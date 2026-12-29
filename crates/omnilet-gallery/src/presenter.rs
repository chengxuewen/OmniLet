//! Window presenter over the wgpu host surface for composited RGBA frames.

use std::sync::Arc;

use omnilet_hmi_host::gpu::{
    GpuRenderer, GpuSurface, PresentBackend, physical_surface_size,
};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_render::{Renderer, SurfaceHandle};

use crate::shell::{self, Shell};

pub struct GalleryPresenter {
    renderer: GpuRenderer,
    scale: f32,
}

impl GalleryPresenter {
    pub fn attach_window(
        window: Arc<winit::window::Window>,
        backend: PresentBackend,
        display: Option<winit::event_loop::OwnedDisplayHandle>,
        scale: f32,
    ) -> Result<Self, String> {
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let mut renderer =
            GpuRenderer::with_fonts_backend_display(FontRegistry::new(), backend, display)
                .map_err(|error| format!("renderer init failed: {error:?}"))?;
        let surface = GpuSurface::Window {
            window,
            logical_width: shell::WINDOW_WIDTH,
            logical_height: shell::WINDOW_HEIGHT,
            scale_factor: scale,
        };
        renderer
            .attach(SurfaceHandle(Box::new(surface)))
            .map_err(|error| format!("attach failed: {error:?}"))?;
        Ok(Self { renderer, scale })
    }

    pub fn scale(&self) -> f32 {
        self.scale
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

/// Physical top-bar height for a backing scale factor.
pub fn physical_top_bar_height(scale: f32) -> u32 {
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    (f64::from(shell::TOP_BAR_HEIGHT) * f64::from(scale)).round() as u32
}

/// Compose physical shell frame (top bar) with a physical body frame.
pub fn compose_physical_frame(
    shell_frame: &[u8],
    body_rgba: &[u8],
    scale: f32,
) -> Result<Vec<u8>, String> {
    let (width, height) =
        physical_surface_size(shell::WINDOW_WIDTH, shell::WINDOW_HEIGHT, scale);
    let (body_width, body_height) =
        physical_surface_size(shell::BODY_WIDTH, shell::BODY_HEIGHT, scale);
    let top = physical_top_bar_height(scale);
    let shell_len = width as usize * height as usize * 4;
    let body_len = body_width as usize * body_height as usize * 4;
    if shell_frame.len() != shell_len {
        return Err(format!(
            "shell frame length {} != {shell_len}",
            shell_frame.len()
        ));
    }
    if body_rgba.len() != body_len {
        return Err(format!(
            "body frame length {} != {body_len}",
            body_rgba.len()
        ));
    }
    let top_bytes = top as usize * width as usize * 4;
    if top_bytes + body_len != shell_len {
        return Err(format!(
            "physical body does not match window below top bar ({top}px)"
        ));
    }
    let mut out = vec![0u8; shell_len];
    out[..top_bytes].copy_from_slice(&shell_frame[..top_bytes]);
    out[top_bytes..].copy_from_slice(body_rgba);
    Ok(out)
}

/// Render and compose one complete 1024x768 window frame.
pub fn render_window_frame(
    shell: &Shell,
    fonts: &FontRegistry,
    body_rgba: &[u8],
) -> Result<Vec<u8>, String> {
    render_window_frame_scaled(shell, fonts, body_rgba, 1.0)
}

/// Render and compose one physical-scale window frame.
pub fn render_window_frame_scaled(
    shell: &Shell,
    fonts: &FontRegistry,
    body_rgba: &[u8],
    scale: f32,
) -> Result<Vec<u8>, String> {
    let shell_frame = shell.render_frame_scaled(fonts, scale)?;
    shell.compose_frame_scaled(&shell_frame, body_rgba, scale)
}
