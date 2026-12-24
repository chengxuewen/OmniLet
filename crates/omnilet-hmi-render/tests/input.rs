use omnilet_displaylist::{Color, Rect};
use omnilet_hmi_render::input::{PointerEvent, hit_test, inject_pointer};
use omnilet_hmi_render::layout::{
    Direction, HitRegion, LayoutNode, Size, layout_tree,
};

#[test]
fn overlapping_regions_pick_topmost_and_edges_are_half_open() {
    let hits = vec![
        HitRegion { id: 1, rect: Rect { x: 0.0, y: 0.0, width: 100.0, height: 40.0 } },
        HitRegion { id: 2, rect: Rect { x: 50.0, y: 0.0, width: 100.0, height: 40.0 } },
        HitRegion { id: 3, rect: Rect { x: 10.0, y: 10.0, width: 0.0, height: 10.0 } },
    ];
    assert_eq!(hit_test(&hits, 10.0, 10.0), Some(1));
    assert_eq!(hit_test(&hits, 50.0, 10.0), Some(2));
    assert_eq!(hit_test(&hits, 100.0, 10.0), Some(2));
    assert_eq!(hit_test(&hits, 150.0, 10.0), None);
    assert_eq!(hit_test(&hits, 10.0, 40.0), None);
    assert_eq!(hit_test(&hits, f32::NAN, 10.0), None);
}

#[test]
fn injects_pointer_into_layout_fixture_boxes() {
    let leaf = |id, width, height, fill| LayoutNode {
        id: Some(id),
        direction: Direction::Row,
        width: Some(width),
        height: Some(height),
        padding: 0.0,
        gap: 0.0,
        fill: Some(fill),
        stroke: None,
        children: vec![],
    };
    let root = LayoutNode {
        id: None,
        direction: Direction::Column,
        width: Some(320.0),
        height: Some(240.0),
        padding: 8.0,
        gap: 8.0,
        fill: Some(Color { r: 240, g: 240, b: 240, a: 255 }),
        stroke: None,
        children: vec![
            LayoutNode {
                id: Some(1),
                direction: Direction::Row,
                width: Some(304.0),
                height: Some(40.0),
                padding: 0.0,
                gap: 0.0,
                fill: Some(Color { r: 255, g: 0, b: 0, a: 255 }),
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
                    leaf(3, 100.0, 40.0, Color { r: 0, g: 255, b: 0, a: 255 }),
                    leaf(4, 150.0, 40.0, Color { r: 0, g: 0, b: 255, a: 255 }),
                ],
            },
        ],
    };
    let out = layout_tree(&root, Size { width: 320, height: 240 }, Color { r: 255, g: 255, b: 255, a: 255 }).unwrap();
    assert_eq!(inject_pointer(&out.hits, PointerEvent { x: 10.0, y: 10.0 }), Some(1));
    assert_eq!(inject_pointer(&out.hits, PointerEvent { x: 20.0, y: 60.0 }), Some(3));
    assert_eq!(inject_pointer(&out.hits, PointerEvent { x: 108.0, y: 60.0 }), Some(2));
    assert_eq!(inject_pointer(&out.hits, PointerEvent { x: 120.0, y: 60.0 }), Some(4));
    assert_eq!(inject_pointer(&out.hits, PointerEvent { x: 400.0, y: 60.0 }), None);
}

#[test]
fn zero_size_and_outside_return_none() {
    let hits = vec![HitRegion { id: 7, rect: Rect { x: 5.0, y: 5.0, width: 0.0, height: 0.0 } }];
    assert_eq!(hit_test(&hits, 5.0, 5.0), None);
    assert_eq!(hit_test(&hits, f32::INFINITY, 5.0), None);
    assert_eq!(hit_test(&[], 1.0, 1.0), None);
}
