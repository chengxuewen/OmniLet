use omnilet_channel::ring::{HEADER_BYTES, SharedRingBuffer};
use omnilet_channel::StructuredChannel;
use omnilet_jsengine::{JsEngineError, RQuickJsFactory, ScriptEngine, ScriptEngineFactory, StorageRequest};
use omnilet_patch::apply_patch;
use omnilet_worker::{create_worker, WorkerCapability, WorkerError};
use serde_json::{json, Value};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(5);

fn factory() -> Arc<dyn ScriptEngineFactory> {
    Arc::new(RQuickJsFactory::new())
}

fn worker_l1_fixture() -> &'static str {
    include_str!("../../../scripts/testlab/fixtures/engine_matrix/worker_l1.js")
}

fn expected_worker() -> Value {
    serde_json::from_str(include_str!(
        "../../../scripts/testlab/fixtures/engine_matrix/expected_worker.json"
    ))
    .expect("expected_worker.json parses")
}

struct FailingFactory;

impl ScriptEngineFactory for FailingFactory {
    fn create(
        &self,
        _storage_tx: Sender<StorageRequest>,
    ) -> Result<Box<dyn ScriptEngine>, JsEngineError> {
        Err(JsEngineError::Runtime("engine unavailable".into()))
    }
}

#[test]
fn l1_runs_fixture_to_expected_json() {
    let mut handle =
        create_worker(factory(), worker_l1_fixture(), WorkerCapability::L1Compute).expect("spawn");
    let message = handle
        .recv_timeout(TIMEOUT)
        .expect("recv ok")
        .expect("initial message");
    assert_eq!(message, expected_worker());
    handle.shutdown().expect("shutdown");
}

#[test]
fn l1_post_message_handles_onmessage_and_shutdown_rejects() {
    let code = "function onMessage(m) { return { echo: m.value + 1 }; }\nJSON.stringify({ ready: true });";
    let mut handle = create_worker(factory(), code, WorkerCapability::L1Compute).expect("spawn");
    assert_eq!(
        handle.recv_timeout(TIMEOUT).unwrap().unwrap(),
        json!({"ready": true})
    );
    handle.post_message(json!({"value": 41})).expect("post");
    assert_eq!(
        handle.recv_timeout(TIMEOUT).unwrap().unwrap(),
        json!({"echo": 42})
    );
    handle.shutdown().expect("shutdown");
    assert!(matches!(handle.post_message(json!({"late": true})), Err(WorkerError::Shutdown)));
}

#[test]
fn l1_overreach_returns_named_capability_denied() {
    let code = "var v = storageGet('secret'); JSON.stringify({ leaked: v });";
    let mut handle = create_worker(factory(), code, WorkerCapability::L1Compute).expect("spawn");
    let err = handle.recv_timeout(TIMEOUT).expect_err("overreach must fail");
    assert!(matches!(err, WorkerError::CapabilityDenied(_)));
    assert!(err.to_string().contains("WORKER_CAPABILITY_DENIED"));
    let _ = handle.shutdown();

    let set_code = "storageSet('secret', 'x'); JSON.stringify({ ok: true });";
    let mut handle = create_worker(factory(), set_code, WorkerCapability::L1Compute).expect("spawn");
    let err = handle.recv_timeout(TIMEOUT).expect_err("storageSet overreach must fail");
    assert!(err.to_string().contains("WORKER_CAPABILITY_DENIED"));
    let _ = handle.shutdown();
}

#[test]
fn l1_spawn_failure_is_named() {
    let err = create_worker(
        Arc::new(FailingFactory),
        "JSON.stringify({ ok: true });",
        WorkerCapability::L1Compute,
    )
    .err()
    .expect("spawn must fail");
    assert!(matches!(err, WorkerError::SpawnFailed(_)));
    assert!(err.to_string().contains("WORKER_SPAWN_FAILED"));
}

#[test]
fn l1_bounded_queue_returns_queue_full() {
    let code = "JSON.stringify({ ready: true }); function onMessage(m) { return { echo: m }; }";
    let mut handle = create_worker(factory(), code, WorkerCapability::L1Compute).expect("spawn");
    assert_eq!(handle.recv_timeout(TIMEOUT).unwrap().unwrap(), json!({"ready": true}));
    let mut saw_full = false;
    for i in 0..500 {
        match handle.post_message(json!(i)) {
            Ok(()) => {}
            Err(WorkerError::QueueFull) => {
                saw_full = true;
                break;
            }
            Err(other) => panic!("unexpected post error: {other}"),
        }
    }
    assert!(saw_full, "bounded input queue must backpressure");
    let _ = handle.shutdown();
}

#[test]
fn l2_diff_applies_to_identical_tree_through_json_and_ring() {
    let initial = json!({
        "count": 0,
        "user": {"name": "old"},
        "items": [1, 2, 3]
    });
    let next = json!({
        "count": 1,
        "user": {"name": "new"},
        "items": [1, 2],
        "extra": true
    });
    let mut handle = create_worker(
        factory(),
        &serde_json::to_string(&initial).unwrap(),
        WorkerCapability::L2VtreeDiff,
    )
    .expect("spawn");
    handle.post_message(next.clone()).expect("post tree");
    let frame_value = handle
        .recv_timeout(TIMEOUT)
        .expect("recv ok")
        .expect("frame message");
    handle.shutdown().expect("shutdown");

    let json_wire = serde_json::to_string(&frame_value).unwrap();
    let from_json = StructuredChannel::decode_down(&json_wire).expect("valid JSON frame");
    assert_eq!(from_json.seq, 1);
    let mut ring = SharedRingBuffer::new(HEADER_BYTES + 512).unwrap();
    ring.push_frame(&from_json).unwrap();
    let from_ring = ring.pop_frame().unwrap().unwrap();
    assert_eq!(from_json, from_ring);
    assert_eq!(apply_patch(&initial, &from_json.patch).unwrap(), next);
    assert_eq!(apply_patch(&initial, &from_ring.patch).unwrap(), next);
}

#[test]
fn l3_has_no_api_and_absent_from_abi_header() {
    // Exhaustive match proves the exported capability set is exactly L1 + L2.
    let capabilities = [WorkerCapability::L1Compute, WorkerCapability::L2VtreeDiff];
    let mut names = Vec::new();
    for capability in capabilities {
        let name = match capability {
            WorkerCapability::L1Compute => "L1",
            WorkerCapability::L2VtreeDiff => "L2",
        };
        names.push(name);
    }
    assert_eq!(names, vec!["L1", "L2"]);
    let header = include_str!("../../omnilet-abi/include/omnilet.h");
    assert!(!header.contains("L3"));
    assert!(!header.contains("create_worker"));
    assert!(!header.contains("WorkerCapability"));
}
