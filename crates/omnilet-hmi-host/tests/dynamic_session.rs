use omnilet_displaylist::Op;
use omnilet_hmi_host::runtime::DynamicError;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::ViewportSize;
use omnilet_hmi_render::font::FontRegistry;
use omnilet_render::{DamageRect, DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle};

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({ count: 0, list: [{ id: 'a', name: 'A' }] })
createPage({
  state,
  methods: {
    inc() { state.count++ },
    overflow() { for (var i = 0; i < 30; i++) state.list.push({ id: 'x' + i, name: 'X' }) },
    badTree() { state.bad = true },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  if (s.bad) return 'not-json'
  var children = [
    {
      uid: '2',
      role: 'text',
      style: { width: 232, height: 24, flexDirection: 'column', padding: 0, gap: 0, textColor: '#112233', fontSize: 16 },
      text: 'Count ' + String(s.count),
      children: [],
    },
    {
      uid: '3',
      role: 'button',
      style: { width: 120, height: 36, flexDirection: 'row', padding: 0, gap: 0, fill: '#3366ff', textColor: '#ffffff', fontSize: 14 },
      text: 'inc',
      tap: 'inc',
      children: [],
    },
    {
      uid: '4',
      role: 'button',
      style: { width: 120, height: 36, flexDirection: 'row', padding: 0, gap: 0, fill: '#cc0000', textColor: '#ffffff', fontSize: 14 },
      text: 'overflow',
      tap: 'overflow',
      children: [],
    },
    {
      uid: '5',
      role: 'button',
      style: { width: 120, height: 36, flexDirection: 'row', padding: 0, gap: 0, fill: '#00aa00', textColor: '#ffffff', fontSize: 14 },
      text: 'bad',
      tap: 'badTree',
      children: [],
    },
  ]
  for (var i = 0; i < s.list.length; i++) {
    var item = s.list[i]
    children.push({
      uid: '6/' + String(item.id),
      role: 'button',
      style: { width: 160, height: 28, flexDirection: 'row', padding: 0, gap: 0, fill: '#eeeeee', textColor: '#000000', fontSize: 12 },
      text: String(item.name),
      children: [],
    })
  }
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: { width: 240, height: 400, flexDirection: 'column', padding: 4, gap: 4, fill: '#f0f0f0' },
    children: children,
  })
}
"#;

const VIEWPORT: ViewportSize = ViewportSize { width: 240, height: 400 };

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
fn session_renders_deterministically_updates_cpu_frame_and_reports_damage() {
    let mut a = DynamicSession::load_with_fonts(SCRIPT, VIEWPORT, FontRegistry::new()).expect("load a");
    let b = DynamicSession::load_with_fonts(SCRIPT, VIEWPORT, FontRegistry::new()).expect("load b");
    assert_eq!(a.display_list(), b.display_list());
    assert_eq!(a.frame_rgba(), b.frame_rgba());
    assert_eq!(a.tree(), b.tree());
    assert!(!a.frame_rgba().is_empty());
    assert_eq!(a.frame_rgba().len(), 240 * 400 * 4);

    let initial_rgba = a.frame_rgba().to_vec();
    let outcome = a.apply_event("3").expect("inc");
    assert_eq!(outcome.seq, 1);
    assert!(!outcome.full_redraw);
    assert_ne!(a.frame_rgba(), initial_rgba.as_slice());
    assert!(!a.damage_rects().is_empty());
    assert!(a.display_list().ops.iter().any(|op| matches!(
        op,
        Op::DrawTextV3 { text, font, .. } if text == "Count 1" && font == "default"
    )));

    let mut stub = StubRenderer { damage: None, rects: Vec::new() };
    a.report_damage_to(&mut stub);
    assert_eq!(stub.damage.map(|d| d.full_redraw), Some(false));
    assert_eq!(stub.rects, a.damage_rects());
}

#[test]
fn session_fail_closed_paths_keep_last_good_frame_and_gap_free_seq() {
    let mut session =
        DynamicSession::load_with_fonts(SCRIPT, VIEWPORT, FontRegistry::new()).expect("load");
    let initial_list = session.display_list().clone();
    let initial_rgba = session.frame_rgba().to_vec();
    let initial_state = session.state_json().to_string();
    assert!(session.damage_rects().is_empty());

    let err = session.apply_event("4").expect_err("layout overflow from list growth");
    assert!(matches!(err, DynamicError::Layout(_)));
    assert_eq!(session.display_list(), &initial_list);
    assert_eq!(session.frame_rgba(), initial_rgba.as_slice());
    assert_eq!(session.state_json(), initial_state.as_str());
    assert!(session.damage_rects().is_empty());
    assert_eq!(session.last_applied_seq(), 0);

    let err = session.apply_event("5").expect_err("invalid tree JSON");
    assert!(matches!(err, DynamicError::Render(_)));
    assert_eq!(session.display_list(), &initial_list);
    assert_eq!(session.frame_rgba(), initial_rgba.as_slice());
    assert_eq!(session.state_json(), initial_state.as_str());
    assert_eq!(session.last_applied_seq(), 0);

    // Missing font fails closed before a session exists.
    let err = match DynamicSession::load_with_fonts(SCRIPT, VIEWPORT, FontRegistry::empty()) {
        Ok(_) => panic!("missing default font must fail"),
        Err(err) => err,
    };
    assert!(matches!(err, DynamicError::Render(_)));

    // Replacing fonts with a missing-font registry keeps the last good frame pixels.
    session.replace_fonts(FontRegistry::empty());
    assert_eq!(session.frame_rgba(), initial_rgba.as_slice());

    let outcome = session.apply_event("3").expect("valid update");
    assert_eq!(outcome.seq, 1, "failed candidates burned no seq");
    assert_eq!(session.last_applied_seq(), 1);
    assert_ne!(session.frame_rgba(), initial_rgba.as_slice());

    let err = session.apply_event("4").expect_err("overflow after a valid frame");
    assert!(matches!(err, DynamicError::Layout(_)));
    assert_eq!(session.last_applied_seq(), 1);
    let outcome = session.apply_event("3").expect("valid update after failure");
    assert_eq!(outcome.seq, 2, "seq remains contiguous after failures");
}
