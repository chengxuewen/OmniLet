//! CLI/runtime helpers moved out of main.rs to keep the binary entry under 800 lines.

use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use omnilet_gallery::mode_router::ModeRouter;
use omnilet_gallery::shell::{AppMode, WINDOW_HEIGHT, WINDOW_WIDTH};
use omnilet_gallery::web_view::WebView;
use omnilet_hmi_host::host_input::{HostInputEvent, HostWindowAction};
use omnilet_gallery::shell::TOP_BAR_HEIGHT;

pub fn scale_host_event(event: HostInputEvent, scale: f32) -> HostInputEvent {
    let scale = if scale.is_finite() && scale > 0.0 {
        f64::from(scale)
    } else {
        1.0
    };
    let sx = |value: f32| (f64::from(value) / scale) as f32;
    match event {
        HostInputEvent::PointerTap { x, y } => HostInputEvent::PointerTap { x: sx(x), y: sx(y) },
        HostInputEvent::PointerDrag {
            start_x,
            start_y,
            x,
            y,
        } => HostInputEvent::PointerDrag {
            start_x: sx(start_x),
            start_y: sx(start_y),
            x: sx(x),
            y: sx(y),
        },
        other => other,
    }
}

pub fn print_web_boot_error(error: &omnilet_gallery::GalleryError) {
    match error {
        omnilet_gallery::GalleryError::WebEngine(reason) => {
            eprintln!("GALLERY_ERROR web_engine {reason}")
        }
        other => eprintln!("GALLERY_ERROR web {other}"),
    }
}

pub fn native_display_scale() -> f32 {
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

pub fn boot_web_early() -> Result<(), omnilet_gallery::GalleryError> {
    WebView::boot_early_with_scale(native_display_scale())
}

pub fn dump_frame_if_requested(router: Option<&ModeRouter>, frame: &[u8]) {
    let Ok(dir) = std::env::var("OMNILET_GALLERY_SCREEN_DIR") else {
        return;
    };
    if dir.is_empty() {
        return;
    }
    let Some(router) = router else {
        return;
    };
    let name = match router.mode() {
        AppMode::Native => "native.ppm",
        AppMode::Web => "web.ppm",
    };
    let path = Path::new(&dir).join(name);
    if path.exists() {
        return;
    }
    let mut ppm = Vec::with_capacity(frame.len() / 4 * 3 + 32);
    ppm.extend_from_slice(
        format!("P6\n{} {}\n{}", WINDOW_WIDTH, WINDOW_HEIGHT, 255).as_bytes(),
    );
    ppm.extend_from_slice(b"\n");
    for pixel in frame.chunks_exact(4) {
        ppm.extend_from_slice(&pixel[..3]);
    }
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(path, ppm);
}

pub fn web_probe_exit(engine: &str, web_dir: &Path) -> ExitCode {
    let probe_scale = native_display_scale();
    let result = match engine {
        "cef" => WebView::run_probe(web_dir, probe_scale),
        "wkwebview" => {
            #[cfg(target_os = "macos")]
            {
                omnilet_gallery::web_wkwebview::run_probe(web_dir, probe_scale)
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
            ExitCode::SUCCESS
        }
        Err(omnilet_gallery::GalleryError::WebEngine(reason)) => {
            eprintln!("GALLERY_ERROR web_engine {reason}");
            ExitCode::from(1)
        }
        Err(error) => {
            eprintln!("GALLERY_ERROR web {error}");
            ExitCode::from(1)
        }
    }
}

pub fn apply_window_actions(
    window: Option<&Arc<winit::window::Window>>,
    actions: Vec<HostWindowAction>,
) {
    if let Some(window) = window {
        for action in actions {
            match action {
                HostWindowAction::SetImeAllowed(allowed) => {
                    window.set_ime_allowed(allowed);
                }
                HostWindowAction::SetImeCursorArea(area) => {
                    window.set_ime_cursor_area(
                        winit::dpi::LogicalPosition::new(
                            area.x as f64,
                            f64::from(TOP_BAR_HEIGHT) + f64::from(area.y),
                        ),
                        winit::dpi::LogicalSize::new(
                            area.width.max(1),
                            area.height.max(1),
                        ),
                    );
                }
            }
        }
    }
}
