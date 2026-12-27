use omnilet_hmi_host::host_input::{
    EditKey, HostImeEvent, HostInputAdapter, HostInputEvent, HostModifiers, HostWindowAction,
    ImeCursorArea,
};
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::{InputCaretPixels, ViewportSize};
use omnilet_hmi_render::font::{FontRegistry, shape_text};
use serde_json::json;

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({ first: '', second: '', inputCount: 0, confirmCount: 0 })
createPage({
  state,
  methods: {
    onFirstInput(ev) { state.inputCount++; state.first = ev.value },
    onSecondInput(ev) { state.inputCount++; state.second = ev.value },
    onFirstConfirm(ev) { state.confirmCount++ },
    onSecondConfirm(ev) { state.confirmCount++ },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  function inputNode(uid, value, placeholder, inputMethod, confirmMethod) {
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
      input: { value: value, placeholder: placeholder, input: inputMethod, confirm: confirmMethod },
      children: [],
    }
  }
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: { width: 360, height: 240, flexDirection: 'column', padding: 8, gap: 8, fill: '#f0f0f0' },
    children: [
      inputNode('2', s.first, 'First', 'onFirstInput', 'onFirstConfirm'),
      inputNode('3', s.second, 'Second', 'onSecondInput', 'onSecondConfirm'),
    ],
  })
}
"#;

fn load() -> DynamicSession {
    DynamicSession::load(
        SCRIPT,
        ViewportSize {
            width: 360,
            height: 240,
        },
    )
    .expect("load")
}

fn center(session: &DynamicSession, uid: &str) -> (f32, f32) {
    let rect = session
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .expect("node")
        .rect;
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

fn expected_x(prefix: &str, preedit: Option<&str>) -> u32 {
    let fonts = FontRegistry::new();
    let width = |text: &str| {
        if text.is_empty() {
            0.0
        } else {
            shape_text(&fonts, "default", text, 16.0, f32::INFINITY)
                .expect("shape")
                .width
        }
    };
    let x = 16.0 + width(prefix) + width(preedit.unwrap_or(""));
    x.round() as u32
}

fn tap(session: &mut DynamicSession, adapter: &mut HostInputAdapter, uid: &str) {
    let (x, y) = center(session, uid);
    adapter
        .handle(session, HostInputEvent::PointerTap { x, y })
        .expect("tap");
}

fn key(
    session: &mut DynamicSession,
    adapter: &mut HostInputAdapter,
    key: EditKey,
) -> omnilet_hmi_host::host_input::HostInputOutcome {
    adapter
        .handle(
            session,
            HostInputEvent::Key {
                key: Some(key),
                text: None,
                repeat: false,
            },
        )
        .expect("key")
}

fn text(
    session: &mut DynamicSession,
    adapter: &mut HostInputAdapter,
    value: &str,
) -> omnilet_hmi_host::host_input::HostInputOutcome {
    adapter
        .handle(
            session,
            HostInputEvent::Key {
                key: None,
                text: Some(value.into()),
                repeat: false,
            },
        )
        .expect("text")
}

fn preedit(
    session: &mut DynamicSession,
    adapter: &mut HostInputAdapter,
    value: &str,
) -> omnilet_hmi_host::host_input::HostInputOutcome {
    adapter
        .handle(
            session,
            HostInputEvent::Ime(HostImeEvent::Preedit {
                text: value.into(),
                cursor: None,
            }),
        )
        .expect("preedit")
}

#[test]
fn caret_x_tracks_cursor_text_and_preedit_actions() {
    let mut session = load();
    let mut adapter = HostInputAdapter::new();
    let (fx, fy) = center(&session, "2");
    let focused = adapter
        .handle(&mut session, HostInputEvent::PointerTap { x: fx, y: fy })
        .expect("focus first");
    assert_eq!(
        focused.actions,
        vec![
            HostWindowAction::SetImeAllowed(true),
            HostWindowAction::SetImeCursorArea(ImeCursorArea {
                x: 16,
                y: 16,
                width: 1,
                height: 24
            }),
        ]
    );
    let repeat = adapter
        .handle(&mut session, HostInputEvent::PointerTap { x: fx, y: fy })
        .expect("repeat tap");
    assert!(repeat.actions.is_empty());
    assert_eq!(
        caret(&session),
        InputCaretPixels {
            x: 16,
            y: 16,
            width: 1,
            height: 24
        }
    );

    let inserted = text(&mut session, &mut adapter, "a");
    assert_eq!(
        inserted.actions,
        vec![HostWindowAction::SetImeCursorArea(ImeCursorArea {
            x: expected_x("a", None),
            y: 16,
            width: 1,
            height: 24
        })]
    );
    assert_eq!(area(caret(&session)).x, expected_x("a", None));
    let inserted_b = text(&mut session, &mut adapter, "b");
    assert_eq!(
        inserted_b.actions,
        vec![HostWindowAction::SetImeCursorArea(area(InputCaretPixels {
            x: expected_x("ab", None),
            ..caret(&session)
        }))]
    );

    let left = key(&mut session, &mut adapter, EditKey::Left);
    assert_eq!(
        left.actions,
        vec![HostWindowAction::SetImeCursorArea(area(InputCaretPixels {
            x: expected_x("a", None),
            ..caret(&session)
        }))]
    );
    let home = key(&mut session, &mut adapter, EditKey::Home);
    assert_eq!(
        home.actions,
        vec![HostWindowAction::SetImeCursorArea(ImeCursorArea {
            x: expected_x("", None),
            y: 16,
            width: 1,
            height: 24
        })]
    );
    let left_at_start = key(&mut session, &mut adapter, EditKey::Left);
    assert!(left_at_start.actions.is_empty());
    let end = key(&mut session, &mut adapter, EditKey::End);
    assert_eq!(
        end.actions,
        vec![HostWindowAction::SetImeCursorArea(area(InputCaretPixels {
            x: expected_x("ab", None),
            ..caret(&session)
        }))]
    );
    let right_at_end = key(&mut session, &mut adapter, EditKey::Right);
    assert!(right_at_end.actions.is_empty());
    key(&mut session, &mut adapter, EditKey::Left);
    let backspace = key(&mut session, &mut adapter, EditKey::Backspace);
    assert_eq!(session.editor().value(), "b");
    assert_eq!(session.editor().cursor(), 0);
    assert_eq!(
        backspace.actions,
        vec![HostWindowAction::SetImeCursorArea(ImeCursorArea {
            x: expected_x("", None),
            y: 16,
            width: 1,
            height: 24
        })]
    );
    let delete = key(&mut session, &mut adapter, EditKey::Delete);
    assert_eq!(session.editor().value(), "");
    assert!(delete.actions.is_empty());
    assert_eq!(caret(&session).x, 16);

    text(&mut session, &mut adapter, "ab");
    key(&mut session, &mut adapter, EditKey::Home);
    let pre = preedit(&mut session, &mut adapter, "ni");
    assert_eq!(
        pre.actions,
        vec![HostWindowAction::SetImeCursorArea(area(InputCaretPixels {
            x: expected_x("", Some("ni")),
            ..caret(&session)
        }))]
    );
    let pre_area = area(caret(&session));
    let committed = adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Commit("\u{4f60}".into())),
        )
        .expect("commit");
    assert_eq!(session.editor().value(), "\u{4f60}ab");
    assert_eq!(
        committed.actions,
        vec![HostWindowAction::SetImeCursorArea(area(caret(&session)))]
    );
    assert_ne!(area(caret(&session)), pre_area);
    let pre_again = preedit(&mut session, &mut adapter, "ni");
    assert_eq!(
        pre_again.actions,
        vec![HostWindowAction::SetImeCursorArea(area(caret(&session)))]
    );
    let cancelled = preedit(&mut session, &mut adapter, "");
    assert_eq!(
        cancelled.actions,
        vec![HostWindowAction::SetImeCursorArea(area(caret(&session)))]
    );
    key(&mut session, &mut adapter, EditKey::End);
    let tab = key(&mut session, &mut adapter, EditKey::Tab);
    assert_eq!(session.editor().focused_uid(), Some("3"));
    assert_eq!(
        tab.actions,
        vec![
            HostWindowAction::SetImeAllowed(false),
            HostWindowAction::SetImeAllowed(true),
            HostWindowAction::SetImeCursorArea(ImeCursorArea {
                x: 16,
                y: 64,
                width: 1,
                height: 24
            }),
        ]
    );
    let unchanged = adapter
        .handle(
            &mut session,
            HostInputEvent::Modifiers(HostModifiers::default()),
        )
        .expect("unchanged modifiers");
    assert!(unchanged.actions.is_empty());
}

#[test]
fn enabled_after_disabled_reemits_caret_marker_not_full_box() {
    let mut session = load();
    let mut adapter = HostInputAdapter::new();
    tap(&mut session, &mut adapter, "2");
    text(&mut session, &mut adapter, "a");
    let disabled = adapter
        .handle(&mut session, HostInputEvent::Ime(HostImeEvent::Disabled))
        .expect("disabled");
    assert!(disabled.actions.is_empty());
    assert!(adapter.ime_allowed());
    let enabled = adapter
        .handle(&mut session, HostInputEvent::Ime(HostImeEvent::Enabled))
        .expect("enabled");
    let expected = InputCaretPixels {
        x: expected_x("a", None),
        y: 16,
        width: 1,
        height: 24,
    };
    assert_eq!(
        enabled.actions,
        vec![HostWindowAction::SetImeCursorArea(area(expected))]
    );
    assert_ne!(expected.width, 344);
    let enabled_again = adapter
        .handle(&mut session, HostInputEvent::Ime(HostImeEvent::Enabled))
        .expect("enabled again");
    assert!(enabled_again.actions.is_empty());
}

#[test]
fn caret_geometry_error_is_atomic_and_recovers() {
    let mut session = load();
    let mut adapter = HostInputAdapter::new();
    tap(&mut session, &mut adapter, "2");
    text(&mut session, &mut adapter, "ab");
    let failed = adapter.handle(
        &mut session,
        HostInputEvent::Ime(HostImeEvent::Preedit {
            text: "ni".into(),
            cursor: Some(99),
        }),
    );
    assert!(failed.is_err());
    assert!(!adapter.ime_allowed());
    assert_eq!(session.editor().value(), "ab");
    let recovered = text(&mut session, &mut adapter, "c");
    let expected = area(InputCaretPixels {
        x: expected_x("abc", None),
        y: 16,
        width: 1,
        height: 24,
    });
    assert_eq!(
        recovered.actions,
        vec![
            HostWindowAction::SetImeAllowed(true),
            HostWindowAction::SetImeCursorArea(expected)
        ]
    );
    let state: serde_json::Value = serde_json::from_str(session.state_json()).expect("state");
    assert_eq!(state["inputCount"], json!(2));
}
