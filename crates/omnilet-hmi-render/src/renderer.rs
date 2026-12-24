//! Deterministic headless CPU renderer behind the frozen `Renderer` trait.
//!
//! `HeadlessRenderer` retains only plain data between frames; Skia surfaces
//! and paint objects are created and dropped inside each `submit` call.

use omnilet_displaylist::{Color, DisplayList, Op, Rect, decode};
use omnilet_render::{DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle};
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
}

impl Default for HeadlessRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl HeadlessRenderer {
    pub fn new() -> Self {
        Self { surface: None, frame: None, full_redraw: false }
    }

    pub fn frame(&self) -> Option<&Frame> {
        self.frame.as_ref()
    }

    pub fn full_redraw(&self) -> bool {
        self.full_redraw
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

fn render_list(list: &DisplayList) -> Result<Frame, RenderError> {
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
        self.frame = Some(render_list(&list)?);
        Ok(())
    }

    fn report_damage(&mut self, damage: DamageReport) {
        self.full_redraw = damage.full_redraw;
    }
}
