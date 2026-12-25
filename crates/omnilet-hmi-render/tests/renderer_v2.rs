use omnilet_displaylist::{Color, DisplayList, NodeRole, Op, Rect, encode};
use omnilet_hmi_render::renderer::{HeadlessRenderer, HeadlessSurface};
use omnilet_render::{RenderCommands, RenderError, Renderer, SurfaceHandle};

fn color(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color { r, g, b, a }
}

fn fixture_v1() -> DisplayList {
    DisplayList {
        width: 64,
        height: 48,
        ops: vec![
            Op::Clear { color: color(255, 255, 255, 255) },
            Op::FillRect {
                rect: Rect { x: 0.0, y: 0.0, width: 64.0, height: 48.0 },
                color: color(240, 240, 240, 255),
            },
            Op::FillRect {
                rect: Rect { x: 8.0, y: 8.0, width: 48.0, height: 16.0 },
                color: color(255, 0, 0, 255),
            },
            Op::StrokeRect {
                rect: Rect { x: 8.0, y: 28.0, width: 48.0, height: 12.0 },
                color: color(0, 0, 255, 255),
                width: 2.0,
            },
            Op::PushClip { rect: Rect { x: 8.0, y: 8.0, width: 20.0, height: 8.0 } },
            Op::FillRect {
                rect: Rect { x: 20.0, y: 8.0, width: 30.0, height: 8.0 },
                color: color(0, 255, 0, 255),
            },
            Op::PopClip,
        ],
    }
}

fn render_bytes(bytes: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut concrete = HeadlessRenderer::new();
    {
        let r: &mut dyn Renderer = &mut concrete;
        r.attach(SurfaceHandle(Box::new(HeadlessSurface { width, height }))).unwrap();
        r.submit(RenderCommands { payload: bytes }).unwrap();
    }
    concrete.frame().expect("frame stored").png.clone()
}

fn render_rgba(list: &DisplayList) -> Vec<u8> {
    let bytes = encode(list).unwrap();
    let mut concrete = HeadlessRenderer::new();
    {
        let r: &mut dyn Renderer = &mut concrete;
        r.attach(SurfaceHandle(Box::new(HeadlessSurface {
            width: list.width,
            height: list.height,
        })))
        .unwrap();
        r.submit(RenderCommands { payload: &bytes }).unwrap();
    }
    concrete.frame().expect("frame stored").rgba.clone()
}

#[test]
fn v2_text_renders_deterministically_and_matches_golden() {
    let list = DisplayList {
        width: 64,
        height: 24,
        ops: vec![
            Op::Clear { color: color(255, 255, 255, 255) },
            Op::PushNode { id: 1, role: NodeRole::Text },
            Op::DrawText {
                rect: Rect { x: 4.0, y: 4.0, width: 48.0, height: 16.0 },
                color: color(0, 0, 0, 255),
                font_size: 14.0,
                text: "+1".into(),
            },
            Op::PopNode,
        ],
    };
    let bytes = encode(&list).unwrap();
    let png = render_bytes(&bytes, 64, 24);
    assert_eq!(png, render_bytes(&bytes, 64, 24));
    assert_eq!(png.as_slice(), include_bytes!("golden/d2-text.png").as_slice());
}

#[test]
fn v1_golden_remains_byte_identical() {
    let bytes = encode(&fixture_v1()).unwrap();
    let png = render_bytes(&bytes, 64, 48);
    assert_eq!(png.as_slice(), include_bytes!("golden/d1-headless.png").as_slice());
}

#[test]
fn truncated_text_box_clips_glyphs() {
    let list = DisplayList {
        width: 32,
        height: 24,
        ops: vec![
            Op::Clear { color: color(255, 255, 255, 255) },
            Op::DrawText {
                rect: Rect { x: 4.0, y: 4.0, width: 4.0, height: 8.0 },
                color: color(0, 0, 0, 255),
                font_size: 14.0,
                text: "+1".into(),
            },
        ],
    };
    let rgba = render_rgba(&list);
    let mut black_inside = 0;
    for y in 0..24u32 {
        for x in 0..32u32 {
            let i = ((y * 32 + x) * 4) as usize;
            let px = [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]];
            let inside = (4..8).contains(&x) && (4..12).contains(&y);
            if inside {
                if px == [0, 0, 0, 255] {
                    black_inside += 1;
                }
            } else {
                assert_eq!(px, [255, 255, 255, 255], "pixel ({x},{y}) outside clip changed");
            }
        }
    }
    assert!(black_inside > 0, "clipped glyph should still draw inside the rect");
}

#[test]
fn ascii_space_draws_nothing() {
    let base = DisplayList {
        width: 32,
        height: 24,
        ops: vec![Op::Clear { color: color(255, 255, 255, 255) }],
    };
    let space = DisplayList {
        width: 32,
        height: 24,
        ops: vec![
            Op::Clear { color: color(255, 255, 255, 255) },
            Op::PushNode { id: 1, role: NodeRole::Text },
            Op::DrawText {
                rect: Rect { x: 4.0, y: 4.0, width: 24.0, height: 16.0 },
                color: color(0, 0, 0, 255),
                font_size: 14.0,
                text: "   ".into(),
            },
            Op::PopNode,
        ],
    };
    assert_eq!(render_rgba(&space), render_rgba(&base));
}

#[test]
fn invalid_v2_payload_returns_commands_rejected() {
    let mut raw = Vec::new();
    raw.extend_from_slice(b"OMDL");
    raw.extend_from_slice(&2u16.to_le_bytes());
    raw.extend_from_slice(&64u32.to_le_bytes());
    raw.extend_from_slice(&48u32.to_le_bytes());
    raw.extend_from_slice(&1u32.to_le_bytes());
    raw.push(7); // PopNode at depth zero

    let mut r = HeadlessRenderer::new();
    r.attach(SurfaceHandle(Box::new(HeadlessSurface { width: 64, height: 48 }))).unwrap();
    let res = r.submit(RenderCommands { payload: &raw });
    assert!(matches!(res, Err(RenderError::CommandsRejected(_))));
}
