use omnilet_displaylist::{
    Color, DisplayList, DisplayListError, Op, Rect, decode, encode,
};

fn v1_header(width: u32, height: u32, count: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"OMDL");
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&width.to_le_bytes());
    bytes.extend_from_slice(&height.to_le_bytes());
    bytes.extend_from_slice(&count.to_le_bytes());
    bytes
}

#[test]
fn v1_encoding_stays_byte_identical() {
    let list = DisplayList {
        width: 16,
        height: 16,
        ops: vec![Op::Clear { color: Color { r: 1, g: 2, b: 3, a: 4 } }],
    };
    let bytes = encode(&list).unwrap();
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 1);
    assert_eq!(bytes.len(), 23);
    assert_eq!(decode(&bytes).unwrap(), list);
}

#[test]
fn v1_decode_rejects_v2_only_tags() {
    for tag in [6u8, 7, 8] {
        let mut bytes = v1_header(8, 8, 1);
        bytes.push(tag);
        assert_eq!(decode(&bytes), Err(DisplayListError::InvalidOp(tag)), "tag={tag}");
    }
}

#[test]
fn v2_decodes_v1_ops_too() {
    let list = DisplayList {
        width: 16,
        height: 16,
        ops: vec![Op::Clear { color: Color { r: 9, g: 8, b: 7, a: 255 } }],
    };
    let mut bytes = encode(&list).unwrap();
    bytes[4..6].copy_from_slice(&2u16.to_le_bytes());
    assert_eq!(decode(&bytes).unwrap(), list);
}

#[test]
fn v1_rect_encoding_unchanged_inside_v2() {
    let list = DisplayList {
        width: 8,
        height: 8,
        ops: vec![
            Op::PushNode { id: 1, role: omnilet_displaylist::NodeRole::Box },
            Op::FillRect {
                rect: Rect { x: 1.0, y: 2.0, width: 3.0, height: 4.0 },
                color: Color { r: 5, g: 6, b: 7, a: 8 },
            },
            Op::PopNode,
        ],
    };
    let bytes = encode(&list).unwrap();
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 2);
    assert_eq!(bytes.len(), 18 + 6 + 21 + 1);
    assert_eq!(decode(&bytes).unwrap(), list);
}
