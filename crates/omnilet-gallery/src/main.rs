//! Omnilet HMI gallery binary entry point.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use omnilet_gallery::backend::{self, BackendEntry, BackendKind};
use omnilet_gallery::cli;
use omnilet_gallery::mode_router::{ModeRouter, to_body_coords};
use omnilet_gallery::native_view::NativeView;
use omnilet_gallery::presenter::GalleryPresenter;
use omnilet_gallery::shell::{
    AppMode, Shell, ShellHit, TOP_BAR_HEIGHT, WINDOW_HEIGHT, WINDOW_WIDTH,
};
use omnilet_gallery::smoke;
use omnilet_gallery::web_view::WebView;
use omnilet_hmi_host::gpu::PresentBackend;
use omnilet_hmi_host::host_input::{HostInputEvent, HostWindowAction};
use omnilet_hmi_host::winit_input::WinitInputState;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

fn resolve_backend(
    entries: &[BackendEntry],
    requested: Option<&str>,
) -> Result<(String, PresentBackend), String> {
    if let Some(id) = requested
        && id != "auto"
    {
        let entry = entries
            .iter()
            .find(|entry| entry.id == id)
            .ok_or_else(|| format!("unknown backend id '{id}'"))?;
        if !entry.enabled || entry.kind != BackendKind::Native {
            return Err(format!(
                "backend '{}' unavailable: {}",
                entry.id, entry.reason
            ));
        }
        return Ok((
            entry.id.clone(),
            backend::parse_present_backend(id)?,
        ));
    }
    let entry = backend::initial_backend(entries)
        .ok_or_else(|| "no enabled native backend probed".to_string())?;
    Ok((
        entry.id.clone(),
        backend::parse_present_backend(&entry.id)?,
    ))
}

struct GalleryApp {
    hmi_dir: PathBuf,
    web_dir: PathBuf,
    backend_requested: Option<String>,
    web_boot_error: Option<String>,
    router: Option<ModeRouter>,
    presenter: Option<GalleryPresenter>,
    window: Option<Arc<Window>>,
    input: WinitInputState,
    cursor: (f64, f64),
    failed: bool,
    exiting: bool,
}

impl GalleryApp {
    fn new(
        hmi_dir: PathBuf,
        web_dir: PathBuf,
        backend_requested: Option<String>,
        web_boot_error: Option<String>,
    ) -> Self {
        Self {
            hmi_dir,
            web_dir,
            backend_requested,
            web_boot_error,
            router: None,
            presenter: None,
            window: None,
            input: WinitInputState::new(),
            cursor: (0.0, 0.0),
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

    fn render_and_present(&mut self, event_loop: &ActiveEventLoop) {
        let fonts = omnilet_hmi_render::font::FontRegistry::new();
        let frame = match self.router.as_mut() {
            Some(router) => {
                let body = router.active_body_frame();
                let shell = router.shell();
                omnilet_gallery::presenter::render_window_frame(shell, &fonts, &body)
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
                let open = !router.shell().overlay_open();
                router.shell_mut().set_overlay_open(open);
                self.request_redraw();
            }
            ShellHit::BackendEntry(index) => {
                let entry = router.shell().entries().get(index).cloned();
                if let Some(entry) = entry {
                    if entry.enabled && entry.kind == BackendKind::Native {
                        router.shell_mut().select_backend(&entry.id);
                        router.shell_mut().set_overlay_open(false);
                    } else {
                        let status = format!("{} disabled: {}", entry.label, entry.reason);
                        router.shell_mut().set_status(status);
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
        let native = match NativeView::load(&self.hmi_dir) {
            Ok(native) => native,
            Err(error) => {
                self.fail(event_loop, "native_load", &error.to_string());
                return;
            }
        };
        let entries = backend::probe_native_entries();
        let (backend_id, present_backend) =
            match resolve_backend(&entries, self.backend_requested.as_deref()) {
                Ok(resolved) => resolved,
                Err(error) => {
                    self.fail(event_loop, "backend", &error);
                    return;
                }
            };
        let presenter = match GalleryPresenter::attach_window(Arc::clone(&window), present_backend)
        {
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
        let web = WebView::new(self.web_boot_error.clone());
        let router = ModeRouter::new(shell, native, Box::new(web), self.web_dir.clone());
        self.router = Some(router);
        self.presenter = Some(presenter);
        self.window = Some(window);
        println!(
            "GALLERY_READY mode=native size={}x{} backend={}",
            WINDOW_WIDTH, WINDOW_HEIGHT, backend_id
        );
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
        if !web_mode {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        }
        if let Some(router) = self.router.as_mut() {
            let _ = router.pump();
        }
        let still_web = self
            .router
            .as_ref()
            .is_some_and(|router| router.mode() == AppMode::Web);
        self.request_redraw();
        if still_web {
            event_loop.set_control_flow(ControlFlow::WaitUntil(
                Instant::now() + Duration::from_millis(16),
            ));
        } else {
            event_loop.set_control_flow(ControlFlow::Wait);
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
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
    if options.check || options.smoke {
        eprintln!("GALLERY_ERROR check not implemented yet");
        return ExitCode::from(2);
    }
    let Some(hmi_dir) = options.hmi_dir.clone() else {
        eprintln!("GALLERY_ERROR cli missing --hmi-dir <dir>");
        return ExitCode::from(2);
    };
    let web_dir = options
        .web_dir
        .clone()
        .unwrap_or_else(|| PathBuf::from(""));
    // Adjudication 5 A: early windowless OSR boot in the main process before winit.
    let web_boot_error = match WebView::boot_early() {
        Ok(()) => None,
        Err(error) => Some(error.to_string()),
    };
    let event_loop = match EventLoop::new() {
        Ok(event_loop) => event_loop,
        Err(error) => {
            eprintln!("GALLERY_ERROR event_loop {error}");
            return ExitCode::from(1);
        }
    };
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = GalleryApp::new(hmi_dir, web_dir, options.backend.clone(), web_boot_error);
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
