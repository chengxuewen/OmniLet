use omnilet_hmi_render::font::{
    FontError, FontRegistry, bundled_font_bytes, shape_text,
};

fn assert_send<T: Send>() {}

fn all_finite(glyphs: &[omnilet_hmi_render::font::ShapedGlyph]) -> bool {
    glyphs.iter().all(|glyph| {
        glyph.x.is_finite() && glyph.y.is_finite() && glyph.font_size.is_finite()
    })
}

#[test]
fn default_registry_shapes_latin_and_cjk_deterministically() {
    let registry = FontRegistry::new();
    for text in ["Hi", "你好"] {
        let first = shape_text(&registry, "default", text, 24.0, 280.0).expect("shape");
        let second = shape_text(&registry, "default", text, 24.0, 280.0).expect("shape");
        assert!(!first.glyphs.is_empty(), "text {text:?} produced no glyphs");
        assert!(first.width > 0.0);
        assert!(first.height > 0.0);
        assert!(all_finite(&first.glyphs));
        assert_eq!(first, second);
        assert!(first.glyphs.iter().all(|glyph| glyph.font == "default"));
    }
}

#[test]
fn explicit_font_registration_loads_bytes_and_matches_default() {
    let mut registry = FontRegistry::new();
    registry
        .register("alt", bundled_font_bytes().to_vec())
        .expect("register alt");
    assert!(registry.contains("alt"));
    assert!(registry.contains("default"));

    let default = shape_text(&registry, "default", "HMI 你好", 18.0, 200.0).expect("default");
    let alt = shape_text(&registry, "alt", "HMI 你好", 18.0, 200.0).expect("alt");
    let strip_font = |glyphs: &[omnilet_hmi_render::font::ShapedGlyph]| {
        glyphs
            .iter()
            .map(|glyph| (glyph.glyph_id, glyph.x, glyph.y, glyph.font_size))
            .collect::<Vec<_>>()
    };
    assert_eq!(strip_font(&default.glyphs), strip_font(&alt.glyphs));
    assert_eq!(default.width, alt.width);
    assert_eq!(default.height, alt.height);
}

#[test]
fn unknown_font_and_system_family_are_not_resolved() {
    let registry = FontRegistry::new();
    assert_eq!(
        shape_text(&registry, "missing", "Hi", 12.0, 100.0),
        Err(FontError::UnknownFont)
    );
    assert_eq!(
        shape_text(&registry, "DejaVu Sans", "Hi", 12.0, 100.0),
        Err(FontError::UnknownFont)
    );
}

#[test]
fn invalid_duplicate_and_corrupt_fonts_are_rejected_without_mutating_registry() {
    let mut registry = FontRegistry::new();
    assert_eq!(
        registry.register("bad id", bundled_font_bytes().to_vec()),
        Err(FontError::InvalidFontId)
    );
    assert_eq!(
        registry.register("", bundled_font_bytes().to_vec()),
        Err(FontError::InvalidFontId)
    );
    assert_eq!(
        registry.register("default", bundled_font_bytes().to_vec()),
        Err(FontError::DuplicateFont)
    );
    registry
        .register("alt", bundled_font_bytes().to_vec())
        .expect("register alt");
    assert_eq!(
        registry.register("alt", bundled_font_bytes().to_vec()),
        Err(FontError::DuplicateFont)
    );
    assert_eq!(
        registry.register("broken", b"not a font".to_vec()),
        Err(FontError::InvalidFontData)
    );
    assert!(!registry.contains("broken"));
    let shaped = shape_text(&registry, "default", "ok", 12.0, 100.0).expect("default intact");
    assert!(!shaped.glyphs.is_empty());
}

#[test]
fn shape_text_wraps_at_max_width_and_is_empty_for_empty_text() {
    let registry = FontRegistry::new();
    let wide = shape_text(&registry, "default", "hello world hello world", 18.0, 600.0)
        .expect("wide");
    let narrow = shape_text(&registry, "default", "hello world hello world", 18.0, 40.0)
        .expect("narrow");
    assert!(narrow.height > wide.height);
    assert!(narrow.glyphs.len() >= wide.glyphs.len());
    assert!(all_finite(&narrow.glyphs));

    let empty = shape_text(&registry, "default", "", 18.0, 100.0).expect("empty");
    assert!(empty.glyphs.is_empty());
    assert_eq!(empty.width, 0.0);
    assert_eq!(empty.height, 0.0);
}

#[test]
fn font_registry_is_send() {
    assert_send::<FontRegistry>();
}
