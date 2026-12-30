use omnilet_displaylist::{Color, NodeRole, Op, Rect};
use omnilet_hmi_render::dynamic::{
    Dimension, DynamicLayoutError, DynamicNode, DynamicStyle, FlexDirection, InputRenderState, RenderedNode,
    ViewportSize, input_damage_rects, layout_dynamic, layout_dynamic_with_input,
    parse_dynamic_tree,
};
use omnilet_hmi_render::font::{FontRegistry, shape_text};
use omnilet_hmi_render::renderer::{
    rasterize_damage_pixels_with_fonts, rasterize_pixels_with_fonts, rasterize_with_fonts,
};
use omnilet_render::DamageRect;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn tree_json() -> Value {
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

fn state(focused: Option<&str>, cursor: usize, preedit: Option<&str>) -> InputRenderState {
    InputRenderState {
        focused_uid: focused.map(str::to_string),
        cursor,
        preedit: preedit.map(str::to_string),
        selection: None,
    }
}

fn parse(value: &Value) -> Result<DynamicNode, DynamicLayoutError> {
    parse_dynamic_tree(&value.to_string())
}

fn check_or_record(path: &Path, bytes: &[u8], record: bool) -> Result<(), String> {
    if record {
        std::fs::write(path, bytes).map_err(|err| format!("write golden failed: {err}"))
    } else {
        let stored = std::fs::read(path).map_err(|err| format!("read golden failed: {err}"))?;
        if stored != bytes {
            return Err("golden mismatch".into());
        }
        Ok(())
    }
}

#[test]
fn parses_valid_input_nodes_and_rejects_invalid_metadata() {
    let tree = parse(&tree_json()).expect("valid input tree");
    let input = tree.children[0].input.as_ref().expect("input metadata");
    assert_eq!(input.value, "ab\u{4f60}");
    assert_eq!(input.placeholder.as_deref(), Some("Type"));
    assert_eq!(input.input, "onInput");
    assert_eq!(input.confirm.as_deref(), Some("onConfirm"));
    assert_eq!(input.focus.as_deref(), Some("onFocus"));
    assert_eq!(input.blur.as_deref(), Some("onBlur"));
    assert_eq!(tree.children[0].role, NodeRole::Box);

    let mutate = |f: &dyn Fn(&mut Value)| -> Result<DynamicNode, DynamicLayoutError> {
        let mut value = tree_json();
        f(&mut value);
        parse(&value)
    };
    type ParseCase = (&'static str, Box<dyn Fn(&mut Value)>);
    let cases: Vec<ParseCase> = vec![
        (
            "missing input object",
            Box::new(|v| {
                v["children"][0].as_object_mut().unwrap().remove("input");
            }),
        ),
        (
            "input on box",
            Box::new(|v| {
                let input = v["children"][0]["input"].take();
                v["children"][0]["role"] = json!("box");
                v["children"][0]["text"] = json!("x");
                v["children"][0]["input"] = input;
            }),
        ),
        (
            "input not object",
            Box::new(|v| {
                v["children"][0]["input"] = json!("bad");
            }),
        ),
        (
            "unknown input field",
            Box::new(|v| {
                v["children"][0]["input"]["extra"] = json!(1);
            }),
        ),
        (
            "missing handler",
            Box::new(|v| {
                v["children"][0]["input"]
                    .as_object_mut()
                    .unwrap()
                    .remove("input");
            }),
        ),
        (
            "empty handler",
            Box::new(|v| {
                v["children"][0]["input"]["input"] = json!("");
            }),
        ),
        (
            "malformed handler",
            Box::new(|v| {
                v["children"][0]["input"]["input"] = json!("on input");
            }),
        ),
        (
            "malformed optional handler",
            Box::new(|v| {
                v["children"][0]["input"]["confirm"] = json!("a-b");
            }),
        ),
        (
            "value over 1024 bytes",
            Box::new(|v| {
                v["children"][0]["input"]["value"] = json!("a".repeat(1025));
            }),
        ),
        (
            "value NUL",
            Box::new(|v| {
                v["children"][0]["input"]["value"] = json!("a\u{0}b");
            }),
        ),
        (
            "empty placeholder",
            Box::new(|v| {
                v["children"][0]["input"]["placeholder"] = json!("");
            }),
        ),
        (
            "placeholder over 1024 bytes",
            Box::new(|v| {
                v["children"][0]["input"]["placeholder"] = json!("a".repeat(1025));
            }),
        ),
        (
            "placeholder NUL",
            Box::new(|v| {
                v["children"][0]["input"]["placeholder"] = json!("a\u{0}b");
            }),
        ),
        (
            "non-empty children",
            Box::new(|v| {
                v["children"][0]["children"] = json!([{
                    "uid": "9",
                    "role": "box",
                    "style": { "width": 10, "height": 10, "flexDirection": "row", "padding": 0, "gap": 0 },
                    "children": []
                }]);
            }),
        ),
        (
            "text on input",
            Box::new(|v| {
                v["children"][0]["text"] = json!("bad");
            }),
        ),
        (
            "tap on input",
            Box::new(|v| {
                v["children"][0]["tap"] = json!("onTap");
            }),
        ),
    ];
    for (name, apply) in cases {
        let result = mutate(&*apply);
        assert!(
            matches!(result, Err(DynamicLayoutError::InvalidInput(_))),
            "case {name} should fail with InvalidInput, got {result:?}"
        );
    }
}

#[test]
fn layout_emits_only_v3_ops_with_exact_ascii_and_cjk_geometry() {
    let tree = parse(&tree_json()).expect("tree");
    let fonts = FontRegistry::new();
    let focused = state(Some("2"), 2, Some("ni"));
    let frame =
        layout_dynamic_with_input(&tree, viewport(), Some(&focused), Some(&fonts)).expect("layout");
    assert_eq!(
        frame
            .nodes
            .iter()
            .map(|n| n.uid.as_str())
            .collect::<Vec<_>>(),
        vec!["1", "2", "3"]
    );
    assert_eq!(
        frame.nodes[1].rect,
        DamageRect {
            x: 8,
            y: 8,
            width: 184,
            height: 40
        }
    );
    assert_eq!(
        frame.nodes[2].rect,
        DamageRect {
            x: 8,
            y: 52,
            width: 184,
            height: 40
        }
    );
    for op in &frame.list.ops {
        assert!(
            matches!(
                op,
                Op::Clear { .. }
                    | Op::FillRect { .. }
                    | Op::StrokeRect { .. }
                    | Op::PushClip { .. }
                    | Op::PopClip
                    | Op::PushNode { .. }
                    | Op::DrawTextV3 { .. }
                    | Op::PopNode
            ),
            "unexpected op {op:?}"
        );
    }
    let inner = Rect {
        x: 16.0,
        y: 16.0,
        width: 168.0,
        height: 24.0,
    };
    let prefix_w = shape_text(&fonts, "default", "ab", 16.0, f32::INFINITY)
        .expect("shape ab")
        .width;
    let preedit_w = shape_text(&fonts, "default", "ni", 16.0, f32::INFINITY)
        .expect("shape ni")
        .width;
    let close = |a: f32, b: f32| assert!((a - b).abs() < 1e-4, "{a} vs {b}");
    let i2 = frame
        .list
        .ops
        .iter()
        .position(|op| {
            matches!(
                op,
                Op::PushNode {
                    id: 2,
                    role: NodeRole::Box
                }
            )
        })
        .expect("input push node");
    assert!(matches!(frame.list.ops[i2 + 1], Op::FillRect { .. }));
    assert!(matches!(frame.list.ops[i2 + 2], Op::StrokeRect { .. }));
    match frame.list.ops[i2 + 3] {
        Op::PushClip { rect } => assert_eq!(rect, inner),
        ref other => panic!("expected PushClip, got {other:?}"),
    }
    match &frame.list.ops[i2 + 4] {
        Op::DrawTextV3 {
            rect,
            color,
            font_size,
            font,
            text,
        } => {
            assert_eq!(*text, "ab");
            assert_eq!(*font, "default");
            assert_eq!(*font_size, 16.0);
            assert_eq!(
                *color,
                Color {
                    r: 0x11,
                    g: 0x22,
                    b: 0x33,
                    a: 255
                }
            );
            assert_eq!(*rect, inner);
        }
        other => panic!("expected prefix text, got {other:?}"),
    }
    match &frame.list.ops[i2 + 5] {
        Op::DrawTextV3 { rect, text, .. } => {
            assert_eq!(*text, "ni");
            close(rect.x, inner.x + prefix_w);
            close(rect.width, inner.width - prefix_w);
        }
        other => panic!("expected preedit text, got {other:?}"),
    }
    match &frame.list.ops[i2 + 6] {
        Op::DrawTextV3 { rect, text, .. } => {
            assert_eq!(*text, "\u{4f60}");
            close(rect.x, inner.x + prefix_w + preedit_w);
            close(rect.width, inner.width - prefix_w - preedit_w);
        }
        other => panic!("expected suffix text, got {other:?}"),
    }
    match frame.list.ops[i2 + 7] {
        Op::FillRect { rect, color } => {
            close(rect.x, inner.x + prefix_w);
            close(rect.y, inner.y + inner.height - 1.0);
            close(rect.width, preedit_w);
            assert_eq!(rect.height, 1.0);
            assert_eq!(
                color,
                Color {
                    r: 0x11,
                    g: 0x22,
                    b: 0x33,
                    a: 255
                }
            );
        }
        ref other => panic!("expected underline, got {other:?}"),
    }
    match frame.list.ops[i2 + 8] {
        Op::FillRect { rect, color } => {
            close(rect.x, inner.x + prefix_w + preedit_w);
            assert_eq!(rect.y, inner.y);
            assert_eq!(rect.width, 1.0);
            assert_eq!(rect.height, inner.height);
            assert_eq!(
                color,
                Color {
                    r: 0x11,
                    g: 0x22,
                    b: 0x33,
                    a: 255
                }
            );
        }
        ref other => panic!("expected caret, got {other:?}"),
    }
    assert!(matches!(frame.list.ops[i2 + 9], Op::PopClip));
    let i3 = frame
        .list
        .ops
        .iter()
        .position(|op| {
            matches!(
                op,
                Op::PushNode {
                    id: 3,
                    role: NodeRole::Box
                }
            )
        })
        .expect("second input");
    match &frame.list.ops[i3 + 4] {
        Op::DrawTextV3 {
            rect, color, text, ..
        } => {
            assert_eq!(*text, "Name");
            assert_eq!(
                *color,
                Color {
                    r: 0x88,
                    g: 0x88,
                    b: 0x88,
                    a: 255
                }
            );
            assert_eq!(
                *rect,
                Rect {
                    x: 16.0,
                    y: 60.0,
                    width: 168.0,
                    height: 24.0
                }
            );
        }
        other => panic!("expected placeholder, got {other:?}"),
    }
    assert_eq!(
        layout_dynamic(&tree, viewport()).expect("plain"),
        layout_dynamic_with_input(&tree, viewport(), None, None).expect("none")
    );
}

#[test]
fn focused_edges_skip_empty_segments_and_show_placeholder_without_preedit() {
    let tree = parse(&tree_json()).expect("tree");
    let fonts = FontRegistry::new();
    let start = state(Some("2"), 0, None);
    let frame =
        layout_dynamic_with_input(&tree, viewport(), Some(&start), Some(&fonts)).expect("start");
    let texts: Vec<&str> = frame
        .list
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::DrawTextV3 { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(!texts.contains(&""), "empty DrawTextV3 emitted: {texts:?}");
    assert_eq!(texts, vec!["ab\u{4f60}", "Name"]);
    let caret = frame
        .list
        .ops
        .iter()
        .find_map(|op| match op {
            Op::FillRect { rect, .. } if rect.width == 1.0 && rect.height == 24.0 => Some(*rect),
            _ => None,
        })
        .expect("caret");
    assert_eq!(caret.x, 16.0);
    assert_eq!(caret.y, 16.0);

    let end = state(Some("2"), 5, None);
    let frame_end =
        layout_dynamic_with_input(&tree, viewport(), Some(&end), Some(&fonts)).expect("end");
    let end_texts: Vec<&str> = frame_end
        .list
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::DrawTextV3 { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(
        !end_texts.contains(&""),
        "empty DrawTextV3 emitted: {end_texts:?}"
    );
    assert_eq!(end_texts, vec!["ab\u{4f60}", "Name"]);
    let end_prefix = shape_text(&fonts, "default", "ab\u{4f60}", 16.0, f32::INFINITY)
        .expect("shape")
        .width;
    let end_caret = frame_end
        .list
        .ops
        .iter()
        .find_map(|op| match op {
            Op::FillRect { rect, .. } if rect.width == 1.0 && rect.height == 24.0 => Some(*rect),
            _ => None,
        })
        .expect("caret");
    assert!((end_caret.x - (16.0 + end_prefix)).abs() < 1e-4);

    let mut empty_tree = tree_json();
    empty_tree["children"][0]["input"]["value"] = json!("");
    let empty = parse(&empty_tree).expect("empty value tree");
    let focused_empty = state(Some("2"), 0, None);
    let frame_empty =
        layout_dynamic_with_input(&empty, viewport(), Some(&focused_empty), Some(&fonts))
            .expect("empty focused");
    let colors: Vec<(&str, Color)> = frame_empty
        .list
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::DrawTextV3 { text, color, .. } => Some((text.as_str(), *color)),
            _ => None,
        })
        .collect();
    assert_eq!(
        colors,
        vec![
            (
                "Type",
                Color {
                    r: 0x88,
                    g: 0x88,
                    b: 0x88,
                    a: 255
                }
            ),
            (
                "Name",
                Color {
                    r: 0x88,
                    g: 0x88,
                    b: 0x88,
                    a: 255
                }
            ),
        ]
    );
    let composing = state(Some("2"), 0, Some("ni"));
    let frame_preedit =
        layout_dynamic_with_input(&empty, viewport(), Some(&composing), Some(&fonts))
            .expect("empty composing");
    let preedit_texts: Vec<&str> = frame_preedit
        .list
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::DrawTextV3 { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(preedit_texts, vec!["ni", "Name"]);
}

#[test]
fn layout_fails_closed_on_invalid_render_state_and_padding() {
    let tree = parse(&tree_json()).expect("tree");
    let fonts = FontRegistry::new();
    let focused = state(Some("2"), 2, None);
    assert!(matches!(
        layout_dynamic_with_input(&tree, viewport(), Some(&focused), None),
        Err(DynamicLayoutError::InvalidInput(_))
    ));
    assert!(matches!(
        layout_dynamic_with_input(
            &tree,
            viewport(),
            Some(&focused),
            Some(&FontRegistry::empty())
        ),
        Err(DynamicLayoutError::InvalidInput(_))
    ));
    for bad_cursor in [3usize, 6usize] {
        let bad = state(Some("2"), bad_cursor, None);
        assert!(matches!(
            layout_dynamic_with_input(&tree, viewport(), Some(&bad), Some(&fonts)),
            Err(DynamicLayoutError::InvalidInput(_))
        ));
    }
    let missing = state(Some("99"), 0, None);
    assert!(matches!(
        layout_dynamic_with_input(&tree, viewport(), Some(&missing), Some(&fonts)),
        Err(DynamicLayoutError::InvalidInput(_))
    ));
    let non_input = state(Some("1"), 0, None);
    assert!(matches!(
        layout_dynamic_with_input(&tree, viewport(), Some(&non_input), Some(&fonts)),
        Err(DynamicLayoutError::InvalidInput(_))
    ));
    for preedit in [Some("a".repeat(257)), Some("a\u{0}b".into())] {
        let bad = InputRenderState {
            focused_uid: Some("2".into()),
            cursor: 0,
            preedit,
            selection: None,
        };
        assert!(matches!(
            layout_dynamic_with_input(&tree, viewport(), Some(&bad), Some(&fonts)),
            Err(DynamicLayoutError::InvalidInput(_))
        ));
    }
    let mut tight = tree_json();
    tight["children"][0]["style"]["width"] = json!(16);
    match parse(&tight) {
        Ok(tight_tree) => assert!(matches!(
            layout_dynamic(&tight_tree, viewport()),
            Err(DynamicLayoutError::InvalidInput(_))
        )),
        Err(err) => assert!(matches!(err, DynamicLayoutError::InvalidInput(_))),
    }
    let mut programmatic = parse(&tree_json()).expect("tree");
    programmatic.children[0].input.as_mut().unwrap().value = "x".into();
    assert!(layout_dynamic(&programmatic, viewport()).is_ok());
    programmatic.children[0]
        .input
        .as_mut()
        .unwrap()
        .input
        .clear();
    assert!(matches!(
        layout_dynamic(&programmatic, viewport()),
        Err(DynamicLayoutError::InvalidInput(_))
    ));
    let mut sample = DynamicNode {
        canvas: None,
        pointer: None,
        uid: "1".into(),
        role: NodeRole::Box,
        style: DynamicStyle {
            width: Dimension::Px(50),
            height: Dimension::Px(20),
            flex_direction: FlexDirection::Column,
            flex_grow: 0,
            hidden: false,
            radius: 0,
            padding: 0,
            gap: 0,
            fill: None,
            stroke: None,
            stroke_width: None,
            text_color: None,
            font_size: None,
            line_height_milli: None,
            letter_spacing_milli: None,
            font_weight: None,
        },
        text: None,
        tap: None,
        input: None,
        children: vec![],
    };
    sample.input = Some(omnilet_hmi_render::dynamic::DynamicInput {
        value: "ok".into(),
        placeholder: None,
        input: "onInput".into(),
        confirm: None,
        focus: None,
        blur: None,
    });
    assert!(layout_dynamic(&sample, viewport()).is_ok());
}

#[test]
fn input_damage_rects_cover_focus_cursor_preedit_and_clamp() {
    let tree = parse(&tree_json()).expect("tree");
    let fonts = FontRegistry::new();
    let prev_state = state(Some("2"), 0, None);
    let next_state = state(Some("2"), 2, Some("ni"));
    let prev = layout_dynamic_with_input(&tree, viewport(), Some(&prev_state), Some(&fonts))
        .expect("prev");
    let next = layout_dynamic_with_input(&tree, viewport(), Some(&next_state), Some(&fonts))
        .expect("next");
    assert!(
        input_damage_rects(
            Some(&prev_state),
            Some(&prev_state),
            &prev.nodes,
            &prev.nodes,
            viewport().width,
            viewport().height
        )
        .is_empty()
    );
    assert_eq!(
        input_damage_rects(
            Some(&prev_state),
            Some(&next_state),
            &prev.nodes,
            &next.nodes,
            viewport().width,
            viewport().height
        ),
        vec![DamageRect {
            x: 8,
            y: 8,
            width: 184,
            height: 40
        }]
    );
    let second = state(Some("3"), 0, None);
    assert_eq!(
        input_damage_rects(
            Some(&next_state),
            Some(&second),
            &next.nodes,
            &next.nodes,
            viewport().width,
            viewport().height
        ),
        vec![
            DamageRect {
                x: 8,
                y: 8,
                width: 184,
                height: 40
            },
            DamageRect {
                x: 8,
                y: 52,
                width: 184,
                height: 40
            },
        ]
    );
    let clamp_a = RenderedNode {
        uid: "a".into(),
        rect: DamageRect {
            x: -5,
            y: -5,
            width: 10,
            height: 10,
        },
    };
    let clamp_b = RenderedNode {
        uid: "b".into(),
        rect: DamageRect {
            x: 195,
            y: 115,
            width: 20,
            height: 20,
        },
    };
    let clamp_state_a = state(Some("a"), 0, None);
    let clamp_state_b = state(Some("b"), 0, None);
    assert_eq!(
        input_damage_rects(
            Some(&clamp_state_a),
            Some(&clamp_state_b),
            &[clamp_a],
            &[clamp_b],
            200,
            120
        ),
        vec![
            DamageRect {
                x: 0,
                y: 0,
                width: 5,
                height: 5
            },
            DamageRect {
                x: 195,
                y: 115,
                width: 5,
                height: 5
            },
        ]
    );
    let prev_pixels = rasterize_pixels_with_fonts(&prev.list, &fonts).expect("previous pixels");
    let damage = input_damage_rects(
        Some(&prev_state),
        Some(&next_state),
        &prev.nodes,
        &next.nodes,
        viewport().width,
        viewport().height,
    );
    let partial = rasterize_damage_pixels_with_fonts(&next.list, &fonts, &prev_pixels, &damage)
        .expect("partial pixels");
    let full = rasterize_pixels_with_fonts(&next.list, &fonts).expect("full pixels");
    assert_eq!(partial.rgba, full.rgba);
}

#[test]
fn golden_png_records_and_default_mode_is_read_only() {
    let tree = parse(&tree_json()).expect("tree");
    let fonts = FontRegistry::new();
    let focused = state(Some("2"), 2, Some("ni"));
    let frame =
        layout_dynamic_with_input(&tree, viewport(), Some(&focused), Some(&fonts)).expect("layout");
    let raster = rasterize_with_fonts(&frame.list, &fonts).expect("raster");
    #[cfg(target_os = "macos")]
    let golden = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/d7-input-macos.png");
    #[cfg(not(target_os = "macos"))]
    let golden = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/d7-input.png");
    let record = std::env::var("OMNILET_RECORD_D7_GOLDEN").ok().as_deref() == Some("1");
    check_or_record(&golden, &raster.png, record).expect("golden check");

    let temp = std::env::temp_dir().join(format!("omnilet-d7-readonly-{}.png", std::process::id()));
    let _ = std::fs::remove_file(&temp);
    assert!(check_or_record(&temp, b"new", false).is_err());
    assert!(!temp.exists());
    std::fs::write(&temp, b"stored").expect("seed temp");
    assert!(check_or_record(&temp, b"changed", false).is_err());
    assert_eq!(std::fs::read(&temp).expect("read temp"), b"stored");
    let _ = std::fs::remove_file(&temp);
}
