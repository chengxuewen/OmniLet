use omnilet_displaylist::{Color, DisplayList, Op, Rect};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;

fn pixel(pixels: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let offset = ((y * width + x) * 4) as usize;
    [
        pixels[offset],
        pixels[offset + 1],
        pixels[offset + 2],
        pixels[offset + 3],
    ]
}

#[test]
fn round_rect_paints_center_and_leaves_corner_background() {
    let list = DisplayList {
        width: 20,
        height: 20,
        ops: vec![
            Op::Clear { color: Color { r: 255, g: 255, b: 255, a: 255 } },
            Op::FillRoundRect {
                rect: Rect { x: 0.0, y: 0.0, width: 20.0, height: 20.0 },
                radius: 8.0,
                color: Color { r: 37, g: 99, b: 235, a: 255 },
            },
        ],
    };
    let frame = rasterize_pixels_with_fonts(&list, &FontRegistry::empty()).expect("raster");
    assert_eq!(pixel(&frame.rgba, 20, 10, 10), [37, 99, 235, 255]);
    assert_eq!(pixel(&frame.rgba, 20, 0, 0), [255, 255, 255, 255]);
}
