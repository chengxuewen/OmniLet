use omnilet_displaylist::{Color, DisplayList, Op, Rect};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::{
    rasterize_pixels_with_fonts, rasterize_pixels_with_fonts_scaled, rasterize_with_fonts,
    rasterize_with_fonts_scaled,
};

fn sample_list() -> DisplayList {
    DisplayList {
        width: 100,
        height: 50,
        ops: vec![
            Op::Clear {
                color: Color { r: 10, g: 20, b: 30, a: 255 },
            },
            Op::FillRect {
                rect: Rect { x: 10.0, y: 5.0, width: 40.0, height: 20.0 },
                color: Color { r: 200, g: 100, b: 50, a: 255 },
            },
            Op::DrawTextV3 {
                rect: Rect { x: 4.0, y: 30.0, width: 80.0, height: 16.0 },
                color: Color { r: 255, g: 255, b: 255, a: 255 },
                font_size: 12.0,
                font: "default".to_string(),
                text: "Hi".to_string(),
            },
        ],
    }
}

fn pixel(frame: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let index = ((y * width + x) * 4) as usize;
    [
        frame[index],
        frame[index + 1],
        frame[index + 2],
        frame[index + 3],
    ]
}

#[test]
fn scale_one_matches_existing_raster_byte_identical() {
    let list = sample_list();
    let fonts = FontRegistry::new();
    let pixels = rasterize_pixels_with_fonts(&list, &fonts).expect("legacy pixels");
    let scaled_pixels =
        rasterize_pixels_with_fonts_scaled(&list, &fonts, 1.0).expect("scale 1 pixels");
    assert_eq!(scaled_pixels, pixels);
    let frame = rasterize_with_fonts(&list, &fonts).expect("legacy frame");
    let scaled_frame = rasterize_with_fonts_scaled(&list, &fonts, 1.0).expect("scale 1 frame");
    assert_eq!(scaled_frame, frame);
    assert_eq!(scaled_frame.width, 100);
    assert_eq!(scaled_frame.height, 50);
    assert_eq!(scaled_frame.rgba, frame.rgba);
    assert_eq!(scaled_frame.png, frame.png);
}

#[test]
fn scale_two_dimensions_are_logical_times_two() {
    let list = sample_list();
    let fonts = FontRegistry::new();
    let pixels = rasterize_pixels_with_fonts_scaled(&list, &fonts, 2.0).expect("scale 2 pixels");
    assert_eq!(pixels.width, 200);
    assert_eq!(pixels.height, 100);
    assert_eq!(pixels.rgba.len(), 200 * 100 * 4);
    // Clear color at top-left and scaled fill rect interior.
    let clear = pixel(&pixels.rgba, pixels.width, 0, 0);
    assert_eq!(&clear[..3], &[10, 20, 30]);
    let fill = pixel(&pixels.rgba, pixels.width, 30, 20);
    assert_eq!(&fill[..3], &[200, 100, 50]);
    let frame = rasterize_with_fonts_scaled(&list, &fonts, 2.0).expect("scale 2 frame");
    assert_eq!((frame.width, frame.height), (200, 100));
    assert_eq!(frame.rgba, pixels.rgba);
    assert!(!frame.png.is_empty());
}

#[test]
fn scale_two_rejects_zero_negative_nonfinite() {
    let list = sample_list();
    let fonts = FontRegistry::new();
    for scale in [0.0_f32, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(
            rasterize_pixels_with_fonts_scaled(&list, &fonts, scale).is_err(),
            "pixel scale {scale} must fail"
        );
        assert!(
            rasterize_with_fonts_scaled(&list, &fonts, scale).is_err(),
            "frame scale {scale} must fail"
        );
    }
}
