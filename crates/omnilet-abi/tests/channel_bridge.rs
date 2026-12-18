use omnilet_channel::structured::ChannelError;
use omnilet_channel::{DownFrame, EventKind, StructuredChannel, UpEvent};
use omnilet_patch::{Op, Patch};

fn set(path: &str, value: serde_json::Value) -> DownFrame {
    DownFrame {
        seq: 7,
        patch: Patch::new(vec![Op::Set { path: path.into(), value }]),
    }
}

#[test]
fn down_and_up_envelopes_roundtrip() {
    let frame = set("/counter", serde_json::json!(2));
    let json = StructuredChannel::encode_down(&frame).unwrap();
    assert!(json.contains("\"schemaVersion\":1"));
    let decoded = StructuredChannel::decode_down(&json).unwrap();
    assert_eq!(decoded, frame);

    let event = UpEvent { view_seq: 7, kind: EventKind::Tap, target: "btn".into() };
    let up_json = StructuredChannel::encode_up(&event).unwrap();
    assert!(up_json.contains("\"viewSeq\":7"));
    assert_eq!(StructuredChannel::decode_up(&up_json).unwrap(), event);
}

#[test]
fn malformed_or_unsupported_envelopes_are_rejected() {
    assert!(matches!(
        StructuredChannel::decode_down("{not json"),
        Err(ChannelError::InvalidJson(_))
    ));
    let unsupported =
        StructuredChannel::decode_down("{\"seq\":1,\"patch\":{\"schemaVersion\":2,\"ops\":[]}}")
            .unwrap_err();
    assert!(matches!(unsupported, ChannelError::UnsupportedVersion(2)));
    let bad_path = StructuredChannel::decode_down(
        "{\"seq\":1,\"patch\":{\"schemaVersion\":1,\"ops\":[{\"set\":{\"path\":\"bad\",\"value\":1}}]}}",
    )
    .unwrap_err();
    assert!(matches!(bad_path, ChannelError::InvalidPatch(_)));

    assert!(matches!(
        StructuredChannel::decode_up("{\"viewSeq\":1,\"kind\":\"hover\",\"target\":\"btn\"}"),
        Err(ChannelError::InvalidKind(_))
    ));
    assert!(matches!(
        StructuredChannel::decode_up("{\"viewSeq\":1,\"kind\":\"tap\",\"target\":\"\"}"),
        Err(ChannelError::InvalidTarget)
    ));
}
