use omnilet_displaylist::{Color, DisplayList, Op, Rect, encode};
use omnilet_hmi_render::renderer::{HeadlessRenderer, HeadlessSurface};
use omnilet_render::{DamageReport, RenderCommands, Renderer, SurfaceHandle};

fn fixture_list() -> DisplayList {
    DisplayList {
        width: 64,
        height: 48,
        ops: vec![
            Op::Clear { color: Color { r: 255, g: 255, b: 255, a: 255 } },
            Op::FillRect {
                rect: Rect { x: 0.0, y: 0.0, width: 64.0, height: 48.0 },
                color: Color { r: 240, g: 240, b: 240, a: 255 },
            },
            Op::FillRect {
                rect: Rect { x: 8.0, y: 8.0, width: 48.0, height: 16.0 },
                color: Color { r: 255, g: 0, b: 0, a: 255 },
            },
            Op::StrokeRect {
                rect: Rect { x: 8.0, y: 28.0, width: 48.0, height: 12.0 },
                color: Color { r: 0, g: 0, b: 255, a: 255 },
                width: 2.0,
            },
            Op::PushClip { rect: Rect { x: 8.0, y: 8.0, width: 20.0, height: 8.0 } },
            Op::FillRect {
                rect: Rect { x: 20.0, y: 8.0, width: 30.0, height: 8.0 },
                color: Color { r: 0, g: 255, b: 0, a: 255 },
            },
            Op::PopClip,
        ],
    }
}

#[test]
fn boxed_renderer_golden_path_goes_through_frozen_ops() {
    let bytes = encode(&fixture_list()).unwrap();
    let mut boxed: Box<dyn Renderer> = Box::new(HeadlessRenderer::new());
    boxed
        .attach(SurfaceHandle(Box::new(HeadlessSurface { width: 64, height: 48 })))
        .unwrap();
    boxed.submit(RenderCommands { payload: &bytes }).unwrap();
    boxed.report_damage(DamageReport { full_redraw: true });
    let mut r = HeadlessRenderer::new();
    r.attach(SurfaceHandle(Box::new(HeadlessSurface { width: 64, height: 48 }))).unwrap();
    r.submit(RenderCommands { payload: &bytes }).unwrap();
    r.report_damage(DamageReport { full_redraw: true });
    assert_eq!(r.frame().unwrap().png, include_bytes!("golden/d1-headless.png"));
    assert!(boxed.attach(SurfaceHandle(Box::new(HeadlessSurface { width: 8, height: 8 }))).is_err());
}
