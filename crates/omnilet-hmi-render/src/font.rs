//! Explicit font registry and deterministic cosmic-text shaping.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight};
use skia_safe::{FontMgr, Typeface};
use fontdb::{Database, ID, Source};
use omnilet_displaylist::{DEFAULT_FONT_ID, is_valid_font_id};

pub const BOLD_FONT_ID: &str = "default-bold";

const DEFAULT_FONT_BYTES: &[u8] =
    include_bytes!("../assets/fonts/NotoSansCJKsc-Regular.otf");
const BOLD_FONT_BYTES: &[u8] =
    include_bytes!("../assets/fonts/NotoSansCJKsc-Bold.otf");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontError {
    InvalidFontId,
    DuplicateFont,
    InvalidFontData,
    UnknownFont,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShapedGlyph {
    pub font: String,
    pub glyph_id: u32,
    pub x: f32,
    pub y: f32,
    pub font_size: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasTextMetrics {
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShapedText {
    pub glyphs: Vec<ShapedGlyph>,
    pub width: f32,
    pub height: f32,
}

type FontData = Arc<dyn AsRef<[u8]> + Send + Sync>;

#[derive(Clone)]
struct FontFace {
    id: String,
    family: String,
    data: FontData,
    typeface: Typeface,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ShapeCacheKey {
    font: String,
    text: String,
    font_size_bits: u32,
    max_width_bits: u32,
    line_height_bits: u32,
    letter_spacing_bits: u32,
}

const SHAPE_CACHE_CAPACITY: usize = 4096;

pub struct FontRegistry {
    faces: Vec<FontFace>,
    shape_cache: Mutex<HashMap<ShapeCacheKey, ShapedText>>,
}

impl Default for FontRegistry {
    fn default() -> Self {
        Self::new()
    }
}

pub fn bundled_font_bytes() -> &'static [u8] {
    DEFAULT_FONT_BYTES
}

pub fn bundled_bold_font_bytes() -> &'static [u8] {
    BOLD_FONT_BYTES
}

/// Files served to Web `@font-face` and staged by H5/App hosts (D62).
pub fn bundled_font_files() -> &'static [(&'static str, &'static [u8])] {
    &[
        ("NotoSansCJKsc-Regular.otf", DEFAULT_FONT_BYTES),
        ("NotoSansCJKsc-Bold.otf", BOLD_FONT_BYTES),
    ]
}

fn parse_face(id: &str, data: FontData) -> Option<FontFace> {
    let mut db = Database::new();
    let ids = db.load_font_source(Source::Binary(Arc::clone(&data)));
    let face = db.face(*ids.first()?)?;
    let family = face.families.first()?.0.clone();
    let bytes = data.as_ref().as_ref();
    let typeface = FontMgr::custom_empty()
        .and_then(|font_mgr| font_mgr.new_from_bytes(bytes, None))
        .or_else(|| FontMgr::new().new_from_bytes(bytes, None))
        .or_else(|| FontMgr::empty().new_from_bytes(bytes, None))?;
    Some(FontFace { id: id.to_owned(), family, data, typeface })
}

impl FontRegistry {
    fn empty_cache() -> Mutex<HashMap<ShapeCacheKey, ShapedText>> {
        Mutex::new(HashMap::new())
    }

    pub fn new() -> Self {
        let mut registry = Self { faces: Vec::new(), shape_cache: Self::empty_cache() };
        let data: FontData = Arc::new(DEFAULT_FONT_BYTES.to_vec());
        if let Some(face) = parse_face(DEFAULT_FONT_ID, data) {
            registry.faces.push(face);
        }
        let bold: FontData = Arc::new(BOLD_FONT_BYTES.to_vec());
        if let Some(face) = parse_face(BOLD_FONT_ID, bold) {
            registry.faces.push(face);
        }
        registry
    }

    /// Registry with no faces (fail-closed tests and explicit-only hosts).
    pub fn empty() -> Self {
        Self { faces: Vec::new(), shape_cache: Self::empty_cache() }
    }

    pub fn register(&mut self, id: &str, data: Vec<u8>) -> Result<(), FontError> {
        if !is_valid_font_id(id) {
            return Err(FontError::InvalidFontId);
        }
        if self.contains(id) {
            return Err(FontError::DuplicateFont);
        }
        let data: FontData = Arc::new(data);
        let face = parse_face(id, data).ok_or(FontError::InvalidFontData)?;
        self.faces.push(face);
        if let Ok(mut cache) = self.shape_cache.lock() {
            cache.clear();
        }
        Ok(())
    }

    #[cfg(test)]
    fn cache_len(&self) -> usize {
        self.shape_cache.lock().map(|cache| cache.len()).unwrap_or(0)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.faces.iter().any(|face| face.id == id)
    }

    fn face(&self, id: &str) -> Option<&FontFace> {
        self.faces.iter().find(|face| face.id == id)
    }

    pub(crate) fn typeface(&self, id: &str) -> Option<Typeface> {
        self.face(id).map(|face| face.typeface.clone())
    }
}

fn empty_shape() -> ShapedText {
    ShapedText { glyphs: Vec::new(), width: 0.0, height: 0.0 }
}

pub fn measure_canvas_text(
    registry: &FontRegistry,
    font: &str,
    text: &str,
    font_size: f32,
    letter_spacing: f32,
) -> Result<CanvasTextMetrics, FontError> {
    let shaped = shape_text_with_metrics(
        registry,
        font,
        text,
        font_size,
        f32::INFINITY,
        font_size * 1.2,
        letter_spacing,
    )?;
    Ok(CanvasTextMetrics {
        width: shaped.width,
        ascent: font_size * 0.8,
        descent: font_size * 0.2,
    })
}

pub fn shape_text(
    registry: &FontRegistry,
    font: &str,
    text: &str,
    font_size: f32,
    max_width: f32,
) -> Result<ShapedText, FontError> {
    shape_text_with_metrics(
        registry,
        font,
        text,
        font_size,
        max_width,
        font_size * 1.2,
        0.0,
    )
}

pub fn shape_text_with_metrics(
    registry: &FontRegistry,
    font: &str,
    text: &str,
    font_size: f32,
    max_width: f32,
    line_height: f32,
    letter_spacing: f32,
) -> Result<ShapedText, FontError> {
    let requested = registry.face(font).ok_or(FontError::UnknownFont)?;
    if text.is_empty() || !font_size.is_finite() || font_size <= 0.0 {
        return Ok(empty_shape());
    }
    let line_height = if line_height.is_finite() && line_height > 0.0 {
        line_height
    } else {
        font_size * 1.2
    };
    let letter_spacing = if letter_spacing.is_finite() { letter_spacing } else { 0.0 };
    let key = ShapeCacheKey {
        font: font.to_owned(),
        text: text.to_owned(),
        font_size_bits: font_size.to_bits(),
        max_width_bits: max_width.to_bits(),
        line_height_bits: line_height.to_bits(),
        letter_spacing_bits: letter_spacing.to_bits(),
    };
    if let Ok(cache) = registry.shape_cache.lock() {
        if let Some(cached) = cache.get(&key) {
            return Ok(cached.clone());
        }
    }

    let mut db = Database::new();
    let mut id_map: Vec<(ID, String)> = Vec::new();
    for face in &registry.faces {
        let ids = db.load_font_source(Source::Binary(Arc::clone(&face.data)));
        for id in ids {
            id_map.push((id, face.id.clone()));
        }
    }

    let mut font_system = FontSystem::new_with_locale_and_db("en-US".to_owned(), db);
    let mut buffer = Buffer::new(&mut font_system, Metrics::new(font_size, line_height));
    if max_width.is_finite() {
        buffer.set_size(Some(max_width.max(0.0)), None);
    }
    let weight = if requested.id == BOLD_FONT_ID {
        Weight::BOLD
    } else {
        Weight::NORMAL
    };
    let attrs = Attrs::new().family(Family::Name(&requested.family)).weight(weight);
    buffer.set_text(text, &attrs, Shaping::Advanced, None);
    buffer.shape_until_scroll(&mut font_system, false);

    let mut glyphs = Vec::new();
    let mut width = 0.0f32;
    let mut height = 0.0f32;
    for run in buffer.layout_runs() {
        let glyph_count = run.glyphs.len() as f32;
        width = width.max(run.line_w + letter_spacing * glyph_count);
        height = height.max(run.line_top + run.line_height);
        for (index, glyph) in run.glyphs.iter().enumerate() {
            let actual = id_map
                .iter()
                .find(|(id, _)| *id == glyph.font_id)
                .map(|(_, name)| name.clone())
                .unwrap_or_else(|| requested.id.clone());
            glyphs.push(ShapedGlyph {
                font: actual,
                glyph_id: u32::from(glyph.glyph_id),
                x: glyph.x + glyph.font_size * glyph.x_offset + index as f32 * letter_spacing,
                y: run.line_y + glyph.y - glyph.font_size * glyph.y_offset,
                font_size: glyph.font_size,
            });
        }
    }
    let shaped = ShapedText { glyphs, width, height };
    if let Ok(mut cache) = registry.shape_cache.lock() {
        if cache.len() >= SHAPE_CACHE_CAPACITY {
            cache.clear();
        }
        cache.insert(key, shaped.clone());
    }
    Ok(shaped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_cache_reuses_entries_and_clears_on_register() {
        let registry = FontRegistry::new();
        assert_eq!(registry.cache_len(), 0);
        let first = shape_text(&registry, "default", "Cache test", 16.0, 200.0).unwrap();
        assert_eq!(registry.cache_len(), 1);
        let second = shape_text(&registry, "default", "Cache test", 16.0, 200.0).unwrap();
        assert_eq!(first, second);
        assert_eq!(registry.cache_len(), 1);
        let _ = shape_text(&registry, "default", "Cache test", 18.0, 200.0).unwrap();
        assert_eq!(registry.cache_len(), 2);
        assert_eq!(
            shape_text(&registry, "missing", "x", 12.0, 10.0),
            Err(FontError::UnknownFont)
        );
        assert_eq!(registry.cache_len(), 2);

        let mut custom = FontRegistry::empty();
        custom.register("alt", bundled_font_bytes().to_vec()).unwrap();
        let _ = shape_text(&custom, "alt", "Cache", 12.0, 100.0).unwrap();
        assert_eq!(custom.cache_len(), 1);
        custom.register("alt2", bundled_font_bytes().to_vec()).unwrap();
        assert_eq!(custom.cache_len(), 0);
    }

    #[test]
    fn shape_cache_overflow_clears_wholesale_then_inserts_new_entry() {
        let registry = FontRegistry::new();
        for index in 0..SHAPE_CACHE_CAPACITY {
            let text = format!("overflow-{index}");
            let _ = shape_text(&registry, "default", &text, 8.0, 100.0).unwrap();
        }
        assert_eq!(registry.cache_len(), SHAPE_CACHE_CAPACITY);
        let _ = shape_text(&registry, "default", "overflow-next", 8.0, 100.0).unwrap();
        assert_eq!(registry.cache_len(), 1);
    }
}
