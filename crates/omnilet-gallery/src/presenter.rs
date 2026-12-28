//! Window presenter over the wgpu host surface for composited RGBA frames.

use std::sync::Arc;

use omnilet_hmi_host::gpu::{GpuRenderer, GpuSurface, PresentBackend};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_render::{Renderer, SurfaceHandle};

use crate::shell::{self, Shell};

pub struct GalleryPresenter {
    renderer: GpuRenderer,
}

impl GalleryPresenter {
    pub fn attach_window(
        window: Arc<winit::window::Window>,
        backend: PresentBackend,
        display: Option<winit::event_loop::OwnedDisplayHandle>,
    ) -> Result<Self, String> {
        let mut renderer =
            GpuRenderer::with_fonts_backend_display(FontRegistry::new(), backend, display)
                .map_err(|error| format!("renderer init failed: {error:?}"))?;
        let surface = GpuSurface::Window {
            window,
            width: shell::WINDOW_WIDTH,
            height: shell::WINDOW_HEIGHT,
        };
        renderer
            .attach(SurfaceHandle(Box::new(surface)))
            .map_err(|error| format!("attach failed: {error:?}"))?;
        Ok(Self { renderer })
    }

    pub fn present_rgba(&mut self, rgba: &[u8]) -> Result<(), String> {
        self.renderer
            .present_rgba(rgba)
            .map_err(|error| format!("present failed: {error:?}"))
    }

    pub fn renderer(&self) -> &GpuRenderer {
        &self.renderer
    }
}

/// Render and compose one complete 1024x768 window frame.
pub fn render_window_frame(
    shell: &Shell,
    fonts: &FontRegistry,
    body_rgba: &[u8],
) -> Result<Vec<u8>, String> {
    let shell_frame = shell.render_frame(fonts)?;
    shell.compose_frame(&shell_frame, body_rgba)
}
