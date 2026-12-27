use omnilet_displaylist::{DEFAULT_FONT_ID, Rect};
use omnilet_hmi_host::editor::EditKey;
use omnilet_hmi_host::runtime::DynamicError;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::ViewportSize;
use omnilet_hmi_render::font::{FontRegistry, shape_text};
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;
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
  failUndo: false,
})
function record(ev) {
  state.lastValue = ev.value
  return ev
}
createPage({
  state,
  methods: {
    onFirstInput(ev) {
      state.inputCount++
      record(ev)
      if (state.failUndo && ev.value === 'ab') throw new Error('undo boom')
      state.first = ev.value
    },
    onSecondInput(ev) {
      state.inputCount++
      record(ev)
      state.second = ev.value
    },
    onFirstFocus(ev) { state.focusCount++; record(ev) },
    onFirstBlur(ev) { state.blurCount++; record(ev) },
    onSecondFocus(ev) { state.focusCount++; record(ev) },
    onSecondBlur(ev) { state.blurCount++; record(ev) },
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

fn new_session() -> DynamicSession {
    DynamicSession::load(SCRIPT, viewport()).expect("session load")
}

fn new_session_fail() -> DynamicSession {
    let script = SCRIPT.replace("failUndo: false", "failUndo: true");
    DynamicSession::load(&script, viewport()).expect("failing session load")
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

fn covers(damage: &[DamageRect], target: DamageRect) -> bool {
    let left = i64::from(target.x);
    let top = i64::from(target.y);
    let right = left + i64::from(target.width);
    let bottom = top + i64::from(target.height);
    damage.iter().any(|rect| {
        let rx = i64::from(rect.x);
        let ry = i64::from(rect.y);
        rx <= left
            && ry <= top
            && rx + i64::from(rect.width) >= right
            && ry + i64::from(rect.height) >= bottom
    })
}

fn assert_pixels_match_full(session: &DynamicSession) {
    let full = rasterize_pixels_with_fonts(session.display_list(), &FontRegistry::new())
        .expect("full raster");
    assert_eq!(session.frame_rgba(), full.rgba.as_slice());
}

#[test]
fn pointer_tap_places_caret_and_clears_selection() {
    let mut session = new_session();
    let first_rect = rect_of(&session, "2");
    let value = "ab";
    let x = x_at_offset(&session, "2", value, 1);
    let y = y_at_inner(&session, "2");
    let tapped = session.pointer_tap(x, y).expect("tap first");
    assert_eq!(tapped.focused.as_deref(), Some("2"));
    assert_eq!(tapped.value.as_deref(), Some("ab"));
    assert_eq!(session.editor().cursor(), 1);
    assert_eq!(session.editor().selection(), None);
    assert_eq!(state(&session)["focusCount"], json!(1));
    assert!(covers(&tapped.damage_rects, first_rect));
    assert_pixels_match_full(&session);
    let caret_before = session
        .input_caret()
        .expect("caret before")
        .expect("focused caret");

    let selected = session.select_all().expect("select all");
    assert_eq!(session.editor().selection(), Some((0, 2)));
    assert_eq!(session.editor().cursor(), 2);
    assert!(covers(&selected.damage_rects, first_rect));
    assert_pixels_match_full(&session);
    let extended = session
        .handle_key_extend(EditKey::Left)
        .expect("extend selection backward");
    assert_eq!(session.editor().selection(), Some((0, 1)));
    assert_eq!(session.editor().cursor(), 1);
    assert!(covers(&extended.damage_rects, first_rect));
    assert_eq!(
        session.input_caret().expect("caret after extend"),
        Some(caret_before),
        "caret query must track the selection head"
    );
    assert_pixels_match_full(&session);

    let right = x_at_offset(&session, "2", value, 2);
    let tapped_same = session.pointer_tap(right, y).expect("tap same input");
    assert_eq!(session.editor().cursor(), 2);
    assert_eq!(session.editor().selection(), None);
    assert_eq!(state(&session)["focusCount"], json!(1));
    assert_eq!(state(&session)["blurCount"], json!(0));
    assert!(covers(&tapped_same.damage_rects, first_rect));
    assert_pixels_match_full(&session);

    let mut cjk = new_session();
    let cjk_value = "a\u{4f60}b";
    let cjk_y = y_at_inner(&cjk, "3");
    for offset in [1usize, 4, 5, 0] {
        let x = x_at_offset(&cjk, "3", cjk_value, offset);
        cjk.pointer_tap(x, cjk_y).expect("tap cjk");
        assert_eq!(cjk.editor().focused_uid(), Some("3"));
        assert_eq!(cjk.editor().cursor(), offset, "offset {offset}");
        assert_eq!(cjk.editor().selection(), None);
        assert_eq!(cjk.editor().value(), cjk_value);
        assert_pixels_match_full(&cjk);
    }
    assert_eq!(state(&cjk)["focusCount"], json!(1));
    assert_eq!(state(&cjk)["blurCount"], json!(0));

    cjk.ime_preedit("ni", None).expect("preedit");
    assert!(cjk.editor().preedit().is_some());
    let x = x_at_offset(&cjk, "3", cjk_value, 1);
    let canceled = cjk.pointer_tap(x, cjk_y).expect("tap cancels preedit");
    assert_eq!(cjk.editor().preedit(), None);
    assert_eq!(cjk.editor().cursor(), 1);
    assert!(covers(&canceled.damage_rects, rect_of(&cjk, "3")));
    assert_pixels_match_full(&cjk);

    let blurred = cjk.pointer_tap(350.0, 450.0).expect("tap outside");
    assert_eq!(blurred.focused, None);
    assert_eq!(cjk.editor().focused_uid(), None);
    assert_eq!(state(&cjk)["blurCount"], json!(1));
    assert_pixels_match_full(&cjk);

    let mut enter = new_session();
    let (fx, fy) = center(&enter, "2");
    enter.pointer_tap(fx, fy).expect("focus enter");
    assert_eq!(state(&enter)["focusCount"], json!(1));
    let (sx, sy) = center(&enter, "3");
    let switched = enter.pointer_tap(sx, sy).expect("switch input");
    assert_eq!(switched.focused.as_deref(), Some("3"));
    assert_eq!(state(&enter)["focusCount"], json!(2));
    assert_eq!(state(&enter)["blurCount"], json!(1));
    assert_pixels_match_full(&enter);
}

#[test]
fn pointer_drag_selects_clamped_live_range() {
    let mut session = new_session();
    let value = "a\u{4f60}b";
    let second_rect = rect_of(&session, "3");
    let y = y_at_inner(&session, "3");
    let start = x_at_offset(&session, "3", value, 1);
    let middle = x_at_offset(&session, "3", value, 4);
    let dragged = session.pointer_drag(start, y, middle, y).expect("drag");
    assert_eq!(dragged.focused.as_deref(), Some("3"));
    assert_eq!(state(&session)["focusCount"], json!(1));
    assert_eq!(session.editor().value(), value);
    assert_eq!(session.editor().selection(), Some((1, 4)));
    assert_eq!(session.editor().cursor(), 4);
    assert!(covers(&dragged.damage_rects, second_rect));
    assert_pixels_match_full(&session);

    let inner = inner_of(&session, "3");
    let right_clamped = session
        .pointer_drag(start, y, inner.x + inner.width + 80.0, y)
        .expect("drag right clamp");
    assert_eq!(session.editor().selection(), Some((1, 5)));
    assert_eq!(session.editor().cursor(), 5);
    assert!(covers(&right_clamped.damage_rects, second_rect));
    assert_pixels_match_full(&session);

    let left_clamped = session
        .pointer_drag(start, y, inner.x - 80.0, y)
        .expect("drag left clamp");
    assert_eq!(session.editor().selection(), Some((0, 1)));
    assert_eq!(session.editor().cursor(), 0);
    assert!(covers(&left_clamped.damage_rects, second_rect));
    assert_pixels_match_full(&session);

    let collapsed = session
        .pointer_drag(start, y, start, y)
        .expect("same offset drag");
    assert_eq!(session.editor().selection(), None);
    assert_eq!(session.editor().cursor(), 1);
    assert!(covers(&collapsed.damage_rects, second_rect));
    assert_pixels_match_full(&session);

    let live = session
        .pointer_drag(start, y, middle, y)
        .expect("live drag");
    assert_eq!(session.editor().selection(), Some((1, 4)));
    assert_eq!(session.editor().cursor(), 4);
    assert!(covers(&live.damage_rects, second_rect));
    assert_pixels_match_full(&session);

    let before_state = session.state_json().to_string();
    let before_rgba = session.frame_rgba().to_vec();
    let before_selection = session.editor().selection();
    let before_cursor = session.editor().cursor();
    let outside = session
        .pointer_drag(260.0, 350.0, start, y)
        .expect("drag outside input");
    assert!(outside.damage_rects.is_empty());
    assert_eq!(session.state_json(), before_state);
    assert_eq!(session.frame_rgba(), before_rgba.as_slice());
    assert_eq!(session.editor().selection(), before_selection);
    assert_eq!(session.editor().cursor(), before_cursor);

    let outside_viewport = session
        .pointer_drag(400.0, 450.0, start, y)
        .expect("drag outside viewport");
    assert!(outside_viewport.damage_rects.is_empty());
    assert_eq!(session.state_json(), before_state);
    assert_eq!(session.frame_rgba(), before_rgba.as_slice());
}

#[test]
fn session_shortcuts_and_selection_keys() {
    let mut session = new_session();
    let (fx, fy) = center(&session, "2");
    session.pointer_tap(fx, fy).expect("focus first");
    session.insert_text("x").expect("x");
    session.insert_text("y").expect("y");
    assert_eq!(session.editor().value(), "abxy");
    assert_eq!(state(&session)["first"], json!("abxy"));
    let undo = session.undo().expect("undo group");
    assert_eq!(undo.value.as_deref(), Some("ab"));
    assert_eq!(state(&session)["first"], json!("ab"));
    assert_eq!(state(&session)["lastValue"], json!("ab"));
    assert_eq!(session.editor().value(), "ab");
    assert_eq!(session.editor().cursor(), 2);
    assert!(undo.outcome.is_some());
    assert_pixels_match_full(&session);
    let redo = session.redo().expect("redo group");
    assert_eq!(redo.value.as_deref(), Some("abxy"));
    assert_eq!(state(&session)["first"], json!("abxy"));
    assert_eq!(session.editor().value(), "abxy");
    assert_pixels_match_full(&session);

    let selected = session.select_all().expect("select all");
    assert_eq!(session.editor().selection(), Some((0, 4)));
    assert!(covers(&selected.damage_rects, rect_of(&session, "2")));
    let caret_selected = session.input_caret().expect("selected caret");
    assert!(caret_selected.is_some());
    let replaced = session.insert_text("Q").expect("replace selection");
    assert_eq!(replaced.value.as_deref(), Some("Q"));
    assert_eq!(state(&session)["first"], json!("Q"));
    assert_eq!(session.editor().selection(), None);
    assert_eq!(session.editor().cursor(), 1);
    assert_pixels_match_full(&session);
    let undo_replace = session.undo().expect("undo replacement");
    assert_eq!(undo_replace.value.as_deref(), Some("abxy"));
    assert_eq!(state(&session)["first"], json!("abxy"));
    assert_eq!(session.editor().value(), "abxy");
    assert_eq!(session.editor().selection(), Some((0, 4)));
    assert_eq!(session.editor().cursor(), 4);
    assert_eq!(
        session.input_caret().expect("caret after undo"),
        caret_selected
    );
    assert_pixels_match_full(&session);
    session.undo().expect("undo typing");
    assert_eq!(session.editor().value(), "ab");
    assert_eq!(session.editor().selection(), None);
    let noop = session.undo().expect("empty history");
    assert_eq!(noop.outcome, None);
    assert!(noop.damage_rects.is_empty());
    assert_eq!(session.editor().value(), "ab");
    let redo_rest = session.redo().expect("redo replacement state");
    assert_eq!(redo_rest.value.as_deref(), Some("abxy"));
    assert_eq!(session.editor().selection(), Some((0, 4)));

    let mut keys = new_session();
    let (kx, ky) = center(&keys, "2");
    keys.pointer_tap(kx, ky).expect("focus keys");
    assert_eq!(keys.editor().cursor(), 2);
    keys.handle_key_extend(EditKey::Left).expect("shift left");
    assert_eq!(keys.editor().selection(), Some((1, 2)));
    assert_eq!(keys.editor().cursor(), 1);
    assert_pixels_match_full(&keys);
    keys.handle_key_extend(EditKey::Right)
        .expect("shift right shrink");
    assert_eq!(keys.editor().selection(), None);
    assert_eq!(keys.editor().cursor(), 2);
    keys.handle_key_extend(EditKey::Home).expect("shift home");
    assert_eq!(keys.editor().selection(), Some((0, 2)));
    assert_eq!(keys.editor().cursor(), 0);
    keys.handle_key_extend(EditKey::End)
        .expect("shift end clear");
    assert_eq!(keys.editor().selection(), None);
    assert_eq!(keys.editor().cursor(), 2);
    keys.handle_key_extend(EditKey::Left).expect("select left");
    let deleted = keys
        .handle_key(EditKey::Backspace)
        .expect("delete selection");
    assert_eq!(deleted.value.as_deref(), Some("a"));
    assert_eq!(state(&keys)["first"], json!("a"));
    assert_eq!(keys.editor().value(), "a");
    assert_eq!(keys.editor().cursor(), 1);
    assert_eq!(keys.editor().selection(), None);
    assert_pixels_match_full(&keys);
    keys.undo().expect("undo deletion");
    assert_eq!(state(&keys)["first"], json!("ab"));
    assert_eq!(keys.editor().value(), "ab");
    assert_eq!(keys.editor().selection(), Some((1, 2)));
}

#[test]
fn undo_redo_callbacks_and_atomic_errors() {
    let mut session = new_session();
    let (fx, fy) = center(&session, "2");
    session.pointer_tap(fx, fy).expect("focus first");
    session.insert_text("x").expect("x");
    assert_eq!(state(&session)["inputCount"], json!(1));
    assert_eq!(state(&session)["first"], json!("abx"));
    let (sx, sy) = center(&session, "3");
    session.pointer_tap(sx, sy).expect("focus second");
    session.insert_text("y").expect("y");
    assert_eq!(state(&session)["second"], json!("a\u{4f60}by"));
    let second_inner_caret = session.input_caret().expect("second caret");
    assert!(second_inner_caret.is_some());
    session.pointer_tap(fx, fy).expect("back first");
    assert_eq!(session.editor().value(), "abx");
    let undo_first = session.undo().expect("undo first");
    assert_eq!(undo_first.value.as_deref(), Some("ab"));
    assert_eq!(state(&session)["first"], json!("ab"));
    assert_eq!(state(&session)["lastValue"], json!("ab"));
    assert_eq!(session.editor().value(), "ab");
    session.pointer_tap(sx, sy).expect("back second");
    assert_eq!(session.editor().value(), "a\u{4f60}by");
    let undo_second = session.undo().expect("undo second");
    assert_eq!(undo_second.value.as_deref(), Some("a\u{4f60}b"));
    assert_eq!(state(&session)["second"], json!("a\u{4f60}b"));
    assert_eq!(session.editor().value(), "a\u{4f60}b");
    assert_pixels_match_full(&session);
    let second_before = session.editor().value().to_string();
    let _ = second_before;

    let mut atomic = new_session_fail();
    let (ax, ay) = center(&atomic, "2");
    atomic.pointer_tap(ax, ay).expect("focus atomic");
    atomic.insert_text("x").expect("seed atomic");
    assert_eq!(atomic.editor().value(), "abx");
    atomic.select_all().expect("select for atomic");
    assert_eq!(atomic.editor().selection(), Some((0, 3)));
    let baseline_state = atomic.state_json().to_string();
    let baseline_seq = atomic.last_applied_seq();
    let baseline_patches = atomic.patches_applied();
    let baseline_list = atomic.display_list().clone();
    let baseline_rgba = atomic.frame_rgba().to_vec();
    let baseline_damage = atomic.damage_rects().to_vec();
    let baseline_value = atomic.editor().value().to_string();
    let baseline_cursor = atomic.editor().cursor();
    let baseline_selection = atomic.editor().selection();
    let failed = atomic.undo();
    assert!(failed.is_err(), "undo handler must fail");
    assert_eq!(atomic.state_json(), baseline_state);
    assert_eq!(atomic.last_applied_seq(), baseline_seq);
    assert_eq!(atomic.patches_applied(), baseline_patches);
    assert_eq!(atomic.display_list(), &baseline_list);
    assert_eq!(atomic.frame_rgba(), baseline_rgba.as_slice());
    assert_eq!(atomic.damage_rects(), baseline_damage.as_slice());
    assert_eq!(atomic.editor().value(), baseline_value);
    assert_eq!(atomic.editor().cursor(), baseline_cursor);
    assert_eq!(atomic.editor().selection(), baseline_selection);
    assert!(
        atomic.undo().is_err(),
        "failed undo must retain history entry"
    );
    let no_redo = atomic.redo().expect("redo after failed undo");
    assert_eq!(no_redo.outcome, None);
    assert_eq!(atomic.editor().value(), baseline_value);

    let inner = inner_of(&atomic, "2");
    let start_x = inner.x + 1.0;
    let start_y = inner.y + inner.height / 2.0;
    let invalid = atomic.pointer_drag(start_x, start_y, f32::NAN, start_y);
    assert!(matches!(
        invalid,
        Err(DynamicError::Layout(_)) | Err(DynamicError::Input(_))
    ));
    assert_eq!(atomic.state_json(), baseline_state);
    assert_eq!(atomic.display_list(), &baseline_list);
    assert_eq!(atomic.frame_rgba(), baseline_rgba.as_slice());
    assert_eq!(atomic.editor().value(), baseline_value);
    assert_eq!(atomic.editor().cursor(), baseline_cursor);
    assert_eq!(atomic.editor().selection(), baseline_selection);
}
