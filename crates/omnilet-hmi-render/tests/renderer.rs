use omnilet_displaylist::{Color, DisplayList, Op, Rect, encode};
use omnilet_hmi_render::renderer::{HeadlessRenderer, HeadlessSurface};
use omnilet_render::{DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle};

fn color(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color { r, g, b, a }
}

fn fixture_list() -> DisplayList {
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

fn render_through_trait(bytes: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut concrete = HeadlessRenderer::new();
    {
        let r: &mut dyn Renderer = &mut concrete;
        r.attach(SurfaceHandle(Box::new(HeadlessSurface { width, height }))).unwrap();
        r.submit(RenderCommands { payload: bytes }).unwrap();
        r.report_damage(DamageReport { full_redraw: true });
    }
    assert!(concrete.full_redraw());
    concrete.frame().expect("frame stored").png.clone()
}

#[test]
fn renderer_renders_encoded_ops_and_repeats_identically() {
    let bytes = encode(&fixture_list()).unwrap();
    let png_a = render_through_trait(&bytes, 64, 48);
    let png_b = render_through_trait(&bytes, 64, 48);
    assert_eq!(png_a, png_b);
    assert_eq!(&png_a[..8], b"\x89PNG\r\n\x1a\n");
    let golden = include_bytes!("golden/d1-headless.png");
    assert_eq!(png_a.as_slice(), golden.as_slice());
}

#[test]
fn submit_before_attach_and_wrong_surface_fail() {
    let mut r = HeadlessRenderer::new();
    let bytes = encode(&fixture_list()).unwrap();
    assert!(matches!(
        Renderer::submit(&mut r, RenderCommands { payload: &bytes }),
        Err(RenderError::AttachFailed(_))
    ));
    let wrong = r.attach(SurfaceHandle(Box::new(7u32)));
    assert!(matches!(wrong, Err(RenderError::AttachFailed(_))));
    r.attach(SurfaceHandle(Box::new(HeadlessSurface { width: 64, height: 48 }))).unwrap();
    let again = r.attach(SurfaceHandle(Box::new(HeadlessSurface { width: 64, height: 48 })));
    assert!(matches!(again, Err(RenderError::AttachFailed(_))));
}

#[test]
fn malformed_display_list_returns_commands_rejected() {
    let mut r = HeadlessRenderer::new();
    r.attach(SurfaceHandle(Box::new(HeadlessSurface { width: 64, height: 48 }))).unwrap();
    let bad = r.submit(RenderCommands { payload: b"not-a-display-list" });
    assert!(matches!(bad, Err(RenderError::CommandsRejected(_))));
}

#[test]
fn decode_rejected_payloads_return_commands_rejected() {
    let raw_header = || {
        let mut raw = Vec::new();
        raw.extend_from_slice(b"OMDL");
        raw.extend_from_slice(&1u16.to_le_bytes());
        raw.extend_from_slice(&64u32.to_le_bytes());
        raw.extend_from_slice(&48u32.to_le_bytes());
        raw.extend_from_slice(&1u32.to_le_bytes());
        raw
    };
    let mut pop = raw_header();
    pop.push(5);
    let mut non_finite = raw_header();
    non_finite.push(2);
    for value in [f32::NAN, 0.0f32, 1.0, 1.0] {
        non_finite.extend_from_slice(&value.to_le_bytes());
    }
    non_finite.extend_from_slice(&[0, 0, 0, 255]);

    let mut r = HeadlessRenderer::new();
    r.attach(SurfaceHandle(Box::new(HeadlessSurface { width: 64, height: 48 }))).unwrap();
    assert!(matches!(
        r.submit(RenderCommands { payload: &pop }),
        Err(RenderError::CommandsRejected(_))
    ));
    assert!(matches!(
        r.submit(RenderCommands { payload: &non_finite }),
        Err(RenderError::CommandsRejected(_))
    ));
}

#[test]
fn dimension_mismatch_rejected() {
    let mut r = HeadlessRenderer::new();
    r.attach(SurfaceHandle(Box::new(HeadlessSurface { width: 32, height: 32 }))).unwrap();
    let bytes = encode(&fixture_list()).unwrap();
    let res = r.submit(RenderCommands { payload: &bytes });
    assert!(matches!(res, Err(RenderError::CommandsRejected(_))));
}

#[test]
fn clip_does_not_leak_across_frames() {
    let clipped = encode(&fixture_list()).unwrap();
    let plain = encode(&DisplayList {
        width: 64,
        height: 48,
        ops: vec![
            Op::Clear { color: color(255, 255, 255, 255) },
            Op::FillRect {
                rect: Rect { x: 20.0, y: 8.0, width: 30.0, height: 8.0 },
                color: color(0, 255, 0, 255),
            },
        ],
    })
    .unwrap();

    let mut first = HeadlessRenderer::new();
    first.attach(SurfaceHandle(Box::new(HeadlessSurface { width: 64, height: 48 }))).unwrap();
    first.submit(RenderCommands { payload: &clipped }).unwrap();
    first.submit(RenderCommands { payload: &plain }).unwrap();
    let first_frame = first.frame().unwrap().clone();

    let mut second = HeadlessRenderer::new();
    second.attach(SurfaceHandle(Box::new(HeadlessSurface { width: 64, height: 48 }))).unwrap();
    second.submit(RenderCommands { payload: &plain }).unwrap();
    let second_frame = second.frame().unwrap();

    assert_eq!(first_frame.rgba, second_frame.rgba);
    assert_eq!(first_frame.png, second_frame.png);
}

#[test]
fn headless_renderer_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<HeadlessRenderer>();
    assert_send::<Box<dyn Renderer>>();
}
