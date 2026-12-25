use omnilet_displaylist::{
    Color, DisplayList, DisplayListError, NodeRole, Op, Rect, decode, encode,
};

fn text_op(text: &str) -> Op {
    Op::DrawText {
        rect: Rect { x: 4.0, y: 4.0, width: 40.0, height: 14.0 },
        color: Color { r: 0, g: 0, b: 0, a: 255 },
        font_size: 14.0,
        text: text.into(),
    }
}

fn list_with(ops: Vec<Op>) -> DisplayList {
    DisplayList { width: 64, height: 48, ops }
}

#[test]
fn v2_roundtrips_nodes_and_ascii_text() {
    let list = list_with(vec![
        Op::PushNode { id: 1, role: NodeRole::Box },
        text_op("+1"),
        Op::PopNode,
    ]);
    let bytes = encode(&list).unwrap();
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 2);
    assert_eq!(decode(&bytes).unwrap(), list);
}

#[test]
fn v2_push_node_wire_record_is_six_bytes() {
    let list = list_with(vec![
        Op::PushNode { id: 0x01020304, role: NodeRole::Button },
        Op::PopNode,
    ]);
    let bytes = encode(&list).unwrap();
    assert_eq!(bytes.len(), 18 + 6 + 1);
    assert_eq!(bytes[18], 6);
    assert_eq!(&bytes[19..23], &[4, 3, 2, 1]);
    assert_eq!(bytes[23], 2);
    assert_eq!(bytes[24], 7);
}

#[test]
fn v2_rejects_unbalanced_nodes() {
    let pop_at_zero = list_with(vec![Op::PopNode]);
    assert_eq!(encode(&pop_at_zero), Err(DisplayListError::UnbalancedNode));
    let unclosed = list_with(vec![Op::PushNode { id: 1, role: NodeRole::Box }]);
    assert_eq!(encode(&unclosed), Err(DisplayListError::UnbalancedNode));
    let mut bytes = encode(&list_with(vec![
        Op::PushNode { id: 1, role: NodeRole::Box },
        Op::PopNode,
    ]))
    .unwrap();
    // Extra PopNode after balanced pair.
    bytes[14..18].copy_from_slice(&3u32.to_le_bytes());
    bytes.push(7);
    assert_eq!(decode(&bytes), Err(DisplayListError::UnbalancedNode));
}

#[test]
fn v2_rejects_invalid_role() {
    let mut bytes = encode(&list_with(vec![
        Op::PushNode { id: 1, role: NodeRole::Box },
        Op::PopNode,
    ]))
    .unwrap();
    bytes[23] = 3;
    assert_eq!(decode(&bytes), Err(DisplayListError::InvalidRole(3)));
}

#[test]
fn v2_rejects_invalid_text() {
    let base = list_with(vec![
        Op::PushNode { id: 1, role: NodeRole::Text },
        text_op("A"),
        Op::PopNode,
    ]);
    let bytes_valid = encode(&base).unwrap();
    // Locate text bytes: header 18 + push 6 + tag 8 + rect 16 + color 4 + font 4 + len 4 = 53.
    let text_pos = 18 + 6 + 1 + 16 + 4 + 4 + 4;
    assert_eq!(bytes_valid[text_pos], b'A');

    let empty = list_with(vec![
        Op::PushNode { id: 1, role: NodeRole::Text },
        text_op(""),
        Op::PopNode,
    ]);
    assert_eq!(encode(&empty), Err(DisplayListError::InvalidText));

    let mut control = bytes_valid.clone();
    control[text_pos] = 0x1f;
    assert_eq!(decode(&control), Err(DisplayListError::InvalidText));

    let mut del = bytes_valid.clone();
    del[text_pos] = 0x7f;
    assert_eq!(decode(&del), Err(DisplayListError::InvalidText));

    let mut non_ascii = bytes_valid.clone();
    non_ascii[text_pos] = 0xc3;
    assert_eq!(decode(&non_ascii), Err(DisplayListError::InvalidText));

    let long = "a".repeat(257);
    let too_long = list_with(vec![
        Op::PushNode { id: 1, role: NodeRole::Text },
        text_op(&long),
        Op::PopNode,
    ]);
    assert_eq!(encode(&too_long), Err(DisplayListError::InvalidText));
    // decode must reject oversized length before allocation
    let mut len257 = bytes_valid;
    len257[49..53].copy_from_slice(&257u32.to_le_bytes());
    assert_eq!(decode(&len257), Err(DisplayListError::InvalidText));
}

#[test]
fn v2_rejects_zero_and_duplicate_node_ids() {
    let zero = list_with(vec![
        Op::PushNode { id: 0, role: NodeRole::Box },
        Op::PopNode,
    ]);
    assert_eq!(encode(&zero), Err(DisplayListError::InvalidNodeId));

    let duplicate = list_with(vec![
        Op::PushNode { id: 2, role: NodeRole::Box },
        Op::PushNode { id: 2, role: NodeRole::Text },
        Op::PopNode,
        Op::PopNode,
    ]);
    assert_eq!(encode(&duplicate), Err(DisplayListError::DuplicateNodeId));

    // Build valid v2 bytes then patch id to zero.
    let mut bytes = encode(&list_with(vec![
        Op::PushNode { id: 1, role: NodeRole::Box },
        Op::PopNode,
    ]))
    .unwrap();
    bytes[19..23].copy_from_slice(&0u32.to_le_bytes());
    assert_eq!(decode(&bytes), Err(DisplayListError::InvalidNodeId));
}

#[test]
fn v2_rejects_bad_font_size_and_rect() {
    for font_size in [0.0f32, -1.0, f32::NAN, f32::INFINITY, 128.5] {
        let list = list_with(vec![
            Op::PushNode { id: 1, role: NodeRole::Text },
            Op::DrawText {
                rect: Rect { x: 0.0, y: 0.0, width: 10.0, height: 10.0 },
                color: Color { r: 0, g: 0, b: 0, a: 255 },
                font_size,
                text: "A".into(),
            },
            Op::PopNode,
        ]);
        let expected = if font_size.is_finite() {
            DisplayListError::InvalidBounds
        } else {
            DisplayListError::InvalidNumber
        };
        assert_eq!(encode(&list), Err(expected), "font_size={font_size}");
    }
    for (rect, expected) in [
        (Rect { x: 0.0, y: 0.0, width: 0.0, height: 10.0 }, DisplayListError::InvalidBounds),
        (Rect { x: 0.0, y: 0.0, width: 10.0, height: 0.0 }, DisplayListError::InvalidBounds),
        (
            Rect { x: f32::NAN, y: 0.0, width: 10.0, height: 10.0 },
            DisplayListError::InvalidNumber,
        ),
    ] {
        let list = list_with(vec![
            Op::PushNode { id: 1, role: NodeRole::Text },
            Op::DrawText {
                rect,
                color: Color { r: 0, g: 0, b: 0, a: 255 },
                font_size: 14.0,
                text: "A".into(),
            },
            Op::PopNode,
        ]);
        assert_eq!(encode(&list), Err(expected), "rect={rect:?}");
    }
}

#[test]
fn v2_rejects_every_truncation() {
    let bytes = encode(&list_with(vec![
        Op::PushNode { id: 1, role: NodeRole::Button },
        text_op("Static"),
        Op::PopNode,
    ]))
    .unwrap();
    for len in 0..bytes.len() {
        assert_eq!(decode(&bytes[..len]), Err(DisplayListError::Truncated), "len={len}");
    }
}

#[test]
fn v2_rejects_trailing_bytes() {
    let mut bytes = encode(&list_with(vec![
        Op::PushNode { id: 1, role: NodeRole::Box },
        Op::PopNode,
    ]))
    .unwrap();
    bytes.push(0);
    assert_eq!(decode(&bytes), Err(DisplayListError::TrailingBytes));
}
