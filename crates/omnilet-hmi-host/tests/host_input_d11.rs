use omnilet_hmi_host::clipboard::{ClipboardBackend, ClipboardError};
use omnilet_hmi_host::host_input::{
    EditKey, HostImeEvent, HostInputAdapter, HostInputEvent, HostInputOutcome, HostModifiers,
    HostShortcut, HostWindowAction, ImeCursorArea,
};
use omnilet_hmi_host::keymap::{BindingKey, EditAction, KeyChord, KeybindingSet};
use omnilet_hmi_host::runtime::DynamicError;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::{InputCaretPixels, ViewportSize};
use omnilet_render::DamageRect;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({
  first: 'INITIAL',
  inputCount: 0,
  focusCount: 0,
  blurCount: 0,
  lastValue: '',
})
createPage({
  state,
  methods: {
    onFirstInput(ev) {
      state.inputCount++
      state.lastValue = ev.value
      if (ev.value === 'boom') throw new Error('input boom')
      state.first = ev.value
    },
    onFirstFocus(ev) { state.focusCount++; state.lastValue = ev.value },
    onFirstBlur(ev) { state.blurCount++; state.lastValue = ev.value },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: {
      width: 300,
      height: 200,
      flexDirection: 'column',
      padding: 8,
      gap: 4,
      fill: '#f0f0f0',
    },
    children: [
      {
        uid: '2',
        role: 'input',
        style: {
          width: 284,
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
          value: s.first,
          placeholder: 'First',
          input: 'onFirstInput',
          focus: 'onFirstFocus',
          blur: 'onFirstBlur',
        },
        children: [],
      },
    ],
  })
}
"#;

#[derive(Default)]
struct BackendState {
    text: Option<String>,
    writes: Vec<String>,
    read_error: bool,
    write_error: bool,
    ignore_write: bool,
}

struct SharedBackend {
    state: Arc<Mutex<BackendState>>,
}

impl ClipboardBackend for SharedBackend {
    fn read_text(&mut self) -> Result<Option<String>, ClipboardError> {
        let state = self.state.lock().expect("backend lock");
        if state.read_error {
            Err(ClipboardError::Io("read boom".into()))
        } else {
            Ok(state.text.clone())
        }
    }
    fn write_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        let mut state = self.state.lock().expect("backend lock");
        state.writes.push(text.to_string());
        if state.write_error {
            return Err(ClipboardError::Unavailable("write boom".into()));
        }
        if !state.ignore_write {
            state.text = Some(text.to_string());
        }
        Ok(())
    }
}

fn viewport() -> ViewportSize {
    ViewportSize {
        width: 300,
        height: 200,
    }
}

fn new_session(initial: &str) -> DynamicSession {
    let script = SCRIPT.replace("'INITIAL'", &format!("'{initial}'"));
    DynamicSession::load(&script, viewport()).expect("session load")
}

fn state(session: &DynamicSession) -> Value {
    serde_json::from_str(session.state_json()).expect("state json")
}

fn rect_of(session: &DynamicSession, uid: &str) -> DamageRect {
    session
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .unwrap_or_else(|| panic!("missing node {uid}"))
        .rect
}

fn center(session: &DynamicSession, uid: &str) -> (f32, f32) {
    let rect = rect_of(session, uid);
    (
        rect.x as f32 + rect.width as f32 / 2.0,
        rect.y as f32 + rect.height as f32 / 2.0,
    )
}

fn caret(session: &DynamicSession) -> InputCaretPixels {
    session
        .input_caret()
        .expect("caret query")
        .expect("focused caret")
}

fn area(pixels: InputCaretPixels) -> ImeCursorArea {
    ImeCursorArea {
        x: pixels.x,
        y: pixels.y,
        width: pixels.width,
        height: pixels.height,
    }
}

fn cursor_areas(actions: &[HostWindowAction]) -> Vec<ImeCursorArea> {
    actions
        .iter()
        .filter_map(|action| match action {
            HostWindowAction::SetImeCursorArea(area) => Some(*area),
            HostWindowAction::SetImeAllowed(_) => None,
        })
        .collect()
}

fn assert_caret_actions_exact(actions: &[HostWindowAction], session: &DynamicSession) {
    let expected = area(caret(session));
    for action_area in cursor_areas(actions) {
        assert_eq!(action_area, expected);
    }
}

fn adapter_with_backend() -> (HostInputAdapter, Arc<Mutex<BackendState>>) {
    let shared = Arc::new(Mutex::new(BackendState::default()));
    let adapter = HostInputAdapter::new().with_clipboard_backend(Box::new(SharedBackend {
        state: shared.clone(),
    }));
    (adapter, shared)
}

fn focus(adapter: &mut HostInputAdapter, session: &mut DynamicSession) -> HostInputOutcome {
    let (x, y) = center(session, "2");
    let outcome = adapter
        .handle(session, HostInputEvent::PointerTap { x, y })
        .expect("focus");
    assert_eq!(session.editor().focused_uid(), Some("2"));
    outcome
}

fn chord_event(key: BindingKey, modifiers: HostModifiers, repeat: bool) -> HostInputEvent {
    HostInputEvent::Chord {
        chord: KeyChord::new(key, modifiers).expect("valid chord"),
        repeat,
    }
}

fn ctrl(key: BindingKey) -> HostInputEvent {
    chord_event(
        key,
        HostModifiers {
            control: true,
            ..Default::default()
        },
        false,
    )
}

fn ctrl_shift(key: BindingKey) -> HostInputEvent {
    chord_event(
        key,
        HostModifiers {
            control: true,
            shift: true,
            ..Default::default()
        },
        false,
    )
}

fn text_event(text: &str) -> HostInputEvent {
    HostInputEvent::Key {
        key: None,
        text: Some(text.to_string()),
        repeat: false,
    }
}

fn key_event(key: EditKey, repeat: bool) -> HostInputEvent {
    HostInputEvent::Key {
        key: Some(key),
        text: None,
        repeat,
    }
}

fn modifiers_event(control: bool, shift: bool, alt: bool, super_key: bool) -> HostInputEvent {
    HostInputEvent::Modifiers(HostModifiers {
        shift,
        control,
        alt,
        super_key,
    })
}

fn char_key(ch: char) -> BindingKey {
    BindingKey::Char(ch)
}

#[test]
fn adapter_default_and_custom_keybindings() {
    let mut session = new_session("ab");
    let mut adapter = HostInputAdapter::new();
    focus(&mut adapter, &mut session);
    adapter
        .handle(&mut session, text_event("xy"))
        .expect("type xy");
    assert_eq!(session.editor().value(), "abxy");

    adapter
        .handle(&mut session, ctrl(char_key('z')))
        .expect("undo chord");
    assert_eq!(session.editor().value(), "ab");
    adapter
        .handle(&mut session, ctrl(char_key('y')))
        .expect("redo chord");
    assert_eq!(session.editor().value(), "abxy");
    adapter
        .handle(&mut session, ctrl(char_key('z')))
        .expect("undo again");
    adapter
        .handle(&mut session, ctrl_shift(char_key('z')))
        .expect("redo shift chord");
    assert_eq!(session.editor().value(), "abxy");

    let selected = adapter
        .handle(&mut session, ctrl(char_key('a')))
        .expect("select all chord");
    assert_eq!(session.editor().selection(), Some((0, 4)));
    assert!(selected.input.is_some());
    assert_caret_actions_exact(&selected.actions, &session);

    adapter
        .handle(&mut session, ctrl(BindingKey::Named(EditKey::Left)))
        .expect("word left collapses selection");
    assert_eq!(session.editor().cursor(), 0);
    assert_eq!(session.editor().selection(), None);
    adapter
        .handle(&mut session, ctrl(BindingKey::Named(EditKey::Right)))
        .expect("word right");
    assert_eq!(session.editor().cursor(), 4);
    let deleted = adapter
        .handle(&mut session, ctrl(BindingKey::Named(EditKey::Backspace)))
        .expect("delete word left chord");
    assert_eq!(session.editor().value(), "");
    assert_eq!(session.editor().cursor(), 0);
    assert!(deleted.input.is_some());
    assert_caret_actions_exact(&deleted.actions, &session);

    let mut set = KeybindingSet::default_editing();
    let custom = KeyChord::new(
        char_key('c'),
        HostModifiers {
            control: true,
            shift: true,
            ..Default::default()
        },
    )
    .expect("custom chord");
    set.bind(custom, EditAction::Copy)
        .expect("bind custom copy");
    let shared = Arc::new(Mutex::new(BackendState::default()));
    let mut adapter = HostInputAdapter::new()
        .with_keybindings(set)
        .with_clipboard_backend(Box::new(SharedBackend {
            state: shared.clone(),
        }));
    assert_eq!(
        adapter.keybindings().action_for(&custom),
        Some(EditAction::Copy)
    );
    let mut session = new_session("ab");
    focus(&mut adapter, &mut session);
    adapter
        .handle(&mut session, ctrl(char_key('a')))
        .expect("select all");
    let input_before = state(&session)["inputCount"].as_u64().expect("input count");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Chord {
                chord: custom,
                repeat: false,
            },
        )
        .expect("custom copy chord");
    assert_eq!(session.editor().selection(), Some((0, 2)));
    assert_eq!(session.editor().value(), "ab");
    assert_eq!(
        state(&session)["inputCount"],
        json!(input_before),
        "copy must not emit input callback"
    );
    assert_eq!(
        shared.lock().expect("backend lock").writes,
        vec!["ab".to_string()]
    );
}

#[test]
fn adapter_clipboard_actions_and_caret_actions() {
    let mut session = new_session("ab");
    let (mut adapter, shared) = adapter_with_backend();
    focus(&mut adapter, &mut session);
    adapter
        .handle(&mut session, text_event(" cd"))
        .expect("type");
    assert_eq!(session.editor().value(), "ab cd");
    assert_eq!(state(&session)["inputCount"], json!(1));

    let selected = adapter
        .handle(&mut session, ctrl(char_key('a')))
        .expect("select all");
    assert_caret_actions_exact(&selected.actions, &session);
    let copied = adapter
        .handle(&mut session, ctrl(char_key('c')))
        .expect("copy");
    assert!(
        copied.input.is_none(),
        "copy must not emit an input outcome"
    );
    assert_eq!(session.editor().value(), "ab cd");
    assert_eq!(session.editor().selection(), Some((0, 5)));
    assert_eq!(state(&session)["inputCount"], json!(1));
    assert_caret_actions_exact(&copied.actions, &session);
    {
        let state = shared.lock().expect("backend lock");
        assert_eq!(state.writes, vec!["ab cd".to_string()]);
        assert_eq!(state.text.as_deref(), Some("ab cd"));
    }

    adapter
        .handle(&mut session, key_event(EditKey::End, false))
        .expect("collapse selection at end");
    assert_eq!(session.editor().selection(), None);
    shared.lock().expect("backend lock").text = Some("XY".to_string());
    let pasted = adapter
        .handle(&mut session, ctrl(char_key('v')))
        .expect("paste system text");
    assert_eq!(session.editor().value(), "ab cdXY");
    assert_eq!(session.editor().cursor(), 7);
    assert_eq!(session.editor().selection(), None);
    assert_eq!(state(&session)["inputCount"], json!(2));
    assert!(pasted.input.is_some());
    assert_caret_actions_exact(&pasted.actions, &session);
    adapter
        .handle(&mut session, ctrl(char_key('z')))
        .expect("undo paste");
    assert_eq!(session.editor().value(), "ab cd");

    adapter
        .handle(&mut session, ctrl(char_key('a')))
        .expect("select all for cut");
    let cut = adapter
        .handle(&mut session, ctrl(char_key('x')))
        .expect("cut");
    assert_eq!(session.editor().value(), "");
    assert_eq!(session.editor().selection(), None);
    assert_eq!(state(&session)["inputCount"], json!(4));
    assert!(cut.input.is_some());
    assert_caret_actions_exact(&cut.actions, &session);
    {
        let state = shared.lock().expect("backend lock");
        assert_eq!(state.writes, vec!["ab cd".to_string(), "ab cd".to_string()]);
        assert_eq!(state.text.as_deref(), Some("ab cd"));
    }

    shared.lock().expect("backend lock").text = None;
    let pasted_internal = adapter
        .handle(&mut session, ctrl(char_key('v')))
        .expect("paste internal fallback");
    assert_eq!(session.editor().value(), "ab cd");
    assert_eq!(state(&session)["inputCount"], json!(5));
    assert_caret_actions_exact(&pasted_internal.actions, &session);

    adapter
        .handle(&mut session, ctrl(char_key('a')))
        .expect("select all second cut");
    adapter
        .handle(&mut session, ctrl(char_key('x')))
        .expect("second cut");
    assert_eq!(session.editor().value(), "");
    shared.lock().expect("backend lock").read_error = true;
    let pasted_error = adapter
        .handle(&mut session, ctrl(char_key('v')))
        .expect("paste internal on read error");
    assert_eq!(session.editor().value(), "ab cd");
    assert_eq!(state(&session)["inputCount"], json!(7));
    assert_caret_actions_exact(&pasted_error.actions, &session);
}

#[test]
fn adapter_cut_rollback_preserves_clipboard_and_pixels() {
    let mut session = new_session("boomX");
    let (mut adapter, shared) = adapter_with_backend();
    focus(&mut adapter, &mut session);
    adapter
        .handle(&mut session, ctrl(char_key('a')))
        .expect("select all");
    adapter
        .handle(&mut session, ctrl(char_key('c')))
        .expect("copy prior");
    {
        let state = shared.lock().expect("backend lock");
        assert_eq!(state.writes, vec!["boomX".to_string()]);
    }
    adapter
        .handle(&mut session, key_event(EditKey::End, false))
        .expect("collapse");
    adapter
        .handle(&mut session, key_event(EditKey::Left, false))
        .expect("move left");
    assert_eq!(session.editor().cursor(), 4);
    adapter
        .handle(&mut session, modifiers_event(false, true, false, false))
        .expect("shift modifiers");
    adapter
        .handle(&mut session, key_event(EditKey::Right, false))
        .expect("extend selection");
    adapter
        .handle(&mut session, modifiers_event(false, false, false, false))
        .expect("clear modifiers");
    assert_eq!(session.editor().selection(), Some((4, 5)));
    let pixels = session.frame_rgba().to_vec();
    let state_json = session.state_json().to_string();
    let caret_before = caret(&session);
    let failed = adapter.handle(&mut session, ctrl(char_key('x')));
    assert!(matches!(failed, Err(DynamicError::Handler(_))));
    assert_eq!(session.editor().value(), "boomX");
    assert_eq!(session.editor().selection(), Some((4, 5)));
    assert_eq!(session.editor().cursor(), 5);
    assert_eq!(session.frame_rgba(), pixels.as_slice());
    assert_eq!(session.state_json(), state_json);
    assert_eq!(caret(&session), caret_before);
    {
        let mut state = shared.lock().expect("backend lock");
        assert_eq!(
            state.writes,
            vec!["boomX".to_string()],
            "failed cut must not write clipboard"
        );
        state.text = None;
    }
    adapter
        .handle(&mut session, key_event(EditKey::End, false))
        .expect("collapse after failure");
    adapter
        .handle(&mut session, modifiers_event(false, false, false, false))
        .expect("clear modifiers after failure");
    let pasted = adapter
        .handle(&mut session, ctrl(char_key('v')))
        .expect("paste prior clipboard");
    assert_eq!(
        pasted.input.expect("paste outcome").value.as_deref(),
        Some("boomXboomX")
    );
    assert_eq!(session.editor().value(), "boomXboomX");
}

#[test]
fn adapter_preedit_repeat_and_unbound_noop() {
    let mut session = new_session("ab");
    let (mut adapter, shared) = adapter_with_backend();
    focus(&mut adapter, &mut session);
    adapter
        .handle(&mut session, text_event("x"))
        .expect("type x");
    assert_eq!(session.editor().value(), "abx");
    let repeat_undo = adapter
        .handle(
            &mut session,
            chord_event(
                char_key('z'),
                HostModifiers {
                    control: true,
                    ..Default::default()
                },
                true,
            ),
        )
        .expect("repeat undo ignored");
    assert!(repeat_undo.input.is_none());
    assert_eq!(session.editor().value(), "abx");
    let unbound = adapter
        .handle(&mut session, ctrl(char_key('q')))
        .expect("unbound chord");
    assert!(unbound.input.is_none());
    assert_eq!(session.editor().value(), "abx");
    let repeat_delete = adapter
        .handle(
            &mut session,
            chord_event(
                BindingKey::Named(EditKey::Backspace),
                HostModifiers {
                    control: true,
                    ..Default::default()
                },
                true,
            ),
        )
        .expect("repeat delete ignored");
    assert!(repeat_delete.input.is_none());
    assert_eq!(session.editor().value(), "abx");

    adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit {
                text: "ni".into(),
                cursor: Some(1),
            }),
        )
        .expect("preedit");
    assert!(session.editor().preedit().is_some());
    let value_before = session.editor().value().to_string();
    let cursor_before = session.editor().cursor();
    let selection_before = session.editor().selection();
    for event in [
        ctrl(char_key('a')),
        ctrl(char_key('c')),
        ctrl(char_key('x')),
        ctrl(char_key('v')),
        ctrl(char_key('z')),
        ctrl(BindingKey::Named(EditKey::Left)),
        ctrl(BindingKey::Named(EditKey::Backspace)),
        ctrl_shift(char_key('c')),
    ] {
        let out = adapter
            .handle(&mut session, event)
            .expect("bound action blocked by preedit");
        assert!(out.input.is_none());
        assert_eq!(session.editor().value(), value_before);
        assert_eq!(session.editor().cursor(), cursor_before);
        assert_eq!(session.editor().selection(), selection_before);
        assert!(session.editor().preedit().is_some());
    }
    assert!(shared.lock().expect("backend lock").writes.is_empty());

    let repeat_escape = adapter
        .handle(&mut session, key_event(EditKey::Escape, true))
        .expect("repeat escape ignored");
    assert!(repeat_escape.input.is_none());
    assert!(session.editor().preedit().is_some());
    let cancel = adapter
        .handle(&mut session, key_event(EditKey::Escape, false))
        .expect("escape cancels preedit");
    assert!(cancel.input.is_some());
    assert_eq!(session.editor().preedit(), None);
    assert_eq!(session.editor().value(), value_before);

    adapter
        .handle(&mut session, ctrl(char_key('a')))
        .expect("select all");
    assert_eq!(session.editor().selection(), Some((0, 3)));
    let unbound_copy = adapter
        .handle(&mut session, ctrl_shift(char_key('c')))
        .expect("unbound chord variant ignored");
    assert!(unbound_copy.input.is_none());
    assert!(shared.lock().expect("backend lock").writes.is_empty());
    assert_eq!(session.editor().selection(), Some((0, 3)));

    adapter
        .handle(&mut session, modifiers_event(true, false, false, false))
        .expect("control modifiers");
    let legacy_text = adapter
        .handle(&mut session, text_event("c"))
        .expect("legacy control key noop");
    assert!(legacy_text.input.is_none());
    assert_eq!(session.editor().value(), value_before);
    let legacy_key = adapter
        .handle(&mut session, key_event(EditKey::Backspace, false))
        .expect("legacy control backspace noop");
    assert!(legacy_key.input.is_none());
    assert_eq!(session.editor().value(), value_before);
    assert_eq!(session.editor().selection(), Some((0, 3)));
    adapter
        .handle(&mut session, modifiers_event(false, false, false, false))
        .expect("clear modifiers");
}

#[test]
fn adapter_legacy_shortcut_compatibility() {
    let mut session = new_session("ab");
    let mut adapter = HostInputAdapter::new();
    focus(&mut adapter, &mut session);
    adapter
        .handle(&mut session, text_event("x"))
        .expect("type x");
    assert_eq!(session.editor().value(), "abx");
    let undo = adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::Undo,
                repeat: false,
            },
        )
        .expect("legacy undo");
    assert!(undo.input.is_some());
    assert_eq!(session.editor().value(), "ab");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::Redo,
                repeat: false,
            },
        )
        .expect("legacy redo");
    assert_eq!(session.editor().value(), "abx");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::SelectAll,
                repeat: false,
            },
        )
        .expect("legacy select all");
    assert_eq!(session.editor().selection(), Some((0, 3)));
    let repeated = adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::Undo,
                repeat: true,
            },
        )
        .expect("legacy repeat ignored");
    assert!(repeated.input.is_none());
    assert_eq!(session.editor().value(), "abx");
    adapter
        .handle(&mut session, modifiers_event(false, false, true, false))
        .expect("alt modifiers");
    let alt_ignored = adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::Undo,
                repeat: false,
            },
        )
        .expect("legacy alt ignored");
    assert!(alt_ignored.input.is_none());
    assert_eq!(session.editor().value(), "abx");
    adapter
        .handle(&mut session, modifiers_event(false, false, false, false))
        .expect("clear modifiers");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit {
                text: "ni".into(),
                cursor: None,
            }),
        )
        .expect("preedit");
    let preedit_ignored = adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::SelectAll,
                repeat: false,
            },
        )
        .expect("legacy shortcut blocked by preedit");
    assert!(preedit_ignored.input.is_none());
    assert_eq!(session.editor().selection(), Some((0, 3)));
    adapter
        .handle(&mut session, key_event(EditKey::Escape, false))
        .expect("cancel preedit");
    assert_eq!(session.editor().preedit(), None);
}
