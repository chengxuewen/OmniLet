use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::ViewportSize;

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({ frame: 0 })
createPage({
  state,
  methods: {
    draw(ev) {
      const ctx = ev.ctx
      ctx.fillStyle = state.frame === 0 ? '#ff0000' : '#0000ff'
      ctx.fillRect(0, 0, 20, 20)
      requestAnimationFrame(function () { state.frame++; ctx.fillStyle = '#0000ff'; ctx.fillRect(0, 0, 20, 20); requestAnimationFrame(function () { state.frame++ }) })
    },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var canvas = globalThis.__omniletCanvasFor('2', 'draw', 20, 20)
  return JSON.stringify({ uid: '1', role: 'box', style: { width: 20, height: 20, flexDirection: 'column', padding: 0, gap: 0 }, children: [
    { uid: '2', role: 'canvas', style: { width: 20, height: 20, flexDirection: 'column', padding: 0, gap: 0 }, canvas: canvas, children: [] }
  ] })
}
"#;

#[test]
fn animation_ticks_redraw_canvas_and_idle_returns_none() {
    let mut session = DynamicSession::load(SCRIPT, ViewportSize { width: 20, height: 20 }).expect("load");
    let before = session.frame_rgba()[0..4].to_vec();
    assert_eq!(before, vec![255, 0, 0, 255]);
    assert!(session.wants_animation_frame().expect("pending"));
    let frame = session.animation_tick(16).expect("tick").expect("frame");
    assert!(!frame.damage_rects.is_empty());
    assert!(frame.work_ms >= 0.0 && frame.raster_ms >= 0.0);
    assert_eq!(&session.frame_rgba()[0..4], &[0, 0, 255, 255]);
    let _ = session.animation_tick(32).expect("tick2");
    assert_eq!(session.animation_tick(48).expect("idle"), None);
    assert!(!session.wants_animation_frame().expect("no pending"));
}
