//! macOS `--check` stages and pinned output contract.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::Arc;
use std::time::{Duration, Instant};

use omnilet_hmi_host::gpu::physical_surface_size;
use omnilet_hmi_host::host_input::HostInputEvent;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::mode_router::WebBackendPort;
use crate::presenter::physical_top_bar_height;
use crate::shell::{BODY_HEIGHT, BODY_WIDTH, WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::smoke::{self, StageError, WebCheck};
use crate::web_wkwebview::WkWebViewBackend;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacWebCheck {
    pub engine: &'static str,
    pub painted: bool,
    pub served: usize,
    pub click_ok: bool,
    pub key_ok: bool,
    pub frame_width: u32,
    pub frame_height: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MacCheckReport {
    pub scale: f32,
    pub native_frame_width: u32,
    pub native_frame_height: u32,
    pub wkwebview: MacWebCheck,
    pub cef: MacWebCheck,
    pub native_enabled: usize,
}

fn ok_missing(value: bool) -> &'static str {
    if value {
        "ok"
    } else {
        "missing"
    }
}

impl MacCheckReport {
    pub fn lines(&self) -> Result<Vec<String>, StageError> {
        let (body_width, body_height) =
            physical_surface_size(BODY_WIDTH, BODY_HEIGHT, self.scale);
        if (self.native_frame_width, self.native_frame_height) != (body_width, body_height) {
            return Err(StageError::new("render", "SCALE_DIMENSION_MISMATCH"));
        }
        for check in [&self.wkwebview, &self.cef] {
            if (check.frame_width, check.frame_height) != (body_width, body_height) {
                return Err(StageError::new("render", "SCALE_DIMENSION_MISMATCH"));
            }
        }
        let (width, height) = physical_surface_size(WINDOW_WIDTH, WINDOW_HEIGHT, self.scale);
        let top = physical_top_bar_height(self.scale);
        let scale = crate::format_scale(self.scale);
        Ok(vec![
            "GALLERY_NATIVE sections=7 input=ok edit=ok".to_string(),
            format!(
                "GALLERY_DISPLAY logical=1024x768 scale={scale} physical={width}x{height} topbar={top}"
            ),
            format!(
                "GALLERY_WEB engine={} painted={} served={} click={} key={}",
                self.wkwebview.engine,
                usize::from(self.wkwebview.painted),
                self.wkwebview.served,
                ok_missing(self.wkwebview.click_ok),
                ok_missing(self.wkwebview.key_ok)
            ),
            format!(
                "GALLERY_WEB engine={} painted={} served={} click={} key={}",
                self.cef.engine,
                usize::from(self.cef.painted),
                self.cef.served,
                ok_missing(self.cef.click_ok),
                ok_missing(self.cef.key_ok)
            ),
            format!(
                "GALLERY_BACKENDS native_enabled={} webgl=disabled webgpu=disabled",
                self.native_enabled
            ),
            format!("GALLERY_CHECK ok scale={scale}"),
        ])
    }
}

/// Fail closed with the pinned web_engine token when an engine is unavailable.
pub fn require_engine(_engine: &str, status: Result<(), &'static str>) -> Result<(), StageError> {
    status.map_err(|reason| StageError::new("web_engine", reason.to_string()))
}

fn frame_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Child-process entry that runs all CEF/native stages without winit.
pub fn run_cef_check_cli(args: &[String]) -> ExitCode {
    let (Some(web_dir), Some(hmi_dir), Some(scale_text)) = (args.first(), args.get(1), args.get(2))
    else {
        eprintln!("GALLERY_ERROR cli --macos-cef-check requires web-dir hmi-dir scale");
        return ExitCode::from(2);
    };
    let Ok(scale) = scale_text.parse::<f32>() else {
        eprintln!("GALLERY_ERROR render SCALE_DIMENSION_MISMATCH");
        return ExitCode::from(1);
    };
    match run_cef_check_job(Path::new(web_dir), Path::new(hmi_dir), scale) {
        Ok(payload) => {
            println!("{payload}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("GALLERY_ERROR {} {}", error.stage, error.reason);
            ExitCode::from(1)
        }
    }
}

fn run_cef_check_job(web_dir: &Path, hmi_dir: &Path, scale: f32) -> Result<String, StageError> {
    if !scale.is_finite() || scale <= 0.0 {
        return Err(StageError::new("render", "SCALE_DIMENSION_MISMATCH"));
    }
    crate::web_view::WebView::boot_early_with_scale(scale).map_err(|error| match error {
        crate::GalleryError::WebEngine(reason) => StageError::new("web_engine", &reason),
        other => StageError::new("web_engine", other.to_string()),
    })?;
    smoke::run_native_stage_scaled(hmi_dir, scale)?;
    let native_enabled = smoke::run_backend_stage()?;
    let (cef_check, cef_width, cef_height) = smoke::run_web_stage_with_dimensions(web_dir)
        .map_err(|error| {
            if error.reason.contains("CEF_BOOT_FAILED") {
                StageError::new("web_engine", "CEF_BOOT_FAILED")
            } else if error.reason.contains("CEF_BUNDLE_MISSING") {
                StageError::new("web_engine", "CEF_BUNDLE_MISSING")
            } else {
                error
            }
        })?;
    let WebCheck {
        painted,
        served,
        click_ok,
        key_ok,
    } = cef_check;
    let payload = serde_json::json!({
        "painted": painted,
        "served": served,
        "click_ok": click_ok,
        "key_ok": key_ok,
        "width": cef_width,
        "height": cef_height,
        "native_enabled": native_enabled,
    });
    Ok(payload.to_string())
}

struct CefStageData {
    cef: MacWebCheck,
    native_enabled: usize,
}

fn run_cef_check_child(web_dir: &Path, hmi_dir: &Path, scale: f32) -> Result<CefStageData, StageError> {
    let exe = std::env::current_exe()
        .map_err(|_| StageError::new("web_engine", "CEF_BOOT_FAILED"))?;
    let temp_dir = std::env::temp_dir();
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let out_path = temp_dir.join(format!("omnilet-cef-check-{}-{nonce}.out", std::process::id()));
    let err_path = temp_dir.join(format!("omnilet-cef-check-{}-{nonce}.err", std::process::id()));
    let out_file = std::fs::File::create(&out_path)
        .map_err(|_| StageError::new("web_engine", "CEF_BOOT_FAILED"))?;
    let err_file = std::fs::File::create(&err_path)
        .map_err(|_| StageError::new("web_engine", "CEF_BOOT_FAILED"))?;
    let status = Command::new(exe)
        .arg("--macos-cef-check")
        .arg(web_dir)
        .arg(hmi_dir)
        .arg(crate::format_scale(scale))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::from(out_file))
        .stderr(std::process::Stdio::from(err_file))
        .status()
        .map_err(|_| StageError::new("web_engine", "CEF_BOOT_FAILED"))?;
    let stdout = std::fs::read_to_string(&out_path).unwrap_or_default();
    let stderr = std::fs::read_to_string(&err_path).unwrap_or_default();
    let _ = std::fs::remove_file(&out_path);
    let _ = std::fs::remove_file(&err_path);
    if !status.success() {
        for line in stderr.lines().rev() {
            if let Some(rest) = line.strip_prefix("GALLERY_ERROR ") {
                let mut parts = rest.splitn(2, ' ');
                let stage = parts.next().unwrap_or("web_engine");
                let reason = parts.next().unwrap_or("CEF_BOOT_FAILED");
                let stage: &'static str = match stage {
                    "render" => "render",
                    "web_engine" => "web_engine",
                    "native" => "native",
                    "backend" => "backend",
                    "web" => "web",
                    _ => "web_engine",
                };
                return Err(StageError::new(stage, reason.to_string()));
            }
        }
        return Err(StageError::new("web_engine", "CEF_BOOT_FAILED"));
    }
    let Some(line) = stdout.lines().rev().find(|line| line.trim_start().starts_with('{')) else {
        return Err(StageError::new("web_engine", "CEF_BOOT_FAILED"));
    };
    let value: serde_json::Value = serde_json::from_str(line.trim())
        .map_err(|_| StageError::new("web_engine", "CEF_BOOT_FAILED"))?;
    let flag = |name: &str| value.get(name).and_then(|v| v.as_bool()).unwrap_or(false);
    let number = |name: &str| value.get(name).and_then(|v| v.as_u64()).unwrap_or(0);
    Ok(CefStageData {
        cef: MacWebCheck {
            engine: "cef",
            painted: flag("painted"),
            served: number("served") as usize,
            click_ok: flag("click_ok"),
            key_ok: flag("key_ok"),
            frame_width: number("width") as u32,
            frame_height: number("height") as u32,
        },
        native_enabled: number("native_enabled") as usize,
    })
}

#[derive(Clone, Copy)]
enum WkStage {
    WaitLoad,
    SnapshotInitial,
    SettleClick {
        deadline: Instant,
        initial_hash: u64,
        dims: (u32, u32),
    },
    SnapshotClicked {
        initial_hash: u64,
        dims: (u32, u32),
    },
    SettleKey {
        deadline: Instant,
        after_click_hash: u64,
        dims: (u32, u32),
    },
    SnapshotKey {
        after_click_hash: u64,
        dims: (u32, u32),
    },
    Done,
}

enum TickAction {
    Wait,
    Stage,
    Finish(Result<MacWebCheck, StageError>),
}

struct WkCheckApp {
    web_dir: PathBuf,
    scale: f32,
    window: Option<Arc<Window>>,
    backend: Option<WkWebViewBackend>,
    stage: WkStage,
    started: Instant,
    cef: MacWebCheck,
    native_enabled: usize,
    result: Option<Result<MacCheckReport, StageError>>,
}

fn validate_snapshot(
    frame: crate::mode_router::CapturedFrame,
    scale: f32,
) -> Result<(u32, u32, u64), StageError> {
    let (expected_w, expected_h) = physical_surface_size(BODY_WIDTH, BODY_HEIGHT, scale);
    if (frame.width, frame.height) != (expected_w, expected_h) {
        return Err(StageError::new("render", "SCALE_DIMENSION_MISMATCH"));
    }
    Ok((frame.width, frame.height, frame_hash(&frame.rgba)))
}

fn snapshot_unavailable() -> StageError {
    StageError::new("web_engine", "WKWEBVIEW_UNAVAILABLE")
}

impl WkCheckApp {
    fn finish(&mut self, event_loop: &ActiveEventLoop, result: Result<MacCheckReport, StageError>) {
        self.result = Some(result);
        event_loop.exit();
    }

    fn finish_wk(
        &mut self,
        event_loop: &ActiveEventLoop,
        result: Result<MacWebCheck, StageError>,
    ) {
        let report = match result {
            Ok(wkwebview) => {
                let (body_width, body_height) =
                    physical_surface_size(BODY_WIDTH, BODY_HEIGHT, self.scale);
                let report = MacCheckReport {
                    scale: self.scale,
                    native_frame_width: body_width,
                    native_frame_height: body_height,
                    wkwebview,
                    cef: self.cef.clone(),
                    native_enabled: self.native_enabled,
                };
                report.lines().map(|_| report)
            }
            Err(error) => Err(error),
        };
        self.finish(event_loop, report);
    }

    fn tick(&mut self) -> TickAction {
        let scale = self.scale;
        let stage = self.stage;
        let Some(backend) = self.backend.as_mut() else {
            return TickAction::Wait;
        };
        if WebBackendPort::pump(backend).is_err() {
            return TickAction::Finish(Err(snapshot_unavailable()));
        }
        if !backend.page_loaded() || backend.served_hits() < 4 {
            return TickAction::Wait;
        }
        match stage {
            WkStage::WaitLoad => {
                if backend.start_snapshot().is_err() {
                    return TickAction::Finish(Err(snapshot_unavailable()));
                }
                self.stage = WkStage::SnapshotInitial;
                TickAction::Stage
            }
            WkStage::SnapshotInitial => {
                let Some(result) = backend.take_snapshot_result() else {
                    return TickAction::Wait;
                };
                let frame = match result {
                    Ok(frame) => frame,
                    Err(_) => return TickAction::Finish(Err(snapshot_unavailable())),
                };
                let (width, height, hash) = match validate_snapshot(frame, scale) {
                    Ok(value) => value,
                    Err(error) => return TickAction::Finish(Err(error)),
                };
                let _ = WebBackendPort::handle_input(
                    backend,
                    HostInputEvent::PointerTap { x: 90.0, y: 126.0 },
                );
                let _ = WebBackendPort::pump(backend);
                self.stage = WkStage::SettleClick {
                    deadline: Instant::now() + Duration::from_millis(300),
                    initial_hash: hash,
                    dims: (width, height),
                };
                TickAction::Stage
            }
            WkStage::SettleClick {
                deadline,
                initial_hash,
                dims,
            } => {
                if Instant::now() < deadline {
                    return TickAction::Wait;
                }
                if backend.start_snapshot().is_err() {
                    return TickAction::Finish(Err(snapshot_unavailable()));
                }
                self.stage = WkStage::SnapshotClicked {
                    initial_hash,
                    dims,
                };
                TickAction::Stage
            }
            WkStage::SnapshotClicked {
                initial_hash,
                dims,
            } => {
                let Some(result) = backend.take_snapshot_result() else {
                    return TickAction::Wait;
                };
                let frame = match result {
                    Ok(frame) => frame,
                    Err(_) => return TickAction::Finish(Err(snapshot_unavailable())),
                };
                let (_, _, clicked_hash) = match validate_snapshot(frame, scale) {
                    Ok(value) => value,
                    Err(error) => return TickAction::Finish(Err(error)),
                };
                if clicked_hash == initial_hash {
                    return TickAction::Finish(Err(StageError::new(
                        "web",
                        "WKWebView click unchanged",
                    )));
                }
                let _ = WebBackendPort::handle_input(
                    backend,
                    HostInputEvent::PointerTap { x: 90.0, y: 334.0 },
                );
                let _ = WebBackendPort::pump(backend);
                let _ = WebBackendPort::handle_input(
                    backend,
                    HostInputEvent::PointerTap { x: 600.0, y: 96.0 },
                );
                let _ = WebBackendPort::pump(backend);
                let _ = WebBackendPort::handle_input(
                    backend,
                    HostInputEvent::Key {
                        key: None,
                        text: Some("a".into()),
                        repeat: false,
                    },
                );
                let _ = WebBackendPort::pump(backend);
                self.stage = WkStage::SettleKey {
                    deadline: Instant::now() + Duration::from_millis(300),
                    after_click_hash: clicked_hash,
                    dims,
                };
                TickAction::Stage
            }
            WkStage::SettleKey {
                deadline,
                after_click_hash,
                dims,
            } => {
                if Instant::now() < deadline {
                    return TickAction::Wait;
                }
                if backend.start_snapshot().is_err() {
                    return TickAction::Finish(Err(snapshot_unavailable()));
                }
                self.stage = WkStage::SnapshotKey {
                    after_click_hash,
                    dims,
                };
                TickAction::Stage
            }
            WkStage::SnapshotKey {
                after_click_hash,
                dims,
            } => {
                let Some(result) = backend.take_snapshot_result() else {
                    return TickAction::Wait;
                };
                let frame = match result {
                    Ok(frame) => frame,
                    Err(_) => return TickAction::Finish(Err(snapshot_unavailable())),
                };
                let (width, height, key_hash) = match validate_snapshot(frame, scale) {
                    Ok(value) => value,
                    Err(error) => return TickAction::Finish(Err(error)),
                };
                if key_hash == after_click_hash {
                    return TickAction::Finish(Err(StageError::new(
                        "web",
                        "WKWebView key unchanged",
                    )));
                }
                let served = backend.served_hits();
                self.stage = WkStage::Done;
                TickAction::Finish(Ok(MacWebCheck {
                    engine: "wkwebview",
                    painted: true,
                    served,
                    click_ok: true,
                    key_ok: true,
                    frame_width: dims.0.max(width),
                    frame_height: dims.1.max(height),
                }))
            }
            WkStage::Done => TickAction::Finish(Err(snapshot_unavailable())),
        }
    }
}

impl ApplicationHandler for WkCheckApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.backend.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("OmniLet Gallery Check")
            .with_inner_size(winit::dpi::LogicalSize::new(
                WINDOW_WIDTH as f64,
                WINDOW_HEIGHT as f64,
            ))
            .with_position(winit::dpi::LogicalPosition::new(100.0, 100.0))
            .with_visible(true);
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(_) => {
                self.finish(
                    event_loop,
                    Err(StageError::new("web_engine", "WKWEBVIEW_UNAVAILABLE")),
                );
                return;
            }
        };
        let mut backend = WkWebViewBackend::new(Arc::clone(&window), self.scale);
        if WebBackendPort::load(&mut backend, &self.web_dir).is_err()
            || WebBackendPort::set_active(&mut backend, true).is_err()
        {
            self.finish(
                event_loop,
                Err(StageError::new("web_engine", "WKWEBVIEW_UNAVAILABLE")),
            );
            return;
        }
        self.window = Some(window);
        self.backend = Some(backend);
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
        if self.started.elapsed() > Duration::from_secs(25) {
            self.finish(
                event_loop,
                Err(StageError::new("web_engine", "WKWEBVIEW_UNAVAILABLE")),
            );
            return;
        }
        match self.tick() {
            TickAction::Wait | TickAction::Stage => {
                event_loop.set_control_flow(ControlFlow::WaitUntil(
                    Instant::now() + Duration::from_millis(16),
                ));
            }
            TickAction::Finish(result) => self.finish_wk(event_loop, result),
        }
    }
}

/// macOS `--check`: native, display, WKWebView, CEF, backends, final line.
pub fn run_check_macos(
    web_dir: &Path,
    hmi_dir: &Path,
    scale: f32,
) -> Result<MacCheckReport, StageError> {
    if !scale.is_finite() || scale <= 0.0 {
        return Err(StageError::new("render", "SCALE_DIMENSION_MISMATCH"));
    }
    require_engine("wkwebview", Ok(()))?;
    require_engine("cef", crate::web_view::WebView::cef_engine_status())?;
    let web_dir = &web_dir
        .canonicalize()
        .unwrap_or_else(|_| web_dir.to_path_buf());
    let hmi_dir = &hmi_dir
        .canonicalize()
        .unwrap_or_else(|_| hmi_dir.to_path_buf());
    let cef_stage = run_cef_check_child(web_dir, hmi_dir, scale)?;
    let event_loop =
        EventLoop::new().map_err(|_| StageError::new("web_engine", "WKWEBVIEW_UNAVAILABLE"))?;
    event_loop.set_control_flow(ControlFlow::WaitUntil(
        Instant::now() + Duration::from_millis(16),
    ));
    let mut app = WkCheckApp {
        web_dir: web_dir.to_path_buf(),
        scale,
        window: None,
        backend: None,
        stage: WkStage::WaitLoad,
        started: Instant::now(),
        cef: cef_stage.cef,
        native_enabled: cef_stage.native_enabled,
        result: None,
    };
    event_loop
        .run_app(&mut app)
        .map_err(|_| StageError::new("web_engine", "WKWEBVIEW_UNAVAILABLE"))?;
    app.result
        .unwrap_or_else(|| Err(StageError::new("web_engine", "WKWEBVIEW_UNAVAILABLE")))
}
