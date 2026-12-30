use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::ViewportSize;

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({ met: 0 })
createPage({
  state,
  methods: {
    draw(ev) {
      const ctx = ev.ctx
      ctx.fillStyle = '#ff0000'
      ctx.fillRect(0, 0, 50, 50)
      ctx.fillStyle = '#00ff00'
      ctx.beginPath()
      ctx.moveTo(50, 0)
      ctx.lineTo(100, 0)
      ctx.lineTo(100, 80)
      ctx.closePath()
      ctx.fill()
      const m = ctx.measureText('HMI')
      ctx.fillStyle = '#0000ff'
      ctx.fillText(m.width > 0 ? 'yes' : 'no', 5, 70)
    },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  var canvas = globalThis.__omniletCanvasFor('2', 'draw', 100, 80)
  return JSON.stringify({
    uid: '1', role: 'box',
    style: { width: 200, height: 100, flexDirection: 'column', padding: 0, gap: 0 },
    children: [{
      uid: '2', role: 'canvas',
      style: { width: 100, height: 80, flexDirection: 'column', padding: 0, gap: 0, fill: '#ffffff' },
      canvas: canvas,
      children: [],
    }],
  })
}
"#;

#[test]
fn native_canvas_draws_commands_and_measure_text_has_host_metrics() {
    let session = DynamicSession::load(SCRIPT, ViewportSize { width: 200, height: 100 }).expect("load");
    let rgba = session.frame_rgba();
    let pixel = |x: usize, y: usize| {
        let i = (y * 200 + x) * 4;
        (rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3])
    };
    assert_eq!(pixel(10, 10), (255, 0, 0, 255), "filled red rect");
    assert_eq!(pixel(90, 10), (0, 255, 0, 255), "filled green triangle");
    assert!(session.display_list().ops.iter().any(|op| matches!(op, omnilet_displaylist::Op::CanvasFillPath { .. })));
    assert!(session.display_list().ops.iter().any(|op| matches!(op, omnilet_displaylist::Op::CanvasFillText { text, .. } if text == "yes")));
}
