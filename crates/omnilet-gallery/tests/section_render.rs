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

#[test]
fn section_render_hashes_are_deterministic_and_match_pinned_baseline() {
    let mut session = load_gallery_session();
    let sections = [
        ("selectLayout", "layout"),
        ("selectText", "text"),
        ("selectButtons", "buttons"),
        ("selectLists", "lists"),
        ("selectState", "state"),
        ("selectInput", "input"),
        ("selectUpdates", "updates"),
    ];
    let mut hashes = Vec::new();
    for (method, name) in sections {
        tap_method(&mut session, method);
        let pixels = session.frame_rgba();
        assert_eq!(pixels.len(), 1024 * 712 * 4, "section {name} pixel length");
        let full = rasterize_pixels_with_fonts(session.display_list(), &FontRegistry::new())
            .expect("full raster");
        assert_eq!(pixels, full.rgba.as_slice(), "partial pixels equal full for {name}");
        hashes.push(fnv1a(pixels));
    }
    assert_eq!(
        hashes,
        vec![
            "76b6e6746da06b39",
            "77e84d4626fc1fbe",
            "30735dd8b44bdb71",
            "9f16e0370f92b3a0",
            "8c7c19cfc608cfb9",
            "9d3d78e4cefb095c",
            "e5cb714eb3e8f9ec",
        ]
    );
}
