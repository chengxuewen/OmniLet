use std::path::PathBuf;

use omnilet_displaylist::{Color, NodeRole, Op};
use omnilet_hmi_render::dynamic::{
    Dimension, DynamicLayoutError, DynamicNode, DynamicStyle, FlexDirection, RenderedNode,
    ViewportSize, damage_rects, layout_dynamic, parse_dynamic_tree,
};
use omnilet_hmi_render::renderer::rasterize;
use omnilet_render::DamageRect;

fn style(
    width: u32,
    height: u32,
    flex_direction: FlexDirection,
    padding: u32,
    gap: u32,
) -> DynamicStyle {
    DynamicStyle {
        width: Dimension::Px(width),
        height: Dimension::Px(height),
        flex_direction,
        flex_grow: 0,
        hidden: false,
        radius: 0,
        padding,
        gap,
        fill: None,
        stroke: None,
        stroke_width: None,
        text_color: None,
        font_size: None,
        line_height_milli: None,
        letter_spacing_milli: None,
        font_weight: None,
    }
}

fn sample_tree() -> DynamicNode {
    let mut root_style = style(100, 60, FlexDirection::Column, 4, 2);
    root_style.fill = Some("#f0f0f0".into());
    let mut text_style = style(92, 20, FlexDirection::Column, 0, 0);
    text_style.text_color = Some("#112233".into());
    text_style.font_size = Some(14);
    let mut row_style = style(92, 26, FlexDirection::Row, 2, 2);
    row_style.fill = Some("#e0e0e0".into());
    let mut red_style = style(20, 22, FlexDirection::Row, 0, 0);
    red_style.fill = Some("#ff0000".into());
    let mut button_style = style(30, 22, FlexDirection::Row, 0, 0);
    button_style.fill = Some("#0000ff".into());
    button_style.stroke = Some("#ffffff".into());
    button_style.stroke_width = Some(1);
    button_style.text_color = Some("#ffffff".into());
    button_style.font_size = Some(12);
    DynamicNode {
        canvas: None,
        pointer: None,
        uid: "1".into(),
        role: NodeRole::Box,
        style: root_style,
        text: None,
        tap: None,
        input: None,
        children: vec![
            DynamicNode {
                canvas: None,
                pointer: None,
                uid: "2".into(),
                role: NodeRole::Text,
                style: text_style,
                text: Some("Hello".into()),
                tap: None,
                input: None,
                children: vec![],
            },
            DynamicNode {
                canvas: None,
                pointer: None,
                uid: "3".into(),
                role: NodeRole::Box,
                style: row_style,
                text: None,
                tap: None,
                input: None,
                children: vec![
                    DynamicNode {
                        canvas: None,
                        pointer: None,
                        uid: "4".into(),
                        role: NodeRole::Box,
                        style: red_style,
                        text: None,
                        tap: None,
                        input: None,
                        children: vec![],
                    },
                    DynamicNode {
                        canvas: None,
                        pointer: None,
                        uid: "5".into(),
                        role: NodeRole::Button,
                        style: button_style,
                        text: Some("OK".into()),
                        tap: Some("ok".into()),
                        input: None,
                        children: vec![],
                    },
                ],
            },
        ],
    }
}

#[test]
fn row_column_tree_matches_literal_integer_geometry_and_v3_ops() {
    let frame = layout_dynamic(&sample_tree(), ViewportSize { width: 100, height: 60 }).expect("layout");
    assert_eq!(frame.list.width, 100);
    assert_eq!(frame.list.height, 60);
    let uids: Vec<&str> = frame.nodes.iter().map(|n| n.uid.as_str()).collect();
    assert_eq!(uids, vec!["1", "2", "3", "4", "5"]);
    for (index, hit) in frame.hits.iter().enumerate() {
        assert_eq!(hit.id, index as u32 + 1);
        assert_eq!(frame.nodes[index].uid, uids[index]);
    }
    assert_eq!(
        frame.nodes[0].rect,
        DamageRect { x: 0, y: 0, width: 100, height: 60 }
    );
    assert_eq!(
        frame.nodes[1].rect,
        DamageRect { x: 4, y: 4, width: 92, height: 20 }
    );
    assert_eq!(
        frame.nodes[2].rect,
        DamageRect { x: 4, y: 26, width: 92, height: 26 }
    );
    assert_eq!(
        frame.nodes[3].rect,
        DamageRect { x: 6, y: 28, width: 20, height: 22 }
    );
    assert_eq!(
        frame.nodes[4].rect,
        DamageRect { x: 28, y: 28, width: 30, height: 22 }
    );
    assert_eq!(
        frame.list.ops[0],
        Op::Clear { color: Color { r: 255, g: 255, b: 255, a: 255 } }
    );
    assert!(matches!(
        frame.list.ops[1],
        Op::PushNode { id: 1, role: NodeRole::Box }
    ));
    assert!(frame.list.ops.iter().any(|op| matches!(
        op,
        Op::DrawTextV3 { font, text, font_size, .. }
            if font == "default" && text == "Hello" && *font_size == 14.0
    )));
    assert!(frame.list.ops.iter().any(|op| matches!(
        op,
        Op::DrawTextV3 { font, text, font_size, .. }
            if font == "default" && text == "OK" && *font_size == 12.0
    )));
    assert!(frame.list.ops.iter().any(|op| matches!(
        op,
        Op::StrokeRect { rect, width, .. }
            if rect.x == 28.0 && rect.y == 28.0 && *width == 1.0
    )));
    assert_eq!(frame.list.ops.last(), Some(&Op::PopNode));
}

#[test]
fn conditional_and_list_trees_are_deterministic_with_stable_uids() {
    let with_panel = parse_dynamic_tree(
        &serde_json::json!({
            "uid": "1",
            "role": "box",
            "style": { "width": 80, "height": 40, "flexDirection": "column", "padding": 0, "gap": 0 },
            "children": [{
                "uid": "2",
                "role": "text",
                "style": { "width": 80, "height": 20, "flexDirection": "column", "padding": 0, "gap": 0 },
                "text": "panel",
                "children": []
            }, {
                "uid": "3/a",
                "role": "text",
                "style": { "width": 80, "height": 20, "flexDirection": "column", "padding": 0, "gap": 0 },
                "text": "first",
                "children": []
            }]
        })
        .to_string(),
    )
    .expect("parse tree");
    let hidden_panel = parse_dynamic_tree(
        &serde_json::json!({
            "uid": "1",
            "role": "box",
            "style": { "width": 80, "height": 40, "flexDirection": "column", "padding": 0, "gap": 0 },
            "children": [{
                "uid": "3/a",
                "role": "text",
                "style": { "width": 80, "height": 20, "flexDirection": "column", "padding": 0, "gap": 0 },
                "text": "first",
                "children": []
            }]
        })
        .to_string(),
    )
    .expect("parse tree");
    let a = layout_dynamic(&with_panel, ViewportSize { width: 80, height: 40 }).expect("layout");
    let b = layout_dynamic(&with_panel, ViewportSize { width: 80, height: 40 }).expect("layout");
    assert_eq!(a, b);
    assert_eq!(
        a.nodes.iter().map(|n| n.uid.as_str()).collect::<Vec<_>>(),
        vec!["1", "2", "3/a"]
    );
    let hidden = layout_dynamic(&hidden_panel, ViewportSize { width: 80, height: 40 }).expect("layout");
    assert_eq!(
        hidden.nodes.iter().map(|n| n.uid.as_str()).collect::<Vec<_>>(),
        vec!["1", "3/a"]
    );
    assert_eq!(hidden.nodes[1].rect.y, 0);
}

#[test]
fn invalid_trees_styles_fonts_roles_and_uids_fail_closed() {
    let base = |mutate: &dyn Fn(&mut serde_json::Value)| -> String {
        let mut value = serde_json::json!({
            "uid": "1",
            "role": "box",
            "style": { "width": 80, "height": 40, "flexDirection": "column", "padding": 0, "gap": 0 },
            "children": []
        });
        mutate(&mut value);
        value.to_string()
    };
    assert!(matches!(
        parse_dynamic_tree(&base(&|v| v["style"]["width"] = serde_json::json!(40.5))),
        Err(DynamicLayoutError::InvalidTree(_))
    ));
    assert!(matches!(
        parse_dynamic_tree(&base(&|v| v["style"]["width"] = serde_json::json!(-4))),
        Err(DynamicLayoutError::InvalidTree(_))
    ));
    assert!(matches!(
        parse_dynamic_tree(&base(&|v| v["style"]["height"] = serde_json::json!("NaN"))),
        Err(DynamicLayoutError::InvalidTree(_))
    ));
    assert!(matches!(
        parse_dynamic_tree(&base(&|v| v["role"] = serde_json::json!("image"))),
        Err(DynamicLayoutError::UnknownRole(_))
    ));
    assert!(matches!(
        parse_dynamic_tree(&base(&|v| v["style"]["width"] = serde_json::json!(0))),
        Err(DynamicLayoutError::InvalidStyle(_))
    ));
    assert!(matches!(
        parse_dynamic_tree(&base(&|v| {
            v["style"]["fill"] = serde_json::json!("#FF0000");
        })),
        Err(DynamicLayoutError::InvalidStyle(_))
    ));
    assert!(matches!(
        parse_dynamic_tree(&base(&|v| {
            v["style"]["stroke"] = serde_json::json!("#000000");
        })),
        Err(DynamicLayoutError::InvalidStyle(_))
    ));
    assert!(matches!(
        parse_dynamic_tree(&base(&|v| {
            v["style"]["stroke"] = serde_json::json!("#000000");
            v["style"]["strokeWidth"] = serde_json::json!(41);
        })),
        Err(DynamicLayoutError::InvalidStyle(_))
    ));
    assert!(matches!(
        parse_dynamic_tree(&base(&|v| {
            v["style"]["fontSize"] = serde_json::json!(129);
        })),
        Err(DynamicLayoutError::InvalidStyle(_))
    ));
    assert!(matches!(
        parse_dynamic_tree(&base(&|v| {
            v["text"] = serde_json::json!("");
        })),
        Err(DynamicLayoutError::InvalidText(_))
    ));
    assert!(matches!(
        parse_dynamic_tree(&base(&|v| {
            v["children"] = serde_json::json!([{
                "uid": "1",
                "role": "box",
                "style": { "width": 10, "height": 10, "flexDirection": "row", "padding": 0, "gap": 0 },
                "children": []
            }]);
        })),
        Err(DynamicLayoutError::DuplicateUid(_))
    ));

    let mut zero = sample_tree();
    zero.style.width = Dimension::Px(0);
    assert!(matches!(
        layout_dynamic(&zero, ViewportSize { width: 100, height: 60 }),
        Err(DynamicLayoutError::InvalidStyle(_))
    ));
    let mut duplicate = sample_tree();
    duplicate.children[0].uid = "1".into();
    assert!(matches!(
        layout_dynamic(&duplicate, ViewportSize { width: 100, height: 60 }),
        Err(DynamicLayoutError::DuplicateUid(_))
    ));
    let mut overflow = sample_tree();
    overflow.children[0].style.height = Dimension::Px(55);
    assert_eq!(
        layout_dynamic(&overflow, ViewportSize { width: 100, height: 60 }),
        Err(DynamicLayoutError::LayoutOverflow)
    );
    assert_eq!(
        layout_dynamic(&sample_tree(), ViewportSize { width: 0, height: 60 }),
        Err(DynamicLayoutError::InvalidViewport)
    );
}

#[test]
fn damage_rects_cover_changed_added_removed_and_merge_deterministically() {
    let node = |uid: &str, rect: DamageRect| RenderedNode { uid: uid.into(), rect };
    let r = |x: i32, y: i32, width: u32, height: u32| DamageRect { x, y, width, height };

    let prev = vec![node("a", r(0, 0, 10, 10)), node("b", r(20, 20, 10, 10))];
    let next = vec![node("a", r(5, 5, 10, 10)), node("b", r(20, 20, 10, 10))];
    assert_eq!(damage_rects(&prev, &next, 100, 100), vec![r(0, 0, 15, 15)]);

    let unchanged = vec![node("a", r(0, 0, 10, 10))];
    assert!(damage_rects(&unchanged, &unchanged, 100, 100).is_empty());

    let prev_a = vec![node("a", r(0, 0, 10, 10))];
    let added = vec![node("new", r(30, 30, 5, 5)), node("a", r(0, 0, 10, 10))];
    assert_eq!(damage_rects(&prev_a, &added, 100, 100), vec![r(30, 30, 5, 5)]);

    let removed = vec![node("a", r(0, 0, 10, 10))];
    assert_eq!(damage_rects(&prev, &removed, 100, 100), vec![r(20, 20, 10, 10)]);

    let merged = vec![
        node("far", r(30, 0, 5, 5)),
        node("touch2", r(10, 0, 10, 10)),
        node("touch1", r(0, 0, 10, 10)),
    ];
    assert_eq!(
        damage_rects(&[], &merged, 100, 100),
        vec![r(0, 0, 20, 10), r(30, 0, 5, 5)]
    );

    let clamped = vec![
        node("neg", r(-5, -5, 10, 10)),
        node("edge", r(95, 95, 10, 10)),
        node("outside", r(100, 0, 10, 10)),
        node("zerowidth", r(0, 50, 0, 10)),
    ];
    assert_eq!(
        damage_rects(&[], &clamped, 100, 100),
        vec![r(0, 0, 5, 5), r(95, 95, 5, 5)]
    );
}

#[test]
fn dynamic_frame_golden_png_matches_rasterize_and_repeats() {
    let frame = layout_dynamic(&sample_tree(), ViewportSize { width: 100, height: 60 }).expect("layout");
    let raster = rasterize(&frame.list).expect("rasterize");
    assert_eq!(raster.width, 100);
    assert_eq!(raster.height, 60);
    assert_eq!(raster.png, rasterize(&frame.list).expect("repeat raster").png);
    #[cfg(target_os = "macos")]
    let golden_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/d5-dynamic-frame-macos.png");
    #[cfg(not(target_os = "macos"))]
    let golden_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/d5-dynamic-frame.png");
    if std::env::var("OMNILET_RECORD_D5_GOLDEN").ok().as_deref() == Some("1") {
        std::fs::write(&golden_path, &raster.png).expect("record d5 golden");
    }
    let golden = std::fs::read(&golden_path).expect("d5 golden present");
    assert_eq!(raster.png, golden);
}

#[test]
fn dynamic_padded_button_text_rect_insets_by_padding() {
    let mut button_style = style(148, 44, FlexDirection::Row, 10, 0);
    button_style.fill = Some("#374151".into());
    button_style.text_color = Some("#ffffff".into());
    button_style.font_size = Some(14);
    let root = DynamicNode {
        canvas: None,
        pointer: None,
        uid: "1".into(),
        role: NodeRole::Box,
        style: style(200, 80, FlexDirection::Column, 0, 0),
        text: None,
        tap: None,
        input: None,
        children: vec![DynamicNode {
            canvas: None,
            pointer: None,
            uid: "2".into(),
            role: NodeRole::Button,
            style: button_style,
            text: Some("Layout".into()),
            tap: Some("selectLayout".into()),
            input: None,
            children: vec![],
        }],
    };
    let frame = layout_dynamic(&root, ViewportSize { width: 200, height: 80 }).expect("layout");
    let text_rect = frame
        .list
        .ops
        .iter()
        .find_map(|op| match op {
            Op::DrawTextV3 { rect, .. } => Some(*rect),
            _ => None,
        })
        .expect("draw text op");
    assert_eq!(
        (text_rect.x, text_rect.y, text_rect.width, text_rect.height),
        (10.0, 10.0, 128.0, 24.0)
    );
}

#[test]
fn percent_and_flex_fill_resolve_against_viewport_and_parent() {
    let tree = parse_dynamic_tree(
        r#"{
            "uid": "root",
            "role": "box",
            "style": {
                "width": "100%", "height": "100%", "flexDirection": "row",
                "padding": 0, "gap": 0, "display": "flex"
            },
            "children": [
                {
                    "uid": "half", "role": "box",
                    "style": {
                        "width": "50%", "height": "100%", "flexDirection": "row",
                        "padding": 0, "gap": 0
                    },
                    "children": []
                },
                {
                    "uid": "fill", "role": "box",
                    "style": {
                        "width": "100%", "height": "100%", "flexDirection": "row",
                        "flexGrow": 1, "padding": 0, "gap": 0
                    },
                    "children": []
                },
                {
                    "uid": "hidden", "role": "box",
                    "style": {
                        "width": 100, "height": 100, "flexDirection": "row",
                        "padding": 0, "gap": 0, "display": "none"
                    },
                    "children": []
                }
            ]
        }"#,
    )
    .expect("responsive tree");
    let frame = layout_dynamic(&tree, ViewportSize { width: 200, height: 100 }).expect("layout");
    assert_eq!(frame.nodes.len(), 3);
    assert_eq!(frame.nodes[0].rect, DamageRect { x: 0, y: 0, width: 200, height: 100 });
    assert_eq!(frame.nodes[1].rect, DamageRect { x: 0, y: 0, width: 100, height: 100 });
    assert_eq!(frame.nodes[2].rect, DamageRect { x: 100, y: 0, width: 100, height: 100 });
}

#[test]
fn radius_emits_round_rect_ops_and_clamps_to_half_min_dimension() {
    let tree = parse_dynamic_tree(
        r##"{
            "uid": "root",
            "role": "box",
            "style": {
                "width": 100, "height": 40, "flexDirection": "row",
                "padding": 0, "gap": 0, "radius": 8, "fill": "#2563eb",
                "stroke": "#112233", "strokeWidth": 1
            },
            "children": []
        }"##,
    )
    .expect("round rect tree");
    let frame = layout_dynamic(&tree, ViewportSize { width: 100, height: 40 }).expect("layout");
    assert!(frame.list.ops.iter().any(|op| matches!(op, Op::FillRoundRect { radius, .. } if *radius == 8.0)));
    assert!(frame.list.ops.iter().any(|op| matches!(op, Op::StrokeRoundRect { radius, .. } if *radius == 8.0)));

    let mut clamped = tree.clone();
    clamped.style.radius = 999;
    let frame = layout_dynamic(&clamped, ViewportSize { width: 100, height: 40 }).expect("layout");
    assert!(frame.list.ops.iter().any(|op| matches!(op, Op::FillRoundRect { radius, .. } if *radius == 20.0)));
}

#[test]
fn explicit_text_metrics_emit_draw_text_v4_while_default_stays_v3() {
    let root_style = style(80, 60, FlexDirection::Column, 0, 0);
    let mut root = DynamicNode {
        canvas: None,
        pointer: None,
        uid: "1".into(),
        role: NodeRole::Box,
        style: root_style,
        text: None,
        tap: None,
        input: None,
        children: vec![],
    };
    let mut text_style = style(80, 24, FlexDirection::Column, 0, 0);
    text_style.text_color = Some("#112233".into());
    text_style.font_size = Some(16);
    text_style.line_height_milli = Some(24000);
    text_style.letter_spacing_milli = Some(-500);
    text_style.font_weight = Some(700);
    root.children.push(DynamicNode {
        canvas: None,
        pointer: None,
        uid: "2".into(),
        role: NodeRole::Text,
        style: text_style,
        text: Some("Hi".into()),
        tap: None,
        input: None,
        children: vec![],
    });
    let viewport = ViewportSize { width: 80, height: 60 };
    let frame = layout_dynamic(&root, viewport).expect("v4 layout");
    let text_ops: Vec<_> = frame
        .list
        .ops
        .iter()
        .filter(|op| matches!(op, Op::DrawTextV3 { .. } | Op::DrawTextV4 { .. }))
        .collect();
    assert_eq!(text_ops.len(), 1);
    assert!(matches!(
        text_ops[0],
        Op::DrawTextV4 { line_height_milli: 24000, letter_spacing_milli: -500, font_size, .. } if *font_size == 16.0
    ));

    let partial = sample_tree();
    let default_frame = layout_dynamic(&partial, viewport).expect("v3 default");
    assert!(default_frame.list.ops.iter().any(|op| matches!(op, Op::DrawTextV3 { .. })));
    assert!(!default_frame.list.ops.iter().any(|op| matches!(op, Op::DrawTextV4 { .. })));
}
