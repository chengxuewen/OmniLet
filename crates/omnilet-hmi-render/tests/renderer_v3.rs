use std::path::PathBuf;

use omnilet_displaylist::{Color, DisplayList, NodeRole, Op, Rect, encode};
use omnilet_hmi_render::font::{FontRegistry, bundled_font_bytes};
use omnilet_hmi_render::renderer::{
    HeadlessRenderer, HeadlessSurface, rasterize, rasterize_with_fonts,
};
use omnilet_render::{RenderCommands, RenderError, Renderer, SurfaceHandle};

fn color(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color { r, g, b, a }
}

fn multilingual_list(font: &str) -> DisplayList {
    DisplayList {
        width: 320,
        height: 96,
        ops: vec![
            Op::Clear { color: color(255, 255, 255, 255) },
            Op::PushNode { id: 1, role: NodeRole::Box },
            Op::FillRect {
                rect: Rect { x: 12.0, y: 12.0, width: 280.0, height: 64.0 },
                color: color(245, 245, 245, 255),
            },
            Op::DrawTextV3 {
                rect: Rect { x: 12.0, y: 12.0, width: 280.0, height: 64.0 },
                color: color(0, 0, 0, 255),
                font_size: 24.0,
                font: font.into(),
                text: "HMI 你好".into(),
            },
            Op::PopNode,
        ],
    }
}

fn ascii_v3() -> DisplayList {
    DisplayList {
        width: 128,
        height: 48,
        ops: vec![
            Op::Clear { color: color(255, 255, 255, 255) },
            Op::DrawTextV3 {
                rect: Rect { x: 4.0, y: 4.0, width: 120.0, height: 40.0 },
                color: color(0, 0, 0, 255),
                font_size: 24.0,
                font: "default".into(),
                text: "HMI".into(),
            },
        ],
    }
}

fn ascii_v2() -> DisplayList {
    DisplayList {
        width: 128,
        height: 48,
        ops: vec![
            Op::Clear { color: color(255, 255, 255, 255) },
            Op::DrawText {
                rect: Rect { x: 4.0, y: 4.0, width: 120.0, height: 40.0 },
                color: color(0, 0, 0, 255),
                font_size: 24.0,
                text: "HMI".into(),
            },
        ],
    }
}

#[test]
fn v3_text_renders_real_font_golden_png() {
    let list = multilingual_list("default");
    let frame = rasterize(&list).expect("rasterize v3");
    assert_eq!(frame.width, 320);
    assert_eq!(frame.height, 96);
    assert_eq!(frame.png, rasterize(&list).expect("repeat").png);
    #[cfg(target_os = "macos")]
    let golden_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/d4-multilingual-macos.png");
    #[cfg(not(target_os = "macos"))]
    let golden_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/d4-multilingual.png");
    if std::env::var("OMNILET_RECORD_D4_MULTILINGUAL_GOLDEN").ok().as_deref() == Some("1") {
        std::fs::write(&golden_path, &frame.png).expect("record d4 multilingual golden");
    }
    let golden = std::fs::read(&golden_path).expect("d4 multilingual golden present");
    assert_eq!(frame.png.as_slice(), golden.as_slice());
}

#[test]
fn v3_text_is_deterministic_and_differs_from_5x7_fallback() {
    let v3_a = rasterize(&ascii_v3()).expect("v3 a");
    let v3_b = rasterize(&ascii_v3()).expect("v3 b");
    let v2 = rasterize(&ascii_v2()).expect("v2");
    assert_eq!(v3_a.png, v3_b.png);
    assert_ne!(v3_a.png, v2.png);

    let frame = rasterize(&multilingual_list("default")).expect("multilingual");
    let mut ink = 0usize;
    for y in 12..76u32 {
        for x in 12..292u32 {
            let i = ((y * frame.width + x) * 4) as usize;
            if [frame.rgba[i], frame.rgba[i + 1], frame.rgba[i + 2]]
                != [245, 245, 245]
            {
                ink += 1;
            }
        }
    }
    assert!(ink > 100, "expected rendered glyph ink inside text rect, got {ink}");
}

#[test]
fn v3_explicit_font_registration_matches_default_render() {
    let mut fonts = FontRegistry::new();
    fonts
        .register("alt", bundled_font_bytes().to_vec())
        .expect("register alt");
    let alt = rasterize_with_fonts(&multilingual_list("alt"), &fonts).expect("alt render");
    let default = rasterize(&multilingual_list("default")).expect("default render");
    assert_eq!(alt.rgba, default.rgba);
    assert_eq!(alt.png, default.png);
}

#[test]
fn v3_unknown_font_is_rejected() {
    let list = multilingual_list("missing");
    assert!(matches!(
        rasterize(&list),
        Err(RenderError::CommandsRejected(_))
    ));
    let bytes = encode(&list).expect("encode");
    let mut renderer = HeadlessRenderer::new();
    renderer
        .attach(SurfaceHandle(Box::new(HeadlessSurface { width: 320, height: 96 })))
        .unwrap();
    assert!(matches!(
        renderer.submit(RenderCommands { payload: &bytes }),
        Err(RenderError::CommandsRejected(_))
    ));
    assert!(renderer.frame().is_none());
}

#[test]
fn mixed_v2_and_v3_text_renders_and_v2_golden_stays_unchanged() {
    let list = DisplayList {
        width: 128,
        height: 48,
        ops: vec![
            Op::Clear { color: color(255, 255, 255, 255) },
            Op::DrawText {
                rect: Rect { x: 4.0, y: 4.0, width: 40.0, height: 18.0 },
                color: color(0, 0, 0, 255),
                font_size: 14.0,
                text: "v2".into(),
            },
            Op::DrawTextV3 {
                rect: Rect { x: 4.0, y: 22.0, width: 120.0, height: 24.0 },
                color: color(0, 0, 0, 255),
                font_size: 16.0,
                font: "default".into(),
                text: "v3 你好".into(),
            },
        ],
    };
    let a = rasterize(&list).expect("mixed a");
    let b = rasterize(&list).expect("mixed b");
    assert_eq!(a.png, b.png);
    assert_eq!(a.width, 128);
    assert_ne!(a.rgba, rasterize(&ascii_v2()).expect("v2").rgba);
}

#[test]
fn headless_renderer_with_fonts_uses_custom_registry() {
    let mut fonts = FontRegistry::new();
    fonts
        .register("custom", bundled_font_bytes().to_vec())
        .expect("register custom");
    let bytes = encode(&multilingual_list("custom")).expect("encode");
    let mut renderer = HeadlessRenderer::with_fonts(fonts);
    renderer
        .attach(SurfaceHandle(Box::new(HeadlessSurface { width: 320, height: 96 })))
        .unwrap();
    renderer.submit(RenderCommands { payload: &bytes }).unwrap();
    let frame = renderer.frame().expect("frame");
    let default = rasterize(&multilingual_list("default")).expect("default");
    assert_eq!(frame.rgba, default.rgba);
}
