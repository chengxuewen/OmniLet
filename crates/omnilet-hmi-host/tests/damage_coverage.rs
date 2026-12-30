use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::ViewportSize;
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;
use omnilet_render::DamageRect;

const WIDTH: usize = 1024;
const HEIGHT: usize = 712;

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({ count: 0, grow: 0 })
createPage({
  state,
  methods: {
    bump() { state.count++ },
    resize() { state.grow = state.grow === 0 ? 24 : 0 },
    noop() {},
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  var rows = []
  for (var r = 0; r < 16; r++) {
    var cells = []
    for (var c = 0; c < 16; c++) {
      var i = r * 16 + c
      var cell = {
        uid: 'n' + i,
        role: 'box',
        style: { width: 40 + (i === 0 ? s.grow : 0), height: 30, flexDirection: 'row', padding: 0, gap: 0, fill: '#e0e0e0', textColor: '#102030', fontSize: 12 },
        children: []
      }
      if (i === 0) { cell.role = 'button'; cell.text = 'item ' + String(s.count); cell.tap = 'bump' }
      if (i === 1) { cell.role = 'button'; cell.text = 'resize'; cell.tap = 'resize' }
      if (i === 2) { cell.role = 'button'; cell.text = 'noop'; cell.tap = 'noop' }
      cells.push(cell)
    }
    rows.push({ uid: 'row' + r, role: 'box', style: { width: 700, height: 40, flexDirection: 'row', padding: 0, gap: 0, fill: '#ffffff' }, children: cells })
  }
  return JSON.stringify({
    uid: 'root',
    role: 'box',
    style: { width: 1024, height: 712, flexDirection: 'column', padding: 4, gap: 0, fill: '#f0f0f0' },
    children: rows,
  })
}
"#;

fn assert_matches_full_raster(session: &DynamicSession) {
    let full = rasterize_pixels_with_fonts(session.display_list(), &FontRegistry::new())
        .expect("full pixel raster");
    assert_eq!(session.frame_rgba(), full.rgba.as_slice());
}

fn assert_changed_pixels_inside_damage(
    before: &[u8],
    after: &[u8],
    damage: &[DamageRect],
) {
    assert_eq!(before.len(), WIDTH * HEIGHT * 4);
    assert_eq!(after.len(), before.len());
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let offset = (y * WIDTH + x) * 4;
            if before[offset..offset + 4] != after[offset..offset + 4] {
                assert!(
                    damage.iter().any(|rect| {
                        let x = x as i64;
                        let y = y as i64;
                        let rx = i64::from(rect.x);
                        let ry = i64::from(rect.y);
                        x >= rx
                            && x < rx + i64::from(rect.width)
                            && y >= ry
                            && y < ry + i64::from(rect.height)
                    }),
                    "changed pixel ({x},{y}) is outside returned damage rects"
                );
            }
        }
    }
}

#[test]
fn session_damage_rects_cover_changes_and_partial_matches_full() {
    let mut session = DynamicSession::load(
        SCRIPT,
        ViewportSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        },
    )
    .expect("session load");
    assert_matches_full_raster(&session);

    let before = session.frame_rgba().to_vec();
    let bump = session.apply_event("n0").expect("bump event");
    assert!(!bump.damage_rects.is_empty());
    let after_bump = session.frame_rgba().to_vec();
    assert_ne!(before, after_bump);
    assert_matches_full_raster(&session);
    assert_changed_pixels_inside_damage(&before, &after_bump, &bump.damage_rects);

    let resize = session.apply_event("n1").expect("resize event");
    assert!(!resize.damage_rects.is_empty());
    let after_resize = session.frame_rgba().to_vec();
    assert_ne!(after_bump, after_resize);
    assert_matches_full_raster(&session);
    assert_changed_pixels_inside_damage(&after_bump, &after_resize, &resize.damage_rects);

    let noop = session.apply_event("n2").expect("noop event");
    assert!(noop.damage_rects.is_empty());
    assert_eq!(session.frame_rgba(), after_resize.as_slice());
}
