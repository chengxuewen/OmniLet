use omnilet_displaylist::{DEFAULT_FONT_ID, Rect};
use omnilet_hmi_host::host_input::{
    EditKey, HostImeEvent, HostInputAdapter, HostInputEvent, HostModifiers, HostShortcut,
    HostWindowAction, ImeCursorArea,
};
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::{InputCaretPixels, ViewportSize};
use omnilet_hmi_render::font::{FontRegistry, shape_text};
use omnilet_render::DamageRect;
use serde_json::{Value, json};

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({
  first: 'ab',
  second: 'a\u4f60b',
  inputCount: 0,
  focusCount: 0,
  blurCount: 0,
  lastValue: '',
})
createPage({
  state,
  methods: {
    onFirstInput(ev) { state.inputCount++; state.lastValue = ev.value; state.first = ev.value },
    onSecondInput(ev) { state.inputCount++; state.lastValue = ev.value; state.second = ev.value },
    onFirstFocus(ev) { state.focusCount++; state.lastValue = ev.value },
    onFirstBlur(ev) { state.blurCount++; state.lastValue = ev.value },
    onSecondFocus(ev) { state.focusCount++; state.lastValue = ev.value },
    onSecondBlur(ev) { state.blurCount++; state.lastValue = ev.value },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  function inputNode(uid, value, placeholder, handlers) {
    return {
      uid: uid,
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
        value: value,
        placeholder: placeholder,
        input: handlers.input,
        focus: handlers.focus,
        blur: handlers.blur,
      },
      children: [],
    }
  }
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: {
      width: 300,
      height: 400,
      flexDirection: 'column',
      padding: 8,
      gap: 4,
      fill: '#f0f0f0',
    },
    children: [
      inputNode('2', s.first, 'First', {
        input: 'onFirstInput',
        focus: 'onFirstFocus',
        blur: 'onFirstBlur',
      }),
      inputNode('3', s.second, 'Second', {
        input: 'onSecondInput',
        focus: 'onSecondFocus',
        blur: 'onSecondBlur',
      }),
    ],
  })
}
"#;

fn viewport() -> ViewportSize {
    ViewportSize {
        width: 300,
        height: 400,
    }
}

fn load() -> DynamicSession {
    DynamicSession::load(SCRIPT, viewport()).expect("session load")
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

fn inner_of(session: &DynamicSession, uid: &str) -> Rect {
    let rect = rect_of(session, uid);
    Rect {
        x: rect.x as f32 + 8.0,
        y: rect.y as f32 + 8.0,
        width: rect.width as f32 - 16.0,
        height: rect.height as f32 - 16.0,
    }
}

fn width(text: &str) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    shape_text(
        &FontRegistry::new(),
        DEFAULT_FONT_ID,
        text,
        16.0,
        f32::INFINITY,
    )
    .expect("shape")
    .width
}

fn x_at_offset(session: &DynamicSession, uid: &str, value: &str, offset: usize) -> f32 {
    inner_of(session, uid).x + width(&value[..offset])
}

fn y_at_inner(session: &DynamicSession, uid: &str) -> f32 {
    let inner = inner_of(session, uid);
    inner.y + inner.height / 2.0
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

fn modifiers(control: bool, shift: bool, alt: bool, super_key: bool) -> HostModifiers {
    HostModifiers {
        shift,
        control,
        alt,
        super_key,
    }
}

#[test]
fn adapter_shortcut_routing_and_preedit_precedence() {
    let mut session = load();
    let mut adapter = HostInputAdapter::new();
    let (fx, fy) = center(&session, "2");
    let focus = adapter
        .handle(&mut session, HostInputEvent::PointerTap { x: fx, y: fy })
        .expect("focus first");
    assert!(
        focus
            .actions
            .contains(&HostWindowAction::SetImeAllowed(true))
    );
    let first_area = area(caret(&session));
    assert_eq!(cursor_areas(&focus.actions), vec![first_area]);
    assert_eq!(session.editor().cursor(), 2);

    for text in ["x", "y"] {
        let out = adapter
            .handle(
                &mut session,
                HostInputEvent::Key {
                    key: None,
                    text: Some(text.into()),
                    repeat: false,
                },
            )
            .expect("insert text");
        assert!(out.input.is_some());
        assert_caret_actions_exact(&out.actions, &session);
    }
    assert_eq!(session.editor().value(), "abxy");
    assert_eq!(state(&session)["first"], json!("abxy"));
    let typed_area = area(caret(&session));

    let undo = adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::Undo,
                repeat: false,
            },
        )
        .expect("shortcut undo");
    assert_eq!(session.editor().value(), "ab");
    assert_eq!(state(&session)["first"], json!("ab"));
    assert!(undo.input.is_some());
    assert_caret_actions_exact(&undo.actions, &session);
    assert_ne!(area(caret(&session)), typed_area);
    assert_eq!(cursor_areas(&undo.actions), vec![area(caret(&session))]);

    let redo = adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::Redo,
                repeat: false,
            },
        )
        .expect("shortcut redo");
    assert_eq!(session.editor().value(), "abxy");
    assert_eq!(state(&session)["first"], json!("abxy"));
    assert!(redo.input.is_some());
    assert_caret_actions_exact(&redo.actions, &session);
    assert_eq!(session.editor().cursor(), 4);

    let select = adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::SelectAll,
                repeat: false,
            },
        )
        .expect("shortcut select all");
    assert_eq!(session.editor().selection(), Some((0, 4)));
    assert_eq!(session.editor().cursor(), 4);
    assert_caret_actions_exact(&select.actions, &session);

    adapter
        .handle(
            &mut session,
            HostInputEvent::Modifiers(modifiers(false, true, false, false)),
        )
        .expect("shift modifiers");
    let shift_left = adapter
        .handle(
            &mut session,
            HostInputEvent::Key {
                key: Some(EditKey::Left),
                text: None,
                repeat: false,
            },
        )
        .expect("shift arrow extend");
    assert_eq!(session.editor().selection(), Some((0, 3)));
    assert_eq!(session.editor().cursor(), 3);
    assert_caret_actions_exact(&shift_left.actions, &session);
    assert!(!cursor_areas(&shift_left.actions).is_empty());
    adapter
        .handle(
            &mut session,
            HostInputEvent::Modifiers(modifiers(false, false, false, false)),
        )
        .expect("clear modifiers");

    let preedit = adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit {
                text: "ni".into(),
                cursor: None,
            }),
        )
        .expect("preedit");
    assert!(session.editor().preedit().is_some());
    assert_caret_actions_exact(&preedit.actions, &session);
    let value_before = session.editor().value().to_string();
    let cursor_before = session.editor().cursor();
    let selection_before = session.editor().selection();
    let ignored = adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::Undo,
                repeat: false,
            },
        )
        .expect("shortcut ignored while composing");
    assert!(ignored.input.is_none());
    assert_eq!(session.editor().value(), value_before);
    assert_eq!(session.editor().cursor(), cursor_before);
    assert_eq!(session.editor().selection(), selection_before);
    assert!(session.editor().preedit().is_some());

    let escape = adapter
        .handle(
            &mut session,
            HostInputEvent::Key {
                key: Some(EditKey::Escape),
                text: None,
                repeat: false,
            },
        )
        .expect("escape cancels preedit");
    assert!(escape.input.is_some());
    assert_eq!(session.editor().preedit(), None);
    assert_eq!(session.editor().value(), value_before);
    assert_eq!(session.editor().cursor(), cursor_before);
    assert_eq!(session.editor().selection(), selection_before);
    assert_caret_actions_exact(&escape.actions, &session);

    let repeated = adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::Undo,
                repeat: true,
            },
        )
        .expect("repeat shortcut ignored");
    assert!(repeated.input.is_none());
    assert_eq!(session.editor().value(), value_before);
    assert_eq!(session.editor().cursor(), cursor_before);
    assert_eq!(session.editor().selection(), selection_before);

    let undo_again = adapter
        .handle(
            &mut session,
            HostInputEvent::Shortcut {
                shortcut: HostShortcut::Undo,
                repeat: false,
            },
        )
        .expect("undo works after preedit");
    assert!(undo_again.input.is_some());
    assert_eq!(session.editor().value(), "ab");
    assert_eq!(state(&session)["first"], json!("ab"));
    assert_caret_actions_exact(&undo_again.actions, &session);

    let value_now = session.editor().value().to_string();
    let cursor_now = session.editor().cursor();
    let selection_now = session.editor().selection();
    for (control, alt, super_key) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        adapter
            .handle(
                &mut session,
                HostInputEvent::Modifiers(modifiers(control, false, alt, super_key)),
            )
            .expect("modifier no-op");
        for (key, text) in [
            (None, Some("c".to_string())),
            (None, Some("x".to_string())),
            (None, Some("v".to_string())),
            (Some(EditKey::Left), None),
        ] {
            let out = adapter
                .handle(
                    &mut session,
                    HostInputEvent::Key {
                        key,
                        text,
                        repeat: false,
                    },
                )
                .expect("guarded key");
            assert!(out.input.is_none());
            assert_eq!(session.editor().value(), value_now);
            assert_eq!(session.editor().cursor(), cursor_now);
            assert_eq!(session.editor().selection(), selection_now);
        }
    }
    adapter
        .handle(
            &mut session,
            HostInputEvent::Modifiers(modifiers(false, false, false, false)),
        )
        .expect("reset modifiers");
}

#[test]
fn adapter_pointer_drag_and_caret_actions() {
    let mut session = load();
    let mut adapter = HostInputAdapter::new();
    let value = "ab";
    let inner = inner_of(&session, "2");
    let y = y_at_inner(&session, "2");
    let start = x_at_offset(&session, "2", value, 0);
    let first = adapter
        .handle(
            &mut session,
            HostInputEvent::PointerDrag {
                start_x: start,
                start_y: y,
                x: inner.x + inner.width + 60.0,
                y,
            },
        )
        .expect("focus drag");
    assert_eq!(session.editor().focused_uid(), Some("2"));
    assert_eq!(state(&session)["focusCount"], json!(1));
    assert_eq!(session.editor().selection(), Some((0, 2)));
    assert_eq!(session.editor().cursor(), 2);
    let drag_area = area(caret(&session));
    assert!(
        first
            .actions
            .contains(&HostWindowAction::SetImeAllowed(true))
    );
    assert_eq!(cursor_areas(&first.actions), vec![drag_area]);
    assert_pixels_full(&session);

    let live_start = start;
    let live_end = x_at_offset(&session, "2", value, 1);
    let live = adapter
        .handle(
            &mut session,
            HostInputEvent::PointerDrag {
                start_x: live_start,
                start_y: y,
                x: live_end,
                y,
            },
        )
        .expect("live drag");
    assert_eq!(session.editor().selection(), Some((0, 1)));
    assert_eq!(session.editor().cursor(), 1);
    let live_area = area(caret(&session));
    assert_ne!(live_area, drag_area);
    assert_eq!(
        live.actions,
        vec![HostWindowAction::SetImeCursorArea(live_area)]
    );
    assert_pixels_full(&session);

    let same = adapter
        .handle(
            &mut session,
            HostInputEvent::PointerDrag {
                start_x: live_start,
                start_y: y,
                x: live_end,
                y,
            },
        )
        .expect("unchanged drag");
    assert!(same.actions.is_empty());
    assert_eq!(session.editor().selection(), Some((0, 1)));
    assert_eq!(session.editor().cursor(), 1);

    let before_state = session.state_json().to_string();
    let before_selection = session.editor().selection();
    let before_cursor = session.editor().cursor();
    let outside = adapter
        .handle(
            &mut session,
            HostInputEvent::PointerDrag {
                start_x: 260.0,
                start_y: 350.0,
                x: live_end,
                y,
            },
        )
        .expect("drag outside");
    assert!(outside.actions.is_empty());
    let input = outside.input.expect("noop input outcome");
    assert!(input.damage_rects.is_empty());
    assert_eq!(session.state_json(), before_state);
    assert_eq!(session.editor().selection(), before_selection);
    assert_eq!(session.editor().cursor(), before_cursor);
}

#[test]
fn adapter_regression_d8_tap_click() {
    let mut session = load();
    let mut adapter = HostInputAdapter::new();
    let (fx, fy) = center(&session, "2");
    let focus = adapter
        .handle(&mut session, HostInputEvent::PointerTap { x: fx, y: fy })
        .expect("focus first tap");
    assert_eq!(session.editor().focused_uid(), Some("2"));
    assert_eq!(state(&session)["focusCount"], json!(1));
    assert!(
        focus
            .actions
            .contains(&HostWindowAction::SetImeAllowed(true))
    );
    assert_caret_actions_exact(&focus.actions, &session);
    let first_area = area(caret(&session));

    let left = x_at_offset(&session, "2", "ab", 0);
    let same_y = y_at_inner(&session, "2");
    let tap_same = adapter
        .handle(
            &mut session,
            HostInputEvent::PointerTap { x: left, y: same_y },
        )
        .expect("tap same input");
    assert_eq!(session.editor().focused_uid(), Some("2"));
    assert_eq!(session.editor().cursor(), 0);
    assert_eq!(state(&session)["focusCount"], json!(1));
    assert_eq!(state(&session)["blurCount"], json!(0));
    let same_area = area(caret(&session));
    assert_ne!(same_area, first_area);
    assert_eq!(
        tap_same.actions,
        vec![HostWindowAction::SetImeCursorArea(same_area)]
    );

    let (sx, sy) = center(&session, "3");
    let switched = adapter
        .handle(&mut session, HostInputEvent::PointerTap { x: sx, y: sy })
        .expect("switch input");
    assert_eq!(session.editor().focused_uid(), Some("3"));
    assert_eq!(state(&session)["focusCount"], json!(2));
    assert_eq!(state(&session)["blurCount"], json!(1));
    assert!(
        switched
            .actions
            .contains(&HostWindowAction::SetImeAllowed(false))
    );
    assert!(
        switched
            .actions
            .contains(&HostWindowAction::SetImeAllowed(true))
    );
    assert_caret_actions_exact(&switched.actions, &session);

    let outside_tap = adapter
        .handle(
            &mut session,
            HostInputEvent::PointerTap { x: 350.0, y: 450.0 },
        )
        .expect("tap outside");
    assert_eq!(session.editor().focused_uid(), None);
    assert_eq!(state(&session)["blurCount"], json!(2));
    assert_eq!(
        outside_tap.actions,
        vec![HostWindowAction::SetImeAllowed(false)]
    );
}

fn assert_pixels_full(session: &DynamicSession) {
    let full = omnilet_hmi_render::renderer::rasterize_pixels_with_fonts(
        session.display_list(),
        &FontRegistry::new(),
    )
    .expect("full raster");
    assert_eq!(session.frame_rgba(), full.rgba.as_slice());
}
