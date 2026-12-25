use omnilet_displaylist::{Color, DisplayList, DisplayListError, NodeRole, Op, Rect};
use omnilet_hmi_host::accessibility::{AccessibilityNode, snapshot};

fn white() -> Color {
    Color { r: 255, g: 255, b: 255, a: 255 }
}

fn black() -> Color {
    Color { r: 0, g: 0, b: 0, a: 255 }
}

#[test]
fn snapshot_preserves_roles_parents_text_and_subtree_bounds() {
    let list = DisplayList {
        width: 80,
        height: 40,
        ops: vec![
            Op::PushNode { id: 1, role: NodeRole::Box },
            Op::FillRect {
                rect: Rect { x: 0.0, y: 0.0, width: 80.0, height: 40.0 },
                color: white(),
            },
            Op::PushNode { id: 2, role: NodeRole::Text },
            Op::DrawText {
                rect: Rect { x: 4.0, y: 4.0, width: 32.0, height: 12.0 },
                color: black(),
                font_size: 12.0,
                text: "L".into(),
            },
            Op::PopNode,
            Op::PopNode,
        ],
    };
    let nodes = snapshot(&list).expect("snapshot");
    assert_eq!(nodes.len(), 2);
    assert_eq!(
        nodes[0],
        AccessibilityNode {
            id: 1,
            role: NodeRole::Box,
            rect: Rect { x: 0.0, y: 0.0, width: 80.0, height: 40.0 },
            text: None,
            parent: None,
        }
    );
    assert_eq!(
        nodes[1],
        AccessibilityNode {
            id: 2,
            role: NodeRole::Text,
            rect: Rect { x: 4.0, y: 4.0, width: 32.0, height: 12.0 },
            text: Some("L".to_owned()),
            parent: Some(1),
        }
    );
}

#[test]
fn v1_list_yields_empty_snapshot() {
    let list = DisplayList {
        width: 64,
        height: 48,
        ops: vec![
            Op::Clear { color: white() },
            Op::FillRect {
                rect: Rect { x: 0.0, y: 0.0, width: 64.0, height: 48.0 },
                color: black(),
            },
            Op::StrokeRect {
                rect: Rect { x: 8.0, y: 8.0, width: 20.0, height: 10.0 },
                color: black(),
                width: 2.0,
            },
            Op::PushClip { rect: Rect { x: 0.0, y: 0.0, width: 10.0, height: 10.0 } },
            Op::PopClip,
        ],
    };
    assert_eq!(snapshot(&list).expect("snapshot"), Vec::new());
}

#[test]
fn nested_node_bounds_are_the_union_of_paint_in_subtree() {
    let list = DisplayList {
        width: 64,
        height: 64,
        ops: vec![
            Op::PushNode { id: 1, role: NodeRole::Box },
            Op::FillRect {
                rect: Rect { x: 2.0, y: 3.0, width: 10.0, height: 6.0 },
                color: black(),
            },
            Op::PushNode { id: 2, role: NodeRole::Button },
            Op::FillRect {
                rect: Rect { x: 20.0, y: 10.0, width: 5.0, height: 5.0 },
                color: black(),
            },
            Op::PopNode,
            Op::PopNode,
        ],
    };
    let nodes = snapshot(&list).expect("snapshot");
    assert_eq!(nodes[0].rect, Rect { x: 2.0, y: 3.0, width: 23.0, height: 12.0 });
    assert_eq!(nodes[1].rect, Rect { x: 20.0, y: 10.0, width: 5.0, height: 5.0 });
}

#[test]
fn direct_text_is_not_attached_to_parent_frames() {
    let list = DisplayList {
        width: 64,
        height: 64,
        ops: vec![
            Op::PushNode { id: 1, role: NodeRole::Box },
            Op::DrawText {
                rect: Rect { x: 1.0, y: 1.0, width: 20.0, height: 8.0 },
                color: black(),
                font_size: 8.0,
                text: "A".into(),
            },
            Op::PushNode { id: 2, role: NodeRole::Text },
            Op::PopNode,
            Op::PopNode,
        ],
    };
    let nodes = snapshot(&list).expect("snapshot");
    assert_eq!(nodes[0].text.as_deref(), Some("A"));
    assert_eq!(nodes[1].text, None);
    assert_eq!(nodes[1].rect, Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 });
}

#[test]
fn multiple_direct_draw_text_ops_concatenate_in_order() {
    let list = DisplayList {
        width: 64,
        height: 64,
        ops: vec![
            Op::PushNode { id: 1, role: NodeRole::Text },
            Op::DrawText {
                rect: Rect { x: 0.0, y: 0.0, width: 10.0, height: 8.0 },
                color: black(),
                font_size: 8.0,
                text: "A".into(),
            },
            Op::DrawText {
                rect: Rect { x: 10.0, y: 0.0, width: 10.0, height: 8.0 },
                color: black(),
                font_size: 8.0,
                text: "B".into(),
            },
            Op::PopNode,
        ],
    };
    let nodes = snapshot(&list).expect("snapshot");
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].text.as_deref(), Some("AB"));
}

#[test]
fn v3_draw_text_populates_text_and_bounds() {
    let list = DisplayList {
        width: 80,
        height: 40,
        ops: vec![
            Op::PushNode { id: 1, role: NodeRole::Box },
            Op::PushNode { id: 2, role: NodeRole::Text },
            Op::DrawTextV3 {
                rect: Rect { x: 4.0, y: 6.0, width: 40.0, height: 14.0 },
                color: black(),
                font_size: 14.0,
                font: "default".into(),
                text: "你好世界".into(),
            },
            Op::PopNode,
            Op::PopNode,
        ],
    };
    let nodes = snapshot(&list).expect("snapshot");
    assert_eq!(nodes[1].text.as_deref(), Some("你好世界"));
    assert_eq!(nodes[1].rect, Rect { x: 4.0, y: 6.0, width: 40.0, height: 14.0 });
    assert_eq!(nodes[0].rect, Rect { x: 4.0, y: 6.0, width: 40.0, height: 14.0 });
}

#[test]
fn unbalanced_ops_return_err_without_panicking() {
    let extra_pop = DisplayList {
        width: 64,
        height: 64,
        ops: vec![Op::PopNode],
    };
    assert_eq!(snapshot(&extra_pop), Err(DisplayListError::UnbalancedNode));
    let unclosed = DisplayList {
        width: 64,
        height: 64,
        ops: vec![Op::PushNode { id: 1, role: NodeRole::Box }],
    };
    assert_eq!(snapshot(&unclosed), Err(DisplayListError::UnbalancedNode));
}
