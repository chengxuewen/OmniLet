use omnilet_gallery::presenter::{
    compose_physical_frame, physical_top_bar_height,
};
use omnilet_hmi_host::gpu::physical_surface_size;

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
