use omnilet_hmi_host::runtime::{DynamicError, DynamicRuntime, apply_patch_checked};
use omnilet_patch::{Op, PATCH_SCHEMA_VERSION, Patch};
use serde_json::{Value, json};

fn script(body: &str) -> String {
    format!(
        "const {{ reactive, ref, computed, watch, createPage }} = require('omnilet-hmi-runtime.js')\n{body}\n"
    )
}

fn boot(body: &str) -> DynamicRuntime {
    let mut rt = DynamicRuntime::new(&script(body)).expect("runtime new");
    rt.load().expect("runtime load");
    rt
}

fn state(rt: &DynamicRuntime) -> Value {
    serde_json::from_str(&rt.state_json().expect("state json")).expect("state parse")
}

#[test]
fn facade_boots_without_dom_and_exposes_words() {
    let rt = boot(
        r#"
const state = reactive({
  win: typeof window,
  doc: typeof document,
  words: [typeof reactive, typeof ref, typeof computed, typeof watch, typeof createPage].join(','),
})
createPage({ state, methods: {}, onLoad() {} })
"#,
    );
    let s = state(&rt);
    assert_eq!(s["win"], "undefined");
    assert_eq!(s["doc"], "undefined");
    assert_eq!(s["words"], "function,function,function,function,function");
}

#[test]
fn reactive_tracks_nested_delete_and_normalizes_arrays_in_patch() {
    let mut rt = boot(
        r#"
const state = reactive({
  nested: { a: 1 },
  list: [{ done: false }],
  groups: { items: [1, 2] },
  gone: 7,
})
function mutate() {
  state.nested.a = 2
  state.list[0].done = true
  state.groups.items.push(3)
  state.list.push({ done: false })
  delete state.gone
}
createPage({ state, methods: { mutate }, onLoad() {} })
"#,
    );
    let before = state(&rt);
    rt.invoke("1", "mutate", 0).expect("invoke mutate");
    let patch = rt.take_patch().expect("take patch").expect("patch present");
    assert_eq!(patch.schema_version, PATCH_SCHEMA_VERSION);
    assert!(patch.validate().is_ok());
    let op_paths: Vec<&str> = patch
        .ops
        .iter()
        .map(|op| match op {
            Op::Set { path, .. } | Op::Delete { path } => path.as_str(),
        })
        .collect();
    assert_eq!(op_paths, vec!["/nested/a", "/groups/items", "/list", "/gone"]);
    let after = apply_patch_checked(&before, &patch).expect("apply patch");
    assert_eq!(after["nested"]["a"], 2);
    assert_eq!(after["list"][0]["done"], true);
    assert_eq!(after["list"].as_array().map(Vec::len), Some(2));
    assert_eq!(after["groups"]["items"], json!([1, 2, 3]));
    assert!(after.get("gone").is_none());
    let current = state(&rt);
    assert_eq!(current["groups"]["items"], json!([1, 2, 3]));
}

#[test]
fn reactive_array_methods_splice_pop_and_delete_normalize_to_array_root() {
    let mut rt = boot(
        r#"
const state = reactive({ list: [1, 2, 3] })
function editList() {
  state.list.push(4)
  state.list.splice(1, 1)
  state.list.pop()
}
createPage({ state, methods: { editList }, onLoad() {} })
"#,
    );
    rt.invoke("1", "editList", 0).expect("invoke");
    let patch = rt.take_patch().expect("patch").expect("some");
    assert_eq!(patch.ops.len(), 1);
    assert_eq!(
        patch.ops[0],
        Op::Set { path: "/list".into(), value: json!([1, 3]) }
    );
}

#[test]
fn ref_computed_watch_and_api_removal_semantics() {
    let mut rt = boot(
        r#"
let evals = 0
const state = reactive({ n: 1 })
const count = ref(5)
const twice = computed(() => { evals++; return state.n * 2 })
const log = []
watch(() => state.n, (nv, ov) => { log.push([nv, ov]); state.watchLog = JSON.stringify(log) })
function probe() {
  state.first = twice.value
  state.second = twice.value
  state.evalsAfterTwo = evals
  let ro = 'none'
  try { twice.value = 99 } catch (e) { ro = 'readonly' }
  state.readonly = ro
  state.n = 2
  state.third = twice.value
  state.evalsAfterChange = evals
  state.refBefore = count.value
  count.value = 7
  state.refAfter = count.value
  state.multiLog = null
}
function multi() {
  state.n = 3
  state.n = 4
}
function badApis() {
  const out = {}
  try { watch(() => state.n, () => {}, { deep: true }); out.watchOptions = 'no-throw' } catch (e) { out.watchOptions = 'throw' }
  try { computed(() => 1, { lazy: true }); out.computedOptions = 'no-throw' } catch (e) { out.computedOptions = 'throw' }
  try { reactive(1); out.reactivePrimitive = 'no-throw' } catch (e) { out.reactivePrimitive = 'throw' }
  try { ref(1, 2); out.refExtra = 'no-throw' } catch (e) { out.refExtra = 'throw' }
  try { require('fs'); out.requireOther = 'no-throw' } catch (e) { out.requireOther = 'throw' }
  out.watchEffect = String(globalThis.require('omnilet-hmi-runtime.js').watchEffect)
  state.facts = JSON.stringify(out)
}
createPage({ state, methods: { probe, multi, badApis }, onLoad() {} })
"#,
    );
    rt.invoke("1", "probe", 0).expect("probe");
    let s = state(&rt);
    assert_eq!(s["first"], 2);
    assert_eq!(s["second"], 2);
    assert_eq!(s["evalsAfterTwo"], 1, "computed is lazy and cached");
    assert_eq!(s["readonly"], "readonly");
    assert_eq!(s["third"], 4);
    assert_eq!(s["evalsAfterChange"], 2, "dependency change invalidates cache");
    assert_eq!(s["refBefore"], 5);
    assert_eq!(s["refAfter"], 7);
    let patch = rt.take_patch().expect("patch").expect("some");
    let paths: Vec<&str> = patch
        .ops
        .iter()
        .map(|op| match op {
            Op::Set { path, .. } | Op::Delete { path } => path.as_str(),
        })
        .collect();
    assert!(paths.contains(&"/n"));
    assert!(!paths.iter().any(|p| p.starts_with("/list")));

    rt.invoke("1", "multi", 0).expect("multi");
    let s = state(&rt);
    assert_eq!(s["watchLog"], "[[2,1],[4,2]]", "watch fires once per event tick with new/old");
    let patch = rt.take_patch().expect("patch").expect("some");
    assert_eq!(patch.ops.iter().filter(|op| matches!(op, Op::Set { path, .. } if path == "/n")).count(), 1);
    assert!(patch.ops.iter().any(|op| matches!(op, Op::Set { path, .. } if path == "/watchLog")));

    rt.invoke("1", "badApis", 0).expect("badApis");
    let facts = state(&rt)["facts"].as_str().expect("facts").to_string();
    assert_eq!(
        facts,
        r#"{"watchOptions":"throw","computedOptions":"throw","reactivePrimitive":"throw","refExtra":"throw","requireOther":"throw","watchEffect":"undefined"}"#
    );
}

#[test]
fn ref_exposed_in_state_records_path_and_patches() {
    let mut rt = boot(
        r#"
const r = ref(1)
const state = reactive({ r })
function bumpRef() { r.value = 3 }
function bumpProxy() { state.r = 4 }
createPage({ state, methods: { bumpRef, bumpProxy }, onLoad() {} })
"#,
    );
    rt.invoke("1", "bumpRef", 0).expect("bumpRef");
    let patch = rt.take_patch().expect("patch").expect("some");
    assert_eq!(patch.ops, vec![Op::Set { path: "/r".into(), value: json!(3) }]);
    rt.invoke("1", "bumpProxy", 0).expect("bumpProxy");
    let patch = rt.take_patch().expect("patch").expect("some");
    assert_eq!(patch.ops, vec![Op::Set { path: "/r".into(), value: json!(4) }]);
}

#[test]
fn emitted_shape_page_flows_patch_and_render() {
    let mut rt = boot(
        r#"
const state = reactive({ count: 0, list: [{ id: 1 }] })
createPage({
  state,
  methods: {
    inc() { state.count++ },
    add() { state.list.push({ id: state.list.length + 1 }) },
    remove() { state.list.pop() },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: { width: 375, height: 667, flexDirection: 'column', padding: 8, gap: 8 },
    children: [{
      uid: '2',
      role: 'text',
      style: { width: 359, height: 32, flexDirection: 'column', padding: 0, gap: 0, textColor: '#000000', fontSize: 16 },
      text: String(s.count) + ':' + String(s.list.length),
      children: [],
    }],
  })
}
"#,
    );
    let initial = state(&rt);
    assert_eq!(initial, json!({ "count": 0, "list": [{ "id": 1 }] }));
    let tree_json = rt
        .render_tree_json(&rt.state_json().expect("state"))
        .expect("render initial");
    let tree: Value = serde_json::from_str(&tree_json).expect("tree parse");
    assert_eq!(tree["children"][0]["text"], "0:1");

    rt.invoke("2", "inc", 0).expect("invoke inc");
    let patch = rt.take_patch().expect("patch").expect("some");
    assert_eq!(patch, Patch::new(vec![Op::Set { path: "/count".into(), value: json!(1) }]));
    let host = apply_patch_checked(&initial, &patch).expect("apply host");
    rt.set_applied_seq(1);
    let tree_json = rt
        .render_tree_json(&serde_json::to_string(&host).expect("host json"))
        .expect("render after inc");
    let tree: Value = serde_json::from_str(&tree_json).expect("tree parse");
    assert_eq!(tree["children"][0]["text"], "1:1");

    rt.invoke("2", "add", 1).expect("invoke add");
    let patch = rt.take_patch().expect("patch").expect("some");
    assert_eq!(
        patch.ops,
        vec![Op::Set {
            path: "/list".into(),
            value: json!([{ "id": 1 }, { "id": 2 }]),
        }]
    );
    let host = apply_patch_checked(&host, &patch).expect("apply add");
    rt.set_applied_seq(2);
    rt.invoke("2", "remove", 2).expect("invoke remove");
    let patch = rt.take_patch().expect("patch").expect("some");
    assert_eq!(
        patch.ops,
        vec![Op::Set { path: "/list".into(), value: json!([{ "id": 1 }]) }]
    );
    let _host = apply_patch_checked(&host, &patch).expect("apply remove");
    assert_eq!(state(&rt)["count"], 1);
}

#[test]
fn repeated_writes_coalesce_delete_and_invalid_patch_errors() {
    let mut rt = boot(
        r#"
const state = reactive({ n: 0, obj: { a: 1 } })
function writeTwice() { state.n = 1; state.n = 2 }
function delObj() { delete state.obj }
createPage({ state, methods: { writeTwice, delObj }, onLoad() {} })
"#,
    );
    rt.invoke("1", "writeTwice", 0).expect("writeTwice");
    let patch = rt.take_patch().expect("patch").expect("some");
    assert_eq!(patch.ops, vec![Op::Set { path: "/n".into(), value: json!(2) }]);
    rt.invoke("1", "delObj", 0).expect("delObj");
    let patch = rt.take_patch().expect("patch").expect("some");
    assert_eq!(patch.ops, vec![Op::Delete { path: "/obj".into() }]);

    let bad_version = Patch { schema_version: 2, ops: vec![] };
    let err = apply_patch_checked(&json!({ "a": 1 }), &bad_version).expect_err("bad version");
    assert!(matches!(err, DynamicError::InvalidPatch(_)));
    let bad_path = Patch::new(vec![Op::Set { path: "no-slash".into(), value: json!(1) }]);
    let err = apply_patch_checked(&json!({ "a": 1 }), &bad_path).expect_err("bad path");
    assert!(matches!(err, DynamicError::InvalidPatch(_)));
    assert!(rt.render_tree_json("{bad").is_err());
    assert!(rt.restore_state_json("{bad").is_err());
}

#[test]
fn unknown_method_target_stale_seq_and_exception_restore() {
    let mut rt = boot(
        r#"
const state = reactive({ n: 0, list: [1] })
function ok() { state.n = 1 }
function boom() { state.n = 99; state.list.push(2); throw new Error('boom') }
createPage({ state, methods: { ok, boom }, onLoad() {} })
"#,
    );
    let committed = rt.state_json().expect("state");
    let err = rt.invoke("1", "missing", 0).expect_err("unknown method");
    assert!(matches!(err, DynamicError::UnknownMethod(_)), "unexpected error: {err:?}");
    let err = rt.invoke("", "ok", 0).expect_err("invalid target");
    assert!(matches!(err, DynamicError::InvalidTarget(_)));
    rt.set_applied_seq(1);
    let err = rt.invoke("1", "ok", 0).expect_err("stale view seq");
    assert!(matches!(err, DynamicError::StaleViewSeq { expected: 1, got: 0 }));
    assert_eq!(rt.state_json().expect("state"), committed);

    rt.set_applied_seq(0);
    let err = rt.invoke("1", "boom", 0).expect_err("handler exception");
    assert!(matches!(err, DynamicError::Handler(_)));
    assert_eq!(state(&rt)["n"], 99, "failed handler mutated JS state before restore");
    rt.restore_state_json(&committed).expect("restore");
    assert_eq!(rt.state_json().expect("restored"), committed);
    assert!(rt.take_patch().expect("dirty cleared").is_none());

    // Candidate failure path: changes staged, then discarded by restore, then a clean update.
    rt.invoke("1", "ok", 0).expect("ok");
    assert!(rt.take_patch().expect("patch").is_some());
    rt.restore_state_json(&committed).expect("restore candidate");
    assert!(rt.take_patch().expect("no leftover dirty").is_none());
    rt.invoke("1", "ok", 0).expect("ok again");
    let patch = rt.take_patch().expect("patch").expect("some");
    assert_eq!(patch.ops, vec![Op::Set { path: "/n".into(), value: json!(1) }]);
}
