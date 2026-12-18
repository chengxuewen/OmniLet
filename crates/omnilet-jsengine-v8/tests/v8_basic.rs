use omnilet_jsengine::{JsEngineError, ScriptEngineFactory, StorageRequest};
use omnilet_jsengine_v8::V8Factory;
use std::collections::HashMap;
use std::sync::mpsc::{self, Sender};
use std::thread;

fn fixture_script() -> &'static str {
    include_str!("../../../scripts/testlab/fixtures/engine_matrix/business_api.js")
}

fn expected_canonical() -> &'static str {
    include_str!("../../../scripts/testlab/fixtures/engine_matrix/expected.json")
}

fn storage_bridge() -> Sender<StorageRequest> {
    let (tx, rx) = mpsc::channel::<StorageRequest>();
    thread::spawn(move || {
        let mut data = HashMap::<String, String>::new();
        while let Ok(request) = rx.recv() {
            match request {
                StorageRequest::Set { key, value } => {
                    data.insert(key, value);
                }
                StorageRequest::Get { key, reply } => {
                    let _ = reply.send(data.get(&key).cloned());
                }
            }
        }
    });
    tx
}

#[test]
fn v8_factory_runs_shared_business_fixture() {
    let factory = V8Factory::new();
    let mut engine = factory.create(storage_bridge()).expect("create v8 engine");
    let output = engine.eval_to_string(fixture_script()).expect("eval fixture");
    assert_eq!(output, expected_canonical());
}

#[test]
fn v8_engine_has_no_browser_globals_and_reports_errors() {
    let factory = V8Factory::new();
    let mut engine = factory.create(storage_bridge()).expect("create v8 engine");
    assert_eq!(
        engine.eval_to_string("typeof window").expect("eval"),
        "undefined"
    );
    let err = engine.eval_to_string("throw new Error('boom')").unwrap_err();
    assert!(matches!(err, JsEngineError::Eval(_)));
}
