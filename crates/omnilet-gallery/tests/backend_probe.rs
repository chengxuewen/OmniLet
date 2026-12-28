use omnilet_gallery::backend::{
    BackendKind, BackendSwitchResult, DX12_DISABLED_REASON, METAL_DISABLED_REASON,
    WEBGL_DISABLED_REASON, WEBGPU_DISABLED_REASON, apply_backend_switch, build_probe_table,
    initial_backend, plan_backend_switch, resolve_backend,
};
#[cfg(target_os = "macos")]
use omnilet_gallery::backend::{MACOS_DISABLED_REASON, build_macos_probe_table};
use omnilet_gallery::shell::Shell;
use omnilet_hmi_host::gpu::PresentBackend;

#[cfg(target_os = "macos")]
#[test]
fn macos_probe_table_enables_metal_when_adapter_probes() {
    let table = build_macos_probe_table(Ok("Apple M1 (Metal)".into()));
    assert_eq!(table.len(), 6);
    assert_eq!(table[0].id, "vulkan");
    assert!(!table[0].enabled);
    assert_eq!(table[0].reason, MACOS_DISABLED_REASON);
    assert_eq!(table[1].id, "gl");
    assert!(!table[1].enabled);
    assert_eq!(table[1].reason, MACOS_DISABLED_REASON);
    assert_eq!(table[2].id, "metal");
    assert!(table[2].enabled);
    assert_eq!(table[2].reason, "Apple M1 (Metal)");
    assert_eq!(table[3].id, "dx12");
    assert!(!table[3].enabled);
    assert_eq!(table[3].reason, MACOS_DISABLED_REASON);
    assert_eq!(table[4].id, "webgl");
    assert!(!table[4].enabled);
    assert_eq!(table[5].id, "webgpu");
    assert!(!table[5].enabled);
    assert_eq!(initial_backend(&table).map(|e| e.id.as_str()), Some("metal"));
    assert_eq!(
        resolve_backend(&table, None),
        Ok(("metal".into(), PresentBackend::Metal))
    );
    assert_eq!(
        resolve_backend(&table, Some("metal")),
        Ok(("metal".into(), PresentBackend::Metal))
    );
    assert!(resolve_backend(&table, Some("vulkan")).is_err());
    assert!(resolve_backend(&table, Some("gl")).is_err());
}

#[cfg(target_os = "macos")]
#[test]
fn macos_probe_table_disables_metal_with_reason_on_error() {
    let table = build_macos_probe_table(Err("no adapter: adapter unavailable".into()));
    assert_eq!(table[2].id, "metal");
    assert!(!table[2].enabled);
    assert_eq!(table[2].reason, "no adapter: adapter unavailable");
    assert!(initial_backend(&table).is_none());
    let err = resolve_backend(&table, Some("metal")).expect_err("metal disabled");
    assert!(err.contains("unavailable"));
    assert!(err.contains("no adapter: adapter unavailable"));
}

#[cfg(target_os = "linux")]
#[test]
fn linux_probe_table_unchanged() {
    let table = build_probe_table(Ok("vk".into()), Ok("gl".into()));
    assert_eq!(table[0].id, "vulkan");
    assert!(table[0].enabled);
    assert_eq!(table[1].id, "gl");
    assert!(table[1].enabled);
    assert_eq!(table[2].id, "metal");
    assert!(!table[2].enabled);
    assert_eq!(table[2].reason, METAL_DISABLED_REASON);
    assert_eq!(table[3].id, "dx12");
    assert!(!table[3].enabled);
    assert_eq!(table[3].reason, DX12_DISABLED_REASON);
    assert_eq!(initial_backend(&table).map(|e| e.id.as_str()), Some("vulkan"));
}

#[test]
fn probe_table_enabled_disabled_reasons_and_initial_selection() {
    let table = build_probe_table(Ok("vulkan-device".into()), Err("no gl".into()));
    assert_eq!(table.len(), 6);
    assert_eq!(table[0].id, "vulkan");
    assert!(table[0].enabled);
    assert_eq!(table[0].kind, BackendKind::Native);
    assert_eq!(table[1].id, "gl");
    assert!(!table[1].enabled);
    assert_eq!(table[1].reason, "no gl");
    assert_eq!(table[2].id, "metal");
    assert!(!table[2].enabled);
    assert_eq!(table[2].reason, METAL_DISABLED_REASON);
    assert_eq!(table[3].id, "dx12");
    assert!(!table[3].enabled);
    assert_eq!(table[3].reason, DX12_DISABLED_REASON);
    assert_eq!(table[4].id, "webgl");
    assert!(!table[4].enabled);
    assert_eq!(table[4].kind, BackendKind::Web);
    assert_eq!(table[4].reason, WEBGL_DISABLED_REASON);
    assert_eq!(table[5].id, "webgpu");
    assert!(!table[5].enabled);
    assert_eq!(table[5].reason, WEBGPU_DISABLED_REASON);
    assert_eq!(initial_backend(&table).map(|e| e.id.as_str()), Some("vulkan"));

    let gl_only = build_probe_table(Err("no vk".into()), Ok("gl-device".into()));
    assert_eq!(initial_backend(&gl_only).map(|e| e.id.as_str()), Some("gl"));
    let none = build_probe_table(Err("no vk".into()), Err("no gl".into()));
    assert!(initial_backend(&none).is_none());
    assert_eq!(none.iter().filter(|e| e.enabled).count(), 0);
}

#[test]
fn selector_rejects_disabled_and_missing_entries_and_accepts_enabled() {
    let entries = build_probe_table(Ok("vk".into()), Ok("gl".into()));
    let mut shell = Shell::new(entries);
    assert_eq!(shell.active_backend_id(), Some("vulkan"));
    assert!(shell.select_backend("gl"));
    assert_eq!(shell.active_backend_id(), Some("gl"));
    assert!(!shell.select_backend("metal"));
    assert!(!shell.select_backend("dx12"));
    assert!(!shell.select_backend("webgl"));
    assert!(!shell.select_backend("webgpu"));
    assert!(!shell.select_backend("nope"));
    assert_eq!(shell.active_backend_id(), Some("gl"));
    assert!(shell.select_backend("vulkan"));
    assert_eq!(shell.active_backend_label(), "Vulkan");
}

#[test]
fn cli_backend_validation_fails_closed_for_disabled_unknown_and_unavailable() {
    let table = build_probe_table(Ok("vk".into()), Err("no gl".into()));
    assert_eq!(
        resolve_backend(&table, None),
        Ok(("vulkan".into(), PresentBackend::Vulkan))
    );
    assert_eq!(
        resolve_backend(&table, Some("auto")).map(|(id, _)| id),
        Ok("vulkan".into())
    );
    let err = resolve_backend(&table, Some("metal")).expect_err("metal disabled");
    assert!(err.contains("unavailable"));
    assert!(err.contains(METAL_DISABLED_REASON));
    assert!(resolve_backend(&table, Some("gl")).is_err(), "gl failed probe");
    assert!(resolve_backend(&table, Some("dx12")).is_err());
    assert!(resolve_backend(&table, Some("webgl")).is_err());
    assert!(resolve_backend(&table, Some("webgpu")).is_err());
    assert!(resolve_backend(&table, Some("bogus")).is_err());
    let both = build_probe_table(Ok("vk".into()), Ok("gl".into()));
    assert_eq!(
        resolve_backend(&both, Some("gl")),
        Ok(("gl".into(), PresentBackend::Gl))
    );
    let none = build_probe_table(Err("no vk".into()), Err("no gl".into()));
    assert!(resolve_backend(&none, None).is_err());
}

#[test]
fn backend_switch_plan_rejects_disabled_and_same_backend() {
    let table = build_probe_table(Ok("vk".into()), Ok("gl".into()));
    assert!(plan_backend_switch(&table, "vulkan", "gl").is_ok());
    assert!(plan_backend_switch(&table, "vulkan", "metal").is_err());
    assert!(plan_backend_switch(&table, "vulkan", "webgl").is_err());
    assert!(plan_backend_switch(&table, "vulkan", "vulkan").is_err());
    assert!(plan_backend_switch(&table, "vulkan", "nope").is_err());
}

#[test]
fn backend_switch_success_updates_shell_and_returns_presenter() {
    let table = build_probe_table(Ok("vk".into()), Ok("gl".into()));
    let mut shell = Shell::new(table);
    shell.set_overlay_open(true);
    let outcome = apply_backend_switch(&mut shell, "gl", |backend| {
        assert_eq!(backend, PresentBackend::Gl);
        Ok::<&str, String>("new-presenter")
    });
    match outcome {
        BackendSwitchResult::Switched { id, value, log } => {
            assert_eq!(id, "gl");
            assert_eq!(value, "new-presenter");
            assert_eq!(log, "GALLERY_BACKEND id=gl status=active");
        }
        other => panic!("unexpected outcome {other:?}"),
    }
    assert_eq!(shell.active_backend_id(), Some("gl"));
    assert!(!shell.overlay_open());
    assert!(shell.status().contains("OpenGL/GLES"));
}

#[test]
fn backend_switch_failure_keeps_previous_backend_with_fallback_log() {
    let table = build_probe_table(Ok("vk".into()), Ok("gl".into()));
    let mut shell = Shell::new(table);
    shell.set_overlay_open(true);
    let outcome = apply_backend_switch(&mut shell, "gl", |_| {
        Err::<(), String>("surface attach failed".into())
    });
    match outcome {
        BackendSwitchResult::Fallback { log, reason } => {
            assert_eq!(reason, "surface attach failed");
            assert!(log.starts_with("GALLERY_BACKEND id=gl status=fallback"));
            assert!(log.contains("previous=vulkan"));
            assert!(log.contains("surface attach failed"));
        }
        other => panic!("unexpected outcome {other:?}"),
    }
    assert_eq!(shell.active_backend_id(), Some("vulkan"));
    assert_eq!(shell.active_backend_label(), "Vulkan");
    assert!(!shell.overlay_open());
    assert!(shell.status().contains("kept 'Vulkan'"));
    assert!(shell.status().contains("surface attach failed"));
}

#[test]
fn backend_switch_rejects_disabled_entries_without_attaching() {
    let table = build_probe_table(Ok("vk".into()), Ok("gl".into()));
    let mut shell = Shell::new(table);
    let mut called = false;
    let outcome = apply_backend_switch(&mut shell, "metal", |_| {
        called = true;
        Ok::<(), String>(())
    });
    assert!(matches!(outcome, BackendSwitchResult::Rejected { .. }));
    assert!(!called, "disabled backend must never attempt attach");
    assert_eq!(shell.active_backend_id(), Some("vulkan"));
    assert!(shell.status().contains("unavailable"));
    assert!(shell.status().contains(METAL_DISABLED_REASON));
    let outcome = apply_backend_switch(&mut shell, "webgl", |_| {
        called = true;
        Ok::<(), String>(())
    });
    assert!(matches!(outcome, BackendSwitchResult::Rejected { .. }));
    assert!(!called);
}
