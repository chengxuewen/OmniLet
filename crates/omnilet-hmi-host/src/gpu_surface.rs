//! Surface target and presentation backend definitions for the wgpu renderer.

use std::sync::Arc;

/// Physical pixel size for a logical size and backing scale factor.
pub fn physical_surface_size(
    logical_width: u32,
    logical_height: u32,
    scale_factor: f32,
) -> (u32, u32) {
    let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    };
    (
        (logical_width as f64 * scale as f64).round() as u32,
        (logical_height as f64 * scale as f64).round() as u32,
    )
}

/// Surface target passed to [`GpuRenderer::attach`].
#[derive(Debug, Clone)]
pub enum GpuSurface {
    Offscreen {
        width: u32,
        height: u32,
    },
    Window {
        window: Arc<winit::window::Window>,
        logical_width: u32,
        logical_height: u32,
        scale_factor: f32,
    },
}

impl GpuSurface {
    pub fn physical_size(&self) -> (u32, u32) {
        match self {
            Self::Offscreen { width, height } => (*width, *height),
            Self::Window {
                logical_width,
                logical_height,
                scale_factor,
                ..
            } => physical_surface_size(*logical_width, *logical_height, *scale_factor),
        }
    }
}

/// Presentation backend selection for the wgpu instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentBackend {
    Auto,
    Vulkan,
    Gl,
    Metal,
}

impl PresentBackend {
    pub fn wgpu_backends(self) -> wgpu::Backends {
        match self {
            Self::Auto => wgpu::Backends::all(),
            Self::Vulkan => wgpu::Backends::VULKAN,
            Self::Gl => wgpu::Backends::GL,
            Self::Metal => wgpu::Backends::METAL,
        }
    }

    pub(crate) fn instance(
        self,
        display: Option<winit::event_loop::OwnedDisplayHandle>,
    ) -> wgpu::Instance {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = self.wgpu_backends();
        if let Some(display) = display {
            desc.display = Some(Box::new(display));
        }
        wgpu::Instance::new(desc)
    }
}

#[cfg(test)]
mod tests {
    use super::PresentBackend;

    #[test]
    fn metal_backend_maps_to_wgpu_metal() {
        assert_eq!(PresentBackend::Metal.wgpu_backends(), wgpu::Backends::METAL);
    }
}
