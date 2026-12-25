//! Deterministic headless CPU renderer behind the frozen `Renderer` trait.
//!
//! `HeadlessRenderer` retains only plain data between frames; Skia surfaces
//! and paint objects are created and dropped inside each `submit` call.

use omnilet_displaylist::{Color, DisplayList, Op, Rect, decode};
use omnilet_render::{
    DamageRect, DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle, SurfaceSize,
};
use skia_safe::{
    AlphaType, ClipOp, Color4f, ColorType, EncodedImageFormat, ImageInfo, Paint, PaintStyle,
    Rect as SkRect, surfaces,
};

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
}

impl Default for HeadlessRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl HeadlessRenderer {
    pub fn new() -> Self {
        Self { surface: None, frame: None, full_redraw: false, damage_rects: Vec::new() }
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

/// Deterministically rasterize a DisplayList to an RGBA frame and PNG bytes.
pub fn rasterize(list: &DisplayList) -> Result<Frame, RenderError> {
    let width = list.width;
    let height = list.height;
    let mut surface = surfaces::raster_n32_premul((width as i32, height as i32))
        .ok_or(RenderError::CommandsRejected("surface allocation failed"))?;
    let canvas = surface.canvas();
    for op in &list.ops {
        match op {
            Op::Clear { color } => {
                canvas.clear(color4f(*color));
            }
            Op::FillRect { rect, color } => {
                let mut paint = Paint::new(color4f(*color), None);
                paint.set_anti_alias(false);
                paint.set_style(PaintStyle::Fill);
                canvas.draw_rect(sk_rect(*rect), &paint);
            }
            Op::StrokeRect { rect, color, width: stroke } => {
                let mut paint = Paint::new(color4f(*color), None);
                paint.set_anti_alias(false);
                paint.set_style(PaintStyle::Stroke);
                paint.set_stroke_width(*stroke);
                let inset = SkRect::from_xywh(
                    rect.x + stroke / 2.0,
                    rect.y + stroke / 2.0,
                    rect.width - stroke,
                    rect.height - stroke,
                );
                canvas.draw_rect(inset, &paint);
            }
            Op::PushClip { rect } => {
                canvas.save();
                canvas.clip_rect(sk_rect(*rect), ClipOp::Intersect, false);
            }
            Op::PopClip => {
                canvas.restore();
            }
            Op::PushNode { .. } | Op::PopNode => {}
            Op::DrawText { rect, color, font_size, text }
            | Op::DrawTextV3 { rect, color, font_size, text, .. } => {
                let scale = (font_size / 7.0).floor().max(1.0);
                let advance = 6.0 * scale;
                canvas.save();
                canvas.clip_rect(sk_rect(*rect), ClipOp::Intersect, false);
                let mut paint = Paint::new(color4f(*color), None);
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
                            canvas.draw_rect(
                                SkRect::from_xywh(x, y, scale, scale),
                                &paint,
                            );
                        }
                    }
                }
                canvas.restore();
            }
        }
    }
    let png = {
        let pixmap = surface
            .peek_pixels()
            .ok_or(RenderError::CommandsRejected("pixels unavailable"))?;
        pixmap
            .encode(EncodedImageFormat::PNG, None)
            .ok_or(RenderError::CommandsRejected("png encode failed"))?
    };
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
    Ok(Frame { width, height, rgba, png })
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
        let surface = self
            .surface
            .ok_or(RenderError::AttachFailed("attach before submit"))?;
        let list = decode(commands.payload)
            .map_err(|_| RenderError::CommandsRejected("malformed display list"))?;
        if list.width != surface.width || list.height != surface.height {
            return Err(RenderError::CommandsRejected("display list dimensions mismatch"));
        }
        self.frame = Some(rasterize(&list)?);
        Ok(())
    }

    fn report_damage(&mut self, damage: DamageReport) {
        self.full_redraw = damage.full_redraw;
        if damage.full_redraw {
            self.damage_rects.clear();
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
        Ok(())
    }

    fn detach(&mut self) -> Result<(), RenderError> {
        self.surface = None;
        self.frame = None;
        Ok(())
    }

    fn device_lost(&mut self) -> Result<(), RenderError> {
        self.frame = None;
        Ok(())
    }

    fn report_damage_rects(&mut self, rects: &[DamageRect]) {
        self.damage_rects = rects.to_vec();
        self.full_redraw = false;
    }
}
