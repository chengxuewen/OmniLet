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
        "d7e4b5eb0dc6510c",
        "800a4cc4d7906905",
        "b0427421af6aab48",
        "cd12d506c1fe2995",
        "9a435cd5b5dac02c",
        "aeaa7fc882af963c",
        "9eb4caded59855b8",
    ];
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
