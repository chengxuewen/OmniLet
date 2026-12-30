//! Native WKWebView web backend (macOS default engine) over wry.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use omnilet_hmi_host::host_input::HostInputEvent;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::mode_router::{CapturedFrame, WebBackendPort, WebPresentation, WebProbe};
use crate::shell::{BODY_HEIGHT, BODY_WIDTH, TOP_BAR_HEIGHT, UiRect, WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::GalleryError;

pub const HOST_INFO_JS: &str = "window.__omniletHostInfo = { mode: 'web', backend: 'wkwebview' };";

pub const SHIM_JS: &str = r#"
(function () {
  if (!window.ipc || !window.ipc.postMessage) { return; }
  var pending = {};
  var nextId = 1;
  window.omnilet = window.omnilet || {};
  window.omnilet.__dispatch = function (id, result) {
    var entry = pending[id];
    if (!entry) { return; }
    delete pending[id];
    if (result && result.ok) { entry.resolve(result); } else { entry.reject((result && result.error) || "storage failed"); }
  };
  function call(op, key, value) {
    return new Promise(function (resolve, reject) {
      var id = nextId++;
      pending[id] = { resolve: resolve, reject: reject };
      var msg = { op: op, id: id, key: key };
      if (value !== undefined) { msg.value = value; }
      window.ipc.postMessage(JSON.stringify(msg));
    });
  }
  window.cefQuery = function (o) {
    var req;
    try { req = JSON.parse(o.request); } catch (e) { if (o.onFailure) o.onFailure(-1, "bad request"); return; }
    if (req.m === "omnilet.storage.get") {
      call("storageGet", req.a, undefined).then(function (res) {
        if (o.onSuccess) o.onSuccess(res.value === null || res.value === undefined ? "null" : JSON.stringify(res.value));
      }, function (err) { if (o.onFailure) o.onFailure(-1, String(err)); });
      return;
    }
    if (req.m === "omnilet.storage.set") {
      var pair;
      try { pair = JSON.parse(req.a); } catch (e) { if (o.onFailure) o.onFailure(-1, "bad set payload"); return; }
      call("storageSet", pair[0], String(pair[1])).then(function () {
        if (o.onSuccess) o.onSuccess("{}");
      }, function (err) { if (o.onFailure) o.onFailure(-1, String(err)); });
      return;
    }
    if (o.onFailure) o.onFailure(-1, "unknown method");
  };
  window.omnilet.storage = {
    set: function (k, v) {
      window.cefQuery({ request: JSON.stringify({ m: "omnilet.storage.set", a: JSON.stringify([k, v]) }), onSuccess: function () {}, onFailure: function () {} });
    },
    get: function (k, onSuccess) {
      window.cefQuery({ request: JSON.stringify({ m: "omnilet.storage.get", a: k }), onSuccess: onSuccess, onFailure: function () {} });
    }
  };
})();
"#;

const PROBE_JS: &str = r#"
(function () {
  window.cefQuery({
    request: JSON.stringify({ m: "omnilet.storage.set", a: JSON.stringify(["gallery-probe", "ok"]) }),
    onSuccess: function () {
      window.cefQuery({
        request: JSON.stringify({ m: "omnilet.storage.get", a: "gallery-probe" }),
        onSuccess: function (v) {
          window.ipc.postMessage(JSON.stringify({ op: "probeResult", payload: v }));
        },
        onFailure: function (c, m) {
          window.ipc.postMessage(JSON.stringify({ op: "probeResult", error: String(m) }));
        }
      });
    },
    onFailure: function (c, m) {
      window.ipc.postMessage(JSON.stringify({ op: "probeResult", error: String(m) }));
    }
  });
})();
"#;

/// Bridge storage/IPC state for one WKWebView instance.
#[derive(Default)]
pub struct BridgeState {
    values: BTreeMap<String, String>,
    probe_payload: Option<String>,
}

fn validate_key(key: &str) -> Result<(), String> {
    if key.is_empty()
        || key.len() > 256
        || key.contains('\0')
        || key.contains('/')
        || key.contains('\\')
        || key.chars().any(|c| c.is_control())
    {
        return Err("invalid storage key".into());
    }
    Ok(())
}

impl BridgeState {
    /// Handle one JSON IPC message; return an optional JS dispatch script.
    pub fn handle_ipc(&mut self, message: &str) -> Option<String> {
        let value: serde_json::Value = serde_json::from_str(message).ok()?;
        let op = value.get("op")?.as_str()?;
        if op == "probeResult" {
            if let Some(payload) = value.get("payload").and_then(|v| v.as_str()) {
                self.probe_payload = Some(payload.to_string());
            } else if let Some(error) = value.get("error").and_then(|v| v.as_str()) {
                self.probe_payload = Some(format!("error:{error}"));
            }
            return None;
        }
        let id = value.get("id").cloned().unwrap_or(serde_json::Value::Null);
        let result = match op {
            "storageGet" => {
                let key = value.get("key").and_then(|v| v.as_str()).unwrap_or("");
                match validate_key(key) {
                    Ok(()) => match self.values.get(key) {
                        Some(stored) => serde_json::json!({"ok": true, "value": stored}),
                        None => serde_json::json!({"ok": true, "value": serde_json::Value::Null}),
                    },
                    Err(error) => serde_json::json!({"ok": false, "error": error}),
                }
            }
            "storageSet" => {
                let key = value.get("key").and_then(|v| v.as_str()).unwrap_or("");
                let stored = value.get("value").and_then(|v| v.as_str()).unwrap_or("");
                match validate_key(key) {
                    Ok(()) => {
                        self.values.insert(key.to_string(), stored.to_string());
                        serde_json::json!({"ok": true, "value": "{}"})
                    }
                    Err(error) => serde_json::json!({"ok": false, "error": error}),
                }
            }
            other => serde_json::json!({"ok": false, "error": format!("unknown op: {other}")}),
        };
        let id_json = serde_json::to_string(&id).ok()?;
        let result_json = serde_json::to_string(&result).ok()?;
        Some(format!(
            "window.omnilet.__dispatch({id_json}, {result_json});"
        ))
    }

    pub fn take_probe_payload(&mut self) -> Option<String> {
        self.probe_payload.take()
    }
}

/// Resolve an `omnilet://app/<rel>` URI to a file under the web package root.
pub fn resolve_web_path(web_dir: &Path, uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("omnilet://")?;
    let rest = if rest == "app" {
        ""
    } else {
        rest.strip_prefix("app/")?
    };
    let rel = rest.split(['?', '#']).next().unwrap_or("");
    let rel = if rel.is_empty() { "index.html" } else { rel };
    let lower = rel.to_ascii_lowercase();
    if rel.starts_with('/')
        || rel.contains('\\')
        || rel.contains('\0')
        || rel.split('/').any(|segment| segment == "..")
        || lower.contains("%2e%2e")
        || lower.contains("%2f")
        || lower.contains("%5c")
    {
        return None;
    }
    let root = web_dir.canonicalize().ok()?;
    let mut path = root.clone();
    for segment in rel.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        path.push(segment);
    }
    let resolved = path.canonicalize().ok()?;
    if !resolved.starts_with(&root) || !resolved.is_file() {
        return None;
    }
    Some(resolved)
}

fn mime_for(path: &Path) -> &'static str {
    match path.extension().and_then(|ext| ext.to_str()).unwrap_or("") {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "otf" => "font/otf",
        _ => "application/octet-stream",
    }
}

fn virtual_font(uri: &str) -> Option<&'static [u8]> {
    let rel = uri.strip_prefix("omnilet://app/")?;
    let rel = rel.split(['?', '#']).next().unwrap_or(rel);
    omnilet_hmi_render::font::bundled_font_files()
        .iter()
        .find(|(name, _)| *name == rel)
        .map(|(_, bytes)| *bytes)
}

fn serve_request(
    web_dir: &Path,
    uri: &str,
    served: &AtomicUsize,
) -> wry::http::Response<Cow<'static, [u8]>> {
    if let Some(font) = virtual_font(uri) {
        return wry::http::Response::builder()
            .status(200)
            .header("Content-Type", "font/otf")
            .body(Cow::Borrowed(font))
            .expect("font response");
    }
    let Some(path) = resolve_web_path(web_dir, uri) else {
        return wry::http::Response::builder()
            .status(404)
            .body(Cow::Owned(Vec::new()))
            .expect("404 response");
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return wry::http::Response::builder()
            .status(404)
            .body(Cow::Owned(Vec::new()))
            .expect("404 response");
    };
    served.fetch_add(1, Ordering::Relaxed);
    wry::http::Response::builder()
        .status(200)
        .header("Content-Type", mime_for(&path))
        .body(Cow::Owned(bytes))
        .expect("file response")
}

/// Logical body rect below the 56px top bar.
pub fn body_bounds() -> UiRect {
    UiRect::new(0, TOP_BAR_HEIGHT as i32, BODY_WIDTH, BODY_HEIGHT)
}

/// Clamp a requested rect so it never covers the native top bar.
pub fn clamp_body_bounds(bounds: UiRect) -> UiRect {
    let top = TOP_BAR_HEIGHT as i32;
    let y = bounds.y.max(top);
    let max_height = (WINDOW_HEIGHT as i32 - y).max(0) as u32;
    UiRect::new(
        bounds.x.max(0),
        y,
        bounds.width.min(WINDOW_WIDTH),
        bounds.height.min(max_height),
    )
}

/// Convert logical body bounds to wry's top-left logical child rect.
pub fn wkwebview_rect_for_body(bounds: UiRect) -> wry::Rect {
    let bounds = clamp_body_bounds(bounds);
    wry::Rect {
        position: wry::dpi::LogicalPosition::new(bounds.x as f64, bounds.y as f64).into(),
        size: wry::dpi::LogicalSize::new(bounds.width as f64, bounds.height as f64).into(),
    }
}

pub fn probe_line(served: usize, scale: f32) -> String {
    format!(
        "GALLERY_WEB_PROBE engine=wkwebview loaded=1 served={served} bridge=ok scale={}",
        crate::format_scale(scale)
    )
}

pub fn payload_is_ok(payload: &str) -> bool {
    match serde_json::from_str::<serde_json::Value>(payload) {
        Ok(serde_json::Value::String(value)) => value == "ok",
        _ => payload == "ok",
    }
}

pub struct WkWebViewBackend {
    parent_window: Arc<Window>,
    webview: Option<wry::WebView>,
    web_dir: Option<PathBuf>,
    bounds: UiRect,
    active: bool,
    bridge: Arc<Mutex<BridgeState>>,
    pending_js: Arc<Mutex<Vec<String>>>,
    eval_results: Arc<Mutex<Vec<String>>>,
    snapshot_slot: Arc<Mutex<Option<Result<(u32, u32, Vec<u8>), String>>>>,
    served: Arc<AtomicUsize>,
    loaded_flag: Arc<AtomicBool>,
}

impl WkWebViewBackend {
    pub fn new(parent_window: Arc<Window>, _scale: f32) -> Self {
        Self {
            parent_window,
            webview: None,
            web_dir: None,
            bounds: body_bounds(),
            active: false,
            bridge: Arc::new(Mutex::new(BridgeState::default())),
            pending_js: Arc::new(Mutex::new(Vec::new())),
            eval_results: Arc::new(Mutex::new(Vec::new())),
            snapshot_slot: Arc::new(Mutex::new(None)),
            served: Arc::new(AtomicUsize::new(0)),
            loaded_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn eval_with_callback(&self, js: &str) -> Result<(), GalleryError> {
        let webview = self
            .webview
            .as_ref()
            .ok_or_else(|| GalleryError::Web("wkwebview not created".into()))?;
        let results = Arc::clone(&self.eval_results);
        webview
            .evaluate_script_with_callback(js, move |result| {
                if let Ok(mut queue) = results.lock() {
                    queue.push(result);
                }
            })
            .map_err(|error| GalleryError::Web(format!("evaluate failed: {error}")))
    }

    pub fn take_eval_result(&self) -> Option<String> {
        self.eval_results
            .lock()
            .ok()
            .and_then(|mut queue| queue.pop())
    }

    pub fn body_bounds_rect(&self) -> UiRect {
        self.bounds
    }

    pub fn page_loaded(&self) -> bool {
        self.loaded_flag.load(Ordering::SeqCst)
    }

    pub fn take_probe_payload(&self) -> Option<String> {
        self.bridge
            .lock()
            .ok()
            .and_then(|mut state| state.take_probe_payload())
    }

    pub fn evaluate_script(&self, js: &str) -> Result<(), GalleryError> {
        let Some(webview) = self.webview.as_ref() else {
            return Err(GalleryError::Web("wkwebview not created".into()));
        };
        webview
            .evaluate_script(js)
            .map_err(|error| GalleryError::Web(format!("evaluate failed: {error}")))
    }

    fn queue_script(&self, script: String) {
        if let Ok(mut queue) = self.pending_js.lock() {
            queue.push(script);
        }
    }

    fn drain_pending(&mut self) -> Result<(), GalleryError> {
        let scripts: Vec<String> = self
            .pending_js
            .lock()
            .map_err(|_| GalleryError::Web("wkwebview js queue poisoned".into()))?
            .drain(..)
            .collect();
        for script in scripts {
            self.evaluate_script(&script)?;
        }
        Ok(())
    }
}

fn js_escape(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
}

impl WebBackendPort for WkWebViewBackend {
    fn load(&mut self, web_dir: &Path) -> Result<(), GalleryError> {
        if self.webview.is_some() {
            return Ok(());
        }
        let pending = Arc::clone(&self.pending_js);
        let bridge = Arc::clone(&self.bridge);
        let loaded = Arc::clone(&self.loaded_flag);
        let protocol_root = web_dir.to_path_buf();
        let protocol_served = Arc::clone(&self.served);
        let bounds = wkwebview_rect_for_body(self.bounds);
        let webview = wry::WebViewBuilder::new()
            .with_bounds(bounds)
            .with_visible(false)
            .with_url("omnilet://app/index.html")
            .with_initialization_script(SHIM_JS)
            .with_initialization_script(HOST_INFO_JS)
            .with_background_throttling(wry::BackgroundThrottlingPolicy::Disabled)
            .with_custom_protocol("omnilet".to_string(), move |_id, request| {
                serve_request(
                    &protocol_root,
                    &request.uri().to_string(),
                    &protocol_served,
                )
            })
            .with_ipc_handler(move |request: wry::http::Request<String>| {
                let body = request.body();
                let Ok(mut state) = bridge.lock() else {
                    return;
                };
                if let Some(script) = state.handle_ipc(body)
                    && let Ok(mut queue) = pending.lock()
                {
                    queue.push(script);
                }
            })
            .with_on_page_load_handler(move |event, _url| {
                if matches!(event, wry::PageLoadEvent::Finished) {
                    loaded.store(true, Ordering::SeqCst);
                }
            })
            .build_as_child(self.parent_window.as_ref())
            .map_err(|error| GalleryError::Web(format!("wkwebview build failed: {error}")))?;
        self.webview = Some(webview);
        self.web_dir = Some(web_dir.to_path_buf());
        Ok(())
    }

    fn pump(&mut self) -> Result<(), GalleryError> {
        self.drain_pending()
    }

    fn frame_rgba(&self) -> Option<&[u8]> {
        None
    }

    fn set_active(&mut self, active: bool) -> Result<(), GalleryError> {
        self.active = active;
        let Some(webview) = self.webview.as_ref() else {
            return Ok(());
        };
        webview
            .set_visible(active)
            .map_err(|error| GalleryError::Web(format!("set_visible failed: {error}")))?;
        if active {
            let _ = webview.focus();
        } else {
            let _ = webview.focus_parent();
        }
        Ok(())
    }

    fn handle_input(&mut self, event: HostInputEvent) -> Result<(), GalleryError> {
        match event {
            HostInputEvent::PointerTap { x, y } => {
                let script = format!(
                    "(function(){{var el=document.elementFromPoint({x},{y});if(el){{el.dispatchEvent(new MouseEvent('mousedown',{{bubbles:true,clientX:{x},clientY:{y}}}));el.dispatchEvent(new MouseEvent('mouseup',{{bubbles:true,clientX:{x},clientY:{y}}}));el.dispatchEvent(new MouseEvent('click',{{bubbles:true,clientX:{x},clientY:{y}}}));}}}})();"
                );
                self.queue_script(script);
            }
            HostInputEvent::Key { text: Some(text), .. } => {
                let escaped = js_escape(&text);
                let script = format!(
                    "(function(){{var el=document.activeElement||document.body;var s={escaped};for(var i=0;i<s.length;i++){{el.dispatchEvent(new KeyboardEvent('keydown',{{key:s[i],bubbles:true}}));if(el.tagName==='INPUT'||el.tagName==='TEXTAREA'){{el.value=(el.value||'')+s[i];el.dispatchEvent(new Event('input',{{bubbles:true}}));}}el.dispatchEvent(new KeyboardEvent('keyup',{{key:s[i],bubbles:true}}));}}}})();"
                );
                self.queue_script(script);
            }
            _ => {}
        }
        Ok(())
    }

    fn served_hits(&self) -> usize {
        self.served.load(Ordering::Relaxed)
    }

    fn presentation(&self) -> WebPresentation {
        WebPresentation::NativeView
    }

    fn set_body_bounds(&mut self, bounds: UiRect) -> Result<(), GalleryError> {
        self.bounds = clamp_body_bounds(bounds);
        if let Some(webview) = self.webview.as_ref() {
            webview
                .set_bounds(wkwebview_rect_for_body(self.bounds))
                .map_err(|error| GalleryError::Web(format!("set_bounds failed: {error}")))?;
        }
        Ok(())
    }

    fn focus(&mut self, focused: bool) -> Result<(), GalleryError> {
        let Some(webview) = self.webview.as_ref() else {
            return Ok(());
        };
        if focused {
            webview
                .focus()
                .map_err(|error| GalleryError::Web(format!("focus failed: {error}")))?;
        } else {
            webview
                .focus_parent()
                .map_err(|error| GalleryError::Web(format!("focus_parent failed: {error}")))?;
        }
        Ok(())
    }

    fn probe_state(&mut self) -> Result<WebProbe, GalleryError> {
        let loaded = self.page_loaded();
        Ok(WebProbe {
            loaded,
            served: self.served_hits(),
            bridge_ok: self.web_dir.is_some() && loaded,
            state: None,
        })
    }

    fn set_overlay_open(&mut self, open: bool) -> Result<(), GalleryError> {
        let Some(webview) = self.webview.as_ref() else {
            return Ok(());
        };
        webview
            .set_visible(self.active && !open)
            .map_err(|error| GalleryError::Web(format!("set_visible failed: {error}")))?;
        if !open && self.active {
            let _ = webview.focus();
        }
        Ok(())
    }

    fn eval_script(&mut self, script: &str) -> Result<(), GalleryError> {
        self.eval_with_callback(script)
    }

    fn take_eval_result(&mut self) -> Option<String> {
        WkWebViewBackend::take_eval_result(self)
    }

    fn snapshot_rgba(&mut self) -> Result<CapturedFrame, GalleryError> {
        self.start_snapshot()?;
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(result) = self.take_snapshot_result() {
                return result;
            }
            if Instant::now() >= deadline {
                return Err(GalleryError::WebEngine(
                    "WKWEBVIEW_SNAPSHOT_FAILED: timeout".into(),
                ));
            }
            let run_loop = objc2_foundation::NSRunLoop::mainRunLoop();
            let limit = objc2_foundation::NSDate::dateWithTimeIntervalSinceNow(0.01);
            run_loop.runUntilDate(&limit);
        }
    }
}

impl WkWebViewBackend {
    /// Begin an asynchronous WKWebView snapshot; poll with `take_snapshot_result`.
    pub fn start_snapshot(&self) -> Result<(), GalleryError> {
        let webview = self
            .webview
            .as_ref()
            .ok_or_else(|| GalleryError::Web("wkwebview not created".into()))?;
        use wry::WebViewExtMacOS;
        let wv = webview.webview();
        let slot = Arc::clone(&self.snapshot_slot);
        let handler = block2::RcBlock::new(
            move |image: *mut objc2_app_kit::NSImage, error: *mut objc2_foundation::NSError| {
                let result = unsafe {
                    if !error.is_null() {
                        Err((*error).localizedDescription().to_string())
                    } else if image.is_null() {
                        Err("snapshot image null".to_string())
                    } else {
                        match objc2::rc::Retained::retain(image) {
                            Some(image) => nsimage_to_rgba(&image),
                            None => Err("snapshot retain failed".to_string()),
                        }
                    }
                };
                if let Ok(mut guard) = slot.lock() {
                    *guard = Some(result);
                }
            },
        );
        unsafe {
            wv.takeSnapshotWithConfiguration_completionHandler(None, &handler);
        }
        Ok(())
    }

    pub fn take_snapshot_result(&self) -> Option<Result<CapturedFrame, GalleryError>> {
        let result = self.snapshot_slot.lock().ok().and_then(|mut guard| guard.take())?;
        Some(match result {
            Ok((width, height, rgba)) => Ok(CapturedFrame {
                width,
                height,
                rgba,
            }),
            Err(error) => Err(GalleryError::WebEngine(format!(
                "WKWEBVIEW_SNAPSHOT_FAILED: {error}"
            ))),
        })
    }

    pub fn has_pending_snapshot(&self) -> bool {
        self.snapshot_slot
            .lock()
            .ok()
            .is_some_and(|guard| guard.is_some())
    }
}

fn nsimage_to_rgba(
    image: &objc2_app_kit::NSImage,
) -> Result<(u32, u32, Vec<u8>), String> {
    let tiff = image
        .TIFFRepresentation()
        .ok_or_else(|| "snapshot tiff missing".to_string())?;
    use objc2::AnyThread;
    let rep = objc2_app_kit::NSBitmapImageRep::initWithData(
        objc2_app_kit::NSBitmapImageRep::alloc(),
        &tiff,
    )
    .ok_or_else(|| "snapshot bitmap missing".to_string())?;
    let width = rep.pixelsWide() as u32;
    let height = rep.pixelsHigh() as u32;
    let bytes_per_row = rep.bytesPerRow() as usize;
    let samples = rep.samplesPerPixel() as usize;
    let bits = rep.bitsPerSample() as usize;
    let ptr = rep.bitmapData();
    if ptr.is_null() || width == 0 || height == 0 {
        return Err("snapshot bitmap empty".to_string());
    }
    let data = unsafe {
        std::slice::from_raw_parts(ptr, bytes_per_row.saturating_mul(height as usize))
    };
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    match (samples, bits) {
        (4, 8) => {
            let alpha_first = rep.bitmapFormat().contains(objc2_app_kit::NSBitmapFormat::AlphaFirst);
            for row in 0..height as usize {
                let start = row * bytes_per_row;
                for x in 0..width as usize {
                    let p = &data[start + x * 4..start + x * 4 + 4];
                    if alpha_first {
                        rgba.extend_from_slice(&[p[1], p[2], p[3], p[0]]);
                    } else {
                        rgba.extend_from_slice(&[p[0], p[1], p[2], p[3]]);
                    }
                }
            }
        }
        (3, 8) => {
            for row in 0..height as usize {
                let start = row * bytes_per_row;
                for x in 0..width as usize {
                    let p = &data[start + x * 3..start + x * 3 + 3];
                    rgba.extend_from_slice(&[p[0], p[1], p[2], 255]);
                }
            }
        }
        _ => {
            return Err(format!(
                "unsupported snapshot format samples={samples} bits={bits}"
            ));
        }
    }
    Ok((width, height, rgba))
}

struct ProbeApp {
    web_dir: PathBuf,
    scale: f32,
    window: Option<Arc<Window>>,
    backend: Option<WkWebViewBackend>,
    probe_sent: bool,
    started: Option<Instant>,
    result: Option<Result<String, GalleryError>>,
}

impl ApplicationHandler for ProbeApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.backend.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("OmniLet Gallery Probe")
            .with_inner_size(winit::dpi::LogicalSize::new(
                WINDOW_WIDTH as f64,
                WINDOW_HEIGHT as f64,
            ))
            .with_visible(false);
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                self.result = Some(Err(GalleryError::Web(format!(
                    "probe window failed: {error}"
                ))));
                event_loop.exit();
                return;
            }
        };
        let mut backend = WkWebViewBackend::new(Arc::clone(&window), self.scale);
        if let Err(error) = WebBackendPort::load(&mut backend, &self.web_dir) {
            self.result = Some(Err(error));
            event_loop.exit();
            return;
        }
        self.window = Some(window);
        self.backend = Some(backend);
        self.started = Some(Instant::now());
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if matches!(event, WindowEvent::CloseRequested) {
            event_loop.exit();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.result.is_some() {
            event_loop.exit();
            return;
        }
        let started = self.started.unwrap_or_else(Instant::now);
        let Some(backend) = self.backend.as_mut() else {
            return;
        };
        if let Err(error) = backend.pump() {
            self.result = Some(Err(error));
            event_loop.exit();
            return;
        }
        if backend.page_loaded() && !self.probe_sent {
            if let Err(error) = backend.evaluate_script(PROBE_JS) {
                self.result = Some(Err(error));
                event_loop.exit();
                return;
            }
            self.probe_sent = true;
        }
        if let Some(payload) = backend.take_probe_payload() {
            let result = if payload_is_ok(&payload) {
                Ok(probe_line(backend.served_hits(), self.scale))
            } else {
                Err(GalleryError::WebEngine(format!(
                    "WKWEBVIEW_PROBE_FAILED: {payload}"
                )))
            };
            self.result = Some(result);
            event_loop.exit();
            return;
        }
        if started.elapsed() > Duration::from_secs(20) {
            self.result = Some(Err(GalleryError::WebEngine(
                "WKWEBVIEW_PROBE_FAILED".into(),
            )));
            event_loop.exit();
            return;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + Duration::from_millis(16),
        ));
    }
}

/// Headless probe: load the web package in a hidden window and check storage.
pub fn run_probe(web_dir: &Path, scale: f32) -> Result<String, GalleryError> {
    let event_loop =
        EventLoop::new().map_err(|error| GalleryError::Web(format!("event loop: {error}")))?;
    event_loop.set_control_flow(ControlFlow::WaitUntil(
        Instant::now() + Duration::from_millis(16),
    ));
    let mut app = ProbeApp {
        web_dir: web_dir.to_path_buf(),
        scale,
        window: None,
        backend: None,
        probe_sent: false,
        started: None,
        result: None,
    };
    event_loop
        .run_app(&mut app)
        .map_err(|error| GalleryError::Web(format!("probe run: {error}")))?;
    app.result
        .unwrap_or_else(|| Err(GalleryError::WebEngine("WKWEBVIEW_PROBE_FAILED".into())))
}
