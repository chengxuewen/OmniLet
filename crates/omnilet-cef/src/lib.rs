//! omnilet-cef — the CefBackend `WebViewBackend` implementation (D18/D16 Linux
//! final form). Boot contract CEF-01..05 distilled from the 2026-10-19 spike
//! (crash-witnessed, SDD.md). OSR software path first (no X dependency);
//! the real-window attachment variant is the winmac lane's concern.

use cef::args::Args;
use cef::*;
use std::sync::atomic::AtomicUsize;
use omnilet_webview::{
    Bounds, BridgeHandler, NavigationPolicy, RequestFilter, WebviewError, WebviewEvent, WebviewParent,
    WebViewBackend,
};
use crate::bridge::bridge_registry;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::io::Read;
use std::sync::{Arc, Mutex, OnceLock};

mod bridge;
mod cage;
pub mod macos;
pub mod osr;

#[cfg(target_os = "macos")]
pub use macos::{async_pump_enabled, enable_async_pump, run_macos_helper};

#[cfg(test)]
mod dispatch_guard_tests;
#[cfg(test)]
mod offline_tests;

pub use bridge::{register_storage_handlers, BOOTSTRAP_JS};

/// Bridge dispatch guard: the P3 permission lane (D29/D37 card 3). Returns Ok
/// to allow or Err(message) to fail the request closed before the handler runs.
pub type DispatchGuard = Arc<dyn Fn(&str) -> Result<(), String> + Send + Sync>;

static DISPATCH_GUARD: OnceLock<std::sync::RwLock<Option<DispatchGuard>>> = OnceLock::new();

fn dispatch_guard_slot() -> &'static std::sync::RwLock<Option<DispatchGuard>> {
    DISPATCH_GUARD.get_or_init(|| std::sync::RwLock::new(None))
}

pub fn set_dispatch_guard(guard: DispatchGuard) {
    if let Ok(mut slot) = dispatch_guard_slot().write() {
        *slot = Some(guard);
    }
}

/// Consult the dispatch guard; a poisoned lock fails closed.
pub(crate) fn check_dispatch(method: &str) -> Result<(), String> {
    let slot = dispatch_guard_slot()
        .read()
        .map_err(|_| "CAPABILITY_DENIED: dispatch guard poisoned".to_string())?;
    match slot.as_ref() {
        Some(guard) => guard(method),
        None => Ok(()),
    }
}

/// Set the package identity used by audit/cage lines (D37 card 1).
pub fn set_app_identity(id: &str) {
    cage::set_app_id(id);
}

/// Process-level engine boot options (Phase 1 Task 1.1 B branch).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BootOptions {
    /// CEF native window mode (windowless_rendering_enabled=false, no headless switches).
    pub windowed: bool,
    /// Loopback remote-debugging port; 0 disables (CEF binds 127.0.0.1 by default).
    pub debug_port: u16,
    /// OSR device scale factor (`CefScreenInfo.device_scale_factor`).
    pub device_scale_factor: f32,
}

impl Default for BootOptions {
    fn default() -> Self {
        Self {
            windowed: false,
            debug_port: 0,
            device_scale_factor: 1.0,
        }
    }
}

/// Selected at boot; read by EngineApp and CefBackend::create (one boot per process).
static WINDOWED_MODE: AtomicBool = AtomicBool::new(false);
static DEVICE_SCALE_BITS: AtomicU32 = AtomicU32::new(0x3f80_0000);

pub(crate) fn device_scale_factor() -> f32 {
    f32::from_bits(DEVICE_SCALE_BITS.load(Ordering::SeqCst))
}

/// Resolve CEF resources/locales paths (CEF-03): env override, packaged install
/// tree (`<prefix>/share/omnilet`), binary-adjacent resources (`target/debug`),
/// then the compile-time dev path.
#[cfg(not(target_os = "macos"))]
fn resource_dirs() -> (std::path::PathBuf, std::path::PathBuf) {
    if let Some(v) = std::env::var_os("OMNILET_CEF_RESOURCES_DIR")
        && !v.is_empty()
    {
        let resources = std::path::PathBuf::from(v);
        let locales = std::env::var_os("OMNILET_CEF_LOCALES_DIR")
            .filter(|x| !x.is_empty())
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| resources.join("locales"));
        return (resources, locales);
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(bin) = exe.parent()
    {
        if bin.join("resources.pak").is_file() {
            return (bin.to_path_buf(), bin.join("locales"));
        }
        if let Some(prefix) = bin.parent() {
            // Distribution layout: CEF runtime files live next to libcef.so in lib/.
            let lib = prefix.join("lib");
            if lib.join("resources.pak").is_file() {
                return (lib.clone(), lib.join("locales"));
            }
        }
    }
    let dbg = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debug");
    let dbg = dbg.canonicalize().unwrap_or(dbg);
    let locales = dbg.join("locales");
    (dbg, locales)
}

/// Envelope version gate (D22 Card 2): `schemaVersion` must be 1 and
/// `minEngineVersion` must be <= `engine` (segment-wise compare on dots; a
/// missing segment reads as 0). Fail-closed: an Err verdict refuses the load
/// (the container wiring lands with the Task 9 closed-loop leg; this task
/// lands the function + unit tier).
///
/// # Errors
/// Unreadable JSON, wrong schemaVersion, or a package newer than the engine.
pub fn validate_manifest_version(manifest_bytes: &str, engine: &str) -> Result<(), String> {
    let v: serde_json::Value =
        serde_json::from_str(manifest_bytes).map_err(|e| format!("manifest.json unreadable: {e}"))?;
    let schema = v.get("schemaVersion").and_then(serde_json::Value::as_i64).ok_or("schemaVersion missing")?;
    if schema != 1 {
        return Err(format!("schemaVersion {schema} unsupported (engine speaks 1)"));
    }
    let min = v.get("minEngineVersion").and_then(serde_json::Value::as_str).ok_or("minEngineVersion missing")?;
    let seg = |s: &str| -> Vec<u64> { s.split('.').map(|p| p.parse().unwrap_or(0)).collect() };
    let (mins, engs) = (seg(min), seg(engine));
    for i in 0..mins.len().max(engs.len()) {
        let m = mins.get(i).copied().unwrap_or(0);
        let e = engs.get(i).copied().unwrap_or(0);
        if m > e {
            return Err(format!("package needs engine >= {min}, this engine is {engine}"));
        }
        if m < e {
            return Ok(());
        }
    }
    Ok(())
}

#[cfg(test)]
mod manifest_gate_tests {
    #[test]
    fn min_engine_gate_bites_and_passes() {
        let ok = r#"{"schemaVersion":1,"minEngineVersion":"0.1.0","packageVersion":"0.1.0","files":[]}"#;
        assert!(super::validate_manifest_version(ok, "0.1.0").is_ok());
        assert!(super::validate_manifest_version(ok, "0.2.0").is_ok());
        assert!(super::validate_manifest_version(ok, "0.0.9").is_err());
        assert!(super::validate_manifest_version(r#"{"schemaVersion":2}"#, "0.1.0").is_err());
        assert!(super::validate_manifest_version("not json", "0.1.0").is_err());
    }
}

/// CEF utf16 string → String (the only lossy path through these wrappers:
/// UserfreeUtf16 → Utf16::as_slice → from_utf16_lossy; utf8 types have as_str)
pub fn cef_url_str(u: &CefStringUserfreeUtf16) -> String {
    CefStringUtf16::from(u)
        .as_slice()
        .map(String::from_utf16_lossy)
        .unwrap_or_default()
}

/// Latest painted frame buffer: BGRA bytes + width + height.
type FrameBuf = (Vec<u8>, i32, i32);

/// Process boot state. The App object must outlive CEF (its vtable is
/// referenced by the C side after initialize — lifetime rule CEF-01):
/// intentionally leaked into &'static mut at boot (CEF-01 addendum).
static BOOT: OnceLock<Result<(), String>> = OnceLock::new();

/// CEF Browser/Host handles are documented callable from any thread
/// (internally forward to the UI thread) — hence Send is safe here.
/// Thread-CAVEAT (CEF-01): pump_drive must run on the SAME thread that
/// booted (external message pump contract); the container core pumps on
/// the main thread (invariant ④), so this holds by construction.
pub(crate) struct SendBrowser(pub(crate) Browser);
// SAFETY: CEF threading model guarantees CefBrowser method thread-safety.
unsafe impl Send for SendBrowser {}

#[derive(Clone)]
struct AppCore;

wrap_browser_process_handler! {
    struct EngineBrowserProc {}

    impl BrowserProcessHandler {
        // Required on macOS: registers the external-pump scheduler callback so
        // CEF does not fall back to the blocking NSApplication pump.
        fn on_schedule_message_pump_work(&self, _delay_ms: i64) {}
    }
}

wrap_app! {
    struct EngineApp {
        core: AppCore,
    }

    impl App {
        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(EngineBrowserProc::new())
        }

        fn render_process_handler(&self) -> Option<RenderProcessHandler> {
            Some(crate::bridge::OmniletRph::new())
        }

        fn on_register_custom_schemes(&self, registrar: Option<&mut SchemeRegistrar>) {
            // omnilet:// = local, secure-context, CORS-eligible (D8 serving lane;
            // flags per cef_scheme_option_t: STANDARD|LOCAL|SECURE|CORS)
            if let Some(r) = registrar {
                use sys::cef_scheme_options_t as so;
                let opts = so::CEF_SCHEME_OPTION_STANDARD as ::std::os::raw::c_int
                    | so::CEF_SCHEME_OPTION_LOCAL as ::std::os::raw::c_int
                    | so::CEF_SCHEME_OPTION_SECURE as ::std::os::raw::c_int
                    | so::CEF_SCHEME_OPTION_CORS_ENABLED as ::std::os::raw::c_int;
                r.add_custom_scheme(Some(&"omnilet".into()), opts);
            }
        }

        fn on_before_command_line_processing(
            &self,
            _process_type: Option<&cef::CefStringUtf16>,
            command_line: Option<&mut CommandLine>,
        ) {
            if let Some(cl) = command_line {
                if !WINDOWED_MODE.load(Ordering::SeqCst) {
                    // CEF-02 headless launch contract (both switches required on Linux)
                    #[cfg(not(target_os = "macos"))]
                    {
                        cl.append_switch(Some(&"headless=new".into()));
                        cl.append_switch_with_value(
                            Some(&"ozone-platform".into()),
                            Some(&"headless".into()),
                        );
                    }
                    // OSR black-frame gate (windowless contract): GPU compositing
                    // under headless SwiftShader submits to a surface OnPaint never
                    // reads — force software compositing.
                    cl.append_switch(Some(&"disable-gpu-compositing".into()));
                } else {
                    // Deterministic screenshot font rasterization across X servers.
                    cl.append_switch(Some(&"disable-lcd-text".into()));
                }
                // standard host posture (osr/cefsimple examples): suppress the
                // implicit startup browser — the host creates what it needs
                cl.append_switch(Some(&"no-startup-window".into()));
                #[cfg(target_os = "macos")]
                {
                    // Gallery has no persistent cookie/profile secrets; avoid the
                    // macOS Keychain "Chromium Safe Storage" access prompt on every
                    // ad-hoc-signed rebuild.
                    cl.append_switch(Some(&"use-mock-keychain".into()));
                    if std::env::var_os("OMNILET_CEF_VERBOSE").is_some() {
                        cl.append_switch_with_value(
                            Some(&"enable-logging".into()),
                            Some(&"stderr".into()),
                        );
                        cl.append_switch_with_value(Some(&"v".into()), Some(&"1".into()));
                    }
                }
            }
        }
    }
}

/// OSR frame sink: view_rect reports current bounds; painted flag proves
/// the pipeline lives (T2 mechanism, promoted from spike).
#[derive(Clone)]
struct FrameSink {
    bounds: Arc<Mutex<(i32, i32)>>,
    painted: Arc<AtomicBool>,
    last_frame: Arc<Mutex<Option<FrameBuf>>>,
    generation: Arc<std::sync::atomic::AtomicU64>,
}

/// Shared serving state for the offline lane (T6): current offline root +
/// served-hit counter (example asserts > 0 = omnilet:// actually answered).
#[derive(Clone, Default)]
pub struct ServingState {
    root: Arc<Mutex<Option<std::path::PathBuf>>>,
    served: Arc<AtomicUsize>,
}

/// extension of WebViewBackend for serving state (backend & handlers share it)
#[derive(Clone)]
pub struct OfflineProvider {
    state: ServingState,
}

const BUNDLED_FONT_FILES: [(&str, &[u8]); 2] = [
    (
        "omnilet-fonts/NotoSansCJKsc-Regular.otf",
        include_bytes!("../../omnilet-hmi-render/assets/fonts/NotoSansCJKsc-Regular.otf"),
    ),
    (
        "omnilet-fonts/NotoSansCJKsc-Bold.otf",
        include_bytes!("../../omnilet-hmi-render/assets/fonts/NotoSansCJKsc-Bold.otf"),
    ),
];

impl OfflineProvider {
    /// Runtime-provided font bytes shared with the HMI FontRegistry.
    pub fn resolve_virtual(&self, url: &str) -> Option<(&'static [u8], &'static str)> {
        let rel = url.strip_prefix("omnilet://app/")?;
        let rel = rel.split('#').next().unwrap_or(rel);
        let rel = rel.split('?').next().unwrap_or(rel);
        BUNDLED_FONT_FILES
            .iter()
            .find(|(name, _)| *name == rel)
            .map(|(_, bytes)| (*bytes, "font/otf"))
    }

    /// Map an omnilet://app/<path> request to a file under the serving root.
    /// Returns (file_path, mime) or None (not ours / traversal miss —
    /// omnilet-protocol resolve is the traversal-proof single point).
    pub fn resolve_omnilet(&self, url: &str) -> Option<(std::path::PathBuf, String)> {
        let root = self.state.root.lock().unwrap().clone()?;
        let rel = url.strip_prefix("omnilet://app/")?;
        let rel = rel.split('#').next().unwrap_or(rel);
        let rel = rel.split('?').next().unwrap_or(rel);
        let rel = if rel.is_empty() { "index.html" } else { rel };
        let lower = rel.to_ascii_lowercase();
        if rel.starts_with('/')
            || rel.contains('\\')
            || rel.contains('\0')
            || rel.split('/').any(|s| s == "..")
            || lower.contains("%2e%2e")
            || lower.contains("%2f")
        {
            crate::cage::audit_blocked("path", url, "host-sensitive-path");
            return None;
        }
        let resolved = omnilet_protocol::resolve(&root, rel);
        match resolved {
            omnilet_protocol::Resolved::File(path) => {
                self.state.served.fetch_add(1, Ordering::Relaxed);
                let mime = mime_for(&path).to_string();
                Some((path, mime))
            }
            omnilet_protocol::Resolved::Miss => None,
        }
    }

    pub fn served_hits(&self) -> usize {
        self.state.served.load(Ordering::Relaxed)
    }
}

/// Minimal mime table for offline packages (extension → type; unknown = octet-stream).
fn mime_for(path: &std::path::Path) -> &'static str {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    match ext {
        "html" | "htm" => "text/html",
        "js" | "mjs" => "text/javascript",
        "css" => "text/css",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "wasm" => "application/wasm",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

wrap_render_handler! {
    struct FrameSinkHolder {
        sink: FrameSink,
    }

    impl RenderHandler {
        fn view_rect(&self, _browser: Option<&mut Browser>, rect: Option<&mut Rect>) {
            let (w, h) = *self.sink.bounds.lock().unwrap();
            if let Some(r) = rect {
                r.width = w;
                r.height = h;
            }
        }

        fn screen_info(
            &self,
            _browser: Option<&mut Browser>,
            screen_info: Option<&mut ScreenInfo>,
        ) -> i32 {
            let Some(info) = screen_info else {
                return 0;
            };
            let (w, h) = *self.sink.bounds.lock().unwrap();
            info.device_scale_factor = crate::device_scale_factor();
            info.rect = Rect { x: 0, y: 0, width: w, height: h };
            info.available_rect = info.rect.clone();
            1
        }

        fn on_paint(
            &self,
            _browser: Option<&mut Browser>,
            _type_: PaintElementType,
            _dirty_rects: Option<&[Rect]>,
            _buffer: *const u8,
            _width: ::std::os::raw::c_int,
            _height: ::std::os::raw::c_int,
        ) {
            self.sink.painted.store(true, Ordering::Relaxed);
            self.sink
                .generation
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            // keep the latest frame for pixel-level proofs (eval visibility check)
            let len = (_width.max(0) * _height.max(0) * 4) as usize;
            if !_buffer.is_null() && len > 0 {
                let bytes = unsafe { std::slice::from_raw_parts(_buffer, len).to_vec() };
                *self.sink.last_frame.lock().unwrap() = Some((bytes, _width, _height));
            }
        }
    }
}

// The offline serving lane: delegate resource loads to the process
// ResourceManager (directory provider added by load_offline_dir).
// IO-thread contract: manager provider callbacks arrive on CEF's IO thread
// (provider debug_asserts it; we only hand objects over, no thread jumps).
wrap_resource_request_handler! {
    struct OfflineRrh {
        provider: OfflineProvider,
    }

    impl ResourceRequestHandler {
        // T6 synchronous serving lane (replaced manager async provider which never
        // completes under external-pump headless — root-caused 2026-10-19):
        // omnilet://app/<rel> -> resolve (protocol proofs, counted) -> file stream.
        fn resource_handler(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
        ) -> Option<ResourceHandler> {
            let url = request.map(|r| cef_url_str(&r.url()))?;
            if let Some((bytes, mime)) = self.provider.resolve_virtual(&url) {
                // Runtime-provided font is not counted in offline served hits.
                return Some(bridge::OfflineResHandler::new(
                    std::sync::Arc::new(bytes.to_vec()),
                    mime.to_string(),
                    std::sync::Arc::new(std::sync::Mutex::new(0i64)),
                ));
            }
            let (path, mime) = self.provider.resolve_omnilet(&url)?;
            // NOTE: cef_response.mime_type accepts the bare type only — a
            // "; charset=..." suffix fails MIME parsing and Chromium falls
            // back to text/plain (renders source as one line, no styles).
            // Charset travels via Response::set_charset in the handler.
            let mut body = Vec::new();
            std::fs::File::open(&path).ok()?.read_to_end(&mut body).ok()?;
            Some(bridge::OfflineResHandler::new(
                std::sync::Arc::new(body),
                mime,
                std::sync::Arc::new(std::sync::Mutex::new(0i64)),
            ))
        }
        fn on_before_resource_load(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            callback: Option<&mut Callback>,
        ) -> ReturnValue {
            let (Some(b), Some(f), Some(r), Some(cb)) = (browser, frame, request, callback) else {
                // D13-2 fail-closed: a gate that cannot read its request must not allow it.
                crate::cage::audit_error("resource", "missing request/callback params");
                return ReturnValue::CANCEL;
            };
            // T8 gate first (off-list resources never reach further)
            let url = cef_url_str(&r.url());
            let reason = match crate::cage::cage().read() {
                Ok(c) => crate::cage::decide_resource(&url, &c).err(),
                Err(_) => Some(crate::cage::UNAVAILABLE),
            };
            if let Some(reason) = reason {
                crate::cage::audit_blocked("resource", &url, reason);
                return ReturnValue::CANCEL;
            }
            // omnilet:// rides the synchronous resource_handler lane (counted
            // inside resolve_omnilet); anything else continues untouched
            let _ = (&b, &f, &r, &cb);
            ReturnValue::CONTINUE
        }
    }
}

wrap_request_handler! {
    struct OfflineRh {
        rrh: ResourceRequestHandler,
    }

    impl RequestHandler {
        fn on_before_browse(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _user_gesture: i32,
            _is_redirect: i32,
        ) -> i32 {
            // D13-2 navigation gate (1 = cancel)
            let Some(url) = request.map(|r| cef_url_str(&r.url())) else {
                crate::cage::audit_error("navigation", "missing request");
                return 1;
            };
            let reason = match crate::cage::cage().read() {
                Ok(c) => crate::cage::decide_navigation(&url, &c).err(),
                Err(_) => Some(crate::cage::UNAVAILABLE),
            };
            if let Some(reason) = reason {
                crate::cage::audit_blocked("navigation", &url, reason);
                return 1;
            }
            0
        }

        fn resource_request_handler(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _request: Option<&mut Request>,
            _is_navigation: i32,
            _is_download: i32,
            _request_initiator: Option<&CefStringUtf16>,
            _disable_default_handling: Option<&mut i32>,
        ) -> Option<ResourceRequestHandler> {
            Some(self.rrh.clone())
        }
    }
}

wrap_client! {
    struct EngineClient {
        render_handler: Option<RenderHandler>,
        request_handler: RequestHandler,
        closed: Arc<AtomicBool>,
        browser_slot: Arc<Mutex<Option<SendBrowser>>>,
    }

    impl Client {
        fn render_handler(&self) -> Option<RenderHandler> {
            self.render_handler.clone()
        }
        fn request_handler(&self) -> Option<RequestHandler> {
            Some(self.request_handler.clone())
        }
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(bridge::OmniletLsp::new(
                self.closed.clone(),
                Some(self.browser_slot.clone()),
            ))
        }
        fn on_process_message_received(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            source_process: ProcessId,
            message: Option<&mut ProcessMessage>,
        ) -> i32 {
            crate::bridge::deliver_browser_message(browser, frame, source_process, message) as i32
        }
        // popup/navigation cage hooks: T8
    }
}

/// The Linux standard-mode backend (D16 final form).
pub struct CefBackend {
    browser: Option<SendBrowser>,
    browser_slot: Arc<Mutex<Option<SendBrowser>>>,
    pending_url: Option<String>,
    pending_focus: Option<bool>,
    pending_hidden: Option<bool>,
    serving: ServingState,
    bounds: Arc<Mutex<(i32, i32)>>,
    painted: Arc<AtomicBool>,
    last_frame: Arc<Mutex<Option<FrameBuf>>>,
    paint_generation: Arc<std::sync::atomic::AtomicU64>,
    offline_dir: Option<std::path::PathBuf>,
    bridges: Vec<(String, crate::bridge::SharedBridge)>, // registered set (T7 live)
    event_cb: Option<Box<dyn Fn(WebviewEvent) + Send>>, // consumed T7/T8
    closed: Arc<AtomicBool>,
}

impl CefBackend {
    /// Process-level boot (call once before the first `create`). Order is the
    /// CEF-01 contract; the returned guard marks the process as booted.
    pub fn boot() -> Result<(), WebviewError> {
        Self::boot_with(BootOptions::default())
    }

    /// Boot with explicit window/debug-port options (Phase 1 B0 windowed host).
    pub fn boot_with(options: BootOptions) -> Result<(), WebviewError> {
        let scale = osr::validate_device_scale(options.device_scale_factor)
            .map_err(WebviewError::Lifecycle)?;
        DEVICE_SCALE_BITS.store(scale.to_bits(), Ordering::SeqCst);
        WINDOWED_MODE.store(options.windowed, Ordering::SeqCst);
        #[cfg(target_os = "macos")]
        {
            let bundle_ok = crate::macos::current_macos_bundle_root().is_ok();
            crate::macos::boot_failure_token(
                crate::macos::injected_cef_boot_failure(),
                bundle_ok,
            )
            .map_err(|token| WebviewError::Lifecycle(token.into()))?;
        }
        let result = BOOT.get_or_init(|| {
            if osr::injected_boot_failure() {
                return Err("injected boot failure (OMNILET_TEST_ENGINE_BOOT_FAIL)".into());
            }
            #[cfg(target_os = "macos")]
            {
                let loader = crate::macos::load_framework(false)?;
                std::mem::forget(loader);
            }
            // CEF-01 order, each step crash-witnessed 2026-10-19:
            let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
            let args = Args::new();
            let app: &mut App = Box::leak(Box::new(EngineApp::new(AppCore {})));
            let ret = execute_process(Some(args.as_main_args()), Some(app), std::ptr::null_mut());
            if ret != -1 {
                // non-browser child (renderer/gpu): CEF owns its exit
                std::process::exit(ret.max(0));
            }
            // CEF-03: parameterized resource/locale resolution.
            // precedence: explicit env override -> packaged install tree (prefix/share/omnilet)
            // -> binary-adjacent resources (cargo target/debug) -> compile-time dev path.
            #[cfg(not(target_os = "macos"))]
            let (resources, locales) = resource_dirs();
            let cache_dir = std::env::temp_dir().join(format!("omnilet-cef-cache-{}", std::process::id()));
            #[cfg(not(target_os = "macos"))]
            let settings = Settings {
                windowless_rendering_enabled: !options.windowed as _,
                external_message_pump: true as _,
                no_sandbox: true as _, // CEF-05 security stance (omnilet layer owns promises)
                remote_debugging_port: options.debug_port as i32,
                root_cache_path: CefString::from(cache_dir.display().to_string().as_str()),
                resources_dir_path: CefString::from(resources.display().to_string().as_str()),
                locales_dir_path: CefString::from(locales.display().to_string().as_str()),
                ..Default::default()
            };
            #[cfg(target_os = "macos")]
            let settings = Settings {
                windowless_rendering_enabled: !options.windowed as _,
                external_message_pump: true as _,
                no_sandbox: true as _, // CEF-05 security stance (omnilet layer owns promises)
                remote_debugging_port: options.debug_port as i32,
                root_cache_path: CefString::from(cache_dir.display().to_string().as_str()),
                ..Default::default()
            };
            let ok = initialize(
                Some(args.as_main_args()),
                Some(&settings),
                Some(app),
                std::ptr::null_mut(),
            );
            osr::map_initialize_result(ok).map_err(|error| error.to_string())
        });
        result.clone().map_err(WebviewError::Lifecycle)
    }

    /// Whether any OSR frame has arrived (T5 verification surface).
    pub fn painted(&self) -> bool {
        self.painted.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Monotonic paint counter; changes only when a new OSR frame arrives.
    pub fn paint_generation(&self) -> u64 {
        self.paint_generation.load(Ordering::Relaxed)
    }

    /// Center pixel (R,G,B) of the latest painted frame — eval-visibility proofs.
    pub fn center_pixel(&self) -> Option<(u8, u8, u8)> {
        let guard = self.last_frame.lock().ok()?;
        let (bytes, w, h) = guard.as_ref()?;
        let (x, y) = (*w / 2, *h / 2);
        let idx = ((y * *w + x) * 4) as usize;
        let bgr = bytes.get(idx..idx + 4)?;
        Some((bgr[2], bgr[1], bgr[0]))
    }

    /// Offline serving hit-count since load (T6 verification surface).
    pub fn offline_served(&self) -> usize {
        self.serving.served.load(Ordering::Relaxed)
    }

    /// Whether the native window/browser was closed by the user or CDP (B0 shutdown).
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    fn host(&self) -> Result<BrowserHost, WebviewError> {
        self.browser
            .as_ref()
            .and_then(|b| b.0.host())
            .ok_or(WebviewError::Lifecycle("no live browser (create first)".into()))
    }

    fn frame(&self) -> Result<Frame, WebviewError> {
        self.browser
            .as_ref()
            .and_then(|b| b.0.main_frame())
            .ok_or(WebviewError::Lifecycle("no main frame".into()))
    }

    pub(crate) fn has_live_or_pending(&self) -> bool {
        self.browser.is_some() || self.offline_dir.is_some() || self.pending_url.is_some()
    }

    /// Adopt the asynchronously created browser handle and flush deferred state.
    fn poll_browser_ready(&mut self) {
        if self.browser.is_none()
            && let Ok(mut slot) = self.browser_slot.lock()
            && let Some(browser) = slot.take()
        {
            self.browser = Some(browser);
        }
        if let Some(host) = self.browser.as_ref().and_then(|browser| browser.0.host()) {
            if let Some(hidden) = self.pending_hidden.take() {
                host.was_hidden(i32::from(hidden));
            }
            if let Some(focused) = self.pending_focus.take() {
                host.set_focus(i32::from(focused));
            }
            if let Some(url) = self.pending_url.take()
                && let Some(frame) = self
                    .browser
                    .as_ref()
                    .and_then(|browser| browser.0.main_frame())
            {
                frame.load_url(Some(&CefString::from(url.as_str())));
            }
        }
    }
}

impl Default for CefBackend {
    fn default() -> Self {
        Self {
            browser: None,
            browser_slot: Arc::new(Mutex::new(None)),
            pending_url: None,
            pending_focus: None,
            pending_hidden: None,
            serving: ServingState::default(),
            bounds: Arc::new(Mutex::new((0, 0))),
            painted: Arc::new(AtomicBool::new(false)),
            last_frame: Arc::new(Mutex::new(None)),
            paint_generation: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            offline_dir: None,
            bridges: Vec::new(),
            event_cb: None,
            closed: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl WebViewBackend for CefBackend {
    fn create(&mut self, _parent: WebviewParent, bounds: Bounds) -> Result<(), WebviewError> {
        if self.browser.is_some() {
            return Err(WebviewError::Lifecycle("already created".into()));
        }
        let size = (bounds.width as i32, bounds.height as i32);
        *self.bounds.lock().unwrap() = size;
        let windowed = WINDOWED_MODE.load(Ordering::SeqCst);
        self.closed.store(false, Ordering::SeqCst);
        self.browser = None;
        if let Ok(mut slot) = self.browser_slot.lock() {
            *slot = None;
        }
        let sink = FrameSink {
            bounds: self.bounds.clone(),
            painted: self.painted.clone(),
            last_frame: self.last_frame.clone(),
            generation: self.paint_generation.clone(),
        };
        let render_handler = if windowed { None } else { Some(FrameSinkHolder::new(sink)) };
        let rrh = OfflineRrh::new(OfflineProvider { state: self.serving.clone() });
        let rh = OfflineRh::new(rrh.clone());
        let window_info = if windowed {
            #[cfg(target_os = "linux")]
            let info = WindowInfo {
                window_name: CefString::from("OmniLet"),
                bounds: Rect {
                    x: bounds.x as i32,
                    y: bounds.y as i32,
                    width: bounds.width as i32,
                    height: bounds.height as i32,
                },
                parent_window: 0,
                windowless_rendering_enabled: 0,
                runtime_style: RuntimeStyle::ALLOY,
                ..Default::default()
            };
            #[cfg(target_os = "macos")]
            let info = WindowInfo {
                window_name: CefString::from("OmniLet"),
                bounds: Rect {
                    x: bounds.x as i32,
                    y: bounds.y as i32,
                    width: bounds.width as i32,
                    height: bounds.height as i32,
                },
                parent_view: std::ptr::null_mut(),
                windowless_rendering_enabled: 0,
                runtime_style: RuntimeStyle::ALLOY,
                ..Default::default()
            };
            info
        } else {
            WindowInfo {
                windowless_rendering_enabled: 1,
                ..Default::default()
            }
        };
        let mut client = EngineClient::new(
            render_handler,
            rh,
            self.closed.clone(),
            self.browser_slot.clone(),
        );
        #[cfg(target_os = "macos")]
        {
            // Async creation avoids spinning the run loop inside the winit event
            // handler; the browser handle arrives via LifeSpanHandler::on_after_created.
            let ok = browser_host_create_browser(
                Some(&window_info),
                Some(&mut client),
                Some(&"about:blank".into()),
                Some(&BrowserSettings {
                    windowless_frame_rate: if windowed { 0 } else { 60 },
                    ..Default::default()
                }),
                None,
                None,
            );
            if ok == 0 {
                return Err(WebviewError::Lifecycle("browser create returned false".into()));
            }
            std::mem::forget(client);
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let browser = browser_host_create_browser_sync(
                Some(&window_info),
                Some(&mut client),
                // about:blank first; navigate()/load_offline_dir() own content
                Some(&"about:blank".into()),
                Some(&BrowserSettings {
                    windowless_frame_rate: if windowed { 0 } else { 60 },
                    ..Default::default()
                }),
                None,
                None,
            )
            .ok_or_else(|| WebviewError::Lifecycle("browser create returned null".into()))?;
            // OSR wake: visible + focused (hidden browsers throttle/park JS tasks)
            if let Some(h) = browser.host() {
                h.was_hidden(0);
                h.set_focus(1);
            }
            self.browser = Some(SendBrowser(browser));
            Ok(())
        }
    }

    fn resize(&mut self, bounds: Bounds) -> Result<(), WebviewError> {
        *self.bounds.lock().unwrap() = (bounds.width as i32, bounds.height as i32);
        // OSR resize = view_rect reports new size; was_resized() updates the viewport
        // (spike-measured 2026-12-17: invalidate alone left innerWidth stale).
        if let Ok(host) = self.host() {
            host.was_resized();
            host.invalidate(PaintElementType::VIEW);
        } else if !self.has_live_or_pending() {
            return Err(WebviewError::Lifecycle("no browser".into()));
        }
        Ok(())
    }

    fn destroy(&mut self) -> Result<(), WebviewError> {
        if let Some(SendBrowser(b)) = self.browser.take()
            && let Some(h) = b.host()
        {
            h.close_browser(1); // force-close (CEF-05: single-omnilet process model)
        }
        Ok(())
    }

    fn navigate(&mut self, url: &str) -> Result<(), WebviewError> {
        let url = CefString::from(url);
        self.frame()?.load_url(Some(&url));
        Ok(())
    }

    fn load_offline_dir(&mut self, dir: &std::path::Path) -> Result<(), WebviewError> {
        // Audit identity comes from the verified signed appId when the container set it
        // (D37 card 1); the directory name is only the last-resort default for examples.
        if let Some(name) = dir.file_name().and_then(|n| n.to_str()) {
            cage::set_app_id(name);
        }
        self.offline_dir = Some(dir.to_path_buf());
        *self.serving.root.lock().map_err(|_| WebviewError::Lifecycle("serving poisoned".into()))? =
            Some(dir.to_path_buf());
        #[cfg(target_os = "macos")]
        {
            self.pending_url = Some("omnilet://app/index.html".to_string());
            self.poll_browser_ready();
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.navigate("omnilet://app/index.html")
        }
    }

    fn eval(&mut self, script: &str) -> Result<String, WebviewError> {
        // D20 (T7 leg re-route): CefFrame::ExecuteJavaScript is non-functional in
        // this build combo (SDD CEF-07). The call rides the live process-message
        // lane instead: renderer performs a render-local eval in the frame's V8
        // context (that lane is proven alive). Result channel stays T7+.
        let mut message = process_message_create(Some(&CefString::from(
            crate::bridge::EVAL_MSG_NAME,
        )))
        .ok_or_else(|| WebviewError::Lifecycle("process message create failed".into()))?;
        if let Some(args) = message.argument_list() {
            args.set_string(0, Some(&CefString::from(script)));
        }
        self.frame()?
            .send_process_message(ProcessId::RENDERER, Some(&mut message));
        Ok("null".into())
    }

    fn register_bridge(&mut self, name: &str, handler: BridgeHandler) -> Result<(), WebviewError> {
        // T7: global registry keyed by the D17 capability name; the browser-side
        // Dispatcher routes window.cefQuery({m}) to it. Name validated here.
        if !name.starts_with("omnilet.") || name.len() < "omnilet.x.y".len() {
            return Err(WebviewError::Lifecycle(format!(
                "bridge name {name:?} violates D17 omnilet.<capability>.<method>"
            )));
        }
        let shared: crate::bridge::SharedBridge = std::sync::Arc::from(handler);
        self.bridges.push((name.to_string(), shared.clone()));
        match bridge_registry().write() {
            Ok(mut reg) => {
                reg.insert(name.to_string(), shared);
                Ok(())
            }
            Err(_) => Err(WebviewError::Lifecycle("bridge registry poisoned".into())),
        }
    }

    fn on_event(&mut self, callback: Box<dyn Fn(WebviewEvent) + Send>) {
        self.event_cb = Some(callback);
    }

    fn set_request_filter(&mut self, filter: RequestFilter) {
        match cage::cage().write() {
            Ok(mut c) => c.filter = Some(filter),
            // The gates fail closed on an unreadable cage, so a failed setter leaves the
            // process blocking rather than allowing — but it must never be silent.
            Err(_) => cage::audit_error("policy-set", "request filter not applied (cage poisoned)"),
        }
    }

    fn set_navigation_policy(&mut self, policy: NavigationPolicy) {
        match cage::cage().write() {
            Ok(mut c) => c.policy = policy,
            Err(_) => cage::audit_error("policy-set", "navigation policy not applied (cage poisoned)"),
        }
    }

    fn pump_drive(&mut self) -> bool {
        self.poll_browser_ready();
        if crate::macos::async_pump_enabled() {
            return true;
        }
        do_message_loop_work();
        true
    }

    fn pump_timeout(&self) -> Option<std::time::Duration> {
        // 60Hz pump pacing (spike-measured 1000/17 pattern from osr example)
        Some(std::time::Duration::from_millis(16))
    }
}


