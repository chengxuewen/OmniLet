use omnilet_jsengine::{ScriptEngineFactory, StorageRequest};
use omnilet_jsengine_jsc::JscFactory;
use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;

fn storage_host() -> mpsc::Sender<StorageRequest> {
    let (tx, rx) = mpsc::channel::<StorageRequest>();
    thread::spawn(move || {
        let mut store = HashMap::<String, String>::new();
        while let Ok(request) = rx.recv() {
            match request {
                StorageRequest::Set { key, value } => {
                    store.insert(key, value);
                }
                StorageRequest::Get { key, reply } => {
                    let _ = reply.send(store.get(&key).cloned());
                }
            }
        }
    });
    tx
}

#[test]
fn evaluates_worker_fixture() {
    let mut engine = JscFactory::new()
        .create(storage_host())
        .expect("create jsc engine");
    let out = engine
        .eval_to_string(r#"JSON.stringify({ sum: [1, 2].reduce(function (a, n) { return a + n; }, 0) })"#)
        .expect("eval fixture");
    assert_eq!(out, r#"{"sum":3}"#);
}

#[test]
fn storage_callbacks_bridge_to_host() {
    let mut engine = JscFactory::new()
        .create(storage_host())
        .expect("create jsc engine");
    let out = engine
        .eval_to_string(
            r#"(function () {
                storageSet("fixture.storage", "v");
                var stored = storageGet("fixture.storage");
                var counter = 1;
                counter = counter + 1;
                return JSON.stringify({ counter: counter, echo: "ok", storage: stored });
            })()"#,
        )
        .expect("eval business fixture");
    assert_eq!(out, r#"{"counter":2,"echo":"ok","storage":"v"}"#);
}
