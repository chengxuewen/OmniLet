use omnilet_hmi_host::host_input::{
    EditKey, HostImeEvent, HostInputAdapter, HostInputEvent, HostModifiers, HostWindowAction,
    ImeCursorArea,
};
use omnilet_hmi_host::runtime::DynamicError;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::ViewportSize;
use serde_json::{Value, json};

const FIXTURE_SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({
  first: '',
  second: '',
  inputCount: 0,
  confirmCount: 0,
  focusCount: 0,
  blurCount: 0,
  lastType: '',
  lastValue: '',
})
createPage({
  state,
  methods: {
    onFirstInput(ev) { state.inputCount++; state.lastType = ev.type; state.lastValue = ev.value; state.first = ev.value },
    onFirstConfirm(ev) { state.confirmCount++; state.lastType = ev.type; state.lastValue = ev.value },
    onFirstFocus(ev) { state.focusCount++; state.lastType = ev.type; state.lastValue = ev.value },
    onFirstBlur(ev) { state.blurCount++; state.lastType = ev.type; state.lastValue = ev.value },
    onSecondInput(ev) { state.inputCount++; state.lastType = ev.type; state.lastValue = ev.value; state.second = ev.value },
    onSecondConfirm(ev) { state.confirmCount++; state.lastType = ev.type; state.lastValue = ev.value },
    onSecondFocus(ev) { state.focusCount++; state.lastType = ev.type; state.lastValue = ev.value },
    onSecondBlur(ev) { state.blurCount++; state.lastType = ev.type; state.lastValue = ev.value },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  function inputNode(uid, value, placeholder, inputMethod, confirmMethod, focusMethod, blurMethod) {
    return {
      uid: uid,
      role: 'input',
      style: {
        width: 344,
        height: 40,
        flexDirection: 'row',
        padding: 8,
        gap: 0,
        fill: '#ffffff',
        stroke: '#cccccc',
        strokeWidth: 1,
        textColor: '#112233',
        fontSize: 16,
      },
      input: {
        value: value,
        placeholder: placeholder,
        input: inputMethod,
        confirm: confirmMethod,
        focus: focusMethod,
        blur: blurMethod,
      },
      children: [],
    }
  }
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: { width: 360, height: 240, flexDirection: 'column', padding: 8, gap: 8, fill: '#f0f0f0' },
    children: [
      inputNode('2', s.first, 'First', 'onFirstInput', 'onFirstConfirm', 'onFirstFocus', 'onFirstBlur'),
      inputNode('3', s.second, 'Second', 'onSecondInput', 'onSecondConfirm', 'onSecondFocus', 'onSecondBlur'),
    ],
  })
}
"#;

const FAIL_BLUR_SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({
  first: '',
  second: '',
  inputCount: 0,
  confirmCount: 0,
  focusCount: 0,
  blurCount: 0,
  lastType: '',
  lastValue: '',
})
createPage({
  state,
  methods: {
    onFirstInput(ev) { state.inputCount++; state.lastType = ev.type; state.lastValue = ev.value; state.first = ev.value },
    onFirstConfirm(ev) { state.confirmCount++; state.lastType = ev.type; state.lastValue = ev.value },
    onFirstFocus(ev) { state.focusCount++; state.lastType = ev.type; state.lastValue = ev.value },
    onFirstBlur(ev) { state.blurCount++; throw new Error('blur boom') },
    onSecondInput(ev) { state.inputCount++; state.lastType = ev.type; state.lastValue = ev.value; state.second = ev.value },
    onSecondConfirm(ev) { state.confirmCount++; state.lastType = ev.type; state.lastValue = ev.value },
    onSecondFocus(ev) { state.focusCount++; state.lastType = ev.type; state.lastValue = ev.value },
    onSecondBlur(ev) { state.blurCount++; throw new Error('blur boom second') },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  function inputNode(uid, value, placeholder, inputMethod, confirmMethod, focusMethod, blurMethod) {
    return {
      uid: uid,
      role: 'input',
      style: {
        width: 344,
        height: 40,
        flexDirection: 'row',
        padding: 8,
        gap: 0,
        fill: '#ffffff',
        stroke: '#cccccc',
        strokeWidth: 1,
        textColor: '#112233',
        fontSize: 16,
      },
      input: {
        value: value,
        placeholder: placeholder,
        input: inputMethod,
        confirm: confirmMethod,
        focus: focusMethod,
        blur: blurMethod,
      },
      children: [],
    }
  }
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: { width: 360, height: 240, flexDirection: 'column', padding: 8, gap: 8, fill: '#f0f0f0' },
    children: [
      inputNode('2', s.first, 'First', 'onFirstInput', 'onFirstConfirm', 'onFirstFocus', 'onFirstBlur'),
      inputNode('3', s.second, 'Second', 'onSecondInput', 'onSecondConfirm', 'onSecondFocus', 'onSecondBlur'),
    ],
  })
}
"#;

fn load(script: &str) -> DynamicSession {
    DynamicSession::load(script, ViewportSize { width: 360, height: 240 }).expect("load session")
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

fn area_of(session: &DynamicSession, uid: &str) -> ImeCursorArea {
    if session.editor().focused_uid() == Some(uid) {
        let pixels = session.input_caret().expect("caret query").expect("focused caret");
        return ImeCursorArea { x: pixels.x, y: pixels.y, width: pixels.width, height: pixels.height };
    }
    let rect = session
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .unwrap_or_else(|| panic!("missing node {uid}"))
        .rect;
    ImeCursorArea {
        x: u32::try_from(rect.x + 8).expect("nonnegative x"),
        y: u32::try_from(rect.y + 8).expect("nonnegative y"),
        width: 1,
        height: rect.height - 16,
    }
}

fn state(session: &DynamicSession) -> Value {
    serde_json::from_str(session.state_json()).expect("state json")
}

fn tap(session: &mut DynamicSession, adapter: &mut HostInputAdapter, uid: &str) {
    let (x, y) = center(session, uid);
    adapter
        .handle(session, HostInputEvent::PointerTap { x, y })
        .expect("tap input");
}

#[test]
fn pointer_focus_blur_emits_ime_actions() {
    let mut session = load(FIXTURE_SCRIPT);
    let mut adapter = HostInputAdapter::new();
    assert!(!adapter.ime_allowed());
    assert!(!adapter.composing());
    assert_eq!(adapter.modifiers(), HostModifiers::default());
    let first_area = area_of(&session, "2");
    let (x, y) = center(&session, "2");
    let focused = adapter
        .handle(&mut session, HostInputEvent::PointerTap { x, y })
        .expect("focus first");
    let input = focused.input.expect("focus input outcome");
    assert_eq!(input.focused.as_deref(), Some("2"));
    assert_eq!(
        focused.actions,
        vec![
            HostWindowAction::SetImeAllowed(true),
            HostWindowAction::SetImeCursorArea(first_area),
        ]
    );
    assert!(adapter.ime_allowed());
    assert_eq!(session.editor().focused_uid(), Some("2"));
    let outside = adapter
        .handle(&mut session, HostInputEvent::PointerTap { x: 500.0, y: 500.0 })
        .expect("tap outside");
    let input = outside.input.expect("blur input outcome");
    assert_eq!(input.focused, None);
    assert_eq!(outside.actions, vec![HostWindowAction::SetImeAllowed(false)]);
    assert!(!adapter.ime_allowed());
    assert_eq!(session.editor().focused_uid(), None);
}

#[test]
fn key_text_editing_modifiers_and_repeat_contract() {
    let mut session = load(FIXTURE_SCRIPT);
    let mut adapter = HostInputAdapter::new();
    tap(&mut session, &mut adapter, "2");
    let inserted = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: None, text: Some("ab".into()), repeat: false },
        )
        .expect("insert ab");
    assert_eq!(inserted.input.expect("insert outcome").value.as_deref(), Some("ab"));
    assert_eq!(state(&session)["inputCount"], json!(1));
    let left = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Left), text: None, repeat: false },
        )
        .expect("left");
    assert_eq!(left.input.expect("left outcome").value.as_deref(), Some("ab"));
    assert_eq!(session.editor().cursor(), 1);
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Home), text: None, repeat: false },
        )
        .expect("home");
    assert_eq!(session.editor().cursor(), 0);
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::End), text: None, repeat: false },
        )
        .expect("end");
    assert_eq!(session.editor().cursor(), 2);
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Right), text: None, repeat: false },
        )
        .expect("right");
    assert_eq!(session.editor().cursor(), 2);
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Backspace), text: None, repeat: false },
        )
        .expect("backspace");
    assert_eq!(session.editor().value(), "a");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Home), text: None, repeat: false },
        )
        .expect("home delete");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Delete), text: None, repeat: false },
        )
        .expect("delete");
    assert_eq!(session.editor().value(), "");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: None, text: Some("xy".into()), repeat: false },
        )
        .expect("insert xy");
    let confirm = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Enter), text: None, repeat: false },
        )
        .expect("enter");
    assert!(confirm.input.is_some());
    assert_eq!(state(&session)["confirmCount"], json!(1));
    assert_eq!(state(&session)["lastType"], json!("confirm"));
    assert_eq!(state(&session)["lastValue"], json!("xy"));
    adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit { text: "ni".into(), cursor: None }),
        )
        .expect("preedit");
    assert!(adapter.composing());
    let escape = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Escape), text: None, repeat: false },
        )
        .expect("escape");
    assert!(escape.input.is_some());
    assert!(!adapter.composing());
    assert_eq!(session.editor().preedit(), None);
    let invalid_text = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: None, text: Some("\t".into()), repeat: false },
        )
        .expect("control text ignored");
    assert!(invalid_text.input.is_none());
    assert_eq!(session.editor().value(), "xy");

    for modifiers in [
        HostModifiers { control: true, ..HostModifiers::default() },
        HostModifiers { alt: true, ..HostModifiers::default() },
        HostModifiers { super_key: true, ..HostModifiers::default() },
    ] {
        let update = adapter
            .handle(&mut session, HostInputEvent::Modifiers(modifiers))
            .expect("modifiers");
        assert!(update.input.is_none());
        assert_eq!(adapter.modifiers(), modifiers);
        let blocked_text = adapter
            .handle(
                &mut session,
                HostInputEvent::Key { key: None, text: Some("z".into()), repeat: false },
            )
            .expect("blocked text");
        assert!(blocked_text.input.is_none());
        let blocked_key = adapter
            .handle(
                &mut session,
                HostInputEvent::Key { key: Some(EditKey::Backspace), text: None, repeat: false },
            )
            .expect("blocked key");
        assert!(blocked_key.input.is_none());
        assert_eq!(session.editor().value(), "xy");
        adapter
            .handle(&mut session, HostInputEvent::Modifiers(HostModifiers::default()))
            .expect("clear modifiers");
    }
    adapter
        .handle(
            &mut session,
            HostInputEvent::Modifiers(HostModifiers { shift: true, ..HostModifiers::default() }),
        )
        .expect("shift");
    let backtab = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::BackTab), text: None, repeat: false },
        )
        .expect("backtab");
    assert_eq!(backtab.input.expect("backtab outcome").focused.as_deref(), Some("3"));
    adapter
        .handle(&mut session, HostInputEvent::Modifiers(HostModifiers::default()))
        .expect("clear shift");

    let mut session = load(FIXTURE_SCRIPT);
    let mut adapter = HostInputAdapter::new();
    tap(&mut session, &mut adapter, "2");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: None, text: Some("ab".into()), repeat: false },
        )
        .expect("insert for repeat");
    let confirms_before = state(&session)["confirmCount"].as_u64().unwrap_or(0);
    let enter_repeat = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Enter), text: None, repeat: true },
        )
        .expect("repeat enter");
    assert!(enter_repeat.input.is_none());
    assert_eq!(state(&session)["confirmCount"].as_u64(), Some(confirms_before));
    let tab_repeat = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Tab), text: None, repeat: true },
        )
        .expect("repeat tab");
    assert!(tab_repeat.input.is_none());
    assert_eq!(session.editor().focused_uid(), Some("2"));
    let backtab_repeat = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::BackTab), text: None, repeat: true },
        )
        .expect("repeat backtab");
    assert!(backtab_repeat.input.is_none());
    assert_eq!(session.editor().focused_uid(), Some("2"));
    adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit { text: "ni".into(), cursor: None }),
        )
        .expect("preedit repeat");
    let escape_repeat = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Escape), text: None, repeat: true },
        )
        .expect("repeat escape");
    assert!(escape_repeat.input.is_none());
    assert!(adapter.composing());
    let escape_cancel = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Escape), text: None, repeat: false },
        )
        .expect("escape repeat cancel");
    assert!(escape_cancel.input.is_some());
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: None, text: Some("c".into()), repeat: true },
        )
        .expect("repeat text");
    assert_eq!(session.editor().value(), "abc");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Backspace), text: None, repeat: true },
        )
        .expect("repeat backspace");
    assert_eq!(session.editor().value(), "ab");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Left), text: None, repeat: true },
        )
        .expect("repeat left");
    assert_eq!(session.editor().cursor(), 1);
}

#[test]
fn ime_lifecycle_notifications_and_preedit_precedence() {
    let mut session = load(FIXTURE_SCRIPT);
    let mut adapter = HostInputAdapter::new();
    let early = adapter
        .handle(&mut session, HostInputEvent::Ime(HostImeEvent::Enabled))
        .expect("early enabled");
    assert!(early.input.is_none());
    assert!(early.actions.is_empty());
    assert_eq!(session.editor().focused_uid(), None);
    assert!(!adapter.ime_allowed());
    tap(&mut session, &mut adapter, "2");
    let first_area = area_of(&session, "2");
    let enabled = adapter
        .handle(&mut session, HostInputEvent::Ime(HostImeEvent::Enabled))
        .expect("enabled");
    assert!(enabled.input.is_none());
    assert!(enabled.actions.is_empty());
    assert_eq!(session.editor().focused_uid(), Some("2"));
    assert!(adapter.ime_allowed());
    let preedit = adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit { text: "ni".into(), cursor: None }),
        )
        .expect("preedit");
    assert!(preedit.input.is_some());
    assert_eq!(preedit.actions, vec![HostWindowAction::SetImeCursorArea(area_of(&session, "2"))]);
    assert!(adapter.composing());
    assert_eq!(state(&session)["inputCount"], json!(0));
    let ignored_text = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: None, text: Some("z".into()), repeat: false },
        )
        .expect("text ignored while composing");
    assert!(ignored_text.input.is_none());
    let ignored_key = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Backspace), text: None, repeat: false },
        )
        .expect("key ignored while composing");
    assert!(ignored_key.input.is_none());
    let ignored_arrow = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Left), text: None, repeat: false },
        )
        .expect("arrow ignored while composing");
    assert!(ignored_arrow.input.is_none());
    assert!(adapter.composing());
    assert_eq!(state(&session)["inputCount"], json!(0));
    assert_eq!(session.editor().value(), "");
    let cancel = adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit { text: String::new(), cursor: None }),
        )
        .expect("empty preedit cancels");
    assert!(cancel.input.is_some());
    assert_eq!(cancel.actions, vec![HostWindowAction::SetImeCursorArea(first_area)]);
    assert!(!adapter.composing());
    assert_eq!(session.editor().preedit(), None);
    adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit { text: "ni".into(), cursor: Some(2) }),
        )
        .expect("preedit before commit");
    let committed = adapter
        .handle(&mut session, HostInputEvent::Ime(HostImeEvent::Commit("\u{4f60}".into())))
        .expect("commit");
    let commit_input = committed.input.expect("commit input");
    assert_eq!(commit_input.value.as_deref(), Some("\u{4f60}"));
    assert_eq!(committed.actions, vec![HostWindowAction::SetImeCursorArea(area_of(&session, "2"))]);
    assert!(!adapter.composing());
    assert_eq!(state(&session)["inputCount"], json!(1));
    adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit { text: "ni".into(), cursor: None }),
        )
        .expect("preedit before disabled");
    assert!(adapter.composing());
    let disabled = adapter
        .handle(&mut session, HostInputEvent::Ime(HostImeEvent::Disabled))
        .expect("disabled");
    assert!(disabled.input.is_some());
    assert!(disabled.actions.is_empty());
    assert!(!adapter.composing());
    assert_eq!(session.editor().preedit(), None);
    assert!(adapter.ime_allowed());
    let reenabled = adapter
        .handle(&mut session, HostInputEvent::Ime(HostImeEvent::Enabled))
        .expect("reenabled");
    assert!(reenabled.input.is_none());
    assert_eq!(reenabled.actions, vec![HostWindowAction::SetImeCursorArea(area_of(&session, "2"))]);
    assert!(adapter.ime_allowed());
    let enabled_again = adapter
        .handle(&mut session, HostInputEvent::Ime(HostImeEvent::Enabled))
        .expect("enabled again");
    assert!(enabled_again.actions.is_empty());
}

#[test]
fn focus_switch_resets_ime_and_avoids_duplicate_actions() {
    let mut session = load(FIXTURE_SCRIPT);
    let mut adapter = HostInputAdapter::new();
    let first_area = area_of(&session, "2");
    let second_area = area_of(&session, "3");
    let (x, y) = center(&session, "2");
    let focused = adapter
        .handle(&mut session, HostInputEvent::PointerTap { x, y })
        .expect("focus first");
    assert_eq!(
        focused.actions,
        vec![
            HostWindowAction::SetImeAllowed(true),
            HostWindowAction::SetImeCursorArea(first_area),
        ]
    );
    let tab = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Tab), text: None, repeat: false },
        )
        .expect("tab to second");
    assert_eq!(
        tab.actions,
        vec![
            HostWindowAction::SetImeAllowed(false),
            HostWindowAction::SetImeAllowed(true),
            HostWindowAction::SetImeCursorArea(second_area),
        ]
    );
    assert_eq!(session.editor().focused_uid(), Some("3"));
    assert!(adapter.ime_allowed());
    let (sx, sy) = center(&session, "3");
    let repeat_tap = adapter
        .handle(&mut session, HostInputEvent::PointerTap { x: sx, y: sy })
        .expect("tap same focused input");
    assert!(repeat_tap.actions.is_empty());
    let local = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: Some(EditKey::Left), text: None, repeat: false },
        )
        .expect("local cursor key");
    assert!(local.actions.is_empty());
    let same_modifiers = adapter
        .handle(&mut session, HostInputEvent::Modifiers(HostModifiers::default()))
        .expect("same modifiers");
    assert!(same_modifiers.actions.is_empty());
}

#[test]
fn window_focus_loss_blurs_and_disables_ime() {
    let mut session = load(FIXTURE_SCRIPT);
    let mut adapter = HostInputAdapter::new();
    tap(&mut session, &mut adapter, "2");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit { text: "ni".into(), cursor: None }),
        )
        .expect("preedit before window blur");
    assert!(adapter.composing());
    let lost = adapter
        .handle(&mut session, HostInputEvent::Focused(false))
        .expect("window focus lost");
    let input = lost.input.expect("blur outcome");
    assert_eq!(input.focused, None);
    assert_eq!(lost.actions, vec![HostWindowAction::SetImeAllowed(false)]);
    assert_eq!(session.editor().focused_uid(), None);
    assert!(!adapter.composing());
    assert!(!adapter.ime_allowed());
    assert_eq!(state(&session)["blurCount"], json!(1));
    let regained = adapter
        .handle(&mut session, HostInputEvent::Focused(true))
        .expect("window focus gained");
    assert!(regained.input.is_none());
    assert!(regained.actions.is_empty());
    assert_eq!(session.editor().focused_uid(), None);
    assert!(!adapter.ime_allowed());
}

#[test]
fn blur_failure_is_atomic_and_resyncs_on_focus_gain() {
    let mut session = load(FAIL_BLUR_SCRIPT);
    let mut adapter = HostInputAdapter::new();
    tap(&mut session, &mut adapter, "2");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: None, text: Some("ab".into()), repeat: false },
        )
        .expect("insert ab");
    let baseline_state = session.state_json().to_string();
    let baseline_seq = session.last_applied_seq();
    let baseline_frame = session.frame().clone();
    let first_area = area_of(&session, "2");
    let failed = adapter.handle(&mut session, HostInputEvent::Focused(false));
    assert!(matches!(failed, Err(DynamicError::Handler(_))));
    assert_eq!(session.state_json(), baseline_state);
    assert_eq!(session.last_applied_seq(), baseline_seq);
    assert_eq!(session.frame(), &baseline_frame);
    assert_eq!(session.editor().focused_uid(), Some("2"));
    assert_eq!(session.editor().value(), "ab");
    assert!(!adapter.ime_allowed());
    assert_eq!(adapter.modifiers(), HostModifiers::default());
    let regained = adapter
        .handle(&mut session, HostInputEvent::Focused(true))
        .expect("focus gain resync");
    assert!(regained.input.is_none());
    assert_eq!(
        regained.actions,
        vec![
            HostWindowAction::SetImeAllowed(true),
            HostWindowAction::SetImeCursorArea(first_area),
        ]
    );
    assert_eq!(session.editor().focused_uid(), Some("2"));
    assert_eq!(session.editor().value(), "ab");
    assert!(adapter.ime_allowed());
}

#[test]
fn session_errors_are_atomic_and_following_valid_events_recover() {
    let mut session = load(FIXTURE_SCRIPT);
    let mut adapter = HostInputAdapter::new();
    tap(&mut session, &mut adapter, "2");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: None, text: Some("ab".into()), repeat: false },
        )
        .expect("insert ab");
    let shifted = HostModifiers { shift: true, ..HostModifiers::default() };
    adapter
        .handle(&mut session, HostInputEvent::Modifiers(shifted))
        .expect("shift modifiers");
    let baseline_state = session.state_json().to_string();
    let baseline_seq = session.last_applied_seq();
    let baseline_frame = session.frame().clone();
    let baseline_value = session.editor().value().to_string();
    let baseline_focus = session.editor().focused_uid().map(str::to_string);
    let invalid_cursor = adapter.handle(
        &mut session,
        HostInputEvent::Ime(HostImeEvent::Preedit { text: "ni".into(), cursor: Some(9) }),
    );
    assert!(matches!(invalid_cursor, Err(DynamicError::Input(_))));
    assert_eq!(session.state_json(), baseline_state);
    assert_eq!(session.last_applied_seq(), baseline_seq);
    assert_eq!(session.frame(), &baseline_frame);
    assert_eq!(session.editor().value(), baseline_value);
    assert_eq!(session.editor().focused_uid().map(str::to_string), baseline_focus);
    assert_eq!(adapter.modifiers(), shifted);
    assert!(!adapter.ime_allowed());
    let recovered = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: None, text: Some("c".into()), repeat: false },
        )
        .expect("valid text after error");
    assert!(recovered.input.is_some());
    assert_eq!(
        recovered.actions,
        vec![
            HostWindowAction::SetImeAllowed(true),
            HostWindowAction::SetImeCursorArea(area_of(&session, "2")),
        ]
    );
    assert_eq!(session.editor().value(), "abc");
    let baseline_state = session.state_json().to_string();
    let baseline_seq = session.last_applied_seq();
    let baseline_frame = session.frame().clone();
    let nul_preedit = adapter.handle(
        &mut session,
        HostInputEvent::Ime(HostImeEvent::Preedit { text: "a\0b".into(), cursor: None }),
    );
    assert!(matches!(nul_preedit, Err(DynamicError::Input(_))));
    assert_eq!(session.state_json(), baseline_state);
    assert_eq!(session.last_applied_seq(), baseline_seq);
    assert_eq!(session.frame(), &baseline_frame);
    assert_eq!(session.editor().value(), "abc");
    assert!(!adapter.ime_allowed());
    let valid_preedit = adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit { text: "ok".into(), cursor: None }),
        )
        .expect("valid preedit after error");
    assert!(valid_preedit.input.is_some());
    assert_eq!(
        valid_preedit.actions,
        vec![
            HostWindowAction::SetImeAllowed(true),
            HostWindowAction::SetImeCursorArea(area_of(&session, "2")),
        ]
    );
    assert!(adapter.composing());
    adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit { text: String::new(), cursor: None }),
        )
        .expect("cancel preedit");
    let baseline_state = session.state_json().to_string();
    let baseline_seq = session.last_applied_seq();
    let baseline_frame = session.frame().clone();
    let overlong_preedit = adapter.handle(
        &mut session,
        HostInputEvent::Ime(HostImeEvent::Preedit { text: "x".repeat(257), cursor: None }),
    );
    assert!(matches!(overlong_preedit, Err(DynamicError::Input(_))));
    assert_eq!(session.state_json(), baseline_state);
    assert_eq!(session.last_applied_seq(), baseline_seq);
    assert_eq!(session.frame(), &baseline_frame);
    assert_eq!(session.editor().value(), "abc");
    assert!(!adapter.ime_allowed());
    let baseline_state = session.state_json().to_string();
    let baseline_seq = session.last_applied_seq();
    let baseline_frame = session.frame().clone();
    let overlong_text = adapter.handle(
        &mut session,
        HostInputEvent::Key { key: None, text: Some("x".repeat(1025)), repeat: false },
    );
    assert!(matches!(overlong_text, Err(DynamicError::Input(_))));
    assert_eq!(session.state_json(), baseline_state);
    assert_eq!(session.last_applied_seq(), baseline_seq);
    assert_eq!(session.frame(), &baseline_frame);
    assert_eq!(session.editor().value(), "abc");
    assert_eq!(adapter.modifiers(), shifted);
    assert!(!adapter.ime_allowed());
    let final_recovery = adapter
        .handle(
            &mut session,
            HostInputEvent::Key { key: None, text: Some("d".into()), repeat: false },
        )
        .expect("valid text after overlong error");
    assert_eq!(final_recovery.actions.len(), 2);
    assert_eq!(session.editor().value(), "abcd");
}
