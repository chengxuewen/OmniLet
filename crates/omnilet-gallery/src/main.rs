//! Omnilet HMI gallery binary entry point.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use omnilet_gallery::backend::{self, BackendSwitchResult};
use omnilet_gallery::cli;
use omnilet_gallery::mode_router::{ModeRouter, WebBackendPort, to_body_coords};
use omnilet_gallery::native_view::NativeView;
use omnilet_gallery::presenter::GalleryPresenter;
use omnilet_gallery::shell::{
    AppMode, Shell, ShellHit, TOP_BAR_HEIGHT, WINDOW_HEIGHT, WINDOW_WIDTH,
};
use omnilet_gallery::smoke;
use omnilet_gallery::web_view::WebView;
use omnilet_hmi_host::host_input::{HostInputEvent, HostWindowAction};
use omnilet_hmi_host::winit_input::WinitInputState;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

struct GalleryApp {
    hmi_dir: PathBuf,
    web_dir: PathBuf,
    backend_requested: Option<String>,
    web_boot_error: Option<String>,
    smoke_mode: bool,
    smoke: Option<smoke::SmokeDriver>,
    router: Option<ModeRouter>,
    presenter: Option<GalleryPresenter>,
    window: Option<Arc<Window>>,
    display_handle: Option<winit::event_loop::OwnedDisplayHandle>,
    input: WinitInputState,
    cursor: (f64, f64),
    scale: f32,
    failed: bool,
    exiting: bool,
}

impl GalleryApp {
    fn new(
        hmi_dir: PathBuf,
        web_dir: PathBuf,
        backend_requested: Option<String>,
        web_boot_error: Option<String>,
        smoke_mode: bool,
    ) -> Self {
        Self {
            hmi_dir,
            web_dir,
            backend_requested,
            web_boot_error,
            smoke_mode,
            smoke: None,
            router: None,
            presenter: None,
            window: None,
            display_handle: None,
            input: WinitInputState::new(),
            cursor: (0.0, 0.0),
            scale: 1.0,
            failed: false,
            exiting: false,
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, stage: &str, reason: &str) {
        eprintln!("GALLERY_ERROR {stage} {reason}");
        self.failed = true;
        self.exiting = true;
        event_loop.exit();
    }

    fn request_redraw(&self) {
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    fn apply_window_actions(&self, actions: Vec<HostWindowAction>) {
        if let Some(window) = self.window.as_ref() {
            for action in actions {
                match action {
                    HostWindowAction::SetImeAllowed(allowed) => {
                        window.set_ime_allowed(allowed);
                    }
                    HostWindowAction::SetImeCursorArea(area) => {
                        window.set_ime_cursor_area(
                            winit::dpi::PhysicalPosition::new(
                                area.x as f64,
                                f64::from(TOP_BAR_HEIGHT) + f64::from(area.y),
                            ),
                            winit::dpi::PhysicalSize::new(area.width.max(1), area.height.max(1)),
                        );
                    }
                }
            }
        }
    }

    fn dump_frame_if_requested(&self, frame: &[u8]) {
        let Ok(dir) = std::env::var("OMNILET_GALLERY_SCREEN_DIR") else {
            return;
        };
        if dir.is_empty() {
            return;
        }
        let Some(router) = self.router.as_ref() else {
            return;
        };
        let name = match router.mode() {
            AppMode::Native => "native.ppm",
            AppMode::Web => "web.ppm",
        };
        let path = std::path::Path::new(&dir).join(name);
        if path.exists() {
            return;
        }
        let mut ppm = Vec::with_capacity(frame.len() / 4 * 3 + 32);
        ppm.extend_from_slice(
            format!("P6\n{} {}\n255\n", WINDOW_WIDTH, WINDOW_HEIGHT).as_bytes(),
        );
        for pixel in frame.chunks_exact(4) {
            ppm.extend_from_slice(&pixel[..3]);
        }
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(path, ppm);
    }

    fn render_and_present(&mut self, event_loop: &ActiveEventLoop) {
        let fonts = omnilet_hmi_render::font::FontRegistry::new();
        let scale = self.scale;
        let frame = match self.router.as_mut() {
            Some(router) => {
                let body = router.active_body_frame();
                let shell = router.shell();
                omnilet_gallery::presenter::render_window_frame_scaled(
                    shell, &fonts, &body, scale,
                )
            }
            None => return,
        };
        let frame = match frame {
            Ok(frame) => frame,
            Err(error) => {
                self.fail(event_loop, "compose", &error);
                return;
            }
        };
        self.dump_frame_if_requested(&frame);
        let result = match self.presenter.as_mut() {
            Some(presenter) => presenter.present_rgba(&frame),
            None => return,
        };
        if let Err(error) = result {
            self.fail(event_loop, "present", &error);
        }
    }

    fn route_body(&mut self, event: HostInputEvent) {
        let Some(router) = self.router.as_mut() else {
            return;
        };
        match router.route_body_input(event) {
            Ok(actions) => self.apply_window_actions(actions),
            Err(_) => {
                // Web failure already fell back to Native with a visible status.
            }
        }
        self.request_redraw();
    }

    fn handle_shell_hit(&mut self, hit: ShellHit) {
        let Some(router) = self.router.as_mut() else {
            return;
        };
        match hit {
            ShellHit::NativeButton => {
                if let Ok(actions) = router.switch_mode(AppMode::Native) {
                    self.apply_window_actions(actions);
                }
                self.request_redraw();
            }
            ShellHit::WebButton => {
                if let Ok(actions) = router.switch_mode(AppMode::Web) {
                    self.apply_window_actions(actions);
                }
                self.request_redraw();
            }
            ShellHit::BackendButton => {
                let open = !router.shell().backend_overlay_open();
                router.shell_mut().set_overlay_open(open);
                self.request_redraw();
            }
            ShellHit::EngineButton => {
                router.shell_mut().toggle_engine_overlay();
                self.request_redraw();
            }
            ShellHit::EngineEntry(index) => {
                let _ = router.select_engine_entry(index);
                self.request_redraw();
            }
            ShellHit::BackendEntry(index) => {
                let entry = router.shell().entries().get(index).cloned();
                let window = self.window.clone();
                let scale = self.scale;
                if let (Some(entry), Some(window)) = (entry, window) {
                    let display = self.display_handle.clone();
                    let outcome = backend::apply_backend_switch(
                        router.shell_mut(),
                        &entry.id,
                        |present_backend| {
                            GalleryPresenter::attach_window(
                                window,
                                present_backend,
                                display,
                                scale,
                            )
                        },
                    );
                    match outcome {
                        BackendSwitchResult::Switched { value, log, .. } => {
                            self.presenter = Some(value);
                            println!("{log}");
                        }
                        BackendSwitchResult::Fallback { log, .. } => {
                            println!("{log}");
                        }
                        BackendSwitchResult::Rejected { .. } => {}
                    }
                    self.request_redraw();
                }
            }
            ShellHit::OverlayOutside => {
                router.shell_mut().set_overlay_open(false);
                self.request_redraw();
            }
            ShellHit::TopBar | ShellHit::Body => {}
        }
    }

    fn handle_window_event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) {
        match &event {
            WindowEvent::CloseRequested => {
                self.exiting = true;
                event_loop.exit();
                return;
            }
            WindowEvent::RedrawRequested => {
                self.render_and_present(event_loop);
                return;
            }
            WindowEvent::Resized(_) => return,
            _ => {}
        }
        match &event {
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x, position.y);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let state = *state;
                let button = *button;
                let translated = self.input.translate(&event);
                if state == ElementState::Released && button == MouseButton::Left {
                    let Some(hit) = self
                        .router
                        .as_ref()
                        .map(|router| router.shell().hit_test(self.cursor.0, self.cursor.1))
                    else {
                        return;
                    };
                    match hit {
                        ShellHit::Body => {
                            if let Some((bx, by)) = to_body_coords(self.cursor.0, self.cursor.1) {
                                let _ = translated;
                                self.route_body(HostInputEvent::PointerTap { x: bx, y: by });
                            }
                        }
                        other => self.handle_shell_hit(other),
                    }
                }
                return;
            }
            _ => {}
        }
        let translated = self.input.translate(&event);
        let Some(host) = translated else {
            return;
        };
        match host {
            HostInputEvent::PointerDrag {
                start_x,
                start_y,
                x,
                y,
            } => {
                if y >= TOP_BAR_HEIGHT as f32 {
                    self.route_body(HostInputEvent::PointerDrag {
                        start_x,
                        start_y: start_y - TOP_BAR_HEIGHT as f32,
                        x,
                        y: y - TOP_BAR_HEIGHT as f32,
                    });
                }
            }
            other => self.route_body(other),
        }
    }
}

impl ApplicationHandler for GalleryApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("OmniLet HMI Gallery")
            .with_inner_size(PhysicalSize::new(WINDOW_WIDTH, WINDOW_HEIGHT));
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                self.fail(event_loop, "window", &format!("create_window: {error}"));
                return;
            }
        };
        let scale = window.scale_factor() as f32;
        self.scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let native = match NativeView::load_with_scale(&self.hmi_dir, self.scale) {
            Ok(native) => native,
            Err(error) => {
                self.fail(event_loop, "native_load", &error.to_string());
                return;
            }
        };
        let entries = backend::probe_native_entries();
        let (backend_id, present_backend) =
            match backend::resolve_backend(&entries, self.backend_requested.as_deref()) {
                Ok(resolved) => resolved,
                Err(error) => {
                    self.fail(event_loop, "backend", &error);
                    return;
                }
            };
        let display = event_loop.owned_display_handle();
        let presenter = match GalleryPresenter::attach_window(
            Arc::clone(&window),
            present_backend,
            Some(display.clone()),
            self.scale,
        ) {
            Ok(presenter) => presenter,
            Err(error) => {
                self.fail(event_loop, "presenter", &error);
                return;
            }
        };
        let mut shell = Shell::new(entries);
        shell.select_backend(&backend_id);
        if self.web_boot_error.is_some() {
            shell.set_status("Web unavailable: CEF boot failed");
        }
        shell.set_web_engines(if self.web_boot_error.is_some() {
            backend::platform_web_engine_entries(Err("CEF_BOOT_FAILED"))
        } else {
            backend::probe_web_engines()
        });
        let factory_window = Arc::clone(&window);
        let factory_boot_error = self.web_boot_error.clone();
        let factory_scale = window.scale_factor() as f32;
        let factory = Box::new(
            move |id: &str| -> Result<Box<dyn WebBackendPort>, omnilet_gallery::GalleryError> {
                match id {
                    "cef" => Ok(Box::new(WebView::new(factory_boot_error.clone()))),
                    "wkwebview" => {
                        #[cfg(target_os = "macos")]
                        {
                            Ok(Box::new(
                                omnilet_gallery::web_wkwebview::WkWebViewBackend::new(
                                    Arc::clone(&factory_window),
                                    factory_scale,
                                ),
                            ))
                        }
                        #[cfg(not(target_os = "macos"))]
                        {
                            let _ = (&factory_window, factory_scale);
                            Err(omnilet_gallery::GalleryError::WebEngine(
                                "WKWEBVIEW_UNAVAILABLE".into(),
                            ))
                        }
                    }
                    other => Err(omnilet_gallery::GalleryError::WebEngine(format!(
                        "unknown web engine: {other}"
                    ))),
                }
            },
        );
        let mut router = ModeRouter::with_engine_factory(
            shell,
            native,
            factory,
            self.web_dir.clone(),
        );
        router.set_scale(self.scale);
        self.router = Some(router);
        self.presenter = Some(presenter);
        self.window = Some(window);
        self.display_handle = Some(display);
        if self.smoke_mode {
            if let Some(window) = self.window.as_ref() {
                window.focus_window();
            }
            self.smoke = Some(smoke::SmokeDriver::new());
        } else {
            println!("{}", omnilet_gallery::shell::ready_line(self.scale, &backend_id));
        }
        self.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if self.failed || self.exiting {
            return;
        }
        self.handle_window_event(event_loop, event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let web_mode = self
            .router
            .as_ref()
            .is_some_and(|router| router.mode() == AppMode::Web);
        if web_mode {
            if let Some(router) = self.router.as_mut() {
                let _ = router.pump();
            }
            self.request_redraw();
        }
        if self.smoke.is_none() {
            if web_mode {
                event_loop.set_control_flow(ControlFlow::WaitUntil(
                    Instant::now() + Duration::from_millis(16),
                ));
            } else {
                event_loop.set_control_flow(ControlFlow::Wait);
            }
            return;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + Duration::from_millis(16),
        ));
        let Some(window) = self.window.clone() else {
            return;
        };
        let outcome = match (self.smoke.as_mut(), self.router.as_mut()) {
            (Some(driver), Some(router)) => driver.tick(router, &window),
            _ => None,
        };
        match outcome {
            Some(Ok(line)) => {
                println!("{line}");
                self.smoke = None;
                self.exiting = true;
                event_loop.exit();
            }
            Some(Err(reason)) => {
                self.smoke = None;
                self.fail(event_loop, "smoke", &reason);
            }
            None => {}
        }
    }
}

fn print_web_boot_error(error: &omnilet_gallery::GalleryError) {
    match error {
        omnilet_gallery::GalleryError::WebEngine(reason) => {
            eprintln!("GALLERY_ERROR web_engine {reason}")
        }
        other => eprintln!("GALLERY_ERROR web {other}"),
    }
}

fn native_display_scale() -> f32 {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::NSScreen;
        if let Some(mtm) = objc2::MainThreadMarker::new()
            && let Some(screen) = NSScreen::mainScreen(mtm)
        {
            let scale = screen.backingScaleFactor() as f32;
            if scale.is_finite() && scale > 0.0 {
                return scale;
            }
        }
        1.0
    }
    #[cfg(not(target_os = "macos"))]
    {
        1.0
    }
}

fn boot_web_early() -> Result<(), omnilet_gallery::GalleryError> {
    WebView::boot_early_with_scale(native_display_scale())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    #[cfg(target_os = "macos")]
    if args.first().map(String::as_str) == Some("--macos-cef-check") {
        return omnilet_gallery::smoke_macos::run_cef_check_cli(&args[1..]);
    }
    // CEF child processes re-exec this binary with --type=...; handle them before
    // strict CLI parsing so Chromium helpers are accepted.
    if args.iter().any(|arg| arg.starts_with("--type=")) {
        if let Err(error) = WebView::boot_early() {
            eprintln!("GALLERY_ERROR cef_child {error}");
            return ExitCode::from(1);
        }
        eprintln!("GALLERY_ERROR cef_child execute_process returned for child arguments");
        return ExitCode::from(1);
    }
    let options = match cli::parse_args(args) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("GALLERY_ERROR cli {error}");
            return ExitCode::from(2);
        }
    };
    if options.help {
        println!("{}", cli::usage());
        return ExitCode::SUCCESS;
    }
    if options.list_backends {
        if let Err(error) = smoke::list_backends() {
            eprintln!("GALLERY_ERROR backend {error}");
            return ExitCode::from(2);
        }
        return ExitCode::SUCCESS;
    }
    if let Some(engine) = options.web_probe.clone() {
        let Some(web_dir) = options.web_dir.clone() else {
            eprintln!("GALLERY_ERROR cli --web-probe requires --web-dir");
            return ExitCode::from(2);
        };
        let probe_scale = native_display_scale();
        let result = match engine.as_str() {
            "cef" => WebView::run_probe(&web_dir, probe_scale),
            "wkwebview" => {
                #[cfg(target_os = "macos")]
                {
                    omnilet_gallery::web_wkwebview::run_probe(&web_dir, probe_scale)
                }
                #[cfg(not(target_os = "macos"))]
                {
                    Err(omnilet_gallery::GalleryError::WebEngine(
                        "WKWEBVIEW_UNAVAILABLE".into(),
                    ))
                }
            }
            other => Err(omnilet_gallery::GalleryError::Cli(format!(
                "invalid web probe: {other}"
            ))),
        };
        match result {
            Ok(line) => {
                println!("{line}");
                return ExitCode::SUCCESS;
            }
            Err(omnilet_gallery::GalleryError::WebEngine(reason)) => {
                eprintln!("GALLERY_ERROR web_engine {reason}");
                return ExitCode::from(1);
            }
            Err(error) => {
                eprintln!("GALLERY_ERROR web {error}");
                return ExitCode::from(1);
            }
        }
    }
    if options.check {
        let (Some(hmi_dir), Some(web_dir)) = (options.hmi_dir.clone(), options.web_dir.clone())
        else {
            eprintln!("GALLERY_ERROR cli --check requires --web-dir and --hmi-dir");
            return ExitCode::from(2);
        };
        #[cfg(not(target_os = "macos"))]
        if let Err(error) = boot_web_early() {
            print_web_boot_error(&error);
            return ExitCode::from(1);
        }
        #[cfg(target_os = "macos")]
        let check_result = omnilet_gallery::smoke_macos::run_check_macos(
            &web_dir,
            &hmi_dir,
            self::native_display_scale(),
        )
        .and_then(|report| report.lines());
        #[cfg(not(target_os = "macos"))]
        let check_result = smoke::run_check(&web_dir, &hmi_dir).map(|report| report.lines());
        match check_result {
            Ok(lines) => {
                for line in lines {
                    println!("{line}");
                }
                return ExitCode::SUCCESS;
            }
            Err(error) => {
                eprintln!("GALLERY_ERROR {} {}", error.stage, error.reason);
                return ExitCode::from(1);
            }
        }
    }
    let Some(hmi_dir) = options.hmi_dir.clone() else {
        eprintln!("GALLERY_ERROR cli missing --hmi-dir <dir>");
        return ExitCode::from(2);
    };
    let web_dir = options
        .web_dir
        .clone()
        .unwrap_or_else(|| PathBuf::from(""));
    if options.smoke {
        if let Err(error) = boot_web_early() {
            print_web_boot_error(&error);
            return ExitCode::from(1);
        }
        if options.web_dir.is_none() {
            eprintln!("GALLERY_ERROR cli --smoke requires --web-dir");
            return ExitCode::from(2);
        }
    }
    // Adjudication 5 A: early windowless OSR boot in the main process before winit.
    let web_boot_error = if options.smoke {
        None
    } else {
        match boot_web_early() {
            Ok(()) => None,
            Err(error) => Some(error.to_string()),
        }
    };
    let event_loop = match EventLoop::new() {
        Ok(event_loop) => event_loop,
        Err(error) => {
            eprintln!("GALLERY_ERROR event_loop {error}");
            return ExitCode::from(1);
        }
    };
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = GalleryApp::new(
        hmi_dir,
        web_dir,
        options.backend.clone(),
        web_boot_error,
        options.smoke,
    );
    if let Err(error) = event_loop.run_app(&mut app) {
        eprintln!("GALLERY_ERROR run_app {error}");
        return ExitCode::from(1);
    }
    if app.failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
