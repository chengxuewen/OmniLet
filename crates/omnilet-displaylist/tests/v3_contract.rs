use omnilet_displaylist::{
    Color, DEFAULT_FONT_ID, DisplayList, DisplayListError, Op, Rect, VERSION_V3, decode, encode,
};

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

fn color() -> Color {
    Color { r: 0, g: 0, b: 0, a: 255 }
}

fn v3_list(font: &str, text: &str, font_size: f32) -> DisplayList {
    DisplayList {
        width: 320,
        height: 96,
        ops: vec![Op::DrawTextV3 {
            rect: rect(4.0, 6.0, 280.0, 64.0),
            color: color(),
            font_size,
            font: font.to_owned(),
            text: text.to_owned(),
        }],
    }
}

fn with_version(bytes: &mut [u8], version: u16) {
    bytes[4..6].copy_from_slice(&version.to_le_bytes());
}

#[test]
fn v3_styled_text_roundtrips_utf8_and_selects_version_3() {
    let list = v3_list(DEFAULT_FONT_ID, "HMI 你好", 24.0);
    let bytes = encode(&list).expect("encode v3");
    assert_eq!(&bytes[..4], b"OMDL");
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), VERSION_V3);
    assert_eq!(bytes[18], 9, "v3 text op uses wire tag 9");
    let decoded = decode(&bytes).expect("decode v3");
    assert_eq!(decoded, list);

    let mut bad = bytes.clone();
    with_version(&mut bad, 1);
    assert_eq!(decode(&bad), Err(DisplayListError::InvalidOp(9)));
}

#[test]
fn v1_and_v2_bytes_are_unchanged_when_no_v3_op_present() {
    let v1 = DisplayList {
        width: 8,
        height: 8,
        ops: vec![Op::Clear { color: color() }],
    };
    let v1_bytes = encode(&v1).expect("encode v1");
    assert_eq!(u16::from_le_bytes([v1_bytes[4], v1_bytes[5]]), 1);
    assert_eq!(&v1_bytes[..4], b"OMDL");
    assert_eq!(decode(&v1_bytes).expect("decode v1"), v1);

    let v2 = DisplayList {
        width: 8,
        height: 8,
        ops: vec![
            Op::PushNode { id: 1, role: omnilet_displaylist::NodeRole::Text },
            Op::DrawText {
                rect: rect(0.0, 0.0, 8.0, 8.0),
                color: color(),
                font_size: 8.0,
                text: "A".into(),
            },
            Op::PopNode,
        ],
    };
    let v2_bytes = encode(&v2).expect("encode v2");
    assert_eq!(u16::from_le_bytes([v2_bytes[4], v2_bytes[5]]), 2);
    assert_eq!(decode(&v2_bytes).expect("decode v2"), v2);
}

#[test]
fn v3_accepts_v1_and_v2_ops_without_version_downgrade() {
    let mut list = v3_list(DEFAULT_FONT_ID, "Hi", 12.0);
    list.ops.insert(0, Op::Clear { color: color() });
    list.ops.insert(1, Op::PushNode { id: 1, role: omnilet_displaylist::NodeRole::Text });
    list.ops.push(Op::PopNode);
    let bytes = encode(&list).expect("encode mixed v3");
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), VERSION_V3);
    assert_eq!(decode(&bytes).expect("decode mixed v3"), list);
}

#[test]
fn tag_9_is_rejected_in_version_2_payload() {
    let mut bytes = encode(&v3_list(DEFAULT_FONT_ID, "Hi", 12.0)).expect("encode");
    with_version(&mut bytes, 2);
    assert_eq!(decode(&bytes), Err(DisplayListError::InvalidOp(9)));
}

#[test]
fn v3_rejects_invalid_font_id_and_invalid_text() {
    for font in ["", "a b", "a/b", "é"] {
        assert_eq!(
            encode(&v3_list(font, "Hi", 12.0)),
            Err(DisplayListError::InvalidFontId),
            "font {font:?}"
        );
    }
    let long_font = "a".repeat(65);
    assert_eq!(
        encode(&v3_list(&long_font, "Hi", 12.0)),
        Err(DisplayListError::InvalidFontId)
    );
    let max_font = "a".repeat(64);
    assert!(encode(&v3_list(&max_font, "Hi", 12.0)).is_ok());

    for bad_text in ["", "a\0b"] {
        assert_eq!(
            encode(&v3_list(DEFAULT_FONT_ID, bad_text, 12.0)),
            Err(DisplayListError::InvalidText),
            "text {bad_text:?}"
        );
    }
    let too_long = "a".repeat(1025);
    assert_eq!(
        encode(&v3_list(DEFAULT_FONT_ID, &too_long, 12.0)),
        Err(DisplayListError::InvalidText)
    );
    let max_text = "a".repeat(1024);
    assert!(encode(&v3_list(DEFAULT_FONT_ID, &max_text, 12.0)).is_ok());
    let multibyte = "你".repeat(342);
    assert_eq!(encode(&v3_list(DEFAULT_FONT_ID, &multibyte, 12.0)), Err(DisplayListError::InvalidText));

    let mut raw = encode(&v3_list(DEFAULT_FONT_ID, "Hi", 12.0)).expect("encode");
    let text_len_offset = raw.len() - 2 - 4;
    raw[text_len_offset..text_len_offset + 4].copy_from_slice(&1u32.to_le_bytes());
    let bad = &mut raw[..text_len_offset + 4 + 1];
    bad[text_len_offset + 4] = 0xFF;
    assert_eq!(decode(bad), Err(DisplayListError::InvalidText));

    let mut raw_font = encode(&v3_list(DEFAULT_FONT_ID, "Hi", 12.0)).expect("encode");
    let font_off = 18 + 1 + 16 + 4 + 4 + 4;
    raw_font[font_off] = b' ';
    assert_eq!(decode(&raw_font), Err(DisplayListError::InvalidFontId));
}

#[test]
fn v3_rejects_bad_rect_and_font_size() {
    let bad_rect = DisplayList {
        width: 32,
        height: 32,
        ops: vec![Op::DrawTextV3 {
            rect: rect(0.0, 0.0, 0.0, 12.0),
            color: color(),
            font_size: 12.0,
            font: DEFAULT_FONT_ID.into(),
            text: "Hi".into(),
        }],
    };
    assert_eq!(encode(&bad_rect), Err(DisplayListError::InvalidBounds));

    for size in [0.0, -1.0, 129.0] {
        assert_eq!(
            encode(&v3_list(DEFAULT_FONT_ID, "Hi", size)),
            Err(DisplayListError::InvalidBounds),
            "size {size}"
        );
    }
    for size in [f32::NAN, f32::INFINITY] {
        assert_eq!(
            encode(&v3_list(DEFAULT_FONT_ID, "Hi", size)),
            Err(DisplayListError::InvalidNumber),
            "size {size}"
        );
    }
}
