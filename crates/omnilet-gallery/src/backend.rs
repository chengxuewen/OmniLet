//! Dynamic presentation backend probe table and selector entries.

use omnilet_hmi_host::gpu::PresentBackend;

pub const METAL_DISABLED_REASON: &str = "not available on Linux host";
pub const DX12_DISABLED_REASON: &str = "not available on Linux host";
pub const WEBGL_DISABLED_REASON: &str = "CEF OSR software path only (no GPU)";
pub const WEBGPU_DISABLED_REASON: &str = "CEF OSR software path only (no GPU)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    Native,
    Web,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendEntry {
    pub id: String,
    pub label: String,
    pub kind: BackendKind,
    pub enabled: bool,
    pub reason: String,
}

fn native_entry(id: &str, label: &str, probe: Result<String, String>) -> BackendEntry {
    match probe {
        Ok(detail) => BackendEntry {
            id: id.to_string(),
            label: label.to_string(),
            kind: BackendKind::Native,
            enabled: true,
            reason: detail,
        },
        Err(reason) => BackendEntry {
            id: id.to_string(),
            label: label.to_string(),
            kind: BackendKind::Native,
            enabled: false,
            reason,
        },
    }
}

fn disabled_web(id: &str, label: &str, reason: &str) -> BackendEntry {
    BackendEntry {
        id: id.to_string(),
        label: label.to_string(),
        kind: BackendKind::Web,
        enabled: false,
        reason: reason.to_string(),
    }
}

/// Build the deterministic backend table from injected native probe results.
pub fn build_probe_table(
    vulkan: Result<String, String>,
    gl: Result<String, String>,
) -> Vec<BackendEntry> {
    vec![
        native_entry("vulkan", "Vulkan", vulkan),
        native_entry("gl", "OpenGL/GLES", gl),
        BackendEntry {
            id: "metal".to_string(),
            label: "Metal".to_string(),
            kind: BackendKind::Native,
            enabled: false,
            reason: METAL_DISABLED_REASON.to_string(),
        },
        BackendEntry {
            id: "dx12".to_string(),
            label: "Direct3D 12".to_string(),
            kind: BackendKind::Native,
            enabled: false,
            reason: DX12_DISABLED_REASON.to_string(),
        },
        disabled_web("webgl", "WebGL", WEBGL_DISABLED_REASON),
        disabled_web("webgpu", "WebGPU", WEBGPU_DISABLED_REASON),
    ]
}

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

/// Probe the current Linux host for native presentation backends.
pub fn probe_native_entries() -> Vec<BackendEntry> {
    build_probe_table(
        probe_backend(PresentBackend::Vulkan),
        probe_backend(PresentBackend::Gl),
    )
}

/// Default Auto selection: first enabled native entry (Vulkan before GL).
pub fn initial_backend(entries: &[BackendEntry]) -> Option<&BackendEntry> {
    entries
        .iter()
        .find(|entry| entry.kind == BackendKind::Native && entry.enabled)
}

pub fn parse_present_backend(id: &str) -> Result<PresentBackend, String> {
    match id {
        "auto" => Ok(PresentBackend::Auto),
        "vulkan" => Ok(PresentBackend::Vulkan),
        "gl" => Ok(PresentBackend::Gl),
        other => Err(format!("unknown backend id: {other}")),
    }
}
