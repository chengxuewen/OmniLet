use omnilet_hmi_host::runtime::DynamicError;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::ViewportSize;
use omnilet_render::{DamageRect, DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle};

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({
  count: 0,
  list: [{ id: 'a', name: 'A' }, { id: 'b', name: 'B' }],
  extra: 1,
})
createPage({
  state,
  methods: {
    inc() { state.count++ },
    add() { state.list.push({ id: 'c', name: 'C' }) },
    spliceOne() { state.list.splice(1, 1) },
    popOne() { state.list.pop() },
    removeFirst() { state.list.shift() },
    delExtra() { delete state.extra },
    overflow() { for (var i = 0; i < 40; i++) state.list.push({ id: 'x' + i, name: 'X' }) },
    dup() { state.list = [{ id: 'z', name: 'Z' }, { id: 'z', name: 'Z2' }] },
    boom() { state.count = 99; state.list.push({ id: 'boom', name: 'B' }); throw new Error('boom') },
    badTree() { state.breakTree = true },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  if (s.breakTree) return '{bad'
  function textNode(uid, text) {
    return { uid: uid, role: 'text', style: { width: 192, height: 20, flexDirection: 'column', padding: 0, gap: 0, textColor: '#112233', fontSize: 14 }, text: text, children: [] }
  }
  function button(uid, tap, label, width) {
    return { uid: uid, role: 'button', style: { width: width, height: 30, flexDirection: 'row', padding: 0, gap: 0, fill: '#3366ff', textColor: '#ffffff', fontSize: 12 }, text: label, tap: tap, children: [] }
  }
  var children = [
    textNode('2', String(s.count)),
    button('3', 'inc', 'inc', 100),
    button('4', 'missing', 'missing', 100),
    button('5', 'boom', 'boom', 100),
    button('6', 'add', 'add', 100),
    button('7', 'spliceOne', 'splice', 100),
    button('8', 'popOne', 'pop', 100),
    button('9', 'delExtra', 'del', 100),
    button('10', 'overflow', 'overflow', 100),
    button('11', 'dup', 'dup', 100),
    button('12', 'badTree', 'bad', 100),
  ]
  var seen = Object.create(null)
  for (var i = 0; i < s.list.length; i++) {
    var item = s.list[i]
    if (item === null || item === undefined || item.id === undefined || item.id === null) throw new Error('empty v-for key')
    var key = String(item.id)
    if (key === '') throw new Error('empty v-for key')
    if (seen[key] === true) throw new Error('duplicate v-for key: ' + key)
    seen[key] = true
    children.push(button('6/' + key, 'removeFirst', String(item.name), 150))
  }
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: { width: 200, height: 800, flexDirection: 'column', padding: 4, gap: 4, fill: '#f0f0f0' },
    children: children,
  })
}
"#;

fn session() -> DynamicSession {
    DynamicSession::load(SCRIPT, ViewportSize { width: 200, height: 800 }).expect("session load")
}

fn center(session: &DynamicSession, uid: &str) -> (f32, f32) {
    let rect = session
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .unwrap_or_else(|| panic!("missing node {uid}"))
        .rect;
    (
        rect.x as f32 + rect.width as f32 / 2.0,
        rect.y as f32 + rect.height as f32 / 2.0,
    )
}

fn text_of(session: &DynamicSession, uid: &str) -> Option<String> {
    fn walk(node: &omnilet_hmi_render::dynamic::DynamicNode, uid: &str) -> Option<String> {
        if node.uid == uid {
            return node.text.clone();
        }
        node.children.iter().find_map(|child| walk(child, uid))
    }
    walk(session.tree(), uid)
}

fn uids(session: &DynamicSession) -> Vec<String> {
    session.frame().nodes.iter().map(|node| node.uid.clone()).collect()
}

struct StubRenderer {
    damage: Option<DamageReport>,
    rects: Vec<DamageRect>,
}

impl Renderer for StubRenderer {
    fn attach(&mut self, _surface: SurfaceHandle) -> Result<(), RenderError> {
        Ok(())
    }
    fn submit(&mut self, _commands: RenderCommands<'_>) -> Result<(), RenderError> {
        Ok(())
    }
    fn report_damage(&mut self, damage: DamageReport) {
        self.damage = Some(damage);
    }
    fn report_damage_rects(&mut self, rects: &[DamageRect]) {
        self.rects = rects.to_vec();
    }
}

#[test]
fn tap_inside_button_updates_frame_and_two_taps_keep_seq_order() {
    let mut session = session();
    assert_eq!(text_of(&session, "2").as_deref(), Some("0"));
    let (x, y) = center(&session, "3");
    let first = session.tap_at(x, y).expect("tap 1");
    assert_eq!(first.target.as_deref(), Some("3"));
    let outcome = first.outcome.expect("outcome 1");
    assert_eq!(outcome.seq, 1);
    assert_eq!(outcome.patch.ops.len(), 1);
    assert_eq!(outcome.patch.schema_version, 1);
    assert_eq!(text_of(&session, "2").as_deref(), Some("1"));
    assert_eq!(session.last_applied_seq(), 1);
    let has_text_1 = session.display_list().ops.iter().any(|op| {
        matches!(op, omnilet_displaylist::Op::DrawTextV3 { text, .. } if text == "1")
    });
    assert!(has_text_1, "new DisplayList shows updated text");

    let (x, y) = center(&session, "3");
    let second = session.tap_at(x, y).expect("tap 2");
    let outcome = second.outcome.expect("outcome 2");
    assert_eq!(outcome.seq, 2);
    assert_eq!(text_of(&session, "2").as_deref(), Some("2"));

    let before = session.frame().clone();
    let ignored = session.tap_at(250.0, 900.0).expect("outside");
    assert!(ignored.target.is_none() && ignored.outcome.is_none());
    assert_eq!(session.frame(), &before);
    let root_hit = session.tap_at(190.0, 790.0).expect("root background");
    assert!(root_hit.target.is_none());
    assert_eq!(session.frame(), &before);
}

#[test]
fn hit_ids_map_to_current_stable_uid_after_list_removal() {
    let mut session = session();
    assert_eq!(
        uids(&session),
        vec![
            "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "6/a", "6/b"
        ]
    );
    let (x, y) = center(&session, "6/a");
    let first = session.tap_at(x, y).expect("tap item a");
    assert_eq!(first.target.as_deref(), Some("6/a"));
    let outcome = first.outcome.expect("outcome");
    assert_eq!(outcome.seq, 1);
    assert!(outcome.patch.ops.iter().any(|op| matches!(
        op,
        omnilet_patch::Op::Set { path, value }
            if path == "/list" && value.as_array().map(Vec::len) == Some(1)
    )));
    assert!(uids(&session).contains(&"6/b".to_string()));
    assert!(!uids(&session).contains(&"6/a".to_string()));
    let (x, y) = center(&session, "6/b");
    let second = session.tap_at(x, y).expect("tap item b");
    assert_eq!(second.target.as_deref(), Some("6/b"));
    let outcome = second.outcome.expect("outcome");
    assert_eq!(outcome.seq, 2);
    assert!(outcome.patch.ops.iter().any(|op| matches!(
        op,
        omnilet_patch::Op::Set { path, value }
            if path == "/list" && value.as_array().map(Vec::len) == Some(0)
    )));
}

#[test]
fn hit_id_zero_and_out_of_range_fail_closed() {
    let mut session = session();
    let node_count = session.frame().nodes.len() as u32;
    let err = session.tap_hit_id(0).expect_err("hit id zero");
    assert!(matches!(err, DynamicError::InvalidTarget(_)));
    let err = session.tap_hit_id(node_count + 1).expect_err("hit id out of range");
    assert!(matches!(err, DynamicError::InvalidTarget(_)));
    let err = session.apply_event("no-such-uid").expect_err("unknown target");
    assert!(matches!(err, DynamicError::InvalidTarget(_)));
    assert_eq!(session.last_applied_seq(), 0);
    assert_eq!(text_of(&session, "2").as_deref(), Some("0"));
}

#[test]
fn stale_or_future_view_seq_is_held_until_state_is_applied() {
    let mut session = session();
    session.submit_event(1, "3").expect("submit future");
    assert!(session.drain_event().expect("drain future").is_none());
    assert_eq!(text_of(&session, "2").as_deref(), Some("0"), "no handler call before view_seq applied");
    assert_eq!(session.last_applied_seq(), 0);

    session.submit_event(0, "3").expect("submit ready");
    let first = session.drain_event().expect("drain ready").expect("ready outcome");
    assert_eq!(first.seq, 1);
    assert_eq!(text_of(&session, "2").as_deref(), Some("1"));

    let held = session.drain_event().expect("drain held").expect("held outcome");
    assert_eq!(held.seq, 2);
    assert_eq!(text_of(&session, "2").as_deref(), Some("2"));
}

#[test]
fn unknown_unbound_exception_and_candidate_failures_keep_last_good_frame_and_seq() {
    let mut session = session();
    let initial_frame = session.frame().clone();
    let initial_rgba = session.frame_rgba().to_vec();
    let initial_state = session.state_json().to_string();

    let err = session.apply_event("4").expect_err("missing method");
    assert!(matches!(err, DynamicError::UnknownMethod(_)));
    let err = session.apply_event("2").expect_err("node without tap binding");
    assert!(matches!(err, DynamicError::InvalidTarget(_)));
    let err = session.apply_event("5").expect_err("script exception");
    assert!(matches!(err, DynamicError::Handler(_)));
    assert_eq!(session.frame(), &initial_frame);
    assert_eq!(session.frame_rgba(), initial_rgba.as_slice());
    assert_eq!(session.state_json(), initial_state.as_str());
    assert_eq!(session.last_applied_seq(), 0);

    let err = session.apply_event("10").expect_err("layout overflow");
    assert!(matches!(err, DynamicError::Layout(_)));
    assert_eq!(session.frame(), &initial_frame);
    assert_eq!(session.frame_rgba(), initial_rgba.as_slice());
    assert_eq!(session.state_json(), initial_state.as_str());
    assert_eq!(session.last_applied_seq(), 0);
    assert!(session.damage_rects().is_empty());

    let err = session.apply_event("11").expect_err("duplicate key");
    assert!(matches!(err, DynamicError::Tree(_) | DynamicError::Render(_)));
    assert_eq!(session.frame(), &initial_frame);
    assert_eq!(session.last_applied_seq(), 0);

    let err = session.apply_event("12").expect_err("invalid tree JSON");
    assert!(matches!(err, DynamicError::Render(_)));
    assert_eq!(session.frame(), &initial_frame);
    assert_eq!(session.last_applied_seq(), 0);

    let outcome = session.apply_event("3").expect("valid update after failures");
    assert_eq!(outcome.seq, 1, "no seq burned by failed updates");
    assert_eq!(text_of(&session, "2").as_deref(), Some("1"));
}

#[test]
fn array_mutations_emit_whole_array_set_patches_and_render_lists() {
    let mut session = session();
    let outcome = session.apply_event("6").expect("add");
    assert_eq!(outcome.seq, 1);
    assert!(matches!(
        &outcome.patch.ops[..],
        [omnilet_patch::Op::Set { path, value }]
            if path == "/list" && value.as_array().map(Vec::len) == Some(3)
    ));
    assert!(uids(&session).contains(&"6/c".to_string()));

    let outcome = session.apply_event("7").expect("splice");
    assert_eq!(outcome.seq, 2);
    assert!(matches!(
        &outcome.patch.ops[..],
        [omnilet_patch::Op::Set { path, value }]
            if path == "/list" && value.as_array().map(Vec::len) == Some(2)
    ));
    assert!(!uids(&session).contains(&"6/b".to_string()));
    assert!(uids(&session).contains(&"6/c".to_string()));

    let outcome = session.apply_event("8").expect("pop");
    assert_eq!(outcome.seq, 3);
    assert!(matches!(
        &outcome.patch.ops[..],
        [omnilet_patch::Op::Set { path, value }]
            if path == "/list" && value.as_array().map(Vec::len) == Some(1)
    ));

    let outcome = session.apply_event("9").expect("delete object property");
    assert_eq!(outcome.seq, 4);
    assert!(matches!(
        &outcome.patch.ops[..],
        [omnilet_patch::Op::Delete { path }] if path == "/extra"
    ));
}

#[test]
fn damage_rects_cover_changed_text_and_full_redraw_is_false() {
    let mut session = session();
    let (x, y) = center(&session, "3");
    let outcome = session
        .tap_at(x, y)
        .expect("tap")
        .outcome
        .expect("outcome");
    assert!(!outcome.full_redraw);
    let expected_text_rect = session
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == "2")
        .expect("text node")
        .rect;
    assert_eq!(session.damage_rects(), &[expected_text_rect]);
    assert_eq!(outcome.damage_rects, vec![expected_text_rect]);

    let mut stub = StubRenderer { damage: None, rects: Vec::new() };
    session.report_damage_to(&mut stub);
    assert_eq!(stub.damage.map(|d| d.full_redraw), Some(false));
    assert_eq!(stub.rects, vec![expected_text_rect]);
}
