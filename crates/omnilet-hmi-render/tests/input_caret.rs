use omnilet_displaylist::{Op, Rect};
use omnilet_hmi_render::dynamic::{
    DynamicLayoutError, DynamicNode, InputCaretPixels, InputCaretRect, InputRenderState,
    ViewportSize, input_caret_pixels, input_caret_rect, layout_dynamic, layout_dynamic_with_input,
    parse_dynamic_tree,
};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;
use serde_json::{Value, json};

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

fn parse(value: &str, font_size: u32) -> DynamicNode {
    parse_dynamic_tree(&tree_json(value, font_size).to_string()).expect("tree")
}

fn viewport() -> ViewportSize {
    ViewportSize {
        width: 200,
        height: 120,
    }
}

fn state(focused: Option<&str>, cursor: usize, preedit: Option<&str>) -> InputRenderState {
    InputRenderState {
        focused_uid: focused.map(str::to_string),
        cursor,
        preedit: preedit.map(str::to_string),
        selection: None,
    }
}

fn rendered_caret(frame: &omnilet_hmi_render::dynamic::DynamicFrame) -> Rect {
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
fn input_caret_query_matches_rendered_caret() {
    let fonts = FontRegistry::new();
    let cases = [
        ("ab\u{4f60}", 0usize, None, false),
        ("ab\u{4f60}", 1, None, false),
        ("ab\u{4f60}", 2, None, false),
        ("ab\u{4f60}", 5, None, false),
        ("ab\u{4f60}", 2, Some("ni"), false),
        ("\u{4f60}\u{597d}", 0, None, false),
        ("\u{4f60}\u{597d}", 3, None, false),
        ("\u{4f60}\u{597d}", 6, None, false),
        ("\u{4f60}\u{597d}", 3, Some("ni"), false),
        ("ab\u{4f60}", 0, None, true),
    ];
    for (value, cursor, preedit, unfocused) in cases {
        let tree = parse(value, 16);
        let focused = if unfocused { None } else { Some("2") };
        let input_state = state(focused, cursor, preedit);
        let frame = layout_dynamic_with_input(&tree, viewport(), Some(&input_state), Some(&fonts))
            .expect("layout");
        let queried = input_caret_rect(&tree, &frame, &input_state, &fonts).expect("query");
        if unfocused {
            assert_eq!(queried, None);
            continue;
        }
        let caret = queried.expect("focused caret");
        let rendered = rendered_caret(&frame);
        assert_eq!(
            caret.x, rendered.x,
            "value={value} cursor={cursor} preedit={preedit:?}"
        );
        assert_eq!(caret.y, rendered.y);
        assert_eq!(caret.width, rendered.width);
        assert_eq!(caret.height, rendered.height);
    }
    let tree = parse("ab", 16);
    let frame = layout_dynamic(&tree, viewport()).expect("plain layout");
    let no_focus = state(None, 0, None);
    assert_eq!(
        input_caret_rect(&tree, &frame, &no_focus, &fonts).expect("unfocused query"),
        None
    );
}

#[test]
fn input_caret_pixels_matches_rasterized_caret_column() {
    let fonts = FontRegistry::new();
    let tree = parse("ab", 15);
    let input_state = state(Some("2"), 2, None);
    let frame = layout_dynamic_with_input(&tree, viewport(), Some(&input_state), Some(&fonts))
        .expect("layout");
    let caret = input_caret_rect(&tree, &frame, &input_state, &fonts)
        .expect("query")
        .expect("caret");
    assert!(
        caret.x.fract().abs() > 1e-4,
        "expected fractional suffix_x, got {}",
        caret.x
    );
    let caret_rect = Rect {
        x: caret.x,
        y: caret.y,
        width: caret.width,
        height: caret.height,
    };
    let mut without = frame.clone();
    let index = without
        .list
        .ops
        .iter()
        .position(|op| matches!(op, Op::FillRect { rect, .. } if *rect == caret_rect))
        .expect("caret fill op");
    without.list.ops.remove(index);
    let full = rasterize_pixels_with_fonts(&frame.list, &fonts).expect("full raster");
    let plain = rasterize_pixels_with_fonts(&without.list, &fonts).expect("plain raster");
    let mut cols = std::collections::BTreeSet::new();
    let mut rows = std::collections::BTreeSet::new();
    let mut changed = 0usize;
    for y in 0..full.height {
        for x in 0..full.width {
            let offset = ((y * full.width + x) * 4) as usize;
            if full.rgba[offset..offset + 4] != plain.rgba[offset..offset + 4] {
                cols.insert(x);
                rows.insert(y);
                changed += 1;
            }
        }
    }
    let pixels = input_caret_pixels(caret).expect("pixel conversion");
    assert_eq!(
        cols.iter().copied().collect::<Vec<_>>(),
        (pixels.x..pixels.x + pixels.width).collect::<Vec<_>>()
    );
    assert_eq!(
        rows.iter().copied().collect::<Vec<_>>(),
        (pixels.y..pixels.y + pixels.height).collect::<Vec<_>>()
    );
    assert_eq!(changed, (pixels.width * pixels.height) as usize);
}

#[test]
fn input_caret_pixels_rejects_invalid_geometry() {
    let valid = InputCaretRect {
        x: 1.4,
        y: 2.6,
        width: 1.0,
        height: 24.0,
    };
    assert_eq!(
        input_caret_pixels(valid).expect("valid geometry"),
        InputCaretPixels {
            x: 1,
            y: 3,
            width: 1,
            height: 24
        }
    );
    let bad = [
        InputCaretRect { x: -1.0, ..valid },
        InputCaretRect { y: -1.0, ..valid },
        InputCaretRect {
            width: 0.0,
            ..valid
        },
        InputCaretRect {
            height: 0.0,
            ..valid
        },
        InputCaretRect {
            width: -1.0,
            ..valid
        },
        InputCaretRect {
            height: -1.0,
            ..valid
        },
        InputCaretRect {
            x: f32::NAN,
            ..valid
        },
        InputCaretRect {
            y: f32::NAN,
            ..valid
        },
        InputCaretRect {
            width: f32::NAN,
            ..valid
        },
        InputCaretRect {
            height: f32::INFINITY,
            ..valid
        },
        InputCaretRect {
            x: f32::MAX,
            ..valid
        },
        InputCaretRect {
            width: 0.4,
            ..valid
        },
    ];
    for caret in bad {
        assert!(
            matches!(
                input_caret_pixels(caret),
                Err(DynamicLayoutError::InvalidInput(_))
            ),
            "expected InvalidInput for {caret:?}"
        );
    }
}
