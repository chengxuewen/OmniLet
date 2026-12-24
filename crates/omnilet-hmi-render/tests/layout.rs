use omnilet_displaylist::{Color, Op, Rect};
use omnilet_hmi_render::layout::{
    Direction, HitRegion, LayoutError, LayoutNode, Size, layout_tree,
};

fn color(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}

fn leaf(id: Option<u32>, width: Option<f32>, height: Option<f32>, fill: Option<Color>) -> LayoutNode {
    LayoutNode {
        id,
        direction: Direction::Row,
        width,
        height,
        padding: 0.0,
        gap: 0.0,
        fill,
        stroke: None,
        children: vec![],
    }
}

fn fixture() -> LayoutNode {
    LayoutNode {
        id: None,
        direction: Direction::Column,
        width: Some(320.0),
        height: Some(240.0),
        padding: 8.0,
        gap: 8.0,
        fill: Some(color(240, 240, 240)),
        stroke: None,
        children: vec![
            LayoutNode {
                id: Some(1),
                direction: Direction::Row,
                width: Some(304.0),
                height: Some(40.0),
                padding: 0.0,
                gap: 0.0,
                fill: Some(color(255, 0, 0)),
                stroke: None,
                children: vec![],
            },
            LayoutNode {
                id: Some(2),
                direction: Direction::Row,
                width: Some(304.0),
                height: Some(40.0),
                padding: 0.0,
                gap: 4.0,
                fill: None,
                stroke: None,
                children: vec![
                    leaf(Some(3), Some(100.0), Some(40.0), Some(color(0, 255, 0))),
                    leaf(Some(4), Some(150.0), Some(40.0), Some(color(0, 0, 255))),
                ],
            },
        ],
    }
}

#[test]
fn column_row_fixture_matches_taffy_geometry_and_paint_order() {
    let out = layout_tree(&fixture(), Size { width: 320, height: 240 }, color(255, 255, 255)).unwrap();
    assert!(matches!(out.display_list.ops[0], Op::Clear { .. }));
    assert_eq!(out.display_list.width, 320);
    assert_eq!(out.display_list.height, 240);
    assert_eq!(
        out.hits,
        vec![
            HitRegion { id: 1, rect: Rect { x: 8.0, y: 8.0, width: 304.0, height: 40.0 } },
            HitRegion { id: 2, rect: Rect { x: 8.0, y: 56.0, width: 304.0, height: 40.0 } },
            HitRegion { id: 3, rect: Rect { x: 8.0, y: 56.0, width: 100.0, height: 40.0 } },
            HitRegion { id: 4, rect: Rect { x: 112.0, y: 56.0, width: 150.0, height: 40.0 } },
        ]
    );
    assert_eq!(out.display_list.ops.len(), 5);
    assert_eq!(
        out.display_list.ops[1],
        Op::FillRect {
            rect: Rect { x: 0.0, y: 0.0, width: 320.0, height: 240.0 },
            color: color(240, 240, 240)
        }
    );
    assert_eq!(
        out.display_list.ops[2],
        Op::FillRect {
            rect: Rect { x: 8.0, y: 8.0, width: 304.0, height: 40.0 },
            color: color(255, 0, 0)
        }
    );
    assert_eq!(
        out.display_list.ops[4],
        Op::FillRect {
            rect: Rect { x: 112.0, y: 56.0, width: 150.0, height: 40.0 },
            color: color(0, 0, 255)
        }
    );
}

#[test]
fn rejects_invalid_viewport_node_and_stroke() {
    let root = fixture();
    assert_eq!(layout_tree(&root, Size { width: 0, height: 10 }, color(0, 0, 0)), Err(LayoutError::InvalidViewport));
    assert_eq!(
        layout_tree(&root, Size { width: 8193, height: 10 }, color(0, 0, 0)),
        Err(LayoutError::InvalidViewport)
    );

    let mut negative_padding = root.clone();
    negative_padding.padding = -1.0;
    assert_eq!(
        layout_tree(&negative_padding, Size { width: 320, height: 240 }, color(0, 0, 0)),
        Err(LayoutError::InvalidNode)
    );

    let leaf_none = leaf(Some(9), None, Some(10.0), None);
    assert_eq!(
        layout_tree(&leaf_none, Size { width: 32, height: 32 }, color(0, 0, 0)),
        Err(LayoutError::InvalidNode)
    );

    for bad_width in [0.0, -2.0] {
        let mut stroked = leaf(Some(5), Some(20.0), Some(20.0), None);
        stroked.stroke = Some((color(0, 0, 0), bad_width));
        assert_eq!(
            layout_tree(&stroked, Size { width: 32, height: 32 }, color(0, 0, 0)),
            Err(LayoutError::InvalidNode),
            "stroke width {bad_width}"
        );
    }

    let mut too_wide = leaf(Some(5), Some(20.0), Some(20.0), None);
    too_wide.stroke = Some((color(0, 0, 0), 21.0));
    assert_eq!(
        layout_tree(&too_wide, Size { width: 32, height: 32 }, color(0, 0, 0)),
        Err(LayoutError::InvalidNode)
    );
}

#[test]
fn emits_stroke_after_fill_and_preserves_parent_paint_order() {
    let child = leaf(Some(2), Some(10.0), Some(10.0), Some(color(0, 255, 0)));
    let root = LayoutNode {
        id: Some(1),
        direction: Direction::Row,
        width: Some(20.0),
        height: Some(20.0),
        padding: 2.0,
        gap: 0.0,
        fill: Some(color(255, 0, 0)),
        stroke: Some((color(0, 0, 0), 2.0)),
        children: vec![child],
    };
    let out = layout_tree(&root, Size { width: 20, height: 20 }, color(255, 255, 255)).unwrap();
    assert_eq!(out.display_list.ops.len(), 4);
    assert!(matches!(out.display_list.ops[0], Op::Clear { .. }));
    assert!(matches!(out.display_list.ops[1], Op::FillRect { .. }));
    assert!(matches!(out.display_list.ops[2], Op::StrokeRect { width: 2.0, .. }));
    assert!(matches!(out.display_list.ops[3], Op::FillRect { .. }));
    assert_eq!(out.hits[0].id, 1);
    assert_eq!(out.hits[1].id, 2);
}

#[test]
fn rejects_stroke_wider_than_computed_auto_container_rect() {
    let child = leaf(Some(2), Some(2.0), Some(2.0), Some(color(0, 255, 0)));
    let root = LayoutNode {
        id: Some(1),
        direction: Direction::Row,
        width: Some(20.0),
        height: None,
        padding: 0.0,
        gap: 0.0,
        fill: None,
        stroke: Some((color(0, 0, 0), 100.0)),
        children: vec![child],
    };
    assert_eq!(
        layout_tree(&root, Size { width: 32, height: 32 }, color(255, 255, 255)),
        Err(LayoutError::LayoutOverflow)
    );
}
