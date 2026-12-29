//! Dynamic presentation backend probe table and selector entries.

use omnilet_hmi_host::gpu::PresentBackend;

use crate::shell::Shell;

pub const METAL_DISABLED_REASON: &str = "not available on Linux host";
pub const DX12_DISABLED_REASON: &str = "not available on Linux host";
pub const MACOS_DISABLED_REASON: &str = "not available on macOS host";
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebEngineEntry {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    pub reason: String,
}

/// Platform default web engine id: WKWebView on macOS, CEF on Linux.
pub fn default_web_engine_id() -> &'static str {
    if cfg!(target_os = "macos") {
        "wkwebview"
    } else {
        "cef"
    }
}

impl WebEngineEntry {
    pub fn is_default(&self) -> bool {
        self.id == default_web_engine_id()
    }
}

/// Build the ordered web engine list from an injected CEF availability result.
pub fn platform_web_engine_entries(
    cef_status: Result<(), &'static str>,
) -> Vec<WebEngineEntry> {
    #[cfg(target_os = "macos")]
    {
        let cef = match cef_status {
            Ok(()) => WebEngineEntry {
                id: "cef".into(),
                label: "CEF OSR".into(),
                enabled: true,
                reason: String::new(),
            },
            Err(reason) => WebEngineEntry {
                id: "cef".into(),
                label: "CEF OSR".into(),
                enabled: false,
                reason: reason.to_string(),
            },
        };
        vec![
            WebEngineEntry {
                id: "wkwebview".into(),
                label: "WKWebView".into(),
                enabled: true,
                reason: String::new(),
            },
            cef,
        ]
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = cef_status;
        vec![WebEngineEntry {
            id: "cef".into(),
            label: "CEF OSR".into(),
            enabled: true,
            reason: String::new(),
        }]
    }
}

/// Probe web engines on the current host.
pub fn probe_web_engines() -> Vec<WebEngineEntry> {
    #[cfg(target_os = "macos")]
    let cef_status = crate::web_view::WebView::cef_engine_status();
    #[cfg(not(target_os = "macos"))]
    let cef_status: Result<(), &'static str> = Ok(());
    platform_web_engine_entries(cef_status)
}

pub fn web_engine_lines(entries: &[WebEngineEntry]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| {
            let status = if entry.enabled { "enabled" } else { "disabled" };
            let default = usize::from(entry.is_default());
            let reason = if entry.reason.is_empty() {
                String::new()
            } else {
                format!(" reason={}", entry.reason)
            };
            format!(
                "WEB_ENGINE id={} label={} status={} default={}{}",
                entry.id, entry.label, status, default, reason
            )
        })
        .collect()
}

pub fn default_web_engine_entry() -> WebEngineEntry {
    let id = default_web_engine_id();
    WebEngineEntry {
        id: id.to_string(),
        label: if id == "wkwebview" { "WKWebView" } else { "CEF OSR" }.to_string(),
        enabled: true,
        reason: String::new(),
    }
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
    omnilet_hmi_host::gpu::probe_backend(backend)
}

/// Build the deterministic macOS backend table from an injected Metal probe.
#[cfg(target_os = "macos")]
pub fn build_macos_probe_table(metal: Result<String, String>) -> Vec<BackendEntry> {
    let disabled = |id: &str, label: &str| BackendEntry {
        id: id.to_string(),
        label: label.to_string(),
        kind: BackendKind::Native,
        enabled: false,
        reason: MACOS_DISABLED_REASON.to_string(),
    };
    vec![
        disabled("vulkan", "Vulkan"),
        disabled("gl", "OpenGL/GLES"),
        native_entry("metal", "Metal", metal),
        disabled("dx12", "Direct3D 12"),
        disabled_web("webgl", "WebGL", WEBGL_DISABLED_REASON),
        disabled_web("webgpu", "WebGPU", WEBGPU_DISABLED_REASON),
    ]
}

/// Probe the current host for native presentation backends.
pub fn probe_native_entries() -> Vec<BackendEntry> {
    #[cfg(target_os = "macos")]
    {
        build_macos_probe_table(probe_backend(PresentBackend::Metal))
    }
    #[cfg(not(target_os = "macos"))]
    {
        build_probe_table(
            probe_backend(PresentBackend::Vulkan),
            probe_backend(PresentBackend::Gl),
        )
    }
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
        "metal" => Ok(PresentBackend::Metal),
        other => Err(format!("unknown backend id: {other}")),
    }
}

/// Resolve `--backend` (or Auto default) against a probed table, fail closed.
pub fn resolve_backend(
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
        return Ok((entry.id.clone(), parse_present_backend(id)?));
    }
    let entry = initial_backend(entries)
        .ok_or_else(|| "no enabled native backend probed".to_string())?;
    Ok((entry.id.clone(), parse_present_backend(&entry.id)?))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendSwitchPlan {
    pub id: String,
    pub label: String,
    pub present_backend: PresentBackend,
}

pub fn plan_backend_switch(
    entries: &[BackendEntry],
    current_id: &str,
    target_id: &str,
) -> Result<BackendSwitchPlan, String> {
    let entry = entries
        .iter()
        .find(|entry| entry.id == target_id)
        .ok_or_else(|| format!("unknown backend id '{target_id}'"))?;
    if !entry.enabled || entry.kind != BackendKind::Native {
        return Err(format!(
            "backend '{}' unavailable: {}",
            entry.id, entry.reason
        ));
    }
    if entry.id == current_id {
        return Err(format!("backend '{}' is already active", entry.id));
    }
    Ok(BackendSwitchPlan {
        id: entry.id.clone(),
        label: entry.label.clone(),
        present_backend: parse_present_backend(&entry.id)?,
    })
}

pub fn switch_success_log(id: &str) -> String {
    format!("GALLERY_BACKEND id={id} status=active")
}

pub fn switch_fallback_log(id: &str, previous: &str, reason: &str) -> String {
    format!("GALLERY_BACKEND id={id} status=fallback previous={previous} reason={reason}")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendSwitchResult<T> {
    Switched { id: String, value: T, log: String },
    Fallback { log: String, reason: String },
    Rejected { reason: String },
}

/// Run a runtime backend switch: attach closure creates the new presenter; on
/// failure keep the previous backend and update shell status visibly.
pub fn apply_backend_switch<T, F>(
    shell: &mut Shell,
    target_id: &str,
    attach: F,
) -> BackendSwitchResult<T>
where
    F: FnOnce(PresentBackend) -> Result<T, String>,
{
    let current = shell
        .active_backend_id()
        .unwrap_or("none")
        .to_string();
    let plan = match plan_backend_switch(shell.entries(), &current, target_id) {
        Ok(plan) => plan,
        Err(reason) => {
            shell.set_status(format!("Backend rejected: {reason}"));
            return BackendSwitchResult::Rejected { reason };
        }
    };
    match attach(plan.present_backend) {
        Ok(value) => {
            shell.select_backend(&plan.id);
            shell.set_overlay_open(false);
            shell.set_status(format!("Backend: {}", plan.label));
            BackendSwitchResult::Switched {
                id: plan.id.clone(),
                value,
                log: switch_success_log(&plan.id),
            }
        }
        Err(reason) => {
            shell.set_overlay_open(false);
            shell.set_status(format!(
                "Backend '{}' failed, kept '{}': {reason}",
                plan.id,
                shell.active_backend_label()
            ));
            BackendSwitchResult::Fallback {
                log: switch_fallback_log(&plan.id, &current, &reason),
                reason,
            }
        }
    }
}
