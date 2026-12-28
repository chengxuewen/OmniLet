//! wgpu offscreen preflight probe used by host preflight tests and benchmarks.

use std::sync::{Arc, Mutex};

use crate::gpu::{PresentBackend, request_adapter, request_device};

/// Probe one presentation backend and describe the selected adapter.
pub fn probe_backend(backend: PresentBackend) -> Result<String, String> {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = backend.wgpu_backends();
    let instance = wgpu::Instance::new(desc);
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::default(),
        force_fallback_adapter: false,
        compatible_surface: None,
        ..Default::default()
    }))
    .map_err(|error| format!("no adapter: {error}"))?;
    let info = adapter.get_info();
    Ok(format!("{} ({:?})", info.name, info.backend))
}

/// Result of the dependency/host preflight probe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeInfo {
    pub adapter_name: String,
    pub backend: String,
    pub clear_pixel: [u8; 4],
}

/// Clears a 1x1 `Rgba8Unorm` target to red through wgpu and reads it back.
pub fn probe_offscreen() -> Result<ProbeInfo, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = request_adapter(&instance, None)?;
    let (adapter_info, device, queue) = request_device(&adapter)?;

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("probe-target"),
        size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("probe-encoder"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("probe-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
    let bytes_per_row = 256u32;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("probe-readback"),
        size: u64::from(bytes_per_row),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(1),
            },
        },
        wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
    );
    queue.submit(Some(encoder.finish()));

    let mapped: Arc<Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> =
        Arc::new(Mutex::new(None));
    let callback_mapped = Arc::clone(&mapped);
    buffer.slice(..).map_async(wgpu::MapMode::Read, move |result| {
        if let Ok(mut slot) = callback_mapped.lock() {
            *slot = Some(result);
        }
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|error| format!("device poll failed: {error}"))?;
    let map_result = mapped
        .lock()
        .map_err(|_| "map callback mutex poisoned".to_owned())?
        .take()
        .ok_or_else(|| "map callback did not run".to_owned())?;
    map_result.map_err(|error| format!("buffer map failed: {error}"))?;
    let mut clear_pixel = [0u8; 4];
    {
        let range = buffer
            .get_mapped_range(..)
            .map_err(|error| format!("mapped range failed: {error}"))?;
        clear_pixel.copy_from_slice(&range[..4]);
    }
    buffer.unmap();

    Ok(ProbeInfo {
        adapter_name: adapter_info.name,
        backend: format!("{:?}", adapter_info.backend),
        clear_pixel,
    })
}
