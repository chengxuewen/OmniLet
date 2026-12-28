use omnilet_channel::{BinaryChannel, ChannelError, DownFrame, StructuredChannel};
use omnilet_patch::{Op, Patch, apply_patch};
use serde_json::{Value, json};

fn fixtures() -> Vec<(&'static str, DownFrame)> {
    let array_items: Vec<Value> = (0..100)
        .map(|i| json!({"id": i, "name": format!("item-{i}"), "active": i % 2 == 0}))
        .collect();
    let object = json!({
        "title": "config",
        "flags": {"a": true, "b": false},
        "limits": [1, 2, 3],
        "nested": {"deep": {"value": "x"}},
    });
    vec![
        (
            "single_set",
            DownFrame {
                seq: 1,
                patch: Patch::new(vec![Op::Set {
                    path: "/counter".into(),
                    value: json!(1),
                }]),
            },
        ),
        (
            "multi_op_mixed",
            DownFrame {
                seq: 42,
                patch: Patch::new(vec![
                    Op::Set {
                        path: "/label".into(),
                        value: json!("hello"),
                    },
                    Op::Set {
                        path: "/flag".into(),
                        value: json!(true),
                    },
                    Op::Set {
                        path: "/none".into(),
                        value: Value::Null,
                    },
                    Op::Set {
                        path: "/ratio".into(),
                        value: json!(1.5),
                    },
                    Op::Set {
                        path: "/items".into(),
                        value: json!([1, "two", {"three": 3}]),
                    },
                    Op::Delete {
                        path: "/obsolete".into(),
                    },
                ]),
            },
        ),
        (
            "unicode_text",
            DownFrame {
                seq: 7,
                patch: Patch::new(vec![Op::Set {
                    path: "/title".into(),
                    value: json!("万应画廊 ASCII 12345"),
                }]),
            },
        ),
        (
            "large_array",
            DownFrame {
                seq: 9,
                patch: Patch::new(vec![Op::Set {
                    path: "/items".into(),
                    value: Value::Array(array_items),
                }]),
            },
        ),
        (
            "large_object",
            DownFrame {
                seq: 12,
                patch: Patch::new(vec![Op::Set {
                    path: "/config".into(),
                    value: object,
                }]),
            },
        ),
        (
            "empty_patch",
            DownFrame {
                seq: 3,
                patch: Patch::new(vec![]),
            },
        ),
    ]
}

#[test]
fn json_and_binary_frames_are_semantically_equal() {
    let base = json!({"counter": 0, "obsolete": "old"});
    for (name, frame) in fixtures() {
        let json_wire = StructuredChannel::encode_down(&frame).unwrap();
        let from_json = StructuredChannel::decode_down(&json_wire).unwrap();
        let binary_wire = BinaryChannel::encode_down(&frame).unwrap();
        let from_binary = BinaryChannel::decode_down(&binary_wire).unwrap();
        assert_eq!(from_json, from_binary, "{name}");
        assert_eq!(
            apply_patch(&base, &from_json.patch).unwrap(),
            apply_patch(&base, &from_binary.patch).unwrap(),
            "{name}"
        );
    }
}

#[test]
fn binary_payload_is_strictly_smaller_than_json_fixture_set() {
    let mut json_total = 0;
    let mut binary_total = 0;
    for (name, frame) in fixtures() {
        let json_len = StructuredChannel::encode_down(&frame).unwrap().len();
        let binary_len = BinaryChannel::encode_down(&frame).unwrap().len();
        assert!(
            binary_len < json_len,
            "{name}: binary={binary_len} json={json_len}"
        );
        json_total += json_len;
        binary_total += binary_len;
    }
    assert!(
        binary_total < json_total,
        "binary={binary_total} json={json_total}"
    );
}

#[test]
fn binary_codec_preserves_value_kinds_and_number_edges() {
    let value = json!({
        "null": null,
        "false": false,
        "true": true,
        "u64": u64::MAX,
        "i64": i64::MIN,
        "zero": 0,
        "negative": -7,
        "float": 1.5,
        "negative_float": -2.25,
        "string": "nul\u{0000}and 万应",
        "array": [1, 2.5, null, {"k": "v"}],
    });
    let frame = DownFrame {
        seq: u64::MAX,
        patch: Patch::new(vec![Op::Set {
            path: "/values".into(),
            value,
        }]),
    };
    let bytes = BinaryChannel::encode_down(&frame).unwrap();
    assert_eq!(BinaryChannel::decode_down(&bytes).unwrap(), frame);
}

#[test]
fn binary_codec_emits_pinned_canonical_bytes() {
    let frame = DownFrame {
        seq: 1,
        patch: Patch::new(vec![Op::Set {
            path: "/x".into(),
            value: json!(1),
        }]),
    };
    let bytes = BinaryChannel::encode_down(&frame).unwrap();
    assert_eq!(bytes, vec![1, 1, 1, 1, 0, 2, b'/', b'x', 3, 1]);
    assert_eq!(BinaryChannel::decode_down(&bytes).unwrap(), frame);
}

#[test]
fn binary_codec_rejects_malformed_inputs_with_named_errors() {
    let frame = DownFrame {
        seq: 1,
        patch: Patch::new(vec![Op::Set {
            path: "/x".into(),
            value: json!(1),
        }]),
    };
    let valid = BinaryChannel::encode_down(&frame).unwrap();
    assert!(matches!(
        BinaryChannel::decode_down(&[]),
        Err(ChannelError::InvalidBinary(_))
    ));
    let mut wrong_version = valid.clone();
    wrong_version[0] = 9;
    assert!(matches!(
        BinaryChannel::decode_down(&wrong_version),
        Err(ChannelError::InvalidBinary(_))
    ));
    let mut truncated = valid.clone();
    truncated.pop();
    assert!(matches!(
        BinaryChannel::decode_down(&truncated),
        Err(ChannelError::InvalidBinary(_))
    ));
    let mut trailing = valid.clone();
    trailing.push(0);
    assert!(matches!(
        BinaryChannel::decode_down(&trailing),
        Err(ChannelError::InvalidBinary(_))
    ));
    let mut bad_op = valid.clone();
    bad_op[4] = 9;
    assert!(matches!(
        BinaryChannel::decode_down(&bad_op),
        Err(ChannelError::InvalidBinary(_))
    ));
    let mut bad_value = valid.clone();
    bad_value[8] = 9;
    assert!(matches!(
        BinaryChannel::decode_down(&bad_value),
        Err(ChannelError::InvalidBinary(_))
    ));
    let mut bad_schema = valid.clone();
    bad_schema[2] = 2;
    assert!(matches!(
        BinaryChannel::decode_down(&bad_schema),
        Err(ChannelError::UnsupportedVersion(2))
    ));
    let overlong_varint = vec![1, 0x81, 0x00, 1, 1, 0, 2, b'/', b'x', 3, 1];
    assert!(matches!(
        BinaryChannel::decode_down(&overlong_varint),
        Err(ChannelError::InvalidBinary(_))
    ));
    let truncated_varint = vec![1, 0x80];
    assert!(matches!(
        BinaryChannel::decode_down(&truncated_varint),
        Err(ChannelError::InvalidBinary(_))
    ));
    let invalid_utf8 = vec![1, 1, 1, 1, 0, 1, 0xff, 3, 1];
    assert!(matches!(
        BinaryChannel::decode_down(&invalid_utf8),
        Err(ChannelError::InvalidBinary(_))
    ));
    let invalid_path = vec![1, 1, 1, 1, 0, 1, b'x', 3, 1];
    assert!(matches!(
        BinaryChannel::decode_down(&invalid_path),
        Err(ChannelError::InvalidPatch(_))
    ));
    let duplicate_key = vec![
        1, 1, 1, 1, 0, 2, b'/', b'v', 8, 2, 1, b'a', 3, 1, 1, b'a', 3, 2,
    ];
    assert!(matches!(
        BinaryChannel::decode_down(&duplicate_key),
        Err(ChannelError::InvalidBinary(_))
    ));
    let mut too_deep = vec![1, 1, 1, 1, 0, 2, b'/', b'v'];
    for _ in 0..65 {
        too_deep.extend([7, 1]);
    }
    too_deep.push(0);
    assert!(matches!(
        BinaryChannel::decode_down(&too_deep),
        Err(ChannelError::InvalidBinary(_))
    ));
    let bad_encode_schema = DownFrame {
        seq: 1,
        patch: Patch {
            schema_version: 2,
            ops: vec![],
        },
    };
    assert!(matches!(
        BinaryChannel::encode_down(&bad_encode_schema),
        Err(ChannelError::UnsupportedVersion(2))
    ));
}

#[test]
fn ring_roundtrips_binary_frames_and_matches_json_semantics() {
    let mut ring = omnilet_channel::SharedRingBuffer::new(64 * 1024).unwrap();
    for (_, frame) in fixtures() {
        ring.push_frame(&frame).unwrap();
    }
    for (name, expected) in fixtures() {
        let popped = ring.pop_frame().unwrap().unwrap();
        assert_eq!(popped, expected, "{name}");
        let json_frame = StructuredChannel::decode_down(
            &StructuredChannel::encode_down(&expected).unwrap(),
        )
        .unwrap();
        assert_eq!(popped, json_frame, "{name}");
    }
    assert_eq!(ring.pop_frame().unwrap(), None);
}
