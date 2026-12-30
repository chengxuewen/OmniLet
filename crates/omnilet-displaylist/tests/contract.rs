use omnilet_displaylist::{
    Color, DisplayList, DisplayListError, MAX_DIMENSION, MAX_OPS, Op, Rect, decode, encode,
};

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

fn color(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color { r, g, b, a }
}

#[test]
fn encode_header_and_ops_exact_bytes() {
    let list = DisplayList {
        width: 320,
        height: 240,
        ops: vec![
            Op::Clear { color: color(255, 255, 255, 255) },
            Op::FillRect {
                rect: rect(8.0, 16.0, 100.0, 40.0),
                color: color(0, 128, 255, 255),
            },
            Op::PushClip { rect: rect(0.0, 0.0, 320.0, 240.0) },
            Op::PopClip,
        ],
    };
    let bytes = encode(&list).expect("valid list encodes");
    assert_eq!(&bytes[..4], b"OMDL");
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 1);
    assert_eq!(u32::from_le_bytes(bytes[6..10].try_into().unwrap()), 320);
    assert_eq!(u32::from_le_bytes(bytes[10..14].try_into().unwrap()), 240);
    assert_eq!(u32::from_le_bytes(bytes[14..18].try_into().unwrap()), 4);
    assert_eq!(bytes[18], 1);
    assert_eq!(&bytes[19..23], &[255, 255, 255, 255]);
    assert_eq!(bytes[23], 2);
    assert_eq!(bytes.len(), 62);
    assert_eq!(decode(&bytes).unwrap(), list);
}

#[test]
fn roundtrips_all_op_types() {
    let list = DisplayList {
        width: 16,
        height: 16,
        ops: vec![
            Op::Clear { color: color(1, 2, 3, 4) },
            Op::FillRect { rect: rect(1.0, 2.0, 3.0, 4.0), color: color(5, 6, 7, 8) },
            Op::StrokeRect {
                rect: rect(0.0, 0.0, 10.0, 10.0),
                color: color(9, 10, 11, 12),
                width: 2.0,
            },
            Op::PushClip { rect: rect(0.5, 0.5, 8.0, 8.0) },
            Op::PopClip,
        ],
    };
    assert_eq!(decode(&encode(&list).unwrap()).unwrap(), list);
}

#[test]
fn decode_rejects_bad_magic() {
    let mut bytes = encode(&DisplayList { width: 1, height: 1, ops: vec![] }).unwrap();
    bytes[0] = b'X';
    assert_eq!(decode(&bytes), Err(DisplayListError::BadMagic));
}

#[test]
fn decode_rejects_unsupported_version() {
    let mut bytes = encode(&DisplayList { width: 1, height: 1, ops: vec![] }).unwrap();
    bytes[4..6].copy_from_slice(&6u16.to_le_bytes());
    assert_eq!(decode(&bytes), Err(DisplayListError::UnsupportedVersion(6)));
}

#[test]
fn draw_text_v4_roundtrips_and_requires_version_5() {
    use omnilet_displaylist::VERSION_V5;
    let list = DisplayList {
        width: 200,
        height: 80,
        ops: vec![Op::DrawTextV4 {
            rect: rect(4.0, 6.0, 180.0, 40.0),
            color: color(0x11, 0x22, 0x33, 0xff),
            font_size: 16.0,
            font: "default".into(),
            line_height_milli: 24000,
            letter_spacing_milli: -500,
            text: "Hello 你好".into(),
        }],
    };
    let bytes = encode(&list).expect("v5 encodes");
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), VERSION_V5);
    assert_eq!(decode(&bytes).unwrap(), list);
    let mut v4 = bytes.clone();
    v4[4..6].copy_from_slice(&4u16.to_le_bytes());
    assert_eq!(decode(&v4), Err(DisplayListError::InvalidOp(12)));
    for (line_height_milli, letter_spacing_milli) in [(999, 0), (512001, 0), (24000, 32001), (24000, -32001)] {
        let bad = DisplayList {
            width: 200,
            height: 80,
            ops: vec![Op::DrawTextV4 {
                rect: rect(0.0, 0.0, 10.0, 10.0),
                color: color(0, 0, 0, 255),
                font_size: 16.0,
                font: "default".into(),
                line_height_milli,
                letter_spacing_milli,
                text: "A".into(),
            }],
        };
        assert_eq!(encode(&bad), Err(DisplayListError::InvalidBounds));
    }
}

#[test]
fn decode_rejects_every_truncation() {
    let bytes = encode(&DisplayList {
        width: 8,
        height: 8,
        ops: vec![
            Op::Clear { color: color(1, 2, 3, 4) },
            Op::FillRect { rect: rect(0.0, 0.0, 4.0, 4.0), color: color(1, 2, 3, 4) },
            Op::PushClip { rect: rect(0.0, 0.0, 8.0, 8.0) },
            Op::PopClip,
        ],
    })
    .unwrap();
    for len in 0..bytes.len() {
        assert_eq!(decode(&bytes[..len]), Err(DisplayListError::Truncated), "len={len}");
    }
}

#[test]
fn decode_rejects_trailing_bytes() {
    let mut bytes = encode(&DisplayList { width: 2, height: 2, ops: vec![] }).unwrap();
    bytes.push(0);
    assert_eq!(decode(&bytes), Err(DisplayListError::TrailingBytes));
}

#[test]
fn decode_rejects_unknown_op_tag() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"OMDL");
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.push(9);
    assert_eq!(decode(&bytes), Err(DisplayListError::InvalidOp(9)));
}

#[test]
fn decode_rejects_non_finite_and_negative_rect() {
    let bad = DisplayList {
        width: 8,
        height: 8,
        ops: vec![Op::FillRect {
            rect: rect(f32::NAN, 0.0, 1.0, 1.0),
            color: color(0, 0, 0, 255),
        }],
    };
    assert_eq!(encode(&bad), Err(DisplayListError::InvalidNumber));

    let negative = DisplayList {
        width: 8,
        height: 8,
        ops: vec![Op::FillRect {
            rect: rect(0.0, 0.0, -1.0, 1.0),
            color: color(0, 0, 0, 255),
        }],
    };
    assert_eq!(encode(&negative), Err(DisplayListError::InvalidBounds));

    let mut bytes = encode(&DisplayList {
        width: 8,
        height: 8,
        ops: vec![Op::FillRect { rect: rect(0.0, 0.0, 1.0, 1.0), color: color(0, 0, 0, 255) }],
    })
    .unwrap();
    bytes[19..23].copy_from_slice(&f32::INFINITY.to_le_bytes());
    assert_eq!(decode(&bytes), Err(DisplayListError::InvalidNumber));
}

#[test]
fn decode_rejects_unbalanced_clip() {
    let pop = DisplayList { width: 16, height: 16, ops: vec![Op::PopClip] };
    assert_eq!(encode(&pop), Err(DisplayListError::UnbalancedClip));

    let push = DisplayList {
        width: 16,
        height: 16,
        ops: vec![Op::PushClip { rect: rect(0.0, 0.0, 1.0, 1.0) }],
    };
    let bytes = {
        // encode must reject unbalanced lists, so build the raw payload by hand.
        let mut raw = Vec::new();
        raw.extend_from_slice(b"OMDL");
        raw.extend_from_slice(&1u16.to_le_bytes());
        raw.extend_from_slice(&16u32.to_le_bytes());
        raw.extend_from_slice(&16u32.to_le_bytes());
        raw.extend_from_slice(&1u32.to_le_bytes());
        raw.push(4);
        for value in [0.0f32, 0.0, 1.0, 1.0] {
            raw.extend_from_slice(&value.to_le_bytes());
        }
        raw
    };
    assert_eq!(encode(&push), Err(DisplayListError::UnbalancedClip));
    assert_eq!(decode(&bytes), Err(DisplayListError::UnbalancedClip));

    let mut pop_raw = Vec::new();
    pop_raw.extend_from_slice(b"OMDL");
    pop_raw.extend_from_slice(&1u16.to_le_bytes());
    pop_raw.extend_from_slice(&16u32.to_le_bytes());
    pop_raw.extend_from_slice(&16u32.to_le_bytes());
    pop_raw.extend_from_slice(&1u32.to_le_bytes());
    pop_raw.push(5);
    assert_eq!(decode(&pop_raw), Err(DisplayListError::UnbalancedClip));
}

#[test]
fn encode_rejects_oversized_dimension_and_too_many_ops() {
    let zero = DisplayList { width: 0, height: 8, ops: vec![] };
    assert_eq!(encode(&zero), Err(DisplayListError::InvalidBounds));
    let huge = DisplayList { width: MAX_DIMENSION + 1, height: 8, ops: vec![] };
    assert_eq!(encode(&huge), Err(DisplayListError::InvalidBounds));
    let many = DisplayList {
        width: 8,
        height: 8,
        ops: vec![Op::Clear { color: color(0, 0, 0, 0) }; MAX_OPS as usize + 1],
    };
    assert_eq!(encode(&many), Err(DisplayListError::TooManyOps));
}

#[test]
fn decode_rejects_oversized_header_claims_before_allocation() {
    let mut header = Vec::new();
    header.extend_from_slice(b"OMDL");
    header.extend_from_slice(&1u16.to_le_bytes());
    header.extend_from_slice(&(MAX_DIMENSION + 1).to_le_bytes());
    header.extend_from_slice(&1u32.to_le_bytes());
    header.extend_from_slice(&0u32.to_le_bytes());
    assert_eq!(decode(&header), Err(DisplayListError::InvalidBounds));

    let mut too_many = Vec::new();
    too_many.extend_from_slice(b"OMDL");
    too_many.extend_from_slice(&1u16.to_le_bytes());
    too_many.extend_from_slice(&1u32.to_le_bytes());
    too_many.extend_from_slice(&1u32.to_le_bytes());
    too_many.extend_from_slice(&(MAX_OPS + 1).to_le_bytes());
    assert_eq!(decode(&too_many), Err(DisplayListError::TooManyOps));
}

#[test]
fn encode_rejects_stroke_width_outside_rect() {
    let zero = DisplayList {
        width: 8,
        height: 8,
        ops: vec![Op::StrokeRect { rect: rect(0.0, 0.0, 4.0, 4.0), color: color(0, 0, 0, 255), width: 0.0 }],
    };
    assert_eq!(encode(&zero), Err(DisplayListError::InvalidBounds));
    let negative = DisplayList {
        width: 8,
        height: 8,
        ops: vec![Op::StrokeRect { rect: rect(0.0, 0.0, 4.0, 4.0), color: color(0, 0, 0, 255), width: -1.0 }],
    };
    assert_eq!(encode(&negative), Err(DisplayListError::InvalidBounds));
    let too_wide = DisplayList {
        width: 8,
        height: 8,
        ops: vec![Op::StrokeRect { rect: rect(0.0, 0.0, 4.0, 2.0), color: color(0, 0, 0, 255), width: 2.5 }],
    };
    assert_eq!(encode(&too_wide), Err(DisplayListError::InvalidBounds));
    let non_finite = DisplayList {
        width: 8,
        height: 8,
        ops: vec![Op::StrokeRect { rect: rect(0.0, 0.0, 4.0, 4.0), color: color(0, 0, 0, 255), width: f32::NAN }],
    };
    assert_eq!(encode(&non_finite), Err(DisplayListError::InvalidNumber));
}
