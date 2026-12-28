//! Surface target and presentation backend definitions for the wgpu renderer.

use std::sync::Arc;

/// Surface target passed to [`GpuRenderer::attach`].
#[derive(Debug, Clone)]
pub enum GpuSurface {
    Offscreen { width: u32, height: u32 },
    Window { window: Arc<winit::window::Window>, width: u32, height: u32 },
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
