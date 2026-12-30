//! Deterministic headless CPU renderer behind the frozen `Renderer` trait.
//!
//! `HeadlessRenderer` retains only plain data between frames; Skia surfaces
//! and paint objects are created and dropped inside each `submit` call.

use omnilet_displaylist::{CanvasPaint, Color, DisplayList, FillRule, LineCap, LineJoin, Op, PathVerb, Rect, TextAlign, TextBaseline, decode};
use omnilet_render::{
    DamageRect, DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle, SurfaceSize,
};
use skia_safe::{
    AlphaType, BlendMode, ClipOp, Color4f, ColorType, EncodedImageFormat, Font, GlyphId, ImageInfo, M44, Paint,
    PaintStyle, Path, PathBuilder, PathFillType, Pixmap, Point, RRect, Rect as SkRect,
    gradient::{Colors as GradientColors, Gradient, Interpolation},
    gradient::shaders as gradient_shaders,
    surfaces,
};

use crate::font::{FontError, FontRegistry, shape_text_with_metrics};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PixelFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameMode {
    Full,
    Partial,
    Empty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RenderStats {
    pub full: u64,
    pub partial: u64,
    pub empty: u64,
    pub uploaded_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeadlessSurface {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub png: Vec<u8>,
}

pub struct HeadlessRenderer {
    surface: Option<HeadlessSurface>,
    frame: Option<Frame>,
    full_redraw: bool,
    damage_rects: Vec<DamageRect>,
    pending_damage: Option<Vec<DamageRect>>,
    last_mode: Option<FrameMode>,
    stats: RenderStats,
    fonts: FontRegistry,
}

impl Default for HeadlessRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl HeadlessRenderer {
    pub fn new() -> Self {
        Self::with_fonts(FontRegistry::new())
    }

    pub fn with_fonts(fonts: FontRegistry) -> Self {
        Self {
            surface: None,
            frame: None,
            full_redraw: false,
            damage_rects: Vec::new(),
            pending_damage: None,
            last_mode: None,
            stats: RenderStats::default(),
            fonts,
        }
    }

    pub fn frame(&self) -> Option<&Frame> {
        self.frame.as_ref()
    }

    pub fn full_redraw(&self) -> bool {
        self.full_redraw
    }

    pub fn damage_rects(&self) -> &[DamageRect] {
        &self.damage_rects
    }

    pub fn stats(&self) -> RenderStats {
        self.stats
    }

    pub fn last_mode(&self) -> Option<FrameMode> {
        self.last_mode
    }
}

fn color4f(color: Color) -> Color4f {
    Color4f::new(
        f32::from(color.r) / 255.0,
        f32::from(color.g) / 255.0,
        f32::from(color.b) / 255.0,
        f32::from(color.a) / 255.0,
    )
}

fn sk_rect(rect: Rect) -> SkRect {
    SkRect::from_xywh(rect.x, rect.y, rect.width, rect.height)
}

fn damage_sk_rect(rect: DamageRect) -> SkRect {
    SkRect::from_xywh(rect.x as f32, rect.y as f32, rect.width as f32, rect.height as f32)
}

fn draw_v3_text(
    canvas: &skia_safe::Canvas,
    fonts: &FontRegistry,
    rect: &Rect,
    color: Color,
    font_size: f32,
    font: &str,
    text: &str,
) -> Result<(), RenderError> {
    draw_text_with_metrics(canvas, fonts, rect, color, font_size, font, text, font_size * 1.2, 0.0)
}

#[allow(clippy::too_many_arguments)]
fn draw_text_with_metrics(
    canvas: &skia_safe::Canvas,
    fonts: &FontRegistry,
    rect: &Rect,
    color: Color,
    font_size: f32,
    font: &str,
    text: &str,
    line_height: f32,
    letter_spacing: f32,
) -> Result<(), RenderError> {
    let shaped = shape_text_with_metrics(
        fonts,
        font,
        text,
        font_size,
        rect.width,
        line_height,
        letter_spacing,
    )
    .map_err(|err| match err {
        FontError::UnknownFont => RenderError::CommandsRejected("text font unknown"),
        _ => RenderError::CommandsRejected("text shaping failed"),
    })?;
    canvas.save();
    canvas.clip_rect(sk_rect(*rect), ClipOp::Intersect, false);
    let mut paint = Paint::new(color4f(color), None);
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Fill);
    for glyph in &shaped.glyphs {
        let typeface = fonts
            .typeface(&glyph.font)
            .ok_or(RenderError::CommandsRejected("font data unavailable"))?;
        let sk_font = Font::from_typeface(typeface, glyph.font_size);
        let positions = [Point::new(glyph.x, glyph.y)];
        canvas.draw_glyphs_at(
            &[glyph.glyph_id as GlyphId],
            positions.as_slice(),
            Point::new(rect.x, rect.y),
            &sk_font,
            &paint,
        );
    }
    canvas.restore();
    Ok(())
}

fn draw_fill_rect(canvas: &skia_safe::Canvas, rect: Rect, color: Color) {
    let mut paint = Paint::new(color4f(color), None);
    paint.set_anti_alias(false);
    paint.set_style(PaintStyle::Fill);
    canvas.draw_rect(sk_rect(rect), &paint);
}

fn draw_stroke_rect(canvas: &skia_safe::Canvas, rect: Rect, color: Color, stroke: f32) {
    let mut paint = Paint::new(color4f(color), None);
    paint.set_anti_alias(false);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(stroke);
    let inset = SkRect::from_xywh(
        rect.x + stroke / 2.0,
        rect.y + stroke / 2.0,
        rect.width - stroke,
        rect.height - stroke,
    );
    canvas.draw_rect(inset, &paint);
}

fn draw_fill_round_rect(canvas: &skia_safe::Canvas, rect: Rect, radius: f32, color: Color) {
    let mut paint = Paint::new(color4f(color), None);
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Fill);
    let rrect = RRect::new_rect_xy(sk_rect(rect), radius, radius);
    canvas.draw_rrect(rrect, &paint);
}

fn draw_stroke_round_rect(
    canvas: &skia_safe::Canvas,
    rect: Rect,
    radius: f32,
    color: Color,
    stroke: f32,
) {
    let mut paint = Paint::new(color4f(color), None);
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(stroke);
    let inset = SkRect::from_xywh(
        rect.x + stroke / 2.0,
        rect.y + stroke / 2.0,
        (rect.width - stroke).max(0.0),
        (rect.height - stroke).max(0.0),
    );
    let inner_radius = (radius - stroke / 2.0)
        .max(0.0)
        .min(inset.width().min(inset.height()) / 2.0);
    let rrect = RRect::new_rect_xy(inset, inner_radius, inner_radius);
    canvas.draw_rrect(rrect, &paint);
}

fn draw_legacy_text(canvas: &skia_safe::Canvas, rect: Rect, color: Color, font_size: f32, text: &str) {
    let scale = (font_size / 7.0).floor().max(1.0);
    let advance = 6.0 * scale;
    canvas.save();
    canvas.clip_rect(sk_rect(rect), ClipOp::Intersect, false);
    let mut paint = Paint::new(color4f(color), None);
    paint.set_anti_alias(false);
    paint.set_style(PaintStyle::Fill);
    for (index, ch) in text.bytes().enumerate() {
        let Some(rows) = crate::font5x7::glyph_rows(ch) else {
            continue;
        };
        let origin_x = rect.x + index as f32 * advance;
        for (row, mask) in rows.iter().enumerate() {
            for col in 0..5 {
                if mask & (1 << (4 - col)) == 0 {
                    continue;
                }
                let x = origin_x + col as f32 * scale;
                let y = rect.y + row as f32 * scale;
                canvas.draw_rect(SkRect::from_xywh(x, y, scale, scale), &paint);
            }
        }
    }
    canvas.restore();
}


fn fill_type(rule: FillRule) -> PathFillType {
    match rule { FillRule::NonZero => PathFillType::Winding, FillRule::EvenOdd => PathFillType::EvenOdd }
}

fn build_path(verbs: &[PathVerb], rule: FillRule) -> Path {
    let mut b = PathBuilder::default();
    b.set_fill_type(fill_type(rule));
    for v in verbs {
        match *v {
            PathVerb::MoveTo { x, y } => { b.move_to(Point::new(x, y)); }
            PathVerb::LineTo { x, y } => { b.line_to(Point::new(x, y)); }
            PathVerb::QuadTo { cx, cy, x, y } => { b.quad_to(Point::new(cx, cy), Point::new(x, y)); }
            PathVerb::CubicTo { c1x, c1y, c2x, c2y, x, y } => { b.cubic_to(Point::new(c1x, c1y), Point::new(c2x, c2y), Point::new(x, y)); }
            PathVerb::Close => { b.close(); }
        }
    }
    b.detach()
}

fn paint_from(canvas_paint: &CanvasPaint) -> Paint {
    match canvas_paint {
        CanvasPaint::Solid(color) => {
            let mut p = Paint::new(color4f(*color), None);
            p.set_anti_alias(true);
            p
        }
        CanvasPaint::Linear { x0, y0, x1, y1, stops } => {
            let mut p = Paint::default();
            p.set_anti_alias(true);
            let colors: Vec<Color4f> = stops.iter().map(|s| color4f(s.color)).collect();
            let pos: Vec<f32> = stops.iter().map(|s| s.offset).collect();
            let gcolors = GradientColors::new(&colors, Some(&pos), skia_safe::TileMode::Clamp, None);
            let g = Gradient::new(gcolors, Interpolation::default());
            if let Some(shader) = gradient_shaders::linear_gradient((Point::new(*x0, *y0), Point::new(*x1, *y1)), &g, None) {
                p.set_shader(shader);
            }
            p
        }
        CanvasPaint::Radial { x0, y0, r0, x1, y1, r1, stops } => {
            let mut p = Paint::default();
            p.set_anti_alias(true);
            let colors: Vec<Color4f> = stops.iter().map(|s| color4f(s.color)).collect();
            let pos: Vec<f32> = stops.iter().map(|s| s.offset).collect();
            let gcolors = GradientColors::new(&colors, Some(&pos), skia_safe::TileMode::Clamp, None);
            let g = Gradient::new(gcolors, Interpolation::default());
            if let Some(shader) = gradient_shaders::two_point_conical_gradient(
                (Point::new(*x0, *y0), r0.max(0.01)),
                (Point::new(*x1, *y1), r1.max(0.01)),
                &g,
                None,
            ) {
                p.set_shader(shader);
            }
            p
        }
    }
}

fn canvas_text_paint(p: &CanvasPaint, stroke: Option<f32>) -> Paint {
    let mut paint = paint_from(p);
    if let Some(width) = stroke {
        paint.set_style(PaintStyle::Stroke);
        paint.set_stroke_width(width);
    }
    paint
}

#[allow(clippy::too_many_arguments)]
fn draw_canvas_text(
    canvas: &skia_safe::Canvas,
    fonts: &FontRegistry,
    x: f32,
    y: f32,
    paint: &CanvasPaint,
    font_size: f32,
    font: &str,
    align: TextAlign,
    baseline: TextBaseline,
    letter_spacing: f32,
    stroke: Option<f32>,
    text: &str,
) -> Result<(), RenderError> {
    let shaped = shape_text_with_metrics(fonts, font, text, font_size, f32::INFINITY, font_size * 1.2, letter_spacing)
        .map_err(|_| RenderError::CommandsRejected("canvas text shaping failed"))?;
    let align_offset = match align { TextAlign::Center => -shaped.width / 2.0, TextAlign::Right | TextAlign::End => -shaped.width, _ => 0.0 };
    let baseline_offset = match baseline {
        TextBaseline::Top | TextBaseline::Hanging => -font_size * 0.8,
        TextBaseline::Middle => -font_size * 0.4,
        TextBaseline::Bottom | TextBaseline::Ideographic => font_size * 0.2,
        TextBaseline::Alphabetic => 0.0,
    };
    let paint = canvas_text_paint(paint, stroke);
    for glyph in &shaped.glyphs {
        let typeface = fonts.typeface(&glyph.font).ok_or(RenderError::CommandsRejected("font data unavailable"))?;
        let sk_font = Font::from_typeface(typeface, glyph.font_size);
        let pos = [Point::new(glyph.x + align_offset, glyph.y + baseline_offset)];
        canvas.draw_glyphs_at(&[glyph.glyph_id as GlyphId], pos.as_slice(), Point::new(x, y), &sk_font, &paint);
    }
    Ok(())
}

fn draw_canvas_op(canvas: &skia_safe::Canvas, fonts: &FontRegistry, op: &Op) -> Result<(), RenderError> {
    match op {
        Op::CanvasPushState => { canvas.save(); }
        Op::CanvasPopState => { canvas.restore(); }
        Op::CanvasSetTransform { a, b, c, d, e, f } => {
            let matrix = skia_safe::Matrix::new_all(*a, *c, *e, *b, *d, *f, 0.0, 0.0, 1.0);
            canvas.set_matrix(&M44::from(matrix));
        }
        Op::CanvasClearRect { rect } => {
            let mut p = Paint::default();
            p.set_blend_mode(BlendMode::Clear);
            canvas.draw_rect(sk_rect(*rect), &p);
        }
        Op::CanvasClipPath { rule, path } => {
            let p = build_path(path, *rule);
            canvas.clip_path(&p, ClipOp::Intersect, true);
        }
        Op::CanvasFillPath { rule, paint, path } => {
            let p = build_path(path, *rule);
            canvas.draw_path(&p, &paint_from(paint));
        }
        Op::CanvasStrokePath { paint, width, cap, join, miter_limit, dash, dash_offset, path } => {
            let p = build_path(path, FillRule::NonZero);
            let mut sk_paint = paint_from(paint);
            sk_paint.set_style(PaintStyle::Stroke);
            sk_paint.set_stroke_width(*width);
            sk_paint.set_stroke_cap(match cap { LineCap::Butt => skia_safe::PaintCap::Butt, LineCap::Round => skia_safe::PaintCap::Round, LineCap::Square => skia_safe::PaintCap::Square });
            sk_paint.set_stroke_join(match join { LineJoin::Miter => skia_safe::PaintJoin::Miter, LineJoin::Round => skia_safe::PaintJoin::Round, LineJoin::Bevel => skia_safe::PaintJoin::Bevel });
            sk_paint.set_stroke_miter(*miter_limit);
            if !dash.is_empty() {
                if let Some(effect) = skia_safe::dash_path_effect::new(dash, *dash_offset) {
                    sk_paint.set_path_effect(effect);
                }
            }
            canvas.draw_path(&p, &sk_paint);
        }
        Op::CanvasFillText { x, y, paint, font_size, font, align, baseline, letter_spacing, text } => {
            draw_canvas_text(canvas, fonts, *x, *y, paint, *font_size, font, *align, *baseline, *letter_spacing, None, text)?;
        }
        Op::CanvasStrokeText { x, y, paint, font_size, font, align, baseline, letter_spacing, stroke_width, text } => {
            draw_canvas_text(canvas, fonts, *x, *y, paint, *font_size, font, *align, *baseline, *letter_spacing, Some(*stroke_width), text)?;
        }
        _ => {}
    }
    Ok(())
}

fn draw_full_ops(
    canvas: &skia_safe::Canvas,
    fonts: &FontRegistry,
    ops: &[Op],
) -> Result<(), RenderError> {
    for op in ops {
        match op {
            Op::Clear { color } => {
                canvas.clear(color4f(*color));
            }
            Op::FillRect { rect, color } => draw_fill_rect(canvas, *rect, *color),
            Op::StrokeRect { rect, color, width } => draw_stroke_rect(canvas, *rect, *color, *width),
            Op::FillRoundRect { rect, radius, color } => {
                draw_fill_round_rect(canvas, *rect, *radius, *color);
            }
            Op::StrokeRoundRect { rect, radius, color, width } => {
                draw_stroke_round_rect(canvas, *rect, *radius, *color, *width);
            }
            Op::PushClip { rect } => {
                canvas.save();
                canvas.clip_rect(sk_rect(*rect), ClipOp::Intersect, false);
            }
            Op::PopClip => {
                canvas.restore();
            }
            Op::PushNode { .. } | Op::PopNode => {}
            Op::DrawText { rect, color, font_size, text } => {
                draw_legacy_text(canvas, *rect, *color, *font_size, text);
            }
            Op::DrawTextV3 { rect, color, font_size, font, text } => {
                draw_v3_text(canvas, fonts, rect, *color, *font_size, font, text)?;
            }
            Op::DrawTextV4 {
                rect,
                color,
                font_size,
                font,
                line_height_milli,
                letter_spacing_milli,
                text,
            } => {
                draw_text_with_metrics(
                    canvas,
                    fonts,
                    rect,
                    *color,
                    *font_size,
                    font,
                    text,
                    *line_height_milli as f32 / 1000.0,
                    *letter_spacing_milli as f32 / 1000.0,
                )?;
            }
            Op::CanvasPushState
            | Op::CanvasPopState
            | Op::CanvasSetTransform { .. }
            | Op::CanvasClearRect { .. }
            | Op::CanvasClipPath { .. }
            | Op::CanvasFillPath { .. }
            | Op::CanvasStrokePath { .. }
            | Op::CanvasFillText { .. }
            | Op::CanvasStrokeText { .. } => draw_canvas_op(canvas, fonts, op)?,
        }
    }
    Ok(())
}

fn rect_intersects_damage(rect: Rect, damage: DamageRect) -> bool {
    if !rect.x.is_finite()
        || !rect.y.is_finite()
        || !rect.width.is_finite()
        || !rect.height.is_finite()
    {
        return true;
    }
    let left = rect.x.floor() as i64;
    let top = rect.y.floor() as i64;
    let right = (rect.x + rect.width).ceil() as i64;
    let bottom = (rect.y + rect.height).ceil() as i64;
    let dx1 = i64::from(damage.x);
    let dy1 = i64::from(damage.y);
    let dx2 = dx1 + i64::from(damage.width);
    let dy2 = dy1 + i64::from(damage.height);
    left < dx2 && right > dx1 && top < dy2 && bottom > dy1
}

fn validate_partial_list(list: &DisplayList) -> Result<Color, RenderError> {
    let Some((first, rest)) = list.ops.split_first() else {
        return Err(RenderError::CommandsRejected("partial raster requires leading clear"));
    };
    let Op::Clear { color } = first else {
        return Err(RenderError::CommandsRejected("partial raster requires leading clear"));
    };
    if color.a != 255 {
        return Err(RenderError::CommandsRejected("partial raster requires opaque clear"));
    }
    if rest.iter().any(|op| matches!(op, Op::Clear { .. })) {
        return Err(RenderError::CommandsRejected("partial raster rejects later clear"));
    }
    Ok(*color)
}

/// Validate and normalize damage rectangles; `None` means the hint is invalid.
pub fn normalize_damage_rects(
    rects: &[DamageRect],
    width: u32,
    height: u32,
) -> Option<Vec<DamageRect>> {
    let max_x = i64::from(width);
    let max_y = i64::from(height);
    let mut valid = Vec::new();
    for rect in rects {
        let x = i64::from(rect.x);
        let y = i64::from(rect.y);
        if x < 0 || y < 0 {
            return None;
        }
        let right = x + i64::from(rect.width);
        let bottom = y + i64::from(rect.height);
        if right > max_x || bottom > max_y {
            return None;
        }
        if rect.width == 0 || rect.height == 0 {
            continue;
        }
        valid.push(*rect);
    }
    if valid.is_empty() {
        return Some(Vec::new());
    }
    Some(crate::dynamic::merge_damage_rects(&valid, width, height))
}

/// Choose the frame mode for one submit from the one-shot damage hint.
pub fn plan_damage(
    has_previous_frame: bool,
    full_redraw: bool,
    pending_damage: Option<&[DamageRect]>,
    width: u32,
    height: u32,
) -> (FrameMode, Vec<DamageRect>) {
    if !has_previous_frame || full_redraw {
        return (FrameMode::Full, Vec::new());
    }
    let Some(rects) = pending_damage else {
        return (FrameMode::Full, Vec::new());
    };
    match normalize_damage_rects(rects, width, height) {
        None => (FrameMode::Full, Vec::new()),
        Some(rects) if rects.is_empty() => (FrameMode::Empty, Vec::new()),
        Some(rects) => (FrameMode::Partial, rects),
    }
}

fn rasterize_full_surface(
    list: &DisplayList,
    fonts: &FontRegistry,
) -> Result<(skia_safe::Surface, Vec<u8>), RenderError> {
    let width = list.width;
    let height = list.height;
    let mut surface = surfaces::raster_n32_premul((width as i32, height as i32))
        .ok_or(RenderError::CommandsRejected("surface allocation failed"))?;
    draw_full_ops(surface.canvas(), fonts, &list.ops)?;
    let info = ImageInfo::new(
        (width as i32, height as i32),
        ColorType::RGBA8888,
        AlphaType::Premul,
        None,
    );
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    if !surface.read_pixels(&info, &mut rgba, (width * 4) as usize, (0, 0)) {
        return Err(RenderError::CommandsRejected("pixel read failed"));
    }
    Ok((surface, rgba))
}

fn encode_png(pixels: &PixelFrame) -> Result<Vec<u8>, RenderError> {
    let info = ImageInfo::new(
        (pixels.width as i32, pixels.height as i32),
        ColorType::RGBA8888,
        AlphaType::Premul,
        None,
    );
    let mut rgba = pixels.rgba.clone();
    let pixmap = Pixmap::new(&info, &mut rgba, (pixels.width * 4) as usize)
        .ok_or(RenderError::CommandsRejected("png pixmap allocation failed"))?;
    pixmap
        .encode(EncodedImageFormat::PNG, None)
        .ok_or(RenderError::CommandsRejected("png encode failed"))
}

fn validate_scale(scale: f32) -> Result<(), RenderError> {
    if !scale.is_finite() || scale <= 0.0 {
        return Err(RenderError::CommandsRejected("invalid scale factor"));
    }
    Ok(())
}

fn physical_dimension(logical: u32, scale: f32) -> u32 {
    (logical as f64 * scale as f64).round() as u32
}

fn rasterize_full_surface_scaled(
    list: &DisplayList,
    fonts: &FontRegistry,
    scale: f32,
) -> Result<(skia_safe::Surface, Vec<u8>, u32, u32), RenderError> {
    validate_scale(scale)?;
    if scale == 1.0 {
        let (surface, rgba) = rasterize_full_surface(list, fonts)?;
        return Ok((surface, rgba, list.width, list.height));
    }
    let width = physical_dimension(list.width, scale);
    let height = physical_dimension(list.height, scale);
    if width == 0
        || height == 0
        || width > omnilet_displaylist::MAX_DIMENSION
        || height > omnilet_displaylist::MAX_DIMENSION
    {
        return Err(RenderError::CommandsRejected("invalid scaled dimensions"));
    }
    let mut surface = surfaces::raster_n32_premul((width as i32, height as i32))
        .ok_or(RenderError::CommandsRejected("surface allocation failed"))?;
    {
        let canvas = surface.canvas();
        canvas.scale((scale, scale));
        draw_full_ops(canvas, fonts, &list.ops)?;
    }
    let info = ImageInfo::new(
        (width as i32, height as i32),
        ColorType::RGBA8888,
        AlphaType::Premul,
        None,
    );
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    if !surface.read_pixels(&info, &mut rgba, (width * 4) as usize, (0, 0)) {
        return Err(RenderError::CommandsRejected("pixel read failed"));
    }
    Ok((surface, rgba, width, height))
}

/// Deterministically rasterize a DisplayList into raw pixels with the bundled default font.
pub fn rasterize_pixels_with_fonts(
    list: &DisplayList,
    fonts: &FontRegistry,
) -> Result<PixelFrame, RenderError> {
    let (_surface, rgba) = rasterize_full_surface(list, fonts)?;
    Ok(PixelFrame { width: list.width, height: list.height, rgba })
}

/// Scale-aware pixel rasterization: physical size is logical * scale (rounded).
pub fn rasterize_pixels_with_fonts_scaled(
    list: &DisplayList,
    fonts: &FontRegistry,
    scale: f32,
) -> Result<PixelFrame, RenderError> {
    let (_surface, rgba, width, height) = rasterize_full_surface_scaled(list, fonts, scale)?;
    Ok(PixelFrame { width, height, rgba })
}

/// Scale-aware frame rasterization (PNG + pixel frame).
pub fn rasterize_with_fonts_scaled(
    list: &DisplayList,
    fonts: &FontRegistry,
    scale: f32,
) -> Result<Frame, RenderError> {
    validate_scale(scale)?;
    if scale == 1.0 {
        return rasterize_with_fonts(list, fonts);
    }
    let pixels = rasterize_pixels_with_fonts_scaled(list, fonts, scale)?;
    let png = encode_png(&pixels)?;
    Ok(Frame {
        width: pixels.width,
        height: pixels.height,
        rgba: pixels.rgba,
        png,
    })
}

/// Deterministically rasterize a DisplayList with an explicit font registry.
pub fn rasterize_with_fonts(
    list: &DisplayList,
    fonts: &FontRegistry,
) -> Result<Frame, RenderError> {
    let (mut surface, rgba) = rasterize_full_surface(list, fonts)?;
    let png = {
        let pixmap = surface
            .peek_pixels()
            .ok_or(RenderError::CommandsRejected("pixels unavailable"))?;
        pixmap
            .encode(EncodedImageFormat::PNG, None)
            .ok_or(RenderError::CommandsRejected("png encode failed"))?
    };
    Ok(Frame { width: list.width, height: list.height, rgba, png })
}

/// Deterministically rasterize a DisplayList with the bundled default font.
pub fn rasterize(list: &DisplayList) -> Result<Frame, RenderError> {
    rasterize_with_fonts(list, &FontRegistry::new())
}

/// Deterministically update only the damage rectangles of a previous pixel frame.
pub fn rasterize_damage_pixels_with_fonts(
    list: &DisplayList,
    fonts: &FontRegistry,
    previous: &PixelFrame,
    damage_rects: &[DamageRect],
) -> Result<PixelFrame, RenderError> {
    let clear_color = validate_partial_list(list)?;
    if previous.width != list.width || previous.height != list.height {
        return Err(RenderError::CommandsRejected("partial frame dimensions mismatch"));
    }
    // shortcut: rounded AA clipped to damage rects differs by 1 LSB from full raster in Skia; fall back to full.
    if list
        .ops
        .iter()
        .any(|op| matches!(op, Op::FillRoundRect { .. } | Op::StrokeRoundRect { .. }))
    {
        return rasterize_pixels_with_fonts(list, fonts);
    }
    let normalized = normalize_damage_rects(damage_rects, list.width, list.height)
        .ok_or(RenderError::CommandsRejected("invalid damage rects"))?;
    if normalized.is_empty() {
        return Ok(previous.clone());
    }
    let mut surface = surfaces::raster_n32_premul((list.width as i32, list.height as i32))
        .ok_or(RenderError::CommandsRejected("partial surface allocation failed"))?;
    {
        let source_info = ImageInfo::new(
            (list.width as i32, list.height as i32),
            ColorType::RGBA8888,
            AlphaType::Premul,
            None,
        );
        let mut source_rgba = previous.rgba.clone();
        let source_pixmap = Pixmap::new(
            &source_info,
            source_rgba.as_mut_slice(),
            (list.width * 4) as usize,
        )
        .ok_or(RenderError::CommandsRejected("partial source pixmap failed"))?;
        surface.write_pixels_from_pixmap(&source_pixmap, (0, 0));
    }
    {
        let canvas = surface.canvas();
        for damage in &normalized {
            canvas.save();
            canvas.clip_rect(damage_sk_rect(*damage), ClipOp::Intersect, false);
            draw_fill_rect(
                canvas,
                Rect {
                    x: damage.x as f32,
                    y: damage.y as f32,
                    width: damage.width as f32,
                    height: damage.height as f32,
                },
                clear_color,
            );
            for op in list.ops.iter().skip(1) {
                match op {
                    Op::Clear { .. } => unreachable!("validated partial list rejects later clear"),
                    Op::FillRect { rect, color } => {
                        if rect_intersects_damage(*rect, *damage) {
                            draw_fill_rect(canvas, *rect, *color);
                        }
                    }
                    Op::StrokeRect { rect, color, width } => {
                        if rect_intersects_damage(*rect, *damage) {
                            draw_stroke_rect(canvas, *rect, *color, *width);
                        }
                    }
                    Op::FillRoundRect { rect, radius, color } => {
                        if rect_intersects_damage(*rect, *damage) {
                            draw_fill_round_rect(canvas, *rect, *radius, *color);
                        }
                    }
                    Op::StrokeRoundRect { rect, radius, color, width } => {
                        if rect_intersects_damage(*rect, *damage) {
                            draw_stroke_round_rect(canvas, *rect, *radius, *color, *width);
                        }
                    }
                    Op::PushClip { rect } => {
                        canvas.save();
                        canvas.clip_rect(sk_rect(*rect), ClipOp::Intersect, false);
                    }
                    Op::PopClip => {
                        canvas.restore();
                    }
                    Op::PushNode { .. } | Op::PopNode => {}
                    Op::DrawText { rect, color, font_size, text } => {
                        if rect_intersects_damage(*rect, *damage) {
                            draw_legacy_text(canvas, *rect, *color, *font_size, text);
                        }
                    }
                    Op::DrawTextV3 { rect, color, font_size, font, text } => {
                        if rect_intersects_damage(*rect, *damage) {
                            draw_v3_text(canvas, fonts, rect, *color, *font_size, font, text)?;
                        }
                    }
                    Op::DrawTextV4 {
                        rect,
                        color,
                        font_size,
                        font,
                        line_height_milli,
                        letter_spacing_milli,
                        text,
                    } => {
                        if rect_intersects_damage(*rect, *damage) {
                            draw_text_with_metrics(
                                canvas,
                                fonts,
                                rect,
                                *color,
                                *font_size,
                                font,
                                text,
                                *line_height_milli as f32 / 1000.0,
                                *letter_spacing_milli as f32 / 1000.0,
                            )?;
                        }
                    }
                    Op::CanvasPushState
            | Op::CanvasPopState
            | Op::CanvasSetTransform { .. }
            | Op::CanvasClearRect { .. }
            | Op::CanvasClipPath { .. }
            | Op::CanvasFillPath { .. }
            | Op::CanvasStrokePath { .. }
            | Op::CanvasFillText { .. }
            | Op::CanvasStrokeText { .. } => {
                        return Err(RenderError::CommandsRejected("canvas ops not yet rendered"));
            }
                }
            }
            canvas.restore();
        }
    }
    let info = ImageInfo::new(
        (list.width as i32, list.height as i32),
        ColorType::RGBA8888,
        AlphaType::Premul,
        None,
    );
    let mut rgba = vec![0u8; (list.width * list.height * 4) as usize];
    if !surface.read_pixels(&info, &mut rgba, (list.width * 4) as usize, (0, 0)) {
        return Err(RenderError::CommandsRejected("partial pixel read failed"));
    }
    Ok(PixelFrame { width: list.width, height: list.height, rgba })
}

/// Deterministically update only the damage rectangles of a previous frame and encode PNG.
pub fn rasterize_damage_with_fonts(
    list: &DisplayList,
    fonts: &FontRegistry,
    previous: &Frame,
    damage_rects: &[DamageRect],
) -> Result<Frame, RenderError> {
    let previous_pixels = PixelFrame {
        width: previous.width,
        height: previous.height,
        rgba: previous.rgba.clone(),
    };
    let pixels = rasterize_damage_pixels_with_fonts(list, fonts, &previous_pixels, damage_rects)?;
    let png = encode_png(&pixels)?;
    Ok(Frame { width: pixels.width, height: pixels.height, rgba: pixels.rgba, png })
}

impl Renderer for HeadlessRenderer {
    fn attach(&mut self, surface: SurfaceHandle) -> Result<(), RenderError> {
        if self.surface.is_some() {
            return Err(RenderError::AttachFailed("already attached"));
        }
        let Ok(headless) = surface.0.downcast::<HeadlessSurface>() else {
            return Err(RenderError::AttachFailed("headless surface required"));
        };
        if headless.width == 0
            || headless.height == 0
            || headless.width > omnilet_displaylist::MAX_DIMENSION
            || headless.height > omnilet_displaylist::MAX_DIMENSION
        {
            return Err(RenderError::AttachFailed("invalid surface size"));
        }
        self.surface = Some(*headless);
        Ok(())
    }

    fn submit(&mut self, commands: RenderCommands<'_>) -> Result<(), RenderError> {
        let pending = self.pending_damage.take();
        let surface = self
            .surface
            .ok_or(RenderError::AttachFailed("attach before submit"))?;
        let list = decode(commands.payload)
            .map_err(|_| RenderError::CommandsRejected("malformed display list"))?;
        if list.width != surface.width || list.height != surface.height {
            return Err(RenderError::CommandsRejected("display list dimensions mismatch"));
        }
        let (mode, rects) = plan_damage(
            self.frame.is_some(),
            self.full_redraw,
            pending.as_deref(),
            surface.width,
            surface.height,
        );
        match mode {
            FrameMode::Full => {
                self.frame = Some(rasterize_with_fonts(&list, &self.fonts)?);
                self.stats.full += 1;
                self.last_mode = Some(FrameMode::Full);
            }
            FrameMode::Partial => {
                let previous = self
                    .frame
                    .as_ref()
                    .ok_or(RenderError::CommandsRejected("missing previous frame"))?;
                match rasterize_damage_with_fonts(&list, &self.fonts, previous, &rects) {
                    Ok(frame) => {
                        self.frame = Some(frame);
                        self.stats.partial += 1;
                        self.last_mode = Some(FrameMode::Partial);
                    }
                    Err(_) => {
                        self.frame = Some(rasterize_with_fonts(&list, &self.fonts)?);
                        self.stats.full += 1;
                        self.last_mode = Some(FrameMode::Full);
                    }
                }
            }
            FrameMode::Empty => {
                self.stats.empty += 1;
                self.last_mode = Some(FrameMode::Empty);
            }
        }
        Ok(())
    }

    fn report_damage(&mut self, damage: DamageReport) {
        self.full_redraw = damage.full_redraw;
        if damage.full_redraw {
            self.damage_rects.clear();
            self.pending_damage = None;
        }
    }

    fn resize(&mut self, size: SurfaceSize) -> Result<(), RenderError> {
        let Some(surface) = self.surface.as_mut() else {
            return Err(RenderError::AttachFailed("attach before resize"));
        };
        if size.width == 0
            || size.height == 0
            || size.width > omnilet_displaylist::MAX_DIMENSION
            || size.height > omnilet_displaylist::MAX_DIMENSION
        {
            return Err(RenderError::AttachFailed("invalid surface size"));
        }
        surface.width = size.width;
        surface.height = size.height;
        self.frame = None;
        self.pending_damage = None;
        Ok(())
    }

    fn detach(&mut self) -> Result<(), RenderError> {
        self.surface = None;
        self.frame = None;
        self.pending_damage = None;
        Ok(())
    }

    fn device_lost(&mut self) -> Result<(), RenderError> {
        self.frame = None;
        self.pending_damage = None;
        Ok(())
    }

    fn report_damage_rects(&mut self, rects: &[DamageRect]) {
        self.damage_rects = rects.to_vec();
        self.full_redraw = false;
        self.pending_damage = Some(rects.to_vec());
    }
}
