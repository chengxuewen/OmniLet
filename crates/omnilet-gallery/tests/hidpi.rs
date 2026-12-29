use omnilet_gallery::backend::build_probe_table;
use omnilet_gallery::presenter::{
    compose_physical_frame, physical_top_bar_height,
};
use omnilet_gallery::shell::{Shell, ready_line};
use omnilet_hmi_host::gpu::physical_surface_size;
use omnilet_hmi_render::font::FontRegistry;

#[test]
fn gpu_surface_physical_size_is_logical_times_scale() {
    assert_eq!(physical_surface_size(1024, 768, 1.0), (1024, 768));
    assert_eq!(physical_surface_size(1024, 768, 2.0), (2048, 1536));
    assert_eq!(physical_surface_size(1024, 768, 1.5), (1536, 1152));
    assert_eq!(physical_surface_size(1024, 712, 2.0), (2048, 1424));
    // invalid scales fall back to 1x
    assert_eq!(physical_surface_size(1024, 768, 0.0), (1024, 768));
    assert_eq!(physical_surface_size(1024, 768, -2.0), (1024, 768));
}

#[test]
fn presenter_compose_scale_two_keeps_topbar_height_physical_112() {
    assert_eq!(physical_top_bar_height(2.0), 112);
    assert_eq!(physical_top_bar_height(1.0), 56);
    let shell_frame = vec![0xAAu8; 2048 * 1536 * 4];
    let body = vec![0x55u8; 2048 * 1424 * 4];
    let composed = compose_physical_frame(&shell_frame, &body, 2.0).expect("compose scale 2");
    assert_eq!(composed.len(), 2048 * 1536 * 4);
    let row_bytes = 2048 * 4;
    let top_bytes = 112 * row_bytes;
    assert!(composed[..top_bytes].iter().all(|&b| b == 0xAA));
    assert!(composed[top_bytes..].iter().all(|&b| b == 0x55));
    assert_eq!(composed[top_bytes - 1], 0xAA, "row 111 stays top bar");
    assert_eq!(composed[top_bytes], 0x55, "row 112 starts body");
    let scale_one_shell = vec![0xAAu8; 1024 * 768 * 4];
    let scale_one_body = vec![0x55u8; 1024 * 712 * 4];
    let one = compose_physical_frame(&scale_one_shell, &scale_one_body, 1.0)
        .expect("compose scale 1");
    assert_eq!(one.len(), 1024 * 768 * 4);
    assert!(one[..56 * 1024 * 4].iter().all(|&b| b == 0xAA));
    assert!(one[56 * 1024 * 4..].iter().all(|&b| b == 0x55));
}

fn test_shell() -> Shell {
    Shell::new(build_probe_table(
        Ok("vulkan-test".into()),
        Err("no gl".into()),
    ))
}

#[test]
fn shell_scale_two_frame_is_2048x1536() {
    let shell = test_shell();
    let fonts = FontRegistry::new();
    let scale_one = shell.render_frame(&fonts).expect("scale 1 shell frame");
    let delegated = shell
        .render_frame_scaled(&fonts, 1.0)
        .expect("scaled 1 shell frame");
    assert_eq!(scale_one, delegated, "scale 1 path byte-identical");
    let scale_two = shell
        .render_frame_scaled(&fonts, 2.0)
        .expect("scale 2 shell frame");
    assert_eq!(scale_two.len(), 2048 * 1536 * 4);
    assert!(shell.render_frame_scaled(&fonts, 0.0).is_err());
    let composed = shell
        .compose_frame_scaled(&scale_two, &vec![0u8; 2048 * 1424 * 4], 2.0)
        .expect("scale 2 compose");
    assert_eq!(composed.len(), 2048 * 1536 * 4);
    assert_ne!(composed, vec![0u8; 2048 * 1536 * 4]);
}

#[cfg(target_os = "macos")]
#[test]
fn ready_line_includes_scale() {
    assert_eq!(
        ready_line(1.0, "metal"),
        "GALLERY_READY mode=native size=1024x768 scale=1 backend=metal"
    );
    assert_eq!(
        ready_line(2.0, "metal"),
        "GALLERY_READY mode=native size=1024x768 scale=2 backend=metal"
    );
    assert_eq!(
        ready_line(1.5, "vulkan"),
        "GALLERY_READY mode=native size=1024x768 scale=1.5 backend=vulkan"
    );
    assert_eq!(omnilet_gallery::format_scale(2.0), "2");
    assert_eq!(omnilet_gallery::format_scale(1.5), "1.5");
}

#[cfg(not(target_os = "macos"))]
#[test]
fn ready_line_includes_scale() {
    assert_eq!(
        ready_line(2.0, "vulkan"),
        "GALLERY_READY mode=native size=1024x768 backend=vulkan"
    );
}
