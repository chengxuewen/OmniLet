use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::ViewportSize;

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({ hover: 0, down: 0, up: 0, move: 0, lastDx: 0 })
createPage({
  state,
  methods: {
    draw(ev) { ev.ctx.fillStyle = '#ffffff'; ev.ctx.fillRect(0, 0, 20, 20) },
    onEnter() { state.hover++ },
    onDown() { state.down++ },
    onMove(ev) { state.move++; state.lastDx = ev.dx },
    onUp() { state.up++ },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  var canvas = globalThis.__omniletCanvasFor('2', 'draw', 20, 20)
  return JSON.stringify({ uid: '1', role: 'box', style: { width: 40, height: 20, flexDirection: 'row', padding: 0, gap: 0 }, children: [
    { uid: '2', role: 'canvas', style: { width: 20, height: 20, flexDirection: 'column', padding: 0, gap: 0 }, canvas: canvas,
      pointer: { pointerenter: 'onEnter', pointerdown: 'onDown', pointermove: 'onMove', pointerup: 'onUp' }, children: [] }
  ] })
}
"#;

#[test]
fn canvas_pointer_events_enter_down_move_capture_up() {
    let mut s = DynamicSession::load(SCRIPT, ViewportSize { width: 40, height: 20 }).expect("load");
    let _ = s.pointer_move(10.0, 10.0).expect("enter");
    let _ = s.pointer_down(10.0, 10.0).expect("down");
    let _ = s.pointer_move(12.0, 10.0).expect("move");
    let _ = s.pointer_up(12.0, 10.0).expect("up");
    let json = s.state_json();
    assert!(json.contains("\"hover\":1"), "{json}");
    assert!(json.contains("\"down\":1"), "{json}");
    assert!(json.contains("\"move\":1"), "{json}");
    assert!(json.contains("\"up\":1"), "{json}");
    assert!(json.contains("\"lastDx\":2"), "{json}");
}
