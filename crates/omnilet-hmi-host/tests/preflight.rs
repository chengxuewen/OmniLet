#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn dependency_probe_selects_wgpu_adapter_and_reads_clear_pixel() {
    let info = omnilet_hmi_host::gpu::probe_offscreen().expect("wgpu offscreen probe");
    println!("PROBE adapter={} backend={}", info.adapter_name, info.backend);
    assert!(!info.adapter_name.is_empty());
    assert_eq!(info.clear_pixel, [255, 0, 0, 255]);
}

#[test]
fn window_handle_types_satisfy_renderer_send_bounds() {
    fn assert_send<T: Send>() {}
    assert_send::<std::sync::Arc<winit::window::Window>>();
    assert_send::<wgpu::Surface<'static>>();
}
