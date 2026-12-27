use omnilet_hmi_host::editor::InputEditor;
use omnilet_hmi_host::runtime::DynamicError;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::{
    InputRenderState, ViewportSize, layout_dynamic_with_input,
};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;
use omnilet_render::{DamageRect, DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle};
use serde_json::{Value, json};

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({
  first: '',
  second: '',
  upper: '',
  showFirst: true,
  inputCount: 0,
  confirmCount: 0,
  focusCount: 0,
  blurCount: 0,
  upperCount: 0,
  tapCount: 0,
  lastType: '',
  lastValue: '',
})
function record(ev) {
  state.lastType = ev.type
  state.lastValue = ev.value
  return ev
}
createPage({
  state,
  methods: {
    onFirstInput(ev) {
      state.inputCount++
      record(ev)
      if (ev.value === 'boom') {
        state.first = ev.value
        throw new Error('handler boom')
      }
      if (ev.value.indexOf('badtype') >= 0) {
        state.first = 123
        return
      }
      if (ev.value === 'reject') return
      state.first = ev.value
    },
    onFirstConfirm(ev) { state.confirmCount++; record(ev) },
    onFirstFocus(ev) { state.focusCount++; record(ev) },
    onFirstBlur(ev) { state.blurCount++; record(ev) },
    onSecondInput(ev) { state.inputCount++; record(ev); state.second = ev.value },
    onSecondConfirm(ev) { state.confirmCount++; record(ev) },
    onSecondFocus(ev) { state.focusCount++; record(ev) },
    onSecondBlur(ev) { state.blurCount++; record(ev) },
    onUpperInput(ev) { state.upperCount++; record(ev); state.upper = ev.value.toUpperCase() },
    onTap() { state.tapCount++ },
    removeFirst() { state.showFirst = false },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  function inputNode(uid, value, placeholder, handlers) {
    var meta = { value: value, placeholder: placeholder, input: handlers.input }
    if (handlers.confirm) meta.confirm = handlers.confirm
    if (handlers.focus) meta.focus = handlers.focus
    if (handlers.blur) meta.blur = handlers.blur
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
      input: meta,
      children: [],
    }
  }
  function button(uid, tap, label) {
    return {
      uid: uid,
      role: 'button',
      style: {
        width: 284,
        height: 32,
        flexDirection: 'row',
        padding: 0,
        gap: 0,
        fill: '#3366ff',
        textColor: '#ffffff',
        fontSize: 14,
      },
      text: label,
      tap: tap,
      children: [],
    }
  }
  var children = []
  if (s.showFirst) {
    children.push(inputNode('2', s.first, 'First', {
      input: 'onFirstInput',
      confirm: 'onFirstConfirm',
      focus: 'onFirstFocus',
      blur: 'onFirstBlur',
    }))
  }
  children.push(inputNode('3', s.second, 'Second', {
    input: 'onSecondInput',
    confirm: 'onSecondConfirm',
    focus: 'onSecondFocus',
    blur: 'onSecondBlur',
  }))
  children.push(inputNode('5', s.upper, 'Upper', { input: 'onUpperInput' }))
  children.push(button('4', 'onTap', 'tap'))
  children.push(button('6', 'removeFirst', 'remove'))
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
    children: children,
  })
}
"#;

fn viewport() -> ViewportSize {
    ViewportSize { width: 300, height: 400 }
}

fn session() -> DynamicSession {
    DynamicSession::load(SCRIPT, viewport()).expect("session load")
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

fn rect_of(session: &DynamicSession, uid: &str) -> DamageRect {
    session
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .unwrap_or_else(|| panic!("missing node {uid}"))
        .rect
}

fn state(session: &DynamicSession) -> Value {
    serde_json::from_str(session.state_json()).expect("state json")
}

fn covers(damage: &[DamageRect], target: DamageRect) -> bool {
    let left = i64::from(target.x);
    let top = i64::from(target.y);
    let right = left + i64::from(target.width);
    let bottom = top + i64::from(target.height);
    damage.iter().any(|rect| {
        let rx = i64::from(rect.x);
        let ry = i64::from(rect.y);
        rx <= left && ry <= top && rx + i64::from(rect.width) >= right && ry + i64::from(rect.height) >= bottom
    })
}

fn assert_pixels_match_full(session: &DynamicSession) {
    let full = rasterize_pixels_with_fonts(session.display_list(), &FontRegistry::new())
        .expect("full raster");
    assert_eq!(session.frame_rgba(), full.rgba.as_slice());
}

fn text_ops(session: &DynamicSession) -> Vec<String> {
    session
        .display_list()
        .ops
        .iter()
        .filter_map(|op| match op {
            omnilet_displaylist::Op::DrawTextV3 { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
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
fn pointer_tap_focus_blur_button_and_removal_grouping() {
    let mut session = session();
    let first_rect = rect_of(&session, "2");
    let (x, y) = center(&session, "2");
    let focused = session.pointer_tap(x, y).expect("focus first");
    assert_eq!(focused.target.as_deref(), Some("2"));
    assert_eq!(focused.focused.as_deref(), Some("2"));
    assert_eq!(focused.value.as_deref(), Some(""));
    let outcome = focused.outcome.expect("focus handler patch");
    assert_eq!(outcome.seq, 1);
    assert_eq!(session.last_applied_seq(), 1);
    assert_eq!(state(&session)["focusCount"], json!(1));
    assert_eq!(state(&session)["lastType"], json!("focus"));
    assert!(covers(&focused.damage_rects, first_rect));
    assert_pixels_match_full(&session);
    assert_eq!(session.editor().focused_uid(), Some("2"));

    let outside = session.pointer_tap(350.0, 450.0).expect("tap outside");
    assert_eq!(outside.target, None);
    assert_eq!(outside.focused, None);
    assert_eq!(outside.value, None);
    let outside_outcome = outside.outcome.expect("blur handler patch");
    assert_eq!(outside_outcome.seq, 2);
    assert_eq!(state(&session)["blurCount"], json!(1));
    assert_eq!(state(&session)["lastType"], json!("blur"));
    assert_eq!(session.editor().focused_uid(), None);
    assert!(covers(&outside.damage_rects, first_rect));
    assert_pixels_match_full(&session);

    let mut session = self::session();
    let (x, y) = center(&session, "2");
    session.pointer_tap(x, y).expect("focus first");
    let (bx, by) = center(&session, "4");
    let tapped = session.pointer_tap(bx, by).expect("tap button");
    assert_eq!(tapped.target.as_deref(), Some("4"));
    assert_eq!(tapped.focused, None);
    let tapped_outcome = tapped.outcome.expect("blur+tap patch");
    assert_eq!(tapped_outcome.seq, 2);
    assert_eq!(session.patches_applied(), 2);
    assert_eq!(state(&session)["blurCount"], json!(1));
    assert_eq!(state(&session)["tapCount"], json!(1));
    assert_eq!(state(&session)["lastType"], json!("blur"));
    assert!(covers(&tapped.damage_rects, first_rect));
    assert_pixels_match_full(&session);

    let mut session = self::session();
    let (x, y) = center(&session, "2");
    session.pointer_tap(x, y).expect("focus first");
    let (sx, sy) = center(&session, "3");
    let switched = session.pointer_tap(sx, sy).expect("focus second");
    assert_eq!(switched.target.as_deref(), Some("3"));
    assert_eq!(switched.focused.as_deref(), Some("3"));
    let switched_outcome = switched.outcome.expect("blur+focus patch");
    assert_eq!(switched_outcome.seq, 2);
    assert_eq!(session.patches_applied(), 2);
    assert_eq!(state(&session)["blurCount"], json!(1));
    assert_eq!(state(&session)["focusCount"], json!(2));
    assert_eq!(state(&session)["lastType"], json!("focus"));
    assert_eq!(session.editor().focused_uid(), Some("3"));
    assert_pixels_match_full(&session);

    let (rx, ry) = center(&session, "6");
    let removed = session.pointer_tap(rx, ry).expect("remove focused");
    assert_eq!(removed.target.as_deref(), Some("6"));
    assert_eq!(removed.focused, None);
    assert_eq!(removed.value, None);
    let removed_outcome = removed.outcome.expect("blur+tap remove patch");
    assert_eq!(removed_outcome.seq, 3);
    assert_eq!(session.patches_applied(), 3);
    assert_eq!(session.editor().focused_uid(), None);
    assert!(!session.frame().nodes.iter().any(|node| node.uid == "2"));
    assert_pixels_match_full(&session);

    let before_seq = session.last_applied_seq();
    let before_patches = session.patches_applied();
    let no_focus_tap = session.pointer_tap(350.0, 450.0).expect("no focus outside");
    assert_eq!(no_focus_tap.outcome, None);
    assert!(no_focus_tap.damage_rects.is_empty());
    assert_eq!(session.last_applied_seq(), before_seq);
    assert_eq!(session.patches_applied(), before_patches);
}

#[test]
fn insert_key_editing_damage_and_confirm_contract() {
    let mut session = session();
    let (x, y) = center(&session, "2");
    session.pointer_tap(x, y).expect("focus first");
    let first_rect = rect_of(&session, "2");
    let inserted = session.insert_text("ab").expect("insert ab");
    assert_eq!(inserted.target.as_deref(), Some("2"));
    assert_eq!(inserted.focused.as_deref(), Some("2"));
    assert_eq!(inserted.value.as_deref(), Some("ab"));
    let outcome = inserted.outcome.expect("input patch");
    assert_eq!(outcome.seq, 2);
    assert!(outcome.patch.validate().is_ok());
    assert_eq!(state(&session)["first"], json!("ab"));
    assert_eq!(state(&session)["inputCount"], json!(1));
    assert_eq!(state(&session)["lastType"], json!("input"));
    assert_eq!(state(&session)["lastValue"], json!("ab"));
    assert!(text_ops(&session).iter().any(|text| text == "ab"));
    assert!(covers(&inserted.damage_rects, first_rect));
    assert_pixels_match_full(&session);

    let home = session.handle_key(omnilet_hmi_host::editor::EditKey::Home).expect("home");
    assert_eq!(home.outcome, None);
    assert_eq!(session.last_applied_seq(), 2);
    assert_eq!(session.editor().cursor(), 0);
    assert!(covers(&home.damage_rects, first_rect));
    assert_pixels_match_full(&session);
    let right = session.handle_key(omnilet_hmi_host::editor::EditKey::Right).expect("right");
    assert_eq!(right.outcome, None);
    assert_eq!(session.editor().cursor(), 1);
    let end = session.handle_key(omnilet_hmi_host::editor::EditKey::End).expect("end");
    assert_eq!(end.outcome, None);
    assert_eq!(session.editor().cursor(), 2);
    let left = session.handle_key(omnilet_hmi_host::editor::EditKey::Left).expect("left");
    assert_eq!(left.outcome, None);
    assert_eq!(session.editor().cursor(), 1);
    let right_again = session
        .handle_key(omnilet_hmi_host::editor::EditKey::Right)
        .expect("right again");
    assert_eq!(right_again.outcome, None);
    assert_eq!(session.editor().cursor(), 2);
    assert_eq!(session.last_applied_seq(), 2);

    let backspace = session
        .handle_key(omnilet_hmi_host::editor::EditKey::Backspace)
        .expect("backspace");
    assert_eq!(backspace.value.as_deref(), Some("a"));
    assert_eq!(backspace.outcome.expect("bs patch").seq, 3);
    assert_eq!(state(&session)["first"], json!("a"));
    assert_eq!(state(&session)["inputCount"], json!(2));
    assert_pixels_match_full(&session);
    let home = session.handle_key(omnilet_hmi_host::editor::EditKey::Home).expect("home2");
    assert_eq!(home.outcome, None);
    let delete = session
        .handle_key(omnilet_hmi_host::editor::EditKey::Delete)
        .expect("delete");
    assert_eq!(delete.value.as_deref(), Some(""));
    assert_eq!(delete.outcome.expect("del patch").seq, 4);
    assert_eq!(state(&session)["first"], json!(""));
    assert_eq!(state(&session)["inputCount"], json!(3));
    assert!(text_ops(&session).iter().any(|text| text == "First"));
    assert_pixels_match_full(&session);

    let inserted_xy = session.insert_text("xy").expect("insert xy");
    assert_eq!(inserted_xy.outcome.expect("xy patch").seq, 5);
    let confirm = session
        .handle_key(omnilet_hmi_host::editor::EditKey::Enter)
        .expect("enter");
    assert_eq!(confirm.value.as_deref(), Some("xy"));
    let confirm_outcome = confirm.outcome.expect("confirm patch");
    assert_eq!(confirm_outcome.seq, 6);
    assert_eq!(state(&session)["confirmCount"], json!(1));
    assert_eq!(state(&session)["lastType"], json!("confirm"));
    assert_eq!(state(&session)["lastValue"], json!("xy"));
    assert_eq!(session.editor().value(), "xy");
    assert_pixels_match_full(&session);

    let tab = session.handle_key(omnilet_hmi_host::editor::EditKey::Tab).expect("tab");
    assert_eq!(tab.focused.as_deref(), Some("3"));
    assert_eq!(tab.value.as_deref(), Some(""));
    assert_eq!(tab.outcome.expect("tab patch").seq, 7);
    assert_eq!(state(&session)["blurCount"], json!(1));
    assert_eq!(state(&session)["focusCount"], json!(2));
    assert_eq!(session.editor().focused_uid(), Some("3"));
    assert_pixels_match_full(&session);
    let backtab = session
        .handle_key(omnilet_hmi_host::editor::EditKey::BackTab)
        .expect("backtab");
    assert_eq!(backtab.focused.as_deref(), Some("2"));
    assert_eq!(backtab.value.as_deref(), Some("xy"));
    assert_eq!(backtab.outcome.expect("backtab patch").seq, 8);
    assert_eq!(state(&session)["blurCount"], json!(2));
    assert_eq!(state(&session)["focusCount"], json!(3));
    assert_eq!(session.editor().cursor(), 2);
    assert_pixels_match_full(&session);

    let preedit = session.ime_preedit("ni", None).expect("preedit");
    assert_eq!(preedit.outcome, None);
    assert_eq!(session.last_applied_seq(), 8);
    assert_eq!(state(&session)["inputCount"], json!(4));
    assert_eq!(session.editor().preedit().map(|p| p.text.as_str()), Some("ni"));
    assert!(text_ops(&session).iter().any(|text| text == "ni"));
    assert!(covers(&preedit.damage_rects, first_rect));
    assert_pixels_match_full(&session);
    let escape = session
        .handle_key(omnilet_hmi_host::editor::EditKey::Escape)
        .expect("escape cancel");
    assert_eq!(escape.outcome, None);
    assert_eq!(session.editor().preedit(), None);
    assert_eq!(session.last_applied_seq(), 8);
    assert!(covers(&escape.damage_rects, first_rect));
    assert_pixels_match_full(&session);

    let committed = session.ime_commit("\u{4f60}").expect("ime commit");
    assert_eq!(committed.value.as_deref(), Some("xy\u{4f60}"));
    let commit_outcome = committed.outcome.expect("commit patch");
    assert_eq!(commit_outcome.seq, 9);
    assert_eq!(state(&session)["first"], json!("xy\u{4f60}"));
    assert_eq!(state(&session)["lastType"], json!("input"));
    assert_eq!(session.editor().preedit(), None);
    assert_pixels_match_full(&session);

    session.ime_preedit("ni", None).expect("preedit before cancel");
    let canceled = session.ime_cancel().expect("cancel");
    assert_eq!(canceled.outcome, None);
    assert_eq!(session.last_applied_seq(), 9);
    assert_eq!(session.editor().preedit(), None);
    assert!(covers(&canceled.damage_rects, first_rect));
    assert_pixels_match_full(&session);

    session.ime_preedit("ni", None).expect("preedit before long");
    let before_state = session.state_json().to_string();
    let before_seq = session.last_applied_seq();
    let before_patches = session.patches_applied();
    let before_list = session.display_list().clone();
    let before_rgba = session.frame_rgba().to_vec();
    let before_damage = session.damage_rects().to_vec();
    let before_focus = session.editor().focused_uid().map(str::to_string);
    let before_value = session.editor().value().to_string();
    let before_cursor = session.editor().cursor();
    let before_preedit = session.editor().preedit().map(|p| p.text.clone());
    let long_err = session.ime_commit(&"x".repeat(257));
    assert!(matches!(long_err, Err(DynamicError::Input(_))));
    assert_eq!(session.state_json(), before_state);
    assert_eq!(session.last_applied_seq(), before_seq);
    assert_eq!(session.patches_applied(), before_patches);
    assert_eq!(session.display_list(), &before_list);
    assert_eq!(session.frame_rgba(), before_rgba.as_slice());
    assert_eq!(session.damage_rects(), before_damage.as_slice());
    assert_eq!(session.editor().focused_uid().map(str::to_string), before_focus);
    assert_eq!(session.editor().value(), before_value);
    assert_eq!(session.editor().cursor(), before_cursor);
    assert_eq!(session.editor().preedit().map(|p| p.text.clone()), before_preedit);
}

#[test]
fn handler_normalization_rejection_and_failures_roll_back() {
    let mut session = session();
    let (ux, uy) = center(&session, "5");
    let focus_upper = session.pointer_tap(ux, uy).expect("focus upper");
    assert_eq!(focus_upper.outcome, None);
    assert_eq!(session.last_applied_seq(), 0);
    assert_eq!(session.patches_applied(), 0);
    assert_eq!(focus_upper.focused.as_deref(), Some("5"));
    assert_pixels_match_full(&session);
    let normalized = session.insert_text("ab").expect("upper insert");
    assert_eq!(normalized.outcome.expect("upper patch").seq, 1);
    assert_eq!(state(&session)["upper"], json!("AB"));
    assert_eq!(state(&session)["lastValue"], json!("ab"));
    assert_eq!(session.editor().value(), "AB");
    assert_eq!(session.editor().cursor(), 2);
    assert_pixels_match_full(&session);

    let mut session = self::session();
    let (x, y) = center(&session, "2");
    session.pointer_tap(x, y).expect("focus first");
    let rejected = session.insert_text("reject").expect("reject input");
    assert_eq!(rejected.value.as_deref(), Some(""));
    assert_eq!(rejected.outcome.expect("count patch").seq, 2);
    assert_eq!(state(&session)["first"], json!(""));
    assert_eq!(state(&session)["inputCount"], json!(1));
    assert_eq!(state(&session)["lastValue"], json!("reject"));
    assert_eq!(session.editor().value(), "");
    assert_eq!(session.editor().cursor(), 0);
    assert_pixels_match_full(&session);

    let mut session = self::session();
    let (x, y) = center(&session, "2");
    session.pointer_tap(x, y).expect("focus first boom");
    let baseline_state = session.state_json().to_string();
    let baseline_seq = session.last_applied_seq();
    let baseline_patches = session.patches_applied();
    let baseline_list = session.display_list().clone();
    let baseline_rgba = session.frame_rgba().to_vec();
    let baseline_damage = session.damage_rects().to_vec();
    let boom = session.insert_text("boom");
    assert!(matches!(boom, Err(DynamicError::Handler(_))));
    assert_eq!(session.state_json(), baseline_state);
    assert_eq!(session.last_applied_seq(), baseline_seq);
    assert_eq!(session.patches_applied(), baseline_patches);
    assert_eq!(session.display_list(), &baseline_list);
    assert_eq!(session.frame_rgba(), baseline_rgba.as_slice());
    assert_eq!(session.damage_rects(), baseline_damage.as_slice());
    assert_eq!(session.editor().focused_uid(), Some("2"));
    assert_eq!(session.editor().value(), "");
    assert_eq!(session.editor().cursor(), 0);
    let recovered = session.insert_text("ok").expect("recover after exception");
    assert_eq!(recovered.value.as_deref(), Some("ok"));
    assert_eq!(recovered.outcome.expect("recover patch").seq, 2);
    assert_eq!(state(&session)["first"], json!("ok"));
    assert_pixels_match_full(&session);

    let baseline_state = session.state_json().to_string();
    let baseline_seq = session.last_applied_seq();
    let baseline_list = session.display_list().clone();
    let baseline_rgba = session.frame_rgba().to_vec();
    let baseline_damage = session.damage_rects().to_vec();
    let badtype = session.insert_text("badtype");
    assert!(matches!(badtype, Err(DynamicError::Tree(_))));
    assert_eq!(session.state_json(), baseline_state);
    assert_eq!(session.last_applied_seq(), baseline_seq);
    assert_eq!(session.display_list(), &baseline_list);
    assert_eq!(session.frame_rgba(), baseline_rgba.as_slice());
    assert_eq!(session.damage_rects(), baseline_damage.as_slice());
    assert_eq!(session.editor().value(), "ok");
    assert_eq!(session.editor().cursor(), 2);
    let recovered = session.insert_text("!").expect("recover after bad type");
    assert_eq!(recovered.value.as_deref(), Some("ok!"));
    assert_eq!(recovered.outcome.expect("second recover patch").seq, baseline_seq + 1);
    assert_eq!(state(&session)["first"], json!("ok!"));
    assert_pixels_match_full(&session);
}

#[test]
fn local_focus_damage_report_and_replace_fonts() {
    let mut session = session();
    let upper_rect = rect_of(&session, "5");
    let (ux, uy) = center(&session, "5");
    let focused = session.pointer_tap(ux, uy).expect("local focus");
    assert_eq!(focused.outcome, None);
    assert_eq!(focused.focused.as_deref(), Some("5"));
    assert_eq!(session.last_applied_seq(), 0);
    assert_eq!(session.patches_applied(), 0);
    assert!(covers(&focused.damage_rects, upper_rect));
    assert_pixels_match_full(&session);
    let mut renderer = StubRenderer { damage: None, rects: Vec::new() };
    session.report_damage_to(&mut renderer);
    assert_eq!(renderer.rects, session.damage_rects());
    assert_eq!(renderer.damage.map(|report| report.full_redraw), Some(false));
    let blurred = session.pointer_tap(350.0, 450.0).expect("local blur");
    assert_eq!(blurred.outcome, None);
    assert_eq!(session.last_applied_seq(), 0);
    assert_eq!(session.editor().focused_uid(), None);
    assert!(covers(&blurred.damage_rects, upper_rect));
    assert_pixels_match_full(&session);

    let (ux, uy) = center(&session, "5");
    session.pointer_tap(ux, uy).expect("focus upper again");
    let upper_rect = rect_of(&session, "5");
    session.insert_text("abc").expect("upper value");
    assert_eq!(session.editor().value(), "ABC");
    assert_eq!(session.last_applied_seq(), 1);
    let left = session.handle_key(omnilet_hmi_host::editor::EditKey::Left).expect("left local");
    assert_eq!(left.outcome, None);
    assert_eq!(session.editor().cursor(), 2);
    assert_eq!(session.last_applied_seq(), 1);
    assert!(covers(&left.damage_rects, upper_rect));
    assert_pixels_match_full(&session);
    session
        .handle_key(omnilet_hmi_host::editor::EditKey::Home)
        .expect("home local");

    let mut session = self::session();
    let (x, y) = center(&session, "2");
    session.pointer_tap(x, y).expect("focus first");
    session.insert_text("ab").expect("first value");
    session.handle_key(omnilet_hmi_host::editor::EditKey::Left).expect("cursor local");
    session.ime_preedit("ni", None).expect("preedit local");
    let before_focus = session.editor().focused_uid().map(str::to_string);
    let before_value = session.editor().value().to_string();
    let before_cursor = session.editor().cursor();
    let before_preedit = session.editor().preedit().map(|p| p.text.clone());
    let before_seq = session.last_applied_seq();
    assert!(!session.damage_rects().is_empty());
    session.replace_fonts(FontRegistry::new());
    assert!(session.damage_rects().is_empty());
    assert_eq!(session.editor().focused_uid().map(str::to_string), before_focus);
    assert_eq!(session.editor().value(), before_value);
    assert_eq!(session.editor().cursor(), before_cursor);
    assert_eq!(session.editor().preedit().map(|p| p.text.clone()), before_preedit);
    assert_eq!(session.last_applied_seq(), before_seq);
    let check_fonts = FontRegistry::new();
    let check_state = InputRenderState {
        focused_uid: before_focus.clone(),
        cursor: before_cursor,
        preedit: before_preedit.clone(),
        selection: None,
    };
    let check_frame = layout_dynamic_with_input(
        session.tree(),
        viewport(),
        Some(&check_state),
        Some(&check_fonts),
    )
    .expect("fresh layout");
    assert_eq!(session.frame(), &check_frame);
    let check_pixels =
        rasterize_pixels_with_fonts(session.display_list(), &check_fonts).expect("fresh raster");
    assert_eq!(session.frame_rgba(), check_pixels.rgba.as_slice());

    session.ime_preedit("x", None).expect("damage preedit");
    let baseline_list = session.display_list().clone();
    let baseline_rgba = session.frame_rgba().to_vec();
    let baseline_damage = session.damage_rects().to_vec();
    let baseline_editor = snapshot_editor(session.editor());
    session.replace_fonts(FontRegistry::empty());
    assert_eq!(session.display_list(), &baseline_list);
    assert_eq!(session.frame_rgba(), baseline_rgba.as_slice());
    assert_eq!(session.damage_rects(), baseline_damage.as_slice());
    assert_eq!(snapshot_editor(session.editor()), baseline_editor);

    let mut unfocused = self::session();
    let baseline_list = unfocused.display_list().clone();
    let baseline_rgba = unfocused.frame_rgba().to_vec();
    let baseline_damage = unfocused.damage_rects().to_vec();
    unfocused.replace_fonts(FontRegistry::empty());
    assert_eq!(unfocused.display_list(), &baseline_list);
    assert_eq!(unfocused.frame_rgba(), baseline_rgba.as_slice());
    assert_eq!(unfocused.damage_rects(), baseline_damage.as_slice());
    assert_eq!(snapshot_editor(unfocused.editor()), snapshot_editor(&InputEditor::new()));
}

fn snapshot_editor(editor: &InputEditor) -> (Option<String>, String, usize, Option<String>) {
    (
        editor.focused_uid().map(str::to_string),
        editor.value().to_string(),
        editor.cursor(),
        editor.preedit().map(|p| p.text.clone()),
    )
}
#[test]
fn blur_input_emits_handler_and_local_damage() {
    let mut session = session();
    let first_rect = rect_of(&session, "2");
    let (x, y) = center(&session, "2");
    session.pointer_tap(x, y).expect("focus first");
    session.insert_text("ab").expect("insert ab");
    let blurred = session.blur_input().expect("blur input");
    assert_eq!(blurred.target, None);
    assert_eq!(blurred.focused, None);
    assert_eq!(blurred.value, None);
    let outcome = blurred.outcome.expect("blur handler patch");
    assert_eq!(outcome.seq, 3);
    assert_eq!(state(&session)["blurCount"], json!(1));
    assert_eq!(state(&session)["lastType"], json!("blur"));
    assert_eq!(state(&session)["lastValue"], json!("ab"));
    assert_eq!(session.editor().focused_uid(), None);
    assert!(!blurred.damage_rects.is_empty());
    assert!(covers(&blurred.damage_rects, first_rect));
    assert_pixels_match_full(&session);
}
#[test]
fn blur_input_without_focus_is_noop() {
    let mut session = session();
    let before_seq = session.last_applied_seq();
    let before_patches = session.patches_applied();
    for _ in 0..2 {
        let blurred = session.blur_input().expect("blur noop");
        assert_eq!(blurred.target, None);
        assert_eq!(blurred.focused, None);
        assert_eq!(blurred.value, None);
        assert_eq!(blurred.outcome, None);
        assert!(blurred.damage_rects.is_empty());
    }
    assert_eq!(session.editor().focused_uid(), None);
    assert_eq!(session.last_applied_seq(), before_seq);
    assert_eq!(session.patches_applied(), before_patches);
}
