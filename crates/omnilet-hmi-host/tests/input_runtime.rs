use omnilet_hmi_host::runtime::{DynamicError, DynamicRuntime};
use serde_json::{Value, json};

fn boot(body: &str) -> DynamicRuntime {
    let script = format!(
        "const {{ reactive, ref, computed, watch, createPage }} = require('omnilet-hmi-runtime.js')\n{body}\n"
    );
    let mut rt = DynamicRuntime::new(&script).expect("runtime new");
    rt.load().expect("runtime load");
    rt
}

fn state(rt: &DynamicRuntime) -> Value {
    serde_json::from_str(&rt.state_json().expect("state json")).expect("state parse")
}

const PAGE: &str = r#"
const state = reactive({
  windows: typeof window,
  documents: typeof document,
  processes: typeof process,
  calls: 0,
  argc: -1,
  keys: '',
  type: '',
  value: '',
  plain: -1,
})
function onEvent(ev) {
  state.calls++
  state.argc = arguments.length
  state.keys = Object.keys(ev).sort().join(',')
  state.type = ev.type
  state.value = ev.value
}
function onPlain() {
  state.plain = arguments.length
}
function probeArity() {
  try {
    globalThis.__omniletInvoke('onPlain', '{}', 1)
  } catch (err) {
    state.arityError = String(err && err.message ? err.message : err)
  }
}
createPage({ state, methods: { onEvent, onPlain, probeArity }, onLoad() {} })
"#;

#[test]
fn event_payload_reaches_method_and_existing_invoke_stays_zero_arg() {
    let mut rt = boot(PAGE);
    let initial = state(&rt);
    assert_eq!(initial["windows"], "undefined");
    assert_eq!(initial["documents"], "undefined");
    assert_eq!(initial["processes"], "undefined");
    rt.invoke_with_event("1", "onEvent", 0, r#"{"type":"input","value":"ab"}"#)
        .expect("invoke with event");
    let patch = rt.take_patch().expect("patch").expect("some");
    assert!(patch.validate().is_ok());
    let after = state(&rt);
    assert_eq!(after["calls"], json!(1));
    assert_eq!(after["argc"], json!(1));
    assert_eq!(after["keys"], json!("type,value"));
    assert_eq!(after["type"], json!("input"));
    assert_eq!(after["value"], json!("ab"));
    let before_plain = state(&rt);
    rt.invoke("1", "onPlain", 0).expect("plain invoke");
    let after_plain = state(&rt);
    assert_eq!(after_plain["plain"], json!(0));
    assert_eq!(before_plain["plain"], json!(-1));
}

#[test]
fn invalid_event_payloads_targets_methods_and_sequences_fail_closed() {
    let mut rt = boot(PAGE);
    for payload in ["{bad", "[]", "1", "\"x\"", "null", "true"] {
        let err = rt
            .invoke_with_event("1", "onEvent", 0, payload)
            .expect_err("bad payload rejected");
        assert!(
            matches!(err, DynamicError::Handler(_)),
            "payload {payload} gave {err:?}"
        );
    }
    let after_bad = state(&rt);
    assert_eq!(after_bad["calls"], json!(0));
    assert!(matches!(
        rt.invoke_with_event("1", "missing", 0, "{}"),
        Err(DynamicError::UnknownMethod(_))
    ));
    assert!(matches!(
        rt.invoke_with_event("", "onEvent", 0, "{}"),
        Err(DynamicError::InvalidTarget(_))
    ));
    assert!(matches!(
        rt.invoke_with_event("1", "onEvent", 7, "{}"),
        Err(DynamicError::StaleViewSeq { expected: 0, got: 7 })
    ));
    let script = "const { reactive, createPage } = require('omnilet-hmi-runtime.js')\nconst state = reactive({})\ncreatePage({ state, methods: {}, onLoad() {} })\n";
    let mut unloaded = DynamicRuntime::new(script).expect("runtime new");
    assert!(matches!(
        unloaded.invoke_with_event("1", "onEvent", 0, "{}"),
        Err(DynamicError::NotLoaded)
    ));
    rt.invoke("1", "probeArity", 0).expect("probe arity");
    let after_probe = state(&rt);
    assert!(
        after_probe["arityError"].as_str().is_some_and(|msg| msg.contains("expects")),
        "arity error missing: {after_probe}"
    );
}
