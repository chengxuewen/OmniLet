//! wgpu host-surface preflight and rendering support.

pub use crate::gpu_probe::{ProbeInfo, probe_backend, probe_offscreen};

use std::sync::{Arc, Mutex};

use omnilet_displaylist::{DisplayList, MAX_DIMENSION, decode};
use omnilet_hmi_render::font::{FontError, FontRegistry};
use omnilet_hmi_render::renderer::{
    FrameMode, PixelFrame, RenderStats, plan_damage, rasterize_damage_pixels_with_fonts,
    rasterize_pixels_with_fonts,
};
use omnilet_render::{
    DamageRect, DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle, SurfaceSize,
};

const SHADER: &str = r#"
@vertex
fn vs(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(positions[index], 0.0, 1.0);
}

@group(0) @binding(0) var source_texture: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;

@fragment
fn fs(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(source_texture));
    return textureSample(source_texture, source_sampler, position.xy / size);
}
"#;

#[path = "gpu_surface.rs"]
mod gpu_surface;
pub use gpu_surface::{GpuSurface, PresentBackend, physical_surface_size};

struct GpuResources {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    bind_group_layout: wgpu::BindGroupLayout,
    source_texture: wgpu::Texture,
    source_bind_group: wgpu::BindGroup,
    target_format: wgpu::TextureFormat,
    surface: Option<wgpu::Surface<'static>>,
    surface_config: Option<wgpu::SurfaceConfiguration>,
}

/// wgpu-backed presenter for deterministic CPU raster frames.
pub struct GpuRenderer {
    instance: wgpu::Instance,
    backend: PresentBackend,
    target: Option<GpuSurface>,
    resources: Option<GpuResources>,
    frame_rgba: Option<Vec<u8>>,
    pixel_frame: Option<PixelFrame>,
    full_redraw: bool,
    damage_rects: Vec<DamageRect>,
    pending_damage: Option<Vec<DamageRect>>,
    last_mode: Option<FrameMode>,
    stats: RenderStats,
    reattach_required: bool,
    fonts: FontRegistry,
}

impl GpuRenderer {
    pub fn new() -> Result<Self, RenderError> {
        Self::with_fonts(FontRegistry::new())
    }

    pub fn with_fonts(fonts: FontRegistry) -> Result<Self, RenderError> {
        Self::with_fonts_and_backend(fonts, PresentBackend::Auto)
    }

    pub fn with_fonts_and_backend(
        fonts: FontRegistry,
        backend: PresentBackend,
    ) -> Result<Self, RenderError> {
        Self::with_fonts_backend_display(fonts, backend, None)
    }
    pub fn with_fonts_backend_display(
        fonts: FontRegistry,
        backend: PresentBackend,
        display: Option<winit::event_loop::OwnedDisplayHandle>,
    ) -> Result<Self, RenderError> {
        Ok(Self {
            instance: backend.instance(display),
            backend,
            target: None,
            resources: None,
            frame_rgba: None,
            pixel_frame: None,
            full_redraw: false,
            damage_rects: Vec::new(),
            pending_damage: None,
            last_mode: None,
            stats: RenderStats::default(),
            reattach_required: false,
            fonts,
        })
    }

    pub fn backend(&self) -> PresentBackend {
        self.backend
    }
    /// Upload a complete RGBA frame and present it to the attached surface.
    pub fn present_rgba(&mut self, rgba: &[u8]) -> Result<(), RenderError> {
        if self.reattach_required {
            return Err(RenderError::AttachFailed("device lost; reattach required"));
        }
        let (width, height, is_window) = match self.target.as_ref() {
            Some(GpuSurface::Offscreen { width, height }) => (*width, *height, false),
            Some(GpuSurface::Window {
                logical_width,
                logical_height,
                scale_factor,
                ..
            }) => {
                let (width, height) =
                    physical_surface_size(*logical_width, *logical_height, *scale_factor);
                (width, height, true)
            }
            None => return Err(RenderError::AttachFailed("attach before present")),
        };
        if rgba.len() != width as usize * height as usize * 4 {
            return Err(RenderError::CommandsRejected("raw frame size mismatch"));
        }
        let Some(resources) = self.resources.as_ref() else {
            return Err(RenderError::AttachFailed("attach before present"));
        };
        upload_full(resources, width, height, rgba);
        let blit = if is_window {
            present_window(resources).map(|()| None)
        } else {
            render_offscreen(resources, width, height).map(Some)
        };
        match blit {
            Ok(frame) => {
                self.frame_rgba = frame;
                Ok(())
            }
            Err(error) => {
                self.frame_rgba = None;
                if matches!(error, RenderError::SurfaceLost) {
                    self.reattach_required = true;
                }
                Err(error)
            }
        }
    }

    pub fn register_font(&mut self, id: &str, data: Vec<u8>) -> Result<(), FontError> {
        self.fonts.register(id, data)?;
        self.pixel_frame = None;
        self.pending_damage = None;
        Ok(())
    }

    pub fn frame_rgba(&self) -> Option<&[u8]> {
        self.frame_rgba.as_deref()
    }

    pub fn full_redraw(&self) -> bool {
        self.full_redraw
    }

    pub fn damage_rects(&self) -> &[DamageRect] {
        &self.damage_rects
    }

    pub fn stats(&self) -> RenderStats {
        self.stats
    }

    pub fn last_mode(&self) -> Option<FrameMode> {
        self.last_mode
    }
}

pub(crate) fn request_adapter(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, String> {
    pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::default(),
        force_fallback_adapter: false,
        compatible_surface: surface,
        ..Default::default()
    }))
    .map_err(|error| format!("no wgpu adapter: {error}"))
}

pub(crate) fn request_device(
    adapter: &wgpu::Adapter,
) -> Result<(wgpu::AdapterInfo, wgpu::Device, wgpu::Queue), String> {
    let adapter_info = adapter.get_info();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("omnilet-hmi-host device"),
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .map_err(|error| format!("request_device failed: {error}"))?;
    Ok((adapter_info, device, queue))
}

fn create_source(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    width: u32,
    height: u32,
) -> (wgpu::Texture, wgpu::BindGroup) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("omnilet-hmi-host source"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("omnilet-hmi-host blit bind group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    });
    (texture, bind_group)
}

/// Pick the render-target format/view pair for a surface.
///
/// CPU frames are already sRGB-encoded bytes. When the swapchain format is
/// sRGB, rendering through a non-sRGB view avoids a second linear->sRGB encode.
fn render_target_format(
    format: wgpu::TextureFormat,
    surface_view_formats: bool,
) -> (wgpu::TextureFormat, Vec<wgpu::TextureFormat>) {
    let render = format.remove_srgb_suffix();
    if surface_view_formats && render != format {
        (render, vec![render])
    } else {
        (format, Vec::new())
    }
}

fn create_resources(
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    surface: Option<wgpu::Surface<'static>>,
    surface_config: Option<wgpu::SurfaceConfiguration>,
    width: u32,
    height: u32,
) -> GpuResources {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("omnilet-hmi-host blit"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("omnilet-hmi-host blit layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                count: None,
            },
        ],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("omnilet-hmi-host blit pipeline layout"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        immediate_size: 0,
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("omnilet-hmi-host blit pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("omnilet-hmi-host nearest sampler"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        address_mode_w: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Nearest,
        min_filter: wgpu::FilterMode::Nearest,
        mipmap_filter: wgpu::MipmapFilterMode::Nearest,
        ..Default::default()
    });
    let (source_texture, source_bind_group) =
        create_source(&device, &bind_group_layout, &sampler, width, height);
    GpuResources {
        device,
        queue,
        pipeline,
        sampler,
        bind_group_layout,
        source_texture,
        source_bind_group,
        target_format: format,
        surface,
        surface_config,
    }
}

fn padded_bytes_per_row(width: u32) -> u32 {
    let unpadded = width * 4;
    unpadded.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT
}

fn upload_full(resources: &GpuResources, width: u32, height: u32, rgba: &[u8]) {
    resources.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &resources.source_texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: Some(height),
        },
        wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
    );
}

fn upload_rect(resources: &GpuResources, width: u32, rgba: &[u8], rect: DamageRect) {
    let row_bytes = rect.width as usize * 4;
    let mut data = Vec::with_capacity(row_bytes * rect.height as usize);
    for row in 0..rect.height as usize {
        let y = rect.y as usize + row;
        let start = (y * width as usize + rect.x as usize) * 4;
        data.extend_from_slice(&rgba[start..start + row_bytes]);
    }
    resources.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &resources.source_texture,
            mip_level: 0,
            origin: wgpu::Origin3d { x: rect.x as u32, y: rect.y as u32, z: 0 },
            aspect: wgpu::TextureAspect::All,
        },
        &data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(rect.width * 4),
            rows_per_image: Some(rect.height),
        },
        wgpu::Extent3d {
            width: rect.width,
            height: rect.height,
            depth_or_array_layers: 1,
        },
    );
}

fn render_offscreen(
    resources: &GpuResources,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, RenderError> {
    let extent = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };

    let target = resources.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("omnilet-hmi-host target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let row_bytes = padded_bytes_per_row(width);
    let readback = resources.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("omnilet-hmi-host readback"),
        size: u64::from(row_bytes) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = resources.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("omnilet-hmi-host encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("omnilet-hmi-host blit"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&resources.pipeline);
        pass.set_bind_group(0, &resources.source_bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes),
                rows_per_image: Some(height),
            },
        },
        extent,
    );
    resources.queue.submit(Some(encoder.finish()));

    let mapped: Arc<Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> =
        Arc::new(Mutex::new(None));
    let callback_mapped = Arc::clone(&mapped);
    readback.slice(..).map_async(wgpu::MapMode::Read, move |result| {
        if let Ok(mut slot) = callback_mapped.lock() {
            *slot = Some(result);
        }
    });
    resources
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|_| RenderError::CommandsRejected("gpu poll failed"))?;
    let map_result = mapped
        .lock()
        .map_err(|_| RenderError::CommandsRejected("gpu map mutex poisoned"))?
        .take()
        .ok_or(RenderError::CommandsRejected("gpu readback callback missing"))?;
    map_result.map_err(|_| RenderError::CommandsRejected("gpu map failed"))?;

    let mut output = Vec::with_capacity((width * height * 4) as usize);
    {
        let range = readback
            .get_mapped_range(..)
            .map_err(|_| RenderError::CommandsRejected("gpu mapped range failed"))?;
        let row_usize = row_bytes as usize;
        for row in 0..height as usize {
            let start = row * row_usize;
            let end = start + (width * 4) as usize;
            output.extend_from_slice(&range[start..end]);
        }
    }
    readback.unmap();
    Ok(output)
}

fn present_window(resources: &GpuResources) -> Result<(), RenderError> {
    let Some(surface) = resources.surface.as_ref() else {
        return Err(RenderError::AttachFailed("window surface missing"));
    };
    let surface_texture = match surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(texture)
        | wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture,
        wgpu::CurrentSurfaceTexture::Lost => return Err(RenderError::SurfaceLost),
        wgpu::CurrentSurfaceTexture::Outdated => return Err(RenderError::SurfaceOutdated),
        _ => return Err(RenderError::CommandsRejected("surface acquire failed")),
    };
    let target_view = surface_texture.texture.create_view(&wgpu::TextureViewDescriptor {
        format: Some(resources.target_format),
        ..Default::default()
    });
    let mut encoder = resources.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("omnilet-hmi-host window encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("omnilet-hmi-host window blit"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&resources.pipeline);
        pass.set_bind_group(0, &resources.source_bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
    resources.queue.submit(Some(encoder.finish()));
    resources.queue.present(surface_texture);
    Ok(())
}

impl Renderer for GpuRenderer {
    fn attach(&mut self, surface: SurfaceHandle) -> Result<(), RenderError> {
        if self.target.is_some() && !self.reattach_required {
            return Err(RenderError::AttachFailed("already attached"));
        }
        let Ok(gpu_surface) = surface.0.downcast::<GpuSurface>() else {
            return Err(RenderError::AttachFailed("gpu surface required"));
        };
        let (width, height) = match &*gpu_surface {
            GpuSurface::Offscreen { width, height } => (*width, *height),
            GpuSurface::Window {
                logical_width,
                logical_height,
                scale_factor,
                ..
            } => physical_surface_size(*logical_width, *logical_height, *scale_factor),
        };
        if width == 0 || height == 0 || width > MAX_DIMENSION || height > MAX_DIMENSION {
            return Err(RenderError::AttachFailed("invalid surface size"));
        }
        let (device, queue, format, surface_handle, config) = match &*gpu_surface {
            GpuSurface::Offscreen { .. } => {
                let adapter = request_adapter(&self.instance, None)
                    .map_err(|_| RenderError::AttachFailed("no wgpu adapter"))?;
                let (_, device, queue) = request_device(&adapter)
                    .map_err(|_| RenderError::AttachFailed("no wgpu adapter"))?;
                (device, queue, wgpu::TextureFormat::Rgba8Unorm, None, None)
            }
            GpuSurface::Window { window, .. } => {
                let surface = self
                    .instance
                    .create_surface(Arc::clone(window))
                    .map_err(|_| RenderError::AttachFailed("surface creation failed"))?;
                let adapter = request_adapter(&self.instance, Some(&surface))
                    .map_err(|_| RenderError::AttachFailed("no wgpu adapter"))?;
                let inner = window.inner_size();
                let (surface_width, surface_height) = if inner.width > 0 && inner.height > 0 {
                    (inner.width, inner.height)
                } else {
                    (width, height)
                };
                let mut config = surface
                    .get_default_config(&adapter, surface_width, surface_height)
                    .ok_or(RenderError::AttachFailed("surface unsupported by adapter"))?;
                let surface_view_formats = adapter
                    .get_downlevel_capabilities()
                    .flags
                    .contains(wgpu::DownlevelFlags::SURFACE_VIEW_FORMATS);
                let (format, view_formats) =
                    render_target_format(config.format, surface_view_formats);
                config.view_formats = view_formats;
                let (_, device, queue) = request_device(&adapter)
                    .map_err(|_| RenderError::AttachFailed("no wgpu adapter"))?;
                surface.configure(&device, &config);
                (device, queue, format, Some(surface), Some(config))
            }
        };
        self.resources = Some(create_resources(
            device,
            queue,
            format,
            surface_handle,
            config,
            width,
            height,
        ));
        self.target = Some(*gpu_surface);
        self.frame_rgba = None;
        self.pixel_frame = None;
        self.pending_damage = None;
        self.reattach_required = false;
        Ok(())
    }

    fn submit(&mut self, commands: RenderCommands<'_>) -> Result<(), RenderError> {
        let pending = self.pending_damage.take();
        if self.reattach_required {
            return Err(RenderError::AttachFailed("device lost; reattach required"));
        }
        let Some(target) = self.target.as_ref() else {
            return Err(RenderError::AttachFailed("attach before submit"));
        };
        let (width, height, is_window) = match target {
            GpuSurface::Offscreen { width, height } => (*width, *height, false),
            GpuSurface::Window {
                logical_width,
                logical_height,
                scale_factor,
                ..
            } => {
                let (width, height) =
                    physical_surface_size(*logical_width, *logical_height, *scale_factor);
                (width, height, true)
            }
        };
        let list: DisplayList = decode(commands.payload)
            .map_err(|_| RenderError::CommandsRejected("malformed display list"))?;
        if list.width != width || list.height != height {
            return Err(RenderError::CommandsRejected("display list dimensions mismatch"));
        }
        let has_previous = self
            .pixel_frame
            .as_ref()
            .is_some_and(|pixels| pixels.width == width && pixels.height == height);
        let (mut mode, rects) = plan_damage(
            has_previous,
            self.full_redraw,
            pending.as_deref(),
            width,
            height,
        );
        let Some(resources) = self.resources.as_ref() else {
            return Err(RenderError::AttachFailed("attach before submit"));
        };
        let mut uploaded_bytes = 0u64;
        let new_pixels = match mode {
            FrameMode::Full => {
                let pixels = rasterize_pixels_with_fonts(&list, &self.fonts)?;
                upload_full(resources, width, height, &pixels.rgba);
                uploaded_bytes = u64::from(width) * u64::from(height) * 4;
                Some(pixels)
            }
            FrameMode::Partial => {
                let previous = self
                    .pixel_frame
                    .as_ref()
                    .ok_or(RenderError::CommandsRejected("missing previous pixels"))?;
                match rasterize_damage_pixels_with_fonts(&list, &self.fonts, previous, &rects) {
                    Ok(pixels) => {
                        for rect in &rects {
                            upload_rect(resources, width, &pixels.rgba, *rect);
                            uploaded_bytes +=
                                u64::from(rect.width) * u64::from(rect.height) * 4;
                        }
                        Some(pixels)
                    }
                    Err(_) => {
                        let pixels = rasterize_pixels_with_fonts(&list, &self.fonts)?;
                        upload_full(resources, width, height, &pixels.rgba);
                        uploaded_bytes = u64::from(width) * u64::from(height) * 4;
                        mode = FrameMode::Full;
                        Some(pixels)
                    }
                }
            }
            FrameMode::Empty => None,
        };
        let blit = if is_window {
            present_window(resources).map(|()| None)
        } else {
            render_offscreen(resources, width, height).map(Some)
        };
        match blit {
            Ok(offscreen_rgba) => {
                if let Some(pixels) = new_pixels {
                    self.pixel_frame = Some(pixels);
                }
                if is_window {
                    self.frame_rgba = None;
                } else {
                    self.frame_rgba = offscreen_rgba;
                }
                match mode {
                    FrameMode::Full => self.stats.full += 1,
                    FrameMode::Partial => self.stats.partial += 1,
                    FrameMode::Empty => self.stats.empty += 1,
                }
                self.stats.uploaded_bytes += uploaded_bytes;
                self.last_mode = Some(mode);
                Ok(())
            }
            Err(error) => {
                self.frame_rgba = None;
                self.pixel_frame = None;
                self.pending_damage = None;
                if matches!(error, RenderError::SurfaceLost) {
                    self.reattach_required = true;
                }
                Err(error)
            }
        }
    }

    fn report_damage(&mut self, damage: DamageReport) {
        self.full_redraw = damage.full_redraw;
        if damage.full_redraw {
            self.damage_rects.clear();
            self.pending_damage = None;
        }
    }

    fn resize(&mut self, size: SurfaceSize) -> Result<(), RenderError> {
        let is_window = {
            let Some(target) = self.target.as_mut() else {
                return Err(RenderError::AttachFailed("attach before resize"));
            };
            if size.width == 0
                || size.height == 0
                || size.width > MAX_DIMENSION
                || size.height > MAX_DIMENSION
            {
                return Err(RenderError::AttachFailed("invalid surface size"));
            }
            match target {
                GpuSurface::Offscreen { width, height } => {
                    *width = size.width;
                    *height = size.height;
                    false
                }
                GpuSurface::Window {
                    logical_width,
                    logical_height,
                    ..
                } => {
                    *logical_width = size.width;
                    *logical_height = size.height;
                    true
                }
            }
        };
        self.frame_rgba = None;
        self.pixel_frame = None;
        self.pending_damage = None;
        let Some(resources) = self.resources.as_mut() else {
            return Err(RenderError::AttachFailed("attach before resize"));
        };
        if is_window {
            let Some(surface) = resources.surface.as_ref() else {
                return Err(RenderError::AttachFailed("attach before resize"));
            };
            let Some(config) = resources.surface_config.as_mut() else {
                return Err(RenderError::AttachFailed("attach before resize"));
            };
            config.width = size.width;
            config.height = size.height;
            surface.configure(&resources.device, config);
        }
        let (source_texture, source_bind_group) = create_source(
            &resources.device,
            &resources.bind_group_layout,
            &resources.sampler,
            size.width,
            size.height,
        );
        resources.source_texture = source_texture;
        resources.source_bind_group = source_bind_group;
        Ok(())
    }

    fn detach(&mut self) -> Result<(), RenderError> {
        self.target = None;
        self.resources = None;
        self.frame_rgba = None;
        self.pixel_frame = None;
        self.pending_damage = None;
        self.reattach_required = false;
        Ok(())
    }

    fn device_lost(&mut self) -> Result<(), RenderError> {
        self.resources = None;
        self.frame_rgba = None;
        self.pixel_frame = None;
        self.pending_damage = None;
        self.reattach_required = true;
        Ok(())
    }

    fn report_damage_rects(&mut self, rects: &[DamageRect]) {
        self.damage_rects = rects.to_vec();
        self.full_redraw = false;
        self.pending_damage = Some(rects.to_vec());
    }
}

#[cfg(test)]
mod tests {
    use super::render_target_format;

    #[test]
    fn srgb_surface_uses_non_srgb_render_view() {
        assert_eq!(
            render_target_format(wgpu::TextureFormat::Bgra8UnormSrgb, true),
            (
                wgpu::TextureFormat::Bgra8Unorm,
                vec![wgpu::TextureFormat::Bgra8Unorm]
            )
        );
        assert_eq!(
            render_target_format(wgpu::TextureFormat::Bgra8Unorm, true),
            (wgpu::TextureFormat::Bgra8Unorm, Vec::new())
        );
    }

    #[test]
    fn srgb_surface_keeps_default_view_without_surface_view_formats() {
        assert_eq!(
            render_target_format(wgpu::TextureFormat::Bgra8UnormSrgb, false),
            (wgpu::TextureFormat::Bgra8UnormSrgb, Vec::new())
        );
    }
}
