use omnilet_displaylist::{Color, DEFAULT_FONT_ID, Op, Rect};
use omnilet_hmi_render::dynamic::{
    DynamicFrame, DynamicLayoutError, DynamicNode, InputRenderState, ViewportSize,
    input_caret_pixels, input_caret_rect, input_damage_rects, input_offset_at_x,
    layout_dynamic_with_input, parse_dynamic_tree,
};
use omnilet_hmi_render::font::{FontRegistry, shape_text};
use omnilet_hmi_render::renderer::{
    rasterize_damage_pixels_with_fonts, rasterize_pixels_with_fonts, rasterize_with_fonts,
};
use serde_json::{Value, json};
use std::path::PathBuf;

const SELECTION_BACKGROUND: Color = Color {
    r: 0xB3,
    g: 0xD4,
    b: 0xFF,
    a: 255,
};

fn tree_json(value: &str, font_size: u32) -> Value {
    json!({
        "uid": "1",
        "role": "box",
        "style": {
            "width": 200,
            "height": 120,
            "flexDirection": "column",
            "padding": 8,
            "gap": 4,
            "fill": "#f0f0f0"
        },
        "children": [{
            "uid": "2",
            "role": "input",
            "style": {
                "width": 184,
                "height": 40,
                "flexDirection": "row",
                "padding": 8,
                "gap": 0,
                "fill": "#ffffff",
                "stroke": "#cccccc",
                "strokeWidth": 1,
                "textColor": "#112233",
                "fontSize": font_size
            },
            "input": {
                "value": value,
                "placeholder": "Type",
                "input": "onInput",
                "confirm": "onConfirm"
            },
            "children": []
        }]
    })
}

fn golden_tree_json() -> Value {
    json!({
        "uid": "1",
        "role": "box",
        "style": {
            "width": 200,
            "height": 120,
            "flexDirection": "column",
            "padding": 8,
            "gap": 4,
            "fill": "#f0f0f0"
        },
        "children": [
            {
                "uid": "2",
                "role": "input",
                "style": {
                    "width": 184,
                    "height": 40,
                    "flexDirection": "row",
                    "padding": 8,
                    "gap": 0,
                    "fill": "#ffffff",
                    "stroke": "#cccccc",
                    "strokeWidth": 1,
                    "textColor": "#112233",
                    "fontSize": 16
                },
                "input": {
                    "value": "ab\u{4f60}",
                    "placeholder": "Type",
                    "input": "onInput",
                    "confirm": "onConfirm",
                    "focus": "onFocus",
                    "blur": "onBlur"
                },
                "children": []
            },
            {
                "uid": "3",
                "role": "input",
                "style": {
                    "width": 184,
                    "height": 40,
                    "flexDirection": "row",
                    "padding": 8,
                    "gap": 0,
                    "fill": "#ffffff",
                    "stroke": "#cccccc",
                    "strokeWidth": 1,
                    "textColor": "#112233",
                    "fontSize": 16
                },
                "input": {
                    "value": "",
                    "placeholder": "Name",
                    "input": "onInput"
                },
                "children": []
            }
        ]
    })
}

fn viewport() -> ViewportSize {
    ViewportSize {
        width: 200,
        height: 120,
    }
}

fn parse(value: &str, font_size: u32) -> DynamicNode {
    parse_dynamic_tree(&tree_json(value, font_size).to_string()).expect("tree")
}

fn state(
    focused: Option<&str>,
    cursor: usize,
    preedit: Option<&str>,
    selection: Option<(usize, usize)>,
) -> InputRenderState {
    InputRenderState {
        focused_uid: focused.map(str::to_string),
        cursor,
        preedit: preedit.map(str::to_string),
        selection,
    }
}

fn width(fonts: &FontRegistry, text: &str, font_size: f32) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    shape_text(fonts, DEFAULT_FONT_ID, text, font_size, f32::INFINITY)
        .expect("shape")
        .width
}

fn input_rect(frame: &DynamicFrame, uid: &str) -> Rect {
    let node = frame
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .expect("rendered node");
    Rect {
        x: node.rect.x as f32,
        y: node.rect.y as f32,
        width: node.rect.width as f32,
        height: node.rect.height as f32,
    }
}

fn rendered_caret(frame: &DynamicFrame) -> Rect {
    frame
        .list
        .ops
        .iter()
        .find_map(|op| match op {
            Op::FillRect { rect, .. }
                if (rect.width - 1.0).abs() < 1e-6 && (rect.height - 24.0).abs() < 1e-6 =>
            {
                Some(*rect)
            }
            _ => None,
        })
        .expect("rendered caret")
}

#[test]
fn selection_highlight_uses_v3_fill_rect_before_text() {
    let fonts = FontRegistry::new();
    for (value, selection, prefix, selected) in [
        ("ab\u{4f60}", (0usize, 2usize), "", "ab"),
        ("ab\u{4f60}", (1, 5), "a", "b\u{4f60}"),
        ("ab\u{4f60}", (2, 5), "ab", "\u{4f60}"),
        ("\u{4f60}\u{597d}", (0, 3), "", "\u{4f60}"),
    ] {
        let tree = parse(value, 16);
        let input_state = state(Some("2"), 0, None, Some(selection));
        let frame = layout_dynamic_with_input(&tree, viewport(), Some(&input_state), Some(&fonts))
            .expect("layout");
        let node = input_rect(&frame, "2");
        let inner = Rect {
            x: node.x + 8.0,
            y: node.y + 8.0,
            width: node.width - 16.0,
            height: node.height - 16.0,
        };
        let expected = Rect {
            x: inner.x + width(&fonts, prefix, 16.0),
            y: inner.y,
            width: width(&fonts, selected, 16.0),
            height: inner.height,
        };
        let ops = &frame.list.ops;
        let clip_index = ops
            .iter()
            .position(|op| matches!(op, Op::PushClip { rect } if *rect == inner))
            .expect("input clip");
        let selection_index = ops
            .iter()
            .position(|op| {
                matches!(
                    op,
                    Op::FillRect { rect, color }
                        if *color == SELECTION_BACKGROUND && *rect == expected
                )
            })
            .expect("selection fill rect");
        let first_text = ops
            .iter()
            .position(|op| matches!(op, Op::DrawTextV3 { .. }))
            .expect("text op");
        let pop_clip = ops
            .iter()
            .rposition(|op| matches!(op, Op::PopClip))
            .expect("pop clip");
        assert!(clip_index < selection_index, "highlight before clip?");
        assert!(selection_index < first_text, "highlight must precede text");
        assert!(first_text < pop_clip, "text inside clip");
        assert!(ops.iter().all(|op| matches!(
            op,
            Op::Clear { .. }
                | Op::FillRect { .. }
                | Op::StrokeRect { .. }
                | Op::PushClip { .. }
                | Op::PopClip
                | Op::PushNode { .. }
                | Op::PopNode
                | Op::DrawText { .. }
                | Op::DrawTextV3 { .. }
        )));
    }
    let tree = parse("ab", 16);
    let unselected = state(Some("2"), 0, None, None);
    let frame = layout_dynamic_with_input(&tree, viewport(), Some(&unselected), Some(&fonts))
        .expect("layout");
    assert!(!frame.list.ops.iter().any(|op| matches!(
        op,
        Op::FillRect { color, .. } if *color == SELECTION_BACKGROUND
    )));
}

#[test]
fn selection_default_golden_unchanged_and_partial_matches_full() {
    let fonts = FontRegistry::new();
    let tree = parse_dynamic_tree(&golden_tree_json().to_string()).expect("golden tree");
    let baseline = state(Some("2"), 2, Some("ni"), None);
    let frame =
        layout_dynamic_with_input(&tree, viewport(), Some(&baseline), Some(&fonts)).expect("layout");
    let raster = rasterize_with_fonts(&frame.list, &fonts).expect("raster");
    #[cfg(target_os = "macos")]
    let golden = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/d7-input-macos.png");
    #[cfg(not(target_os = "macos"))]
    let golden = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/d7-input.png");
    let stored = std::fs::read(&golden).expect("golden read");
    assert_eq!(raster.png, stored, "default d7-input golden changed");

    let selected = state(Some("2"), 2, Some("ni"), Some((0, 2)));
    let next = layout_dynamic_with_input(&tree, viewport(), Some(&selected), Some(&fonts))
        .expect("selected layout");
    let prev_pixels = rasterize_pixels_with_fonts(&frame.list, &fonts).expect("prev pixels");
    let damage = input_damage_rects(
        Some(&baseline),
        Some(&selected),
        &frame.nodes,
        &next.nodes,
        viewport().width,
        viewport().height,
    );
    let partial =
        rasterize_damage_pixels_with_fonts(&next.list, &fonts, &prev_pixels, &damage)
            .expect("partial pixels");
    let full = rasterize_pixels_with_fonts(&next.list, &fonts).expect("full pixels");
    assert_eq!(partial.rgba, full.rgba);
}

#[test]
fn selection_validation_rejects_invalid_ranges() {
    let fonts = FontRegistry::new();
    let tree = parse("ab\u{4f60}", 16);
    let valid = state(Some("2"), 0, None, Some((0, 1)));
    assert!(
        layout_dynamic_with_input(&tree, viewport(), Some(&valid), Some(&fonts)).is_ok(),
        "valid selection must layout"
    );
    let bad_states = [
        state(None, 0, None, Some((0, 1))),
        state(Some("2"), 0, None, Some((2, 2))),
        state(Some("2"), 0, None, Some((2, 1))),
        state(Some("2"), 0, None, Some((0, 6))),
        state(Some("2"), 0, None, Some((0, 3))),
        state(Some("2"), 0, None, Some((3, 5))),
        state(Some("1"), 0, None, Some((0, 1))),
    ];
    for bad in bad_states {
        assert!(
            matches!(
                layout_dynamic_with_input(&tree, viewport(), Some(&bad), Some(&fonts)),
                Err(DynamicLayoutError::InvalidInput(_))
            ),
            "expected InvalidInput for {bad:?}"
        );
    }
}

#[test]
fn input_offset_at_x_maps_ascii_cjk_bounds() {
    let fonts = FontRegistry::new();
    for value in ["", "abc", "\u{4f60}\u{597d}", "ab\u{4f60}"] {
        let tree = parse(value, 16);
        let frame_state = state(Some("2"), 0, None, None);
        let frame = layout_dynamic_with_input(&tree, viewport(), Some(&frame_state), Some(&fonts))
            .expect("layout");
        let node = input_rect(&frame, "2");
        let inner_x = node.x + 8.0;
        let inner_right = node.x + node.width - 8.0;
        assert_eq!(
            input_offset_at_x(&tree, &frame, &frame_state, &fonts, inner_x - 50.0).expect("left"),
            Some(0)
        );
        assert_eq!(
            input_offset_at_x(&tree, &frame, &frame_state, &fonts, inner_right + 50.0)
                .expect("right"),
            Some(value.len())
        );
        let mut boundaries: Vec<usize> = value.char_indices().map(|(i, _)| i).collect();
        boundaries.push(value.len());
        for &offset in &boundaries {
            let x = inner_x + width(&fonts, &value[..offset], 16.0);
            assert_eq!(
                input_offset_at_x(&tree, &frame, &frame_state, &fonts, x).expect("boundary"),
                Some(offset),
                "value={value:?} offset={offset}"
            );
        }
        for pair in boundaries.windows(2) {
            let (lower, upper) = (pair[0], pair[1]);
            if lower == upper {
                continue;
            }
            let w0 = width(&fonts, &value[..lower], 16.0);
            let w1 = width(&fonts, &value[..upper], 16.0);
            let low_mid = inner_x + w0 + (w1 - w0) * 0.25;
            let high_mid = inner_x + w0 + (w1 - w0) * 0.75;
            assert_eq!(
                input_offset_at_x(&tree, &frame, &frame_state, &fonts, low_mid).expect("low"),
                Some(lower),
                "value={value:?} pair=({lower},{upper})"
            );
            assert_eq!(
                input_offset_at_x(&tree, &frame, &frame_state, &fonts, high_mid).expect("high"),
                Some(upper),
                "value={value:?} pair=({lower},{upper})"
            );
        }
    }
    let tree = parse("ab", 16);
    let frame_state = state(Some("2"), 0, None, None);
    let frame = layout_dynamic_with_input(&tree, viewport(), Some(&frame_state), Some(&fonts))
        .expect("layout");
    let unfocused = state(None, 0, None, None);
    assert_eq!(
        input_offset_at_x(&tree, &frame, &unfocused, &fonts, 0.0).expect("unfocused"),
        None
    );
    let mut missing = frame.clone();
    missing.nodes.clear();
    assert!(matches!(
        input_offset_at_x(&tree, &missing, &frame_state, &fonts, 0.0),
        Err(DynamicLayoutError::InvalidInput(_))
    ));
    let invalid = state(Some("2"), 3, None, None);
    assert!(matches!(
        input_offset_at_x(&tree, &frame, &invalid, &fonts, 0.0),
        Err(DynamicLayoutError::InvalidInput(_))
    ));
}

#[test]
fn input_caret_still_matches_rendered_caret_with_selection() {
    let fonts = FontRegistry::new();
    for (value, cursor, preedit, selection) in [
        ("ab\u{4f60}", 2usize, None, Some((0, 2))),
        ("ab\u{4f60}", 1, Some("ni"), Some((1, 5))),
        ("\u{4f60}\u{597d}", 3, None, Some((0, 6))),
    ] {
        let tree = parse(value, 16);
        let input_state = state(Some("2"), cursor, preedit, selection);
        let frame = layout_dynamic_with_input(&tree, viewport(), Some(&input_state), Some(&fonts))
            .expect("layout");
        let caret = input_caret_rect(&tree, &frame, &input_state, &fonts)
            .expect("caret query")
            .expect("focused caret");
        let rendered = rendered_caret(&frame);
        assert_eq!(caret.x, rendered.x, "value={value:?} selection={selection:?}");
        assert_eq!(caret.y, rendered.y);
        assert_eq!(caret.width, rendered.width);
        assert_eq!(caret.height, rendered.height);
        let pixels = input_caret_pixels(caret).expect("caret pixels");
        assert!(pixels.width >= 1 && pixels.height >= 1);
        let highlight_count = frame
            .list
            .ops
            .iter()
            .filter(|op| matches!(op, Op::FillRect { color, .. } if *color == SELECTION_BACKGROUND))
            .count();
        assert_eq!(highlight_count, 1);
    }
}
