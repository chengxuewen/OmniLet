use omnilet_displaylist::{Color, DisplayList, NodeRole, Op, Rect};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::{
    normalize_damage_rects, rasterize_damage_pixels_with_fonts, rasterize_damage_with_fonts,
    rasterize_pixels_with_fonts, rasterize_with_fonts, PixelFrame,
};
use omnilet_render::{DamageRect, RenderError};

fn clear(color: Color) -> Op {
    Op::Clear { color }
}

fn white() -> Color {
    Color { r: 255, g: 255, b: 255, a: 255 }
}

fn text_list(text: &str) -> DisplayList {
    DisplayList {
        width: 96,
        height: 32,
        ops: vec![
            clear(white()),
            Op::FillRect {
                rect: Rect { x: 0.0, y: 0.0, width: 96.0, height: 32.0 },
                color: Color { r: 240, g: 240, b: 240, a: 255 },
            },
            Op::PushClip { rect: Rect { x: 0.0, y: 0.0, width: 96.0, height: 32.0 } },
            Op::PushNode { id: 1, role: NodeRole::Box },
            Op::FillRect {
                rect: Rect { x: 4.0, y: 4.0, width: 88.0, height: 24.0 },
                color: Color { r: 32, g: 64, b: 128, a: 255 },
            },
            Op::PushNode { id: 2, role: NodeRole::Text },
            Op::DrawTextV3 {
                rect: Rect { x: 8.0, y: 8.0, width: 80.0, height: 16.0 },
                color: Color { r: 255, g: 255, b: 255, a: 255 },
                font_size: 14.0,
                font: "default".into(),
                text: text.into(),
            },
            Op::PopNode,
            Op::PopNode,
            Op::PopClip,
        ],
    }
}

fn alpha_list() -> DisplayList {
    DisplayList {
        width: 64,
        height: 32,
        ops: vec![
            clear(white()),
            Op::FillRect {
                rect: Rect { x: 0.0, y: 0.0, width: 64.0, height: 32.0 },
                color: Color { r: 20, g: 120, b: 220, a: 128 },
            },
            Op::FillRect {
                rect: Rect { x: 4.0, y: 4.0, width: 44.0, height: 20.0 },
                color: Color { r: 200, g: 40, b: 40, a: 128 },
            },
        ],
    }
}

fn fractional_edge_list() -> DisplayList {
    DisplayList {
        width: 16,
        height: 16,
        ops: vec![
            clear(white()),
            Op::FillRect {
                rect: Rect { x: 4.25, y: 4.25, width: 5.0, height: 5.0 },
                color: Color { r: 255, g: 0, b: 0, a: 255 },
            },
        ],
    }
}

fn r(x: i32, y: i32, width: u32, height: u32) -> DamageRect {
    DamageRect { x, y, width, height }
}

fn assert_pixels_eq(actual: &PixelFrame, expected: &PixelFrame) {
    assert_eq!(actual.width, expected.width);
    assert_eq!(actual.height, expected.height);
    if actual.rgba != expected.rgba {
        for i in 0..actual.rgba.len() {
            if actual.rgba[i] != expected.rgba[i] {
                let px = i / 4;
                let x = px % actual.width as usize;
                let y = px / actual.width as usize;
                panic!("first pixel diff at ({x},{y}) byte {i}: actual={:?} expected={:?}", &actual.rgba[px*4..px*4+4], &expected.rgba[px*4..px*4+4]);
            }
        }
    }
}

#[test]
fn partial_raster_matches_full_raster_for_text_shapes_and_clips() {
    let fonts = FontRegistry::new();
    let list_a = text_list("HMI 1");
    let list_b = text_list("HMI 2");
    let pixels_a = rasterize_pixels_with_fonts(&list_a, &fonts).expect("full pixels a");
    let pixels_b = rasterize_pixels_with_fonts(&list_b, &fonts).expect("full pixels b");
    let damage = [r(8, 8, 80, 16)];

    let partial = rasterize_damage_pixels_with_fonts(&list_b, &fonts, &pixels_a, &damage)
        .expect("partial pixels");
    assert_pixels_eq(&partial, &pixels_b);

    let frame_a = rasterize_with_fonts(&list_a, &fonts).expect("full frame a");
    let frame_b = rasterize_with_fonts(&list_b, &fonts).expect("full frame b");
    let partial_frame =
        rasterize_damage_with_fonts(&list_b, &fonts, &frame_a, &damage).expect("partial frame");
    assert_eq!(partial_frame.rgba, frame_b.rgba);
    assert_eq!(partial_frame.png, frame_b.png);
}

#[test]
fn partial_raster_merges_overlapping_damage_and_matches_full_raster() {
    let fonts = FontRegistry::new();
    let list = alpha_list();
    let previous = rasterize_pixels_with_fonts(&list, &fonts).expect("full pixels");
    let damaged = [
        r(20, 5, 20, 20),
        r(30, 15, 20, 15),
        r(0, 0, 8, 8),
        r(8, 0, 8, 8),
        r(0, 0, 0, 0),
    ];
    let normalized = normalize_damage_rects(&damaged, 64, 32).expect("valid rects");
    assert_eq!(normalized, vec![r(0, 0, 16, 8), r(20, 5, 30, 25)]);

    let partial = rasterize_damage_pixels_with_fonts(&list, &fonts, &previous, &damaged)
        .expect("partial pixels");
    assert_eq!(partial, previous, "leading Clear replacement prevents double blending");
}

#[test]
fn partial_raster_preserves_fractional_edge_pixels() {
    let fonts = FontRegistry::new();
    let list = fractional_edge_list();
    let full = rasterize_pixels_with_fonts(&list, &fonts).expect("full pixels");
    let partial = rasterize_damage_pixels_with_fonts(&list, &fonts, &full, &[r(4, 4, 1, 1)])
        .expect("partial pixels");
    assert_eq!(partial, full);
}

#[test]
fn partial_raster_empty_damage_returns_previous_frame() {
    let fonts = FontRegistry::new();
    let list_a = text_list("HMI 1");
    let list_b = text_list("HMI 2");
    let pixels_a = rasterize_pixels_with_fonts(&list_a, &fonts).expect("full pixels");
    let frame_a = rasterize_with_fonts(&list_a, &fonts).expect("full frame");

    let empty_pixels = rasterize_damage_pixels_with_fonts(&list_b, &fonts, &pixels_a, &[])
        .expect("empty pixels");
    assert_eq!(empty_pixels, pixels_a);
    let empty_frame =
        rasterize_damage_with_fonts(&list_b, &fonts, &frame_a, &[]).expect("empty frame");
    assert_eq!(empty_frame, frame_a);
}

#[test]
fn partial_raster_rejects_bad_clear_dimensions_and_out_of_bounds_damage() {
    let fonts = FontRegistry::new();
    let valid = text_list("ok");
    let previous = rasterize_pixels_with_fonts(&valid, &fonts).expect("full pixels");

    let no_clear = DisplayList {
        width: 16,
        height: 16,
        ops: vec![Op::FillRect {
            rect: Rect { x: 0.0, y: 0.0, width: 16.0, height: 16.0 },
            color: Color { r: 1, g: 2, b: 3, a: 255 },
        }],
    };
    let non_opaque_clear = DisplayList {
        width: 16,
        height: 16,
        ops: vec![clear(Color { r: 255, g: 255, b: 255, a: 128 })],
    };
    let later_clear = DisplayList {
        width: 16,
        height: 16,
        ops: vec![clear(white()), clear(white())],
    };
    let small_previous = rasterize_pixels_with_fonts(
        &DisplayList { width: 8, height: 8, ops: vec![clear(white())] },
        &fonts,
    )
    .expect("small pixels");

    for bad in [&no_clear, &non_opaque_clear, &later_clear] {
        let err = rasterize_damage_pixels_with_fonts(bad, &fonts, &previous, &[r(0, 0, 16, 16)])
            .expect_err("bad clear must fail");
        assert!(matches!(err, RenderError::CommandsRejected(_)));
    }
    let err = rasterize_damage_pixels_with_fonts(&valid, &fonts, &small_previous, &[r(0, 0, 1, 1)])
        .expect_err("dimension mismatch must fail");
    assert!(matches!(err, RenderError::CommandsRejected(_)));
    let err = rasterize_damage_pixels_with_fonts(&valid, &fonts, &previous, &[r(90, 30, 10, 4)])
        .expect_err("out of bounds must fail");
    assert!(matches!(err, RenderError::CommandsRejected(_)));
}

#[test]
fn normalize_damage_rects_filters_and_validates() {
    assert_eq!(normalize_damage_rects(&[], 10, 10), Some(vec![]));
    assert_eq!(normalize_damage_rects(&[r(0, 0, 0, 0)], 10, 10), Some(vec![]));
    assert_eq!(normalize_damage_rects(&[r(2, 2, 0, 4), r(0, 0, 0, 0)], 10, 10), Some(vec![]));
    assert_eq!(
        normalize_damage_rects(&[r(2, 2, 3, 3), r(5, 5, 2, 2), r(0, 0, 2, 2)], 10, 10),
        Some(vec![r(0, 0, 7, 7)])
    );
    assert_eq!(normalize_damage_rects(&[r(-1, 0, 1, 1)], 10, 10), None);
    assert_eq!(normalize_damage_rects(&[r(9, 0, 2, 1)], 10, 10), None);
    assert_eq!(normalize_damage_rects(&[r(0, 9, 1, 2)], 10, 10), None);
    assert_eq!(normalize_damage_rects(&[r(i32::MAX, 0, 1, 1)], 10, 10), None);
}
