use omnilet_displaylist::{Color, DisplayList, NodeRole, Op, Rect, encode};
use omnilet_hmi_host::gpu::{GpuRenderer, GpuSurface};
use omnilet_hmi_render::dynamic::{ViewportSize, layout_dynamic, parse_dynamic_tree};
use omnilet_hmi_render::font::{FontRegistry, bundled_font_bytes};
use omnilet_hmi_render::renderer::rasterize;
use omnilet_render::{
    DamageRect, DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle, SurfaceSize,
};
use std::sync::{Mutex, MutexGuard};

// llvmpipe/lavapipe segfaults when multiple wgpu devices initialize concurrently.
static GPU_TEST_LOCK: Mutex<()> = Mutex::new(());

fn lock_gpu() -> MutexGuard<'static, ()> {
    GPU_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}


fn fixture_list() -> DisplayList {
    DisplayList {
        width: 375,
        height: 48,
        ops: vec![
            Op::Clear { color: Color { r: 255, g: 255, b: 255, a: 255 } },
            Op::FillRect {
                rect: Rect { x: 0.0, y: 0.0, width: 375.0, height: 48.0 },
                color: Color { r: 240, g: 240, b: 240, a: 255 },
            },
            Op::PushNode { id: 1, role: NodeRole::Box },
            Op::FillRect {
                rect: Rect { x: 8.0, y: 8.0, width: 60.0, height: 16.0 },
                color: Color { r: 255, g: 0, b: 0, a: 255 },
            },
            Op::StrokeRect {
                rect: Rect { x: 8.0, y: 28.0, width: 60.0, height: 12.0 },
                color: Color { r: 0, g: 0, b: 255, a: 255 },
                width: 2.0,
            },
            Op::PushNode { id: 2, role: NodeRole::Text },
            Op::DrawText {
                rect: Rect { x: 80.0, y: 12.0, width: 120.0, height: 24.0 },
                color: Color { r: 0, g: 0, b: 0, a: 255 },
                font_size: 14.0,
                text: "HMI 123".into(),
            },
            Op::PopNode,
            Op::PopNode,
        ],
    }
}

fn attached_offscreen(width: u32, height: u32) -> GpuRenderer {
    let mut renderer = GpuRenderer::new().expect("wgpu instance");
    renderer
        .attach(SurfaceHandle(Box::new(GpuSurface::Offscreen { width, height })))
        .expect("attach offscreen");
    renderer
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_matches_cpu_raster_byte_for_byte() {
    let _guard = lock_gpu();
    let list = fixture_list();
    let expected = rasterize(&list).expect("cpu frame");
    let bytes = encode(&list).expect("encode");
    let mut renderer = GpuRenderer::new().expect("wgpu instance");
    renderer
        .attach(SurfaceHandle(Box::new(GpuSurface::Offscreen {
            width: list.width,
            height: list.height,
        })))
        .expect("attach offscreen");
    renderer
        .submit(RenderCommands { payload: &bytes })
        .expect("submit");
    assert_eq!(
        renderer.frame_rgba().expect("gpu readback"),
        expected.rgba.as_slice()
    );
}

fn fixture_v3(font: &str) -> DisplayList {
    DisplayList {
        width: 320,
        height: 48,
        ops: vec![
            Op::Clear { color: Color { r: 255, g: 255, b: 255, a: 255 } },
            Op::DrawTextV3 {
                rect: Rect { x: 8.0, y: 8.0, width: 300.0, height: 32.0 },
                color: Color { r: 0, g: 0, b: 0, a: 255 },
                font_size: 18.0,
                font: font.into(),
                text: "HMI 你好".into(),
            },
        ],
    }
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_matches_cpu_raster_for_v3_text() {
    let _guard = lock_gpu();
    let list = fixture_v3("default");
    let expected = rasterize(&list).expect("cpu frame");
    let bytes = encode(&list).expect("encode");
    let mut renderer = attached_offscreen(320, 48);
    renderer
        .submit(RenderCommands { payload: &bytes })
        .expect("submit");
    assert_eq!(
        renderer.frame_rgba().expect("gpu readback"),
        expected.rgba.as_slice()
    );
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_explicit_font_registration_matches_default() {
    let _guard = lock_gpu();
    let expected = rasterize(&fixture_v3("default")).expect("cpu default frame");
    let bytes = encode(&fixture_v3("alt")).expect("encode alt");
    let mut renderer = GpuRenderer::with_fonts(FontRegistry::new()).expect("wgpu instance");
    renderer
        .register_font("alt", bundled_font_bytes().to_vec())
        .expect("register alt");
    renderer
        .attach(SurfaceHandle(Box::new(GpuSurface::Offscreen { width: 320, height: 48 })))
        .expect("attach offscreen");
    renderer
        .submit(RenderCommands { payload: &bytes })
        .expect("submit");
    assert_eq!(
        renderer.frame_rgba().expect("gpu readback"),
        expected.rgba.as_slice()
    );
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_rejects_wrong_dimensions_and_malformed_payload() {
    let _guard = lock_gpu();
    let mut renderer = attached_offscreen(375, 48);
    let wrong = DisplayList {
        width: 100,
        height: 48,
        ops: vec![Op::Clear { color: Color { r: 0, g: 0, b: 0, a: 255 } }],
    };
    let wrong_bytes = encode(&wrong).expect("encode wrong");
    assert!(matches!(
        renderer.submit(RenderCommands { payload: &wrong_bytes }),
        Err(RenderError::CommandsRejected(_))
    ));
    assert!(matches!(
        renderer.submit(RenderCommands { payload: b"not-a-display-list" }),
        Err(RenderError::CommandsRejected(_))
    ));
    assert!(renderer.frame_rgba().is_none());
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_resize_clears_frame_and_accepts_new_size() {
    let _guard = lock_gpu();
    let mut renderer = attached_offscreen(375, 48);
    let old_bytes = encode(&fixture_list()).expect("encode old");
    renderer.submit(RenderCommands { payload: &old_bytes }).expect("submit old");
    assert!(renderer.frame_rgba().is_some());
    renderer.resize(SurfaceSize { width: 320, height: 48 }).expect("resize");
    assert!(renderer.frame_rgba().is_none());
    assert!(matches!(
        renderer.submit(RenderCommands { payload: &old_bytes }),
        Err(RenderError::CommandsRejected(_))
    ));
    let resized = DisplayList {
        width: 320,
        height: 48,
        ops: vec![Op::Clear { color: Color { r: 10, g: 20, b: 30, a: 255 } }],
    };
    let resized_bytes = encode(&resized).expect("encode resized");
    renderer.submit(RenderCommands { payload: &resized_bytes }).expect("submit resized");
    assert_eq!(renderer.frame_rgba().expect("frame").len(), 320 * 48 * 4);
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_detach_blocks_submit_until_reattach() {
    let _guard = lock_gpu();
    let mut renderer = attached_offscreen(375, 48);
    let bytes = encode(&fixture_list()).expect("encode");
    renderer.submit(RenderCommands { payload: &bytes }).expect("submit");
    renderer.detach().expect("detach");
    assert!(renderer.frame_rgba().is_none());
    renderer.detach().expect("idempotent detach");
    assert!(matches!(
        renderer.submit(RenderCommands { payload: &bytes }),
        Err(RenderError::AttachFailed(_))
    ));
    renderer
        .attach(SurfaceHandle(Box::new(GpuSurface::Offscreen { width: 375, height: 48 })))
        .expect("reattach");
    renderer.submit(RenderCommands { payload: &bytes }).expect("submit after reattach");
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_device_lost_requires_reattach() {
    let _guard = lock_gpu();
    let mut renderer = attached_offscreen(375, 48);
    let bytes = encode(&fixture_list()).expect("encode");
    renderer.submit(RenderCommands { payload: &bytes }).expect("submit");
    renderer.device_lost().expect("device lost");
    assert!(renderer.frame_rgba().is_none());
    assert!(matches!(
        renderer.submit(RenderCommands { payload: &bytes }),
        Err(RenderError::AttachFailed("device lost; reattach required"))
    ));
    renderer
        .attach(SurfaceHandle(Box::new(GpuSurface::Offscreen { width: 375, height: 48 })))
        .expect("reattach");
    renderer.submit(RenderCommands { payload: &bytes }).expect("submit after reattach");
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_records_damage_rects() {
    let _guard = lock_gpu();
    let mut renderer = attached_offscreen(375, 48);
    renderer.report_damage(DamageReport { full_redraw: true });
    assert!(renderer.full_redraw());
    let rects = [
        DamageRect { x: 1, y: 2, width: 3, height: 4 },
        DamageRect { x: 0, y: 0, width: 0, height: 0 },
    ];
    renderer.report_damage_rects(&rects);
    assert_eq!(renderer.damage_rects(), &rects);
    assert!(!renderer.full_redraw());
    renderer.report_damage(DamageReport { full_redraw: true });
    assert!(renderer.full_redraw());
    assert!(renderer.damage_rects().is_empty());
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_strips_row_padding_for_375_width() {
    let _guard = lock_gpu();
    let list = fixture_list();
    let expected = rasterize(&list).expect("cpu frame");
    let bytes = encode(&list).expect("encode");
    let mut renderer = attached_offscreen(375, 48);
    renderer.submit(RenderCommands { payload: &bytes }).expect("submit");
    let gpu = renderer.frame_rgba().expect("gpu readback");
    assert_eq!(gpu.len(), 375 * 48 * 4);
    assert_eq!(gpu, expected.rgba.as_slice());
    let last_row_start = 375 * 47 * 4;
    assert_eq!(&gpu[last_row_start..], &expected.rgba[last_row_start..]);
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_dynamic_frame_matches_cpu_raster() {
    let _guard = lock_gpu();
    let tree = parse_dynamic_tree(
        &serde_json::json!({
            "uid": "1",
            "role": "box",
            "style": { "width": 240, "height": 100, "flexDirection": "column", "padding": 4, "gap": 4, "fill": "#f0f0f0" },
            "children": [
                {
                    "uid": "2",
                    "role": "text",
                    "style": { "width": 232, "height": 24, "flexDirection": "column", "padding": 0, "gap": 0, "textColor": "#112233", "fontSize": 16 },
                    "text": "Dynamic 动态",
                    "children": []
                },
                {
                    "uid": "3",
                    "role": "button",
                    "style": { "width": 120, "height": 32, "flexDirection": "row", "padding": 0, "gap": 0, "fill": "#3366ff", "stroke": "#ffffff", "strokeWidth": 1, "textColor": "#ffffff", "fontSize": 14 },
                    "text": "OK",
                    "tap": "ok",
                    "children": []
                }
            ]
        })
        .to_string(),
    )
    .expect("tree parse");
    let frame = layout_dynamic(&tree, ViewportSize { width: 240, height: 100 }).expect("layout");
    let expected = rasterize(&frame.list).expect("cpu frame");
    let bytes = encode(&frame.list).expect("encode dynamic list");
    let mut renderer = attached_offscreen(240, 100);
    renderer.submit(RenderCommands { payload: &bytes }).expect("submit");
    assert_eq!(
        renderer.frame_rgba().expect("gpu readback"),
        expected.rgba.as_slice()
    );
}

fn partial_fixture(color: Color) -> DisplayList {
    DisplayList {
        width: 375,
        height: 48,
        ops: vec![
            Op::Clear { color: Color { r: 255, g: 255, b: 255, a: 255 } },
            Op::FillRect {
                rect: Rect { x: 0.0, y: 0.0, width: 375.0, height: 48.0 },
                color: Color { r: 240, g: 240, b: 240, a: 255 },
            },
            Op::FillRect {
                rect: Rect { x: 13.0, y: 7.0, width: 37.0, height: 11.0 },
                color,
            },
        ],
    }
}

fn r(x: i32, y: i32, width: u32, height: u32) -> DamageRect {
    DamageRect { x, y, width, height }
}

fn full_cpu_pixels(list: &DisplayList) -> Vec<u8> {
    omnilet_hmi_render::renderer::rasterize_pixels_with_fonts(list, &FontRegistry::new())
        .expect("cpu pixels")
        .rgba
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_partial_submit_matches_full_cpu_raster() {
    let _guard = lock_gpu();
    let initial = partial_fixture(Color { r: 255, g: 0, b: 0, a: 255 });
    let updated = partial_fixture(Color { r: 0, g: 255, b: 0, a: 255 });
    let initial_bytes = encode(&initial).expect("encode initial");
    let updated_bytes = encode(&updated).expect("encode updated");
    let mut renderer = attached_offscreen(375, 48);
    renderer.report_damage(DamageReport { full_redraw: true });
    renderer
        .submit(RenderCommands { payload: &initial_bytes })
        .expect("initial full");
    assert_eq!(renderer.stats().full, 1);
    assert_eq!(renderer.stats().uploaded_bytes, 375 * 48 * 4);
    assert_eq!(renderer.last_mode(), Some(omnilet_hmi_render::renderer::FrameMode::Full));

    renderer.report_damage_rects(&[r(13, 7, 37, 11)]);
    renderer.report_damage(DamageReport { full_redraw: false });
    renderer
        .submit(RenderCommands { payload: &updated_bytes })
        .expect("partial submit");
    let stats = renderer.stats();
    assert_eq!(stats.full, 1);
    assert_eq!(stats.partial, 1);
    assert_eq!(stats.empty, 0);
    assert_eq!(stats.uploaded_bytes, 375 * 48 * 4 + 37 * 11 * 4);
    assert_eq!(renderer.last_mode(), Some(omnilet_hmi_render::renderer::FrameMode::Partial));
    assert_eq!(renderer.frame_rgba().expect("readback"), full_cpu_pixels(&updated).as_slice());
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_empty_damage_reuses_frame_without_upload() {
    let _guard = lock_gpu();
    let list = partial_fixture(Color { r: 255, g: 0, b: 0, a: 255 });
    let bytes = encode(&list).expect("encode");
    let mut renderer = attached_offscreen(375, 48);
    renderer.report_damage(DamageReport { full_redraw: true });
    renderer.submit(RenderCommands { payload: &bytes }).expect("initial");
    let before = renderer.frame_rgba().expect("initial readback").to_vec();
    let uploaded = renderer.stats().uploaded_bytes;

    renderer.report_damage_rects(&[]);
    renderer.report_damage(DamageReport { full_redraw: false });
    renderer.submit(RenderCommands { payload: &bytes }).expect("empty submit");
    let stats = renderer.stats();
    assert_eq!(stats.empty, 1);
    assert_eq!(stats.partial, 0);
    assert_eq!(stats.full, 1);
    assert_eq!(stats.uploaded_bytes, uploaded);
    assert_eq!(renderer.last_mode(), Some(omnilet_hmi_render::renderer::FrameMode::Empty));
    assert_eq!(renderer.frame_rgba().expect("readback"), before.as_slice());
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_report_damage_state_machine_matches_headless() {
    let _guard = lock_gpu();
    let initial = partial_fixture(Color { r: 255, g: 0, b: 0, a: 255 });
    let updated = partial_fixture(Color { r: 0, g: 255, b: 0, a: 255 });
    let initial_bytes = encode(&initial).expect("encode initial");
    let updated_bytes = encode(&updated).expect("encode updated");
    let mut renderer = attached_offscreen(375, 48);
    renderer.report_damage(DamageReport { full_redraw: true });
    renderer.submit(RenderCommands { payload: &initial_bytes }).expect("initial");

    renderer.report_damage(DamageReport { full_redraw: false });
    renderer.submit(RenderCommands { payload: &updated_bytes }).expect("no hint");
    assert_eq!(renderer.last_mode(), Some(omnilet_hmi_render::renderer::FrameMode::Full));

    renderer.report_damage_rects(&[r(13, 7, 37, 11)]);
    renderer.submit(RenderCommands { payload: &initial_bytes }).expect("hint alone");
    assert_eq!(renderer.last_mode(), Some(omnilet_hmi_render::renderer::FrameMode::Partial));

    renderer.report_damage_rects(&[r(13, 7, 37, 11)]);
    renderer.report_damage(DamageReport { full_redraw: true });
    renderer.submit(RenderCommands { payload: &updated_bytes }).expect("full clears hint");
    assert_eq!(renderer.last_mode(), Some(omnilet_hmi_render::renderer::FrameMode::Full));

    renderer.report_damage_rects(&[r(13, 7, 37, 11)]);
    assert!(renderer.submit(RenderCommands { payload: b"bad" }).is_err());
    renderer.submit(RenderCommands { payload: &initial_bytes }).expect("failed attempt consumed hint");
    assert_eq!(renderer.last_mode(), Some(omnilet_hmi_render::renderer::FrameMode::Full));
}

#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_invalid_damage_and_resize_fall_back_full() {
    let _guard = lock_gpu();
    let initial = partial_fixture(Color { r: 255, g: 0, b: 0, a: 255 });
    let updated = partial_fixture(Color { r: 0, g: 255, b: 0, a: 255 });
    let initial_bytes = encode(&initial).expect("encode initial");
    let updated_bytes = encode(&updated).expect("encode updated");
    let mut renderer = attached_offscreen(375, 48);
    renderer.report_damage(DamageReport { full_redraw: true });
    renderer.submit(RenderCommands { payload: &initial_bytes }).expect("initial");

    renderer.report_damage_rects(&[r(370, 40, 10, 10)]);
    renderer.report_damage(DamageReport { full_redraw: false });
    renderer.submit(RenderCommands { payload: &updated_bytes }).expect("invalid hint fallback");
    assert_eq!(renderer.last_mode(), Some(omnilet_hmi_render::renderer::FrameMode::Full));
    assert_eq!(renderer.frame_rgba().expect("readback"), full_cpu_pixels(&updated).as_slice());

    renderer.report_damage_rects(&[r(13, 7, 37, 11)]);
    renderer.resize(SurfaceSize { width: 375, height: 48 }).expect("resize");
    assert!(renderer.frame_rgba().is_none());
    renderer.submit(RenderCommands { payload: &initial_bytes }).expect("submit after resize");
    assert_eq!(renderer.last_mode(), Some(omnilet_hmi_render::renderer::FrameMode::Full));
    assert_eq!(renderer.frame_rgba().expect("readback"), full_cpu_pixels(&initial).as_slice());
}
