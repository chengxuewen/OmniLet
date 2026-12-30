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
    #[cfg(target_os = "macos")]
    let expected = vec![
        "fdd4daac3d0c23d0",
        "65c49bd02ebb1cd3",
        "4f3ffba65177b485",
        "71c3b67c27180fce",
        "c6854b3d8b137d01",
        "eae7b27bbd1a088e",
        "ba3a52f0f2dd21a0",
    ];
    // Linux pinned hashes still need a refresh on a Linux host after the 2026-12-29 rounded-corner unification.
    #[cfg(not(target_os = "macos"))]
    let expected = vec![
        "7fb70e48928e34c5",
        "789b88f2ac787522",
        "003774ba760ba3dd",
        "bdf4389de03717a4",
        "d13fb51d6d208eb9",
        "a036d8a8f617caf8",
        "8692cfe1e46afb20",
    ];
    assert_eq!(hashes, expected);
}
