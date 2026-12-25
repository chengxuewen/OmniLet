use omnilet_hmi_host::runtime::DynamicError;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::ViewportSize;
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({ count: 0, hidden: 0, items: [{ id: 'a', name: 'A' }] })
createPage({
  state,
  methods: {
    inc() { state.count++ },
    hiddenOnly() { state.hidden++ },
    boom() { state.count = 99; throw new Error('boom') },
    overflow() { for (var i = 0; i < 40; i++) state.items.push({ id: 'x' + i, name: 'X' }) },
    dup() { state.items = [{ id: 'z', name: 'Z' }, { id: 'z', name: 'Z2' }] },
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
  function button(uid, tap, label) {
    return { uid: uid, role: 'button', style: { width: 120, height: 28, flexDirection: 'row', padding: 0, gap: 0, fill: '#3366ff', textColor: '#ffffff', fontSize: 12 }, text: label, tap: tap, children: [] }
  }
  var children = [
    textNode('2', 'Count: ' + String(s.count)),
    button('3', 'inc', 'inc'),
    button('4', 'hiddenOnly', 'hidden'),
    button('5', 'boom', 'boom'),
    button('6', 'overflow', 'overflow'),
    button('7', 'dup', 'dup'),
    button('8', 'badTree', 'bad'),
  ]
  var seen = Object.create(null)
  for (var i = 0; i < s.items.length; i++) {
    var item = s.items[i]
    if (item === null || item === undefined || item.id === undefined || item.id === null) throw new Error('empty v-for key')
    var key = String(item.id)
    if (key === '' || seen[key] === true) throw new Error('invalid v-for key')
    seen[key] = true
    children.push(textNode('6/' + key, String(item.name)))
  }
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: { width: 200, height: 500, flexDirection: 'column', padding: 4, gap: 4, fill: '#f0f0f0' },
    children: children,
  })
}
"#;

fn session() -> DynamicSession {
    DynamicSession::load(SCRIPT, ViewportSize { width: 200, height: 500 }).expect("session load")
}

fn assert_matches_full_raster(session: &DynamicSession) {
    let full = rasterize_pixels_with_fonts(session.display_list(), &FontRegistry::new())
        .expect("full pixel raster");
    assert_eq!(session.frame_rgba(), full.rgba.as_slice());
}

#[test]
fn session_partial_tap_matches_full_raster_bytes() {
    let mut session = session();
    assert_matches_full_raster(&session);
    let first = session.apply_event("3").expect("inc 1");
    assert_eq!(first.seq, 1);
    assert!(!first.damage_rects.is_empty());
    assert_matches_full_raster(&session);
    let second = session.apply_event("3").expect("inc 2");
    assert_eq!(second.seq, 2);
    assert_matches_full_raster(&session);
}

#[test]
fn session_partial_no_visual_change_reuses_pixels() {
    let mut session = session();
    let before = session.frame_rgba().to_vec();
    let outcome = session.apply_event("4").expect("hidden state");
    assert_eq!(outcome.seq, 1);
    assert!(outcome.damage_rects.is_empty());
    assert_eq!(session.frame_rgba(), before.as_slice());
    assert_matches_full_raster(&session);
}

#[test]
fn session_partial_failure_keeps_last_good_pixels_and_seq() {
    let mut session = session();
    let initial_frame = session.frame().clone();
    let initial_pixels = session.frame_rgba().to_vec();
    let initial_state = session.state_json().to_string();

    let err = session.apply_event("5").expect_err("handler failure");
    assert!(matches!(err, DynamicError::Handler(_)));
    assert_eq!(session.frame(), &initial_frame);
    assert_eq!(session.frame_rgba(), initial_pixels.as_slice());
    assert_eq!(session.state_json(), initial_state.as_str());
    assert_eq!(session.last_applied_seq(), 0);

    let err = session.apply_event("6").expect_err("layout overflow");
    assert!(matches!(err, DynamicError::Layout(_)));
    assert_eq!(session.frame(), &initial_frame);
    assert_eq!(session.frame_rgba(), initial_pixels.as_slice());
    assert_eq!(session.last_applied_seq(), 0);

    let err = session.apply_event("7").expect_err("duplicate key");
    assert!(matches!(err, DynamicError::Tree(_) | DynamicError::Render(_)));
    assert_eq!(session.frame(), &initial_frame);
    assert_eq!(session.frame_rgba(), initial_pixels.as_slice());
    assert_eq!(session.last_applied_seq(), 0);

    let err = session.apply_event("8").expect_err("invalid tree");
    assert!(matches!(err, DynamicError::Render(_)));
    assert_eq!(session.frame(), &initial_frame);
    assert_eq!(session.frame_rgba(), initial_pixels.as_slice());
    assert_eq!(session.last_applied_seq(), 0);
    assert!(session.damage_rects().is_empty());

    let outcome = session.apply_event("3").expect("valid update after failures");
    assert_eq!(outcome.seq, 1);
    assert_matches_full_raster(&session);
}

#[test]
fn session_font_replacement_resets_damage_and_rebuilds_pixels() {
    let mut session = session();
    let _ = session.apply_event("3").expect("inc");
    assert!(!session.damage_rects().is_empty());
    session.replace_fonts(FontRegistry::new());
    assert!(session.damage_rects().is_empty());
    assert_matches_full_raster(&session);
}
