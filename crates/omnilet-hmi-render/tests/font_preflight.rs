use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping};
use fontdb::Database;

const DEFAULT_FONT: &[u8] = include_bytes!("../assets/fonts/NotoSansCJKsc-Regular.otf");

#[test]
fn preflight_bundled_font_shapes_latin_and_cjk_with_explicit_database() {
    assert_eq!(&DEFAULT_FONT[..4], b"OTTO");

    let mut db = Database::new();
    db.load_font_data(DEFAULT_FONT.to_vec());
    let family = db
        .faces()
        .next()
        .and_then(|face| face.families.first().map(|(name, _)| name.clone()))
        .expect("bundled font exposes a family");
    assert!(!db.faces().next().is_none());

    let mut font_system = FontSystem::new_with_locale_and_db("en-US".to_owned(), db);
    for text in ["Hi", "你好"] {
        let mut buffer = Buffer::new(&mut font_system, Metrics::new(16.0, 19.2));
        buffer.set_size(Some(280.0), None);
        let attrs = Attrs::new().family(Family::Name(&family));
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut font_system, false);
        let mut glyph_count = 0usize;
        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                assert!(glyph.x.is_finite());
                assert!(glyph.y.is_finite());
                assert!(glyph.x_offset.is_finite());
                assert!(glyph.y_offset.is_finite());
                glyph_count += 1;
            }
        }
        assert!(glyph_count > 0, "text {text:?} produced no glyphs");
    }
}
