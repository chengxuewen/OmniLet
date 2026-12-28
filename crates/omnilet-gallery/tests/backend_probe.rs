use omnilet_gallery::backend::{
    BackendKind, DX12_DISABLED_REASON, METAL_DISABLED_REASON, WEBGL_DISABLED_REASON,
    WEBGPU_DISABLED_REASON, build_probe_table, initial_backend,
};
use omnilet_gallery::shell::Shell;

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
