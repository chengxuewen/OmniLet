//! Embedded web view over CEF windowless OSR.

use std::path::Path;
use std::sync::Arc;

use omnilet_cef::osr::{OsrKey, OsrModifiers};
use omnilet_cef::{BootOptions, CefBackend};
use omnilet_hmi_host::editor::EditKey;
use omnilet_hmi_host::host_input::{HostImeEvent, HostInputEvent, HostModifiers};
use omnilet_webview::{Bounds, WebViewBackend, WebviewParent};

use crate::mode_router::WebBackendPort;
use crate::shell;
use crate::GalleryError;

pub const WEB_FAIL_HOOK: &str = "OMNILET_GALLERY_TEST_WEB_FAIL";

pub struct WebView {
    backend: CefBackend,
    boot_error: Option<String>,
    modifiers: OsrModifiers,
    active: bool,
    frame: Option<Vec<u8>>,
    web_dir: Option<std::path::PathBuf>,
}

impl WebView {
    pub fn boot_early() -> Result<(), GalleryError> {
        CefBackend::boot_with(BootOptions::default())
            .map_err(|error| GalleryError::Web(format!("cef boot failed: {error}")))
    }

    pub fn new(boot_error: Option<String>) -> Self {
        Self {
            backend: CefBackend::default(),
            boot_error,
            modifiers: OsrModifiers::default(),
            active: false,
            frame: None,
            web_dir: None,
        }
    }

    fn ensure_ready(&self) -> Result<(), GalleryError> {
        if let Some(error) = &self.boot_error {
            return Err(GalleryError::Web(error.clone()));
        }
        Ok(())
    }

    fn pump_frame(&mut self) -> Result<(), GalleryError> {
        self.backend.pump_drive();
        if let Some(frame) = self.backend.osr_frame_rgba() {
            if frame.width as usize * frame.height as usize * 4 == frame.rgba.len() {
                self.frame = Some(frame.rgba);
            }
        }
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
            HostInputEvent::PointerDrag { x, y, .. } => {
                self.backend
                    .osr_mouse_move(x.round() as i32, y.round() as i32, self.modifiers)
                    .map_err(map)?;
            }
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
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while self.frame.is_none() {
            self.pump_frame()?;
            if self.frame.is_some() {
                break;
            }
            if std::time::Instant::now() >= deadline {
                return Err(GalleryError::Web(
                    "initial OSR frame timeout (5s)".into(),
                ));
            }
            std::thread::sleep(std::time::Duration::from_millis(16));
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
        if active {
            self.backend.pump_drive();
        }
        Ok(())
    }

    fn handle_input(&mut self, event: HostInputEvent) -> Result<(), GalleryError> {
        self.ensure_ready()?;
        self.send_host_event(event)?;
        self.backend.pump_drive();
        self.pump_frame()
    }

    fn served_hits(&self) -> usize {
        self.backend.offline_served()
    }
}
