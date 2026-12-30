mod common;

use common::*;
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;

fn fnv1a(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

const SECTIONS: [(&str, &str); 15] = [
    ("selectLayout", "layout"),
    ("selectText", "text"),
    ("selectButtons", "buttons"),
    ("selectLists", "lists"),
    ("selectState", "state"),
    ("selectInput", "input"),
    ("selectUpdates", "updates"),
    ("selectHello", "hello"),
    ("selectColors", "colors"),
    ("selectPaths", "paths"),
    ("selectTransform", "transform"),
    ("selectFont", "font"),
    ("selectAlign", "align"),
    ("selectStress", "stress"),
    ("selectPointer", "pointer"),
];

#[cfg(not(target_os = "macos"))]
#[test]
fn section_render_hashes_are_deterministic_and_match_pinned_baseline() {
    let mut session = load_gallery_session();
    let mut hashes = Vec::new();
    for (index, (method, name)) in SECTIONS.iter().enumerate() {
        if index == 7 {
            tap_method(&mut session, "selectGroupCanvas");
        } else if index == 0 {
            tap_method(&mut session, "selectGroupFunctional");
        }
        tap_method(&mut session, *method);
        let pixels = session.frame_rgba();
        assert_eq!(pixels.len(), 1024 * 712 * 4, "section {name} pixel length");
        let full = rasterize_pixels_with_fonts(session.display_list(), &FontRegistry::new())
            .expect("full raster");
        assert_eq!(pixels, full.rgba.as_slice(), "partial pixels equal full for {name}");
        hashes.push(fnv1a(pixels));
    }
    let expected = vec![
        "e6927accbb5dbe65",
        "20c212974bd10030",
        "8646eab6b1bed478",
        "4b2ae9674346f5d3",
        "bfd13bb85ae05104",
        "e3542f652fcca20a",
        "afcee77114670fcc",
        "c93f9e9edcd4e057",
        "9333a8a725674423",
        "d41d65dde0231b08",
        "0c500b19c2fb0cf6",
        "587130aefcff1f82",
        "bf370deb21879450",
        "8d45b4070539258e",
        "73282181154dc867",
    ];
    assert_eq!(hashes, expected);
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "macOS gallery pins pending macOS host verification (D72 waiver)"]
fn section_render_hashes_are_deterministic_and_match_pinned_baseline() {
    panic!("macOS gallery pins pending macOS host verification (D72 waiver)");
}
