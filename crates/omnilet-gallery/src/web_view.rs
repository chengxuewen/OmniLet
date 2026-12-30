//! Embedded web view over CEF windowless OSR.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use omnilet_cef::osr::{OsrKey, OsrModifiers};
use omnilet_cef::{BootOptions, CefBackend};
use omnilet_hmi_host::editor::EditKey;
use omnilet_hmi_host::host_input::{HostImeEvent, HostInputEvent, HostModifiers};
use omnilet_webview::{Bounds, WebViewBackend, WebviewParent};

use crate::mode_router::WebBackendPort;
use crate::shell;
use crate::GalleryError;

pub const WEB_FAIL_HOOK: &str = "OMNILET_GALLERY_TEST_WEB_FAIL";

const CEF_PROBE_JS: &str = r#"
(function () {
  window.omnilet.storage.set("gallery-probe", "ok");
  window.cefQuery({
    request: JSON.stringify({ m: "omnilet.storage.get", a: "gallery-probe" }),
    onSuccess: function (v) {
      var got = v;
      try { got = JSON.parse(v); } catch (e) {}
      var payload = got === "ok" ? "ok" : ("bad:" + v);
      window.cefQuery({
        request: JSON.stringify({ m: "omnilet.gallery.probe", a: payload }),
        onSuccess: function () {},
        onFailure: function () {}
      });
    },
    onFailure: function (c, m) {
      window.cefQuery({
        request: JSON.stringify({ m: "omnilet.gallery.probe", a: "get-fail:" + m }),
        onSuccess: function () {},
        onFailure: function () {}
      });
    }
  });
})();
"#;

pub struct WebView {
    backend: CefBackend,
    boot_error: Option<String>,
    modifiers: OsrModifiers,
    active: bool,
    frame: Option<Vec<u8>>,
    has_content_frame: bool,
    last_generation: u64,
    web_dir: Option<std::path::PathBuf>,
    probe_payload: Arc<Mutex<Option<String>>>,
    host_info_injected: bool,
}

impl WebView {
    pub fn boot_early() -> Result<(), GalleryError> {
        Self::boot_early_with_scale(1.0)
    }

    pub fn boot_early_with_scale(scale: f32) -> Result<(), GalleryError> {
        match CefBackend::boot_with(BootOptions {
            device_scale_factor: scale,
            ..Default::default()
        }) {
            Ok(()) => Ok(()),
            Err(error) => {
                #[cfg(target_os = "macos")]
                {
                    let message = error.to_string();
                    if message.contains("CEF_BUNDLE_MISSING") {
                        return Err(GalleryError::WebEngine("CEF_BUNDLE_MISSING".into()));
                    }
                    return Err(GalleryError::WebEngine("CEF_BOOT_FAILED".into()));
                }
                #[cfg(not(target_os = "macos"))]
                {
                    Err(GalleryError::Web(format!("cef boot failed: {error}")))
                }
            }
        }
    }

    pub fn new(boot_error: Option<String>) -> Self {
        Self {
            backend: CefBackend::default(),
            boot_error,
            modifiers: OsrModifiers::default(),
            active: false,
            frame: None,
            has_content_frame: false,
            last_generation: 0,
            web_dir: None,
            probe_payload: Arc::new(Mutex::new(None)),
            host_info_injected: false,
        }
    }

    /// Whether the CEF comparison engine is available on this host.
    pub fn cef_engine_status() -> Result<(), &'static str> {
        #[cfg(target_os = "macos")]
        {
            let bundle_ok = omnilet_cef::macos::current_macos_bundle_root().is_ok();
            omnilet_cef::macos::boot_failure_token(
                omnilet_cef::macos::injected_cef_boot_failure(),
                bundle_ok,
            )
        }
        #[cfg(not(target_os = "macos"))]
        {
            Ok(())
        }
    }

    /// Headless `--web-probe cef` run: load, storage roundtrip, exact line.
    pub fn run_probe(web_dir: &Path, scale: f32) -> Result<String, GalleryError> {
        Self::boot_early_with_scale(scale)?;
        let mut web = WebView::new(None);
        WebBackendPort::load(&mut web, web_dir)?;
        WebBackendPort::set_active(&mut web, true)?;
        let ready_deadline = Instant::now() + Duration::from_secs(10);
        while !(web.has_content_frame && web.backend.offline_served() >= 4) {
            web.pump()?;
            if Instant::now() >= ready_deadline {
                return Err(GalleryError::WebEngine("CEF_PROBE_FAILED".into()));
            }
            std::thread::sleep(Duration::from_millis(16));
        }
        web.backend
            .eval(CEF_PROBE_JS)
            .map_err(|error| GalleryError::Web(error.to_string()))?;
        let deadline = Instant::now() + Duration::from_secs(20);
        let payload = loop {
            web.pump()?;
            if let Some(value) = web
                .probe_payload
                .lock()
                .ok()
                .and_then(|guard| guard.clone())
            {
                break value;
            }
            if Instant::now() >= deadline {
                return Err(GalleryError::WebEngine("CEF_PROBE_FAILED".into()));
            }
            std::thread::sleep(Duration::from_millis(16));
        };
        if payload != "ok" {
            return Err(GalleryError::WebEngine(format!(
                "CEF_PROBE_FAILED: {payload}"
            )));
        }
        let frame = web
            .backend
            .osr_frame_rgba()
            .ok_or_else(|| GalleryError::Web("probe frame missing".into()))?;
        let (expected_width, expected_height) = omnilet_cef::osr::physical_osr_size(
            shell::BODY_WIDTH,
            shell::BODY_HEIGHT,
            scale,
        )
        .map_err(GalleryError::WebEngine)?;
        if (frame.width, frame.height) != (expected_width, expected_height) {
            return Err(GalleryError::WebEngine(format!(
                "CEF_PROBE_FAILED: frame {}x{} != {expected_width}x{expected_height}",
                frame.width, frame.height
            )));
        }
        let served = web.served_hits();
        Ok(format!(
            "GALLERY_WEB_PROBE engine=cef loaded=1 served={served} bridge=ok scale={}",
            crate::format_scale(scale)
        ))
    }

    fn ensure_ready(&self) -> Result<(), GalleryError> {
        if let Some(error) = &self.boot_error {
            return Err(GalleryError::Web(error.clone()));
        }
        Ok(())
    }

    fn pump_frame(&mut self) -> Result<(), GalleryError> {
        self.backend.pump_drive();
        let generation = self.backend.paint_generation();
        if self.has_content_frame && generation == self.last_generation {
            return Ok(());
        }
        if let Some(frame) = self.backend.osr_frame_rgba()
            && frame.width as usize * frame.height as usize * 4 == frame.rgba.len()
            && frame_has_content(&frame.rgba)
        {
            self.frame = Some(frame.rgba);
            self.has_content_frame = true;
        }
        if self.has_content_frame && !self.host_info_injected {
            let _ = self
                .backend
                .eval("window.__omniletHostInfo={mode:'web',backend:'cef-osr'};");
            self.host_info_injected = true;
        }
        self.last_generation = generation;
        Ok(())
    }

    fn copy_modifiers(modifiers: HostModifiers) -> OsrModifiers {
        OsrModifiers {
            shift: modifiers.shift,
            control: modifiers.control,
            alt: modifiers.alt,
        }
    }

    fn send_host_event(&mut self, event: HostInputEvent) -> Result<(), GalleryError> {
        let map = |error: omnilet_webview::WebviewError| GalleryError::Web(error.to_string());
        match event {
            HostInputEvent::PointerTap { x, y } => {
                let xi = x.round() as i32;
                let yi = y.round() as i32;
                self.backend
                    .osr_mouse_move(xi, yi, self.modifiers)
                    .map_err(map)?;
                self.backend
                    .osr_mouse_click(omnilet_cef::osr::OsrMouseButton::Left, xi, yi, self.modifiers, true)
                    .map_err(map)?;
                self.backend
                    .osr_mouse_click(omnilet_cef::osr::OsrMouseButton::Left, xi, yi, self.modifiers, false)
                    .map_err(map)?;
            }
            HostInputEvent::PointerDrag { x, y, .. } | HostInputEvent::PointerMove { x, y } => {
                self.backend
                    .osr_mouse_move(x.round() as i32, y.round() as i32, self.modifiers)
                    .map_err(map)?;
            }
            HostInputEvent::PointerDown { .. } | HostInputEvent::PointerUp { .. } => {}
            HostInputEvent::Modifiers(modifiers) => {
                self.modifiers = Self::copy_modifiers(modifiers);
            }
            HostInputEvent::Key { key, text, .. } => {
                if let Some(key) = key {
                    let osr = match key {
                        EditKey::Enter => Some(OsrKey::Enter),
                        EditKey::Backspace => Some(OsrKey::Backspace),
                        EditKey::Delete => Some(OsrKey::Delete),
                        EditKey::Tab | EditKey::BackTab => Some(OsrKey::Tab),
                        EditKey::Escape => Some(OsrKey::Escape),
                        EditKey::Left => Some(OsrKey::Left),
                        EditKey::Right => Some(OsrKey::Right),
                        EditKey::Home => Some(OsrKey::Home),
                        EditKey::End => Some(OsrKey::End),
                        _ => None,
                    };
                    if let Some(osr_key) = osr {
                        self.backend
                            .osr_key_press(osr_key, self.modifiers)
                            .map_err(map)?;
                    }
                } else if let Some(text) = text {
                    for ch in text.chars() {
                        if ch.is_ascii() {
                            self.backend
                                .osr_key_press(OsrKey::Char(ch), self.modifiers)
                                .map_err(map)?;
                        } else {
                            self.backend.osr_ime_commit(&ch.to_string()).map_err(map)?;
                        }
                    }
                }
            }
            HostInputEvent::Ime(ime) => match ime {
                HostImeEvent::Enabled => {}
                HostImeEvent::Disabled => {
                    self.backend.osr_ime_cancel().map_err(map)?;
                }
                HostImeEvent::Preedit { text, cursor } => {
                    self.backend.osr_ime_preedit(&text, cursor).map_err(map)?;
                }
                HostImeEvent::Commit(text) => {
                    self.backend.osr_ime_commit(&text).map_err(map)?;
                }
            },
            HostInputEvent::Focused(focused) => {
                self.backend.osr_set_focus(focused).map_err(map)?;
            }
            HostInputEvent::Chord { .. } | HostInputEvent::Shortcut { .. } => {}
        }
        Ok(())
    }
}

impl WebBackendPort for WebView {
    fn load(&mut self, web_dir: &Path) -> Result<(), GalleryError> {
        self.ensure_ready()?;
        if std::env::var_os(WEB_FAIL_HOOK).is_some() {
            return Err(GalleryError::Web(format!(
                "injected web failure ({WEB_FAIL_HOOK})"
            )));
        }
        let data_root = web_dir
            .parent()
            .unwrap_or(web_dir)
            .join("gallery-data");
        omnilet_cef::register_storage_handlers(&data_root);
        let slot = Arc::clone(&self.probe_payload);
        self.backend
            .register_bridge(
                "omnilet.gallery.probe",
                Box::new(move |request| {
                    if let Ok(mut guard) = slot.lock() {
                        *guard = Some(request.payload);
                    }
                    request.responder.respond(Ok("ok".to_string()));
                }),
            )
            .map_err(|error| GalleryError::Web(error.to_string()))?;
        self.backend
            .create(
                WebviewParent(Arc::new(())),
                Bounds {
                    x: 0,
                    y: 0,
                    width: shell::BODY_WIDTH,
                    height: shell::BODY_HEIGHT,
                },
            )
            .map_err(|error| GalleryError::Web(format!("create failed: {error}")))?;
        self.backend
            .load_offline_dir(web_dir)
            .map_err(|error| GalleryError::Web(format!("load failed: {error}")))?;
        self.web_dir = Some(web_dir.to_path_buf());
        self.active = false;
        self.host_info_injected = false;
        // CEF can deliver an initial uniform black/transparent paint before the
        // page renders; wait for a real content frame plus the gallery's four
        // offline assets (index.html, css, runtime.js, page js) before switch-in.
        #[cfg(not(target_os = "macos"))]
        {
            const EXPECTED_WEB_ASSETS: usize = 4;
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while self.frame.is_none() || self.backend.offline_served() < EXPECTED_WEB_ASSETS {
                self.pump_frame()?;
                if self.frame.is_some() && self.backend.offline_served() >= EXPECTED_WEB_ASSETS {
                    break;
                }
                if std::time::Instant::now() >= deadline {
                    return Err(GalleryError::Web(
                        "initial OSR content frame timeout (5s)".into(),
                    ));
                }
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
        }
        Ok(())
    }

    fn pump(&mut self) -> Result<(), GalleryError> {
        self.ensure_ready()?;
        self.pump_frame()
    }

    fn frame_rgba(&self) -> Option<&[u8]> {
        self.frame.as_deref()
    }

    fn set_active(&mut self, active: bool) -> Result<(), GalleryError> {
        self.ensure_ready()?;
        let map = |error: omnilet_webview::WebviewError| GalleryError::Web(error.to_string());
        if !active {
            self.backend.osr_ime_cancel().map_err(map)?;
            self.modifiers = OsrModifiers::default();
        }
        self.backend.osr_set_focus(active).map_err(map)?;
        self.backend.osr_set_hidden(!active).map_err(map)?;
        self.active = active;
        // On macOS the event is dispatched from inside a winit callback; pumping
        // CEF's run loop there re-enters AppKit and trips winit's event guard.
        #[cfg(not(target_os = "macos"))]
        if active {
            self.backend.pump_drive();
        }
        Ok(())
    }

    fn handle_input(&mut self, event: HostInputEvent) -> Result<(), GalleryError> {
        self.ensure_ready()?;
        self.send_host_event(event)?;
        #[cfg(not(target_os = "macos"))]
        {
            self.backend.pump_drive();
            self.pump_frame()?;
        }
        Ok(())
    }

    fn served_hits(&self) -> usize {
        self.backend.offline_served()
    }

    fn presentation(&self) -> crate::mode_router::WebPresentation {
        crate::mode_router::WebPresentation::Frame
    }

    fn set_body_bounds(&mut self, bounds: shell::UiRect) -> Result<(), GalleryError> {
        self.ensure_ready()?;
        let map = |error: omnilet_webview::WebviewError| GalleryError::Web(error.to_string());
        self.backend
            .resize(Bounds {
                x: 0,
                y: 0,
                width: bounds.width,
                height: bounds.height,
            })
            .map_err(map)
    }

    fn focus(&mut self, focused: bool) -> Result<(), GalleryError> {
        self.ensure_ready()?;
        let map = |error: omnilet_webview::WebviewError| GalleryError::Web(error.to_string());
        if !focused {
            self.backend.osr_ime_cancel().map_err(map)?;
            self.modifiers = OsrModifiers::default();
        }
        self.backend.osr_set_focus(focused).map_err(map)
    }

    fn probe_state(&mut self) -> Result<crate::mode_router::WebProbe, GalleryError> {
        self.ensure_ready()?;
        self.pump_frame()?;
        let loaded = self.web_dir.is_some() && self.has_content_frame;
        Ok(crate::mode_router::WebProbe {
            loaded,
            served: self.served_hits(),
            bridge_ok: loaded,
            state: None,
        })
    }

    fn has_content(&self) -> bool {
        self.has_content_frame
    }

    fn paint_generation(&self) -> u64 {
        self.backend.paint_generation()
    }

    fn snapshot_rgba(&mut self) -> Result<crate::mode_router::CapturedFrame, GalleryError> {
        self.ensure_ready()?;
        self.pump_frame()?;
        let frame = self
            .backend
            .osr_frame_rgba()
            .ok_or_else(|| GalleryError::Web("snapshot frame missing".into()))?;
        Ok(crate::mode_router::CapturedFrame {
            width: frame.width,
            height: frame.height,
            rgba: frame.rgba,
        })
    }

    fn eval_script(&mut self, script: &str) -> Result<(), GalleryError> {
        self.ensure_ready()?;
        let expression = serde_json::to_string(script)
            .map_err(|error| GalleryError::Web(format!("script encode failed: {error}")))?;
        let wrapped = format!(
            r#"(function(){{try{{var v=(0,eval)({expression});window.cefQuery({{request:JSON.stringify({{m:"omnilet.gallery.probe",a:JSON.stringify(v)}}),onSuccess:function(){{}},onFailure:function(){{}}}});}}catch(e){{window.cefQuery({{request:JSON.stringify({{m:"omnilet.gallery.probe",a:JSON.stringify({{__error:String(e)}})}}),onSuccess:function(){{}},onFailure:function(){{}}}});}}}})();"#
        );
        self.backend
            .eval(&wrapped)
            .map(|_| ())
            .map_err(|error| GalleryError::Web(error.to_string()))
    }

    fn take_eval_result(&mut self) -> Option<String> {
        self.probe_payload
            .lock()
            .ok()
            .and_then(|mut guard| guard.take())
    }
}

/// Reject uniform black/transparent CEF startup frames while accepting page content.
fn frame_has_content(rgba: &[u8]) -> bool {
    let mut first: Option<(u8, u8, u8)> = None;
    for pixel in rgba.chunks_exact(4) {
        let rgb = (pixel[0], pixel[1], pixel[2]);
        if rgb == (0, 0, 0) {
            continue;
        }
        match first {
            None => first = Some(rgb),
            Some(seen) if seen != rgb => return true,
            Some(_) => {}
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::frame_has_content;

    #[test]
    fn rejects_uniform_black_and_accepts_two_tone_content() {
        let mut black = vec![0u8; 1024 * 712 * 4];
        assert!(!frame_has_content(&black));
        // transparent black with alpha 8 still rejected
        for chunk in black.chunks_exact_mut(4) {
            chunk[3] = 8;
        }
        assert!(!frame_has_content(&black));
        let mut white = vec![255u8; 1024 * 712 * 4];
        assert!(!frame_has_content(&white));
        white[0..3].copy_from_slice(&[17, 24, 39]);
        assert!(frame_has_content(&white));
    }
}
