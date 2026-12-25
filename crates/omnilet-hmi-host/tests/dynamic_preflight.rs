use std::sync::mpsc;

use omnilet_channel::{Channel, Downstream, EventKind, UpEvent, Upstream};
use omnilet_jsengine::{RQuickJsFactory, ScriptEngineFactory};
use omnilet_patch::{Op, Patch, apply_patch, PATCH_SCHEMA_VERSION};
use serde_json::json;

#[test]
fn engine_eval_roundtrip_without_dom_globals() {
    let (tx, _rx) = mpsc::channel();
    let mut engine = RQuickJsFactory::new().create(tx).expect("create rquickjs engine");
    engine
        .eval("globalThis.__preflight = JSON.stringify({ ok: true, n: 7 })")
        .expect("eval");
    assert_eq!(
        engine.eval_to_string("globalThis.__preflight").expect("eval_to_string"),
        r#"{"ok":true,"n":7}"#
    );
    assert_eq!(
        engine.eval_to_string("typeof window").expect("window probe"),
        "undefined"
    );
    assert_eq!(
        engine.eval_to_string("typeof document").expect("document probe"),
        "undefined"
    );
}

#[test]
fn patch_validate_apply_merge_roundtrip() {
    let doc = json!({ "count": 0, "list": [{ "id": 1 }] });
    let patch = Patch::new(vec![
        Op::Set { path: "/count".into(), value: json!(1) },
        Op::Set { path: "/list".into(), value: json!([{ "id": 1 }, { "id": 2 }]) },
    ]);
    assert_eq!(patch.schema_version, PATCH_SCHEMA_VERSION);
    patch.validate().expect("valid patch");
    let next = apply_patch(&doc, &patch).expect("apply");
    assert_eq!(next, json!({ "count": 1, "list": [{ "id": 1 }, { "id": 2 }] }));

    let merged = patch.merge(Patch::new(vec![
        Op::Set { path: "/count".into(), value: json!(2) },
        Op::Delete { path: "/list".into() },
    ]));
    let after = apply_patch(&doc, &merged).expect("apply merged");
    assert_eq!(after, json!({ "count": 2 }));
}

#[test]
fn channel_flush_and_event_drain_order() {
    let mut channel = Channel::new();
    channel.push(Patch::new(vec![Op::Set { path: "/a".into(), value: json!(1) }]));
    let frames = channel.flush();
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0].seq, 1);
    assert_eq!(frames[0].patch.ops.len(), 1);

    channel.submit(UpEvent { view_seq: 5, kind: EventKind::Tap, target: "b".into() });
    channel.submit(UpEvent { view_seq: 3, kind: EventKind::Tap, target: "a".into() });
    let events = channel.drain();
    assert_eq!(events.len(), 2);
    assert_eq!((events[0].view_seq, events[0].target.as_str()), (3, "a"));
    assert_eq!((events[1].view_seq, events[1].target.as_str()), (5, "b"));
}
