//! DisplayList v1/v2 — the append-only binary render-command contract (D55).
//!
//! Wire layout: magic `OMDL` (4 bytes) + version `u16` LE + width `u32` LE +
//! height `u32` LE + op count `u32` LE, followed by op-count records. Every
//! float is an IEEE-754 `f32` stored as little-endian bits.
//!
//! Version 2 additively adds structural node ops (`PushNode`/`PopNode`) and
//! deterministic ASCII text (`DrawText`). Version 3 additively adds styled
//! Version 3 additively adds styled UTF-8 text (`DrawTextV3`, tag 9). Version 4
//! additively adds rounded rectangle fill/stroke (`FillRoundRect` tag 10,
//! `StrokeRoundRect` tag 11). Version 5 additively adds text metrics
//! (`DrawTextV4`, tag 12: line-height milli-px and letter-spacing milli-px).
//! Version 6 additively adds cross-platform Canvas 2D ops (tags 13-21) and
//! `NodeRole::Canvas = 3`. `encode` writes the lowest version that covers the
//! op list; older payload versions reject ops newer than themselves.

#![forbid(unsafe_code)]

use std::collections::HashSet;

pub const MAGIC: [u8; 4] = *b"OMDL";
pub const VERSION: u16 = 1;
pub const VERSION_V2: u16 = 2;
pub const VERSION_V3: u16 = 3;
pub const VERSION_V4: u16 = 4;
pub const VERSION_V5: u16 = 5;
pub const VERSION_V6: u16 = 6;
pub const MAX_DIMENSION: u32 = 8192;
pub const MAX_OPS: u32 = 65536;
pub const MAX_TEXT_LEN: usize = 256;
pub const MAX_FONT_ID_BYTES: usize = 64;
pub const MAX_V3_TEXT_BYTES: usize = 1024;
pub const DEFAULT_FONT_ID: &str = "default";
pub const MAX_FONT_SIZE: f32 = 128.0;
pub const MAX_PATH_VERBS: usize = 4096;
pub const MAX_GRADIENT_STOPS: usize = 32;
pub const MAX_DASH_SEGMENTS: usize = 64;
pub const MAX_STROKE_WIDTH: f32 = 4096.0;

const HEADER_LEN: usize = 18;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeRole {
    Box,
    Text,
    Button,
    Canvas,
}

impl NodeRole {
    fn to_u8(self) -> u8 {
        match self {
            Self::Box => 0,
            Self::Text => 1,
            Self::Button => 2,
            Self::Canvas => 3,
        }
    }

    fn from_u8(raw: u8, version: u16) -> Result<Self, DisplayListError> {
        match raw {
            0 => Ok(Self::Box),
            1 => Ok(Self::Text),
            2 => Ok(Self::Button),
            3 if version >= VERSION_V6 => Ok(Self::Canvas),
            other => Err(DisplayListError::InvalidRole(other)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FillRule {
    NonZero,
    EvenOdd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineCap {
    Butt,
    Round,
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineJoin {
    Miter,
    Round,
    Bevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Right,
    Center,
    Start,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextBaseline {
    Alphabetic,
    Top,
    Middle,
    Bottom,
    Ideographic,
    Hanging,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientStop {
    pub offset: f32,
    pub color: Color,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CanvasPaint {
    Solid(Color),
    Linear {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        stops: Vec<GradientStop>,
    },
    Radial {
        x0: f32,
        y0: f32,
        r0: f32,
        x1: f32,
        y1: f32,
        r1: f32,
        stops: Vec<GradientStop>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathVerb {
    MoveTo { x: f32, y: f32 },
    LineTo { x: f32, y: f32 },
    QuadTo { cx: f32, cy: f32, x: f32, y: f32 },
    CubicTo { c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32 },
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Clear { color: Color },
    FillRect { rect: Rect, color: Color },
    StrokeRect { rect: Rect, color: Color, width: f32 },
    FillRoundRect { rect: Rect, radius: f32, color: Color },
    StrokeRoundRect { rect: Rect, radius: f32, color: Color, width: f32 },
    PushClip { rect: Rect },
    PopClip,
    PushNode { id: u32, role: NodeRole },
    PopNode,
    DrawText { rect: Rect, color: Color, font_size: f32, text: String },
    DrawTextV3 { rect: Rect, color: Color, font_size: f32, font: String, text: String },
    DrawTextV4 {
        rect: Rect,
        color: Color,
        font_size: f32,
        font: String,
        line_height_milli: u32,
        letter_spacing_milli: i32,
        text: String,
    },
    CanvasPushState,
    CanvasPopState,
    CanvasSetTransform { a: f32, b: f32, c: f32, d: f32, e: f32, f: f32 },
    CanvasClearRect { rect: Rect },
    CanvasClipPath { rule: FillRule, path: Vec<PathVerb> },
    CanvasFillPath { rule: FillRule, paint: CanvasPaint, path: Vec<PathVerb> },
    CanvasStrokePath {
        paint: CanvasPaint,
        width: f32,
        cap: LineCap,
        join: LineJoin,
        miter_limit: f32,
        dash: Vec<f32>,
        dash_offset: f32,
        path: Vec<PathVerb>,
    },
    CanvasFillText {
        x: f32,
        y: f32,
        paint: CanvasPaint,
        font_size: f32,
        font: String,
        align: TextAlign,
        baseline: TextBaseline,
        letter_spacing: f32,
        text: String,
    },
    CanvasStrokeText {
        x: f32,
        y: f32,
        paint: CanvasPaint,
        font_size: f32,
        font: String,
        align: TextAlign,
        baseline: TextBaseline,
        letter_spacing: f32,
        stroke_width: f32,
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct DisplayList {
    pub width: u32,
    pub height: u32,
    pub ops: Vec<Op>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisplayListError {
    BadMagic,
    UnsupportedVersion(u16),
    Truncated,
    TrailingBytes,
    InvalidOp(u8),
    InvalidNumber,
    InvalidBounds,
    TooManyOps,
    UnbalancedClip,
    UnbalancedNode,
    InvalidRole(u8),
    InvalidText,
    InvalidFontId,
    InvalidNodeId,
    DuplicateNodeId,
    InvalidPath,
    InvalidPaint,
    InvalidCanvasState,
}

fn validate_rect(rect: &Rect) -> Result<(), DisplayListError> {
    if ![rect.x, rect.y, rect.width, rect.height]
        .into_iter()
        .all(f32::is_finite)
    {
        return Err(DisplayListError::InvalidNumber);
    }
    if rect.width < 0.0 || rect.height < 0.0 {
        return Err(DisplayListError::InvalidBounds);
    }
    Ok(())
}

fn validate_radius(rect: &Rect, radius: f32) -> Result<(), DisplayListError> {
    if !radius.is_finite() {
        return Err(DisplayListError::InvalidNumber);
    }
    if radius < 0.0 || radius * 2.0 > rect.width.min(rect.height) {
        return Err(DisplayListError::InvalidBounds);
    }
    Ok(())
}

fn validate_text(text: &str) -> Result<(), DisplayListError> {
    let bytes = text.as_bytes();
    if bytes.is_empty()
        || bytes.len() > MAX_TEXT_LEN
        || !bytes.iter().all(|b| (0x20..=0x7E).contains(b))
    {
        return Err(DisplayListError::InvalidText);
    }
    Ok(())
}

pub fn is_valid_font_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_FONT_ID_BYTES
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn validate_v3_text(text: &str) -> Result<(), DisplayListError> {
    let bytes = text.as_bytes();
    if bytes.is_empty()
        || bytes.len() > MAX_V3_TEXT_BYTES
        || bytes.contains(&0)
    {
        return Err(DisplayListError::InvalidText);
    }
    Ok(())
}


fn validate_path(path: &[PathVerb]) -> Result<(), DisplayListError> {
    if path.is_empty() || path.len() > MAX_PATH_VERBS {
        return Err(DisplayListError::InvalidPath);
    }
    for verb in path {
        let ok = match verb {
            PathVerb::MoveTo { x, y } | PathVerb::LineTo { x, y } => x.is_finite() && y.is_finite(),
            PathVerb::QuadTo { cx, cy, x, y } => [cx, cy, x, y].iter().all(|v| v.is_finite()),
            PathVerb::CubicTo { c1x, c1y, c2x, c2y, x, y } => [c1x, c1y, c2x, c2y, x, y].iter().all(|v| v.is_finite()),
            PathVerb::Close => true,
        };
        if !ok {
            return Err(DisplayListError::InvalidNumber);
        }
    }
    Ok(())
}

fn validate_stops(stops: &[GradientStop]) -> Result<(), DisplayListError> {
    if !(2..=MAX_GRADIENT_STOPS).contains(&stops.len()) {
        return Err(DisplayListError::InvalidPaint);
    }
    let mut prev = -1.0f32;
    for stop in stops {
        if !stop.offset.is_finite() || !(0.0..=1.0).contains(&stop.offset) || stop.offset < prev {
            return Err(DisplayListError::InvalidPaint);
        }
        prev = stop.offset;
    }
    Ok(())
}

fn validate_paint(paint: &CanvasPaint) -> Result<(), DisplayListError> {
    match paint {
        CanvasPaint::Solid(_) => Ok(()),
        CanvasPaint::Linear { x0, y0, x1, y1, stops } => {
            if [x0, y0, x1, y1].iter().any(|v| !v.is_finite()) {
                return Err(DisplayListError::InvalidNumber);
            }
            validate_stops(stops)
        }
        CanvasPaint::Radial { x0, y0, r0, x1, y1, r1, stops } => {
            if [x0, y0, r0, x1, y1, r1].iter().any(|v| !v.is_finite()) || *r0 < 0.0 || *r1 < 0.0 {
                return Err(DisplayListError::InvalidPaint);
            }
            validate_stops(stops)
        }
    }
}

fn validate_canvas_text(font_size: f32, font: &str, letter_spacing: f32, text: &str) -> Result<(), DisplayListError> {
    if !font_size.is_finite() {
        return Err(DisplayListError::InvalidNumber);
    }
    if font_size <= 0.0 || font_size > MAX_FONT_SIZE {
        return Err(DisplayListError::InvalidBounds);
    }
    if !is_valid_font_id(font) {
        return Err(DisplayListError::InvalidFontId);
    }
    if !letter_spacing.is_finite() || !(-128.0..=128.0).contains(&letter_spacing) {
        return Err(DisplayListError::InvalidNumber);
    }
    validate_v3_text(text)
}

fn fill_rule_u8(rule: FillRule) -> u8 { match rule { FillRule::NonZero => 0, FillRule::EvenOdd => 1 } }
fn fill_rule_from_u8(raw: u8) -> Result<FillRule, DisplayListError> { match raw { 0 => Ok(FillRule::NonZero), 1 => Ok(FillRule::EvenOdd), _ => Err(DisplayListError::InvalidPaint) } }
fn line_cap_u8(cap: LineCap) -> u8 { match cap { LineCap::Butt => 0, LineCap::Round => 1, LineCap::Square => 2 } }
fn line_cap_from_u8(raw: u8) -> Result<LineCap, DisplayListError> { match raw { 0 => Ok(LineCap::Butt), 1 => Ok(LineCap::Round), 2 => Ok(LineCap::Square), _ => Err(DisplayListError::InvalidPaint) } }
fn line_join_u8(join: LineJoin) -> u8 { match join { LineJoin::Miter => 0, LineJoin::Round => 1, LineJoin::Bevel => 2 } }
fn line_join_from_u8(raw: u8) -> Result<LineJoin, DisplayListError> { match raw { 0 => Ok(LineJoin::Miter), 1 => Ok(LineJoin::Round), 2 => Ok(LineJoin::Bevel), _ => Err(DisplayListError::InvalidPaint) } }
fn text_align_u8(align: TextAlign) -> u8 { match align { TextAlign::Left => 0, TextAlign::Right => 1, TextAlign::Center => 2, TextAlign::Start => 3, TextAlign::End => 4 } }
fn text_align_from_u8(raw: u8) -> Result<TextAlign, DisplayListError> { match raw { 0 => Ok(TextAlign::Left), 1 => Ok(TextAlign::Right), 2 => Ok(TextAlign::Center), 3 => Ok(TextAlign::Start), 4 => Ok(TextAlign::End), _ => Err(DisplayListError::InvalidPaint) } }
fn text_baseline_u8(baseline: TextBaseline) -> u8 { match baseline { TextBaseline::Alphabetic => 0, TextBaseline::Top => 1, TextBaseline::Middle => 2, TextBaseline::Bottom => 3, TextBaseline::Ideographic => 4, TextBaseline::Hanging => 5 } }
fn text_baseline_from_u8(raw: u8) -> Result<TextBaseline, DisplayListError> { match raw { 0 => Ok(TextBaseline::Alphabetic), 1 => Ok(TextBaseline::Top), 2 => Ok(TextBaseline::Middle), 3 => Ok(TextBaseline::Bottom), 4 => Ok(TextBaseline::Ideographic), 5 => Ok(TextBaseline::Hanging), _ => Err(DisplayListError::InvalidPaint) } }

fn validate(list: &DisplayList) -> Result<(), DisplayListError> {
    if list.width == 0
        || list.width > MAX_DIMENSION
        || list.height == 0
        || list.height > MAX_DIMENSION
    {
        return Err(DisplayListError::InvalidBounds);
    }
    if list.ops.len() as u64 > MAX_OPS as u64 {
        return Err(DisplayListError::TooManyOps);
    }
    let mut clip_depth = 0usize;
    let mut node_depth = 0usize;
    let mut canvas_state_depth = 0usize;
    let mut node_ids = HashSet::new();
    for op in &list.ops {
        match op {
            Op::Clear { .. } => {}
            Op::FillRect { rect, .. } => validate_rect(rect)?,
            Op::StrokeRect { rect, width, .. } => {
                validate_rect(rect)?;
                if !width.is_finite() {
                    return Err(DisplayListError::InvalidNumber);
                }
                if *width <= 0.0 || *width > rect.width.min(rect.height) {
                    return Err(DisplayListError::InvalidBounds);
                }
            }
            Op::FillRoundRect { rect, radius, .. } => {
                validate_rect(rect)?;
                validate_radius(rect, *radius)?;
            }
            Op::StrokeRoundRect { rect, radius, width, .. } => {
                validate_rect(rect)?;
                validate_radius(rect, *radius)?;
                if !width.is_finite() {
                    return Err(DisplayListError::InvalidNumber);
                }
                if *width <= 0.0 || *width > rect.width.min(rect.height) {
                    return Err(DisplayListError::InvalidBounds);
                }
            }
            Op::PushClip { rect } => {
                validate_rect(rect)?;
                clip_depth += 1;
            }
            Op::PopClip => {
                if clip_depth == 0 {
                    return Err(DisplayListError::UnbalancedClip);
                }
                clip_depth -= 1;
            }
            Op::PushNode { id, .. } => {
                if *id == 0 {
                    return Err(DisplayListError::InvalidNodeId);
                }
                if !node_ids.insert(*id) {
                    return Err(DisplayListError::DuplicateNodeId);
                }
                node_depth += 1;
            }
            Op::PopNode => {
                if node_depth == 0 {
                    return Err(DisplayListError::UnbalancedNode);
                }
                node_depth -= 1;
            }
            Op::DrawText { rect, font_size, text, .. } => {
                validate_rect(rect)?;
                if rect.width <= 0.0 || rect.height <= 0.0 {
                    return Err(DisplayListError::InvalidBounds);
                }
                if !font_size.is_finite() {
                    return Err(DisplayListError::InvalidNumber);
                }
                if *font_size <= 0.0 || *font_size > MAX_FONT_SIZE {
                    return Err(DisplayListError::InvalidBounds);
                }
                validate_text(text)?;
            }
            Op::DrawTextV3 { rect, font_size, font, text, .. } => {
                validate_rect(rect)?;
                if rect.width <= 0.0 || rect.height <= 0.0 {
                    return Err(DisplayListError::InvalidBounds);
                }
                if !font_size.is_finite() {
                    return Err(DisplayListError::InvalidNumber);
                }
                if *font_size <= 0.0 || *font_size > MAX_FONT_SIZE {
                    return Err(DisplayListError::InvalidBounds);
                }
                if !is_valid_font_id(font) {
                    return Err(DisplayListError::InvalidFontId);
                }
                validate_v3_text(text)?;
            }
            Op::DrawTextV4 {
                rect,
                font_size,
                font,
                line_height_milli,
                letter_spacing_milli,
                text,
                ..
            } => {
                validate_rect(rect)?;
                if rect.width <= 0.0 || rect.height <= 0.0 {
                    return Err(DisplayListError::InvalidBounds);
                }
                if !font_size.is_finite() {
                    return Err(DisplayListError::InvalidNumber);
                }
                if *font_size <= 0.0 || *font_size > MAX_FONT_SIZE {
                    return Err(DisplayListError::InvalidBounds);
                }
                if !is_valid_font_id(font) {
                    return Err(DisplayListError::InvalidFontId);
                }
                if !(1000..=512000).contains(line_height_milli) {
                    return Err(DisplayListError::InvalidBounds);
                }
                if !(-32000..=32000).contains(letter_spacing_milli) {
                    return Err(DisplayListError::InvalidBounds);
                }
                validate_v3_text(text)?;
            }
            Op::CanvasPushState => canvas_state_depth += 1,
            Op::CanvasPopState => {
                if canvas_state_depth == 0 {
                    return Err(DisplayListError::InvalidCanvasState);
                }
                canvas_state_depth -= 1;
            }
            Op::CanvasSetTransform { a, b, c, d, e, f } => {
                if ![a, b, c, d, e, f].iter().all(|v| v.is_finite()) {
                    return Err(DisplayListError::InvalidNumber);
                }
            }
            Op::CanvasClearRect { rect } => validate_rect(rect)?,
            Op::CanvasClipPath { path, .. } => validate_path(path)?,
            Op::CanvasFillPath { paint, path, .. } => {
                validate_path(path)?;
                validate_paint(paint)?;
            }
            Op::CanvasStrokePath { paint, width, miter_limit, dash, dash_offset, path, .. } => {
                validate_path(path)?;
                validate_paint(paint)?;
                if !width.is_finite() || !miter_limit.is_finite() || !dash_offset.is_finite() {
                    return Err(DisplayListError::InvalidNumber);
                }
                if *width <= 0.0 || *width > MAX_STROKE_WIDTH {
                    return Err(DisplayListError::InvalidBounds);
                }
                if !(1.0..=100.0).contains(miter_limit) {
                    return Err(DisplayListError::InvalidBounds);
                }
                if dash.len() > MAX_DASH_SEGMENTS || dash.iter().any(|v| !v.is_finite() || *v <= 0.0) {
                    return Err(DisplayListError::InvalidPaint);
                }
            }
            Op::CanvasFillText { x, y, paint, font_size, font, letter_spacing, text, .. } => {
                if !x.is_finite() || !y.is_finite() {
                    return Err(DisplayListError::InvalidNumber);
                }
                validate_paint(paint)?;
                validate_canvas_text(*font_size, font, *letter_spacing, text)?;
            }
            Op::CanvasStrokeText { x, y, paint, font_size, font, letter_spacing, stroke_width, text, .. } => {
                if !x.is_finite() || !y.is_finite() || !stroke_width.is_finite() {
                    return Err(DisplayListError::InvalidNumber);
                }
                if *stroke_width <= 0.0 || *stroke_width > MAX_FONT_SIZE {
                    return Err(DisplayListError::InvalidBounds);
                }
                validate_paint(paint)?;
                validate_canvas_text(*font_size, font, *letter_spacing, text)?;
            }
        }
    }
    if clip_depth != 0 {
        return Err(DisplayListError::UnbalancedClip);
    }
    if node_depth != 0 {
        return Err(DisplayListError::UnbalancedNode);
    }
    if canvas_state_depth != 0 {
        return Err(DisplayListError::InvalidCanvasState);
    }
    Ok(())
}

fn contains_v2_op(list: &DisplayList) -> bool {
    list.ops.iter().any(|op| {
        matches!(
            op,
            Op::PushNode { .. }
                | Op::PopNode
                | Op::DrawText { .. }
                | Op::DrawTextV3 { .. }
                | Op::DrawTextV4 { .. }
        )
    })
}

fn contains_v3_op(list: &DisplayList) -> bool {
    list.ops
        .iter()
        .any(|op| matches!(op, Op::DrawTextV3 { .. } | Op::DrawTextV4 { .. }))
}

fn contains_v4_op(list: &DisplayList) -> bool {
    list.ops
        .iter()
        .any(|op| matches!(op, Op::FillRoundRect { .. } | Op::StrokeRoundRect { .. }))
}

fn contains_v5_op(list: &DisplayList) -> bool {
    list.ops.iter().any(|op| matches!(op, Op::DrawTextV4 { .. }))
}

fn contains_v6_op(list: &DisplayList) -> bool {
    list.ops.iter().any(|op| {
        matches!(
            op,
            Op::PushNode { role: NodeRole::Canvas, .. }
                | Op::CanvasPushState
                | Op::CanvasPopState
                | Op::CanvasSetTransform { .. }
                | Op::CanvasClearRect { .. }
                | Op::CanvasClipPath { .. }
                | Op::CanvasFillPath { .. }
                | Op::CanvasStrokePath { .. }
                | Op::CanvasFillText { .. }
                | Op::CanvasStrokeText { .. }
        )
    })
}

fn push_f32(out: &mut Vec<u8>, value: f32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn push_path(out: &mut Vec<u8>, path: &[PathVerb]) {
    out.extend_from_slice(&(path.len() as u32).to_le_bytes());
    for verb in path {
        match verb {
            PathVerb::MoveTo { x, y } => { out.push(0); push_f32(out, *x); push_f32(out, *y); }
            PathVerb::LineTo { x, y } => { out.push(1); push_f32(out, *x); push_f32(out, *y); }
            PathVerb::QuadTo { cx, cy, x, y } => { out.push(2); push_f32(out, *cx); push_f32(out, *cy); push_f32(out, *x); push_f32(out, *y); }
            PathVerb::CubicTo { c1x, c1y, c2x, c2y, x, y } => { out.push(3); push_f32(out, *c1x); push_f32(out, *c1y); push_f32(out, *c2x); push_f32(out, *c2y); push_f32(out, *x); push_f32(out, *y); }
            PathVerb::Close => out.push(4),
        }
    }
}

fn push_stops(out: &mut Vec<u8>, stops: &[GradientStop]) {
    out.extend_from_slice(&(stops.len() as u32).to_le_bytes());
    for stop in stops {
        push_f32(out, stop.offset);
        out.extend_from_slice(&[stop.color.r, stop.color.g, stop.color.b, stop.color.a]);
    }
}

fn push_paint(out: &mut Vec<u8>, paint: &CanvasPaint) {
    match paint {
        CanvasPaint::Solid(c) => {
            out.push(0);
            out.extend_from_slice(&[c.r, c.g, c.b, c.a]);
        }
        CanvasPaint::Linear { x0, y0, x1, y1, stops } => {
            out.push(1);
            push_f32(out, *x0); push_f32(out, *y0); push_f32(out, *x1); push_f32(out, *y1);
            push_stops(out, stops);
        }
        CanvasPaint::Radial { x0, y0, r0, x1, y1, r1, stops } => {
            out.push(2);
            push_f32(out, *x0); push_f32(out, *y0); push_f32(out, *r0);
            push_f32(out, *x1); push_f32(out, *y1); push_f32(out, *r1);
            push_stops(out, stops);
        }
    }
}

pub fn encode(list: &DisplayList) -> Result<Vec<u8>, DisplayListError> {
    validate(list)?;
    let version = if contains_v6_op(list) {
        VERSION_V6
    } else if contains_v5_op(list) {
        VERSION_V5
    } else if contains_v4_op(list) {
        VERSION_V4
    } else if contains_v3_op(list) {
        VERSION_V3
    } else if contains_v2_op(list) {
        VERSION_V2
    } else {
        VERSION
    };
    let mut out = Vec::with_capacity(HEADER_LEN + list.ops.len() * 17);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&list.width.to_le_bytes());
    out.extend_from_slice(&list.height.to_le_bytes());
    out.extend_from_slice(&(list.ops.len() as u32).to_le_bytes());
    for op in &list.ops {
        match op {
            Op::Clear { color } => {
                out.push(1);
                out.extend_from_slice(&[color.r, color.g, color.b, color.a]);
            }
            Op::FillRect { rect, color } => {
                out.push(2);
                push_f32(&mut out, rect.x);
                push_f32(&mut out, rect.y);
                push_f32(&mut out, rect.width);
                push_f32(&mut out, rect.height);
                out.extend_from_slice(&[color.r, color.g, color.b, color.a]);
            }
            Op::StrokeRect { rect, color, width } => {
                out.push(3);
                push_f32(&mut out, rect.x);
                push_f32(&mut out, rect.y);
                push_f32(&mut out, rect.width);
                push_f32(&mut out, rect.height);
                push_f32(&mut out, *width);
                out.extend_from_slice(&[color.r, color.g, color.b, color.a]);
            }
            Op::FillRoundRect { rect, radius, color } => {
                out.push(10);
                push_f32(&mut out, rect.x);
                push_f32(&mut out, rect.y);
                push_f32(&mut out, rect.width);
                push_f32(&mut out, rect.height);
                out.extend_from_slice(&[color.r, color.g, color.b, color.a]);
                push_f32(&mut out, *radius);
            }
            Op::StrokeRoundRect { rect, radius, color, width } => {
                out.push(11);
                push_f32(&mut out, rect.x);
                push_f32(&mut out, rect.y);
                push_f32(&mut out, rect.width);
                push_f32(&mut out, rect.height);
                push_f32(&mut out, *width);
                out.extend_from_slice(&[color.r, color.g, color.b, color.a]);
                push_f32(&mut out, *radius);
            }
            Op::PushClip { rect } => {
                out.push(4);
                push_f32(&mut out, rect.x);
                push_f32(&mut out, rect.y);
                push_f32(&mut out, rect.width);
                push_f32(&mut out, rect.height);
            }
            Op::PopClip => out.push(5),
            Op::PushNode { id, role } => {
                out.push(6);
                out.extend_from_slice(&id.to_le_bytes());
                out.push(role.to_u8());
            }
            Op::PopNode => out.push(7),
            Op::DrawText { rect, color, font_size, text } => {
                out.push(8);
                push_f32(&mut out, rect.x);
                push_f32(&mut out, rect.y);
                push_f32(&mut out, rect.width);
                push_f32(&mut out, rect.height);
                out.extend_from_slice(&[color.r, color.g, color.b, color.a]);
                push_f32(&mut out, *font_size);
                out.extend_from_slice(&(text.len() as u32).to_le_bytes());
                out.extend_from_slice(text.as_bytes());
            }
            Op::DrawTextV3 { rect, color, font_size, font, text } => {
                out.push(9);
                push_f32(&mut out, rect.x);
                push_f32(&mut out, rect.y);
                push_f32(&mut out, rect.width);
                push_f32(&mut out, rect.height);
                out.extend_from_slice(&[color.r, color.g, color.b, color.a]);
                push_f32(&mut out, *font_size);
                out.extend_from_slice(&(font.len() as u32).to_le_bytes());
                out.extend_from_slice(font.as_bytes());
                out.extend_from_slice(&(text.len() as u32).to_le_bytes());
                out.extend_from_slice(text.as_bytes());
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
                out.push(12);
                push_f32(&mut out, rect.x);
                push_f32(&mut out, rect.y);
                push_f32(&mut out, rect.width);
                push_f32(&mut out, rect.height);
                out.extend_from_slice(&[color.r, color.g, color.b, color.a]);
                push_f32(&mut out, *font_size);
                out.extend_from_slice(&line_height_milli.to_le_bytes());
                out.extend_from_slice(&letter_spacing_milli.to_le_bytes());
                out.extend_from_slice(&(font.len() as u32).to_le_bytes());
                out.extend_from_slice(font.as_bytes());
                out.extend_from_slice(&(text.len() as u32).to_le_bytes());
                out.extend_from_slice(text.as_bytes());
            }
            Op::CanvasPushState => out.push(13),
            Op::CanvasPopState => out.push(14),
            Op::CanvasSetTransform { a, b, c, d, e, f } => {
                out.push(15);
                for value in [a, b, c, d, e, f] { push_f32(&mut out, *value); }
            }
            Op::CanvasClearRect { rect } => {
                out.push(16);
                push_f32(&mut out, rect.x); push_f32(&mut out, rect.y);
                push_f32(&mut out, rect.width); push_f32(&mut out, rect.height);
            }
            Op::CanvasClipPath { rule, path } => {
                out.push(17);
                out.push(fill_rule_u8(*rule));
                push_path(&mut out, path);
            }
            Op::CanvasFillPath { rule, paint, path } => {
                out.push(18);
                out.push(fill_rule_u8(*rule));
                push_paint(&mut out, paint);
                push_path(&mut out, path);
            }
            Op::CanvasStrokePath { paint, width, cap, join, miter_limit, dash, dash_offset, path } => {
                out.push(19);
                push_paint(&mut out, paint);
                push_f32(&mut out, *width);
                out.push(line_cap_u8(*cap));
                out.push(line_join_u8(*join));
                push_f32(&mut out, *miter_limit);
                out.extend_from_slice(&(dash.len() as u32).to_le_bytes());
                for value in dash { push_f32(&mut out, *value); }
                push_f32(&mut out, *dash_offset);
                push_path(&mut out, path);
            }
            Op::CanvasFillText { x, y, paint, font_size, font, align, baseline, letter_spacing, text } => {
                out.push(20);
                push_f32(&mut out, *x); push_f32(&mut out, *y);
                push_paint(&mut out, paint);
                push_f32(&mut out, *font_size);
                out.extend_from_slice(&(font.len() as u32).to_le_bytes());
                out.extend_from_slice(font.as_bytes());
                out.push(text_align_u8(*align));
                out.push(text_baseline_u8(*baseline));
                push_f32(&mut out, *letter_spacing);
                out.extend_from_slice(&(text.len() as u32).to_le_bytes());
                out.extend_from_slice(text.as_bytes());
            }
            Op::CanvasStrokeText { x, y, paint, font_size, font, align, baseline, letter_spacing, stroke_width, text } => {
                out.push(21);
                push_f32(&mut out, *x); push_f32(&mut out, *y);
                push_paint(&mut out, paint);
                push_f32(&mut out, *font_size);
                out.extend_from_slice(&(font.len() as u32).to_le_bytes());
                out.extend_from_slice(font.as_bytes());
                out.push(text_align_u8(*align));
                out.push(text_baseline_u8(*baseline));
                push_f32(&mut out, *letter_spacing);
                push_f32(&mut out, *stroke_width);
                out.extend_from_slice(&(text.len() as u32).to_le_bytes());
                out.extend_from_slice(text.as_bytes());
            }
        }
    }
    Ok(out)
}

struct Reader<'a> {
    bytes: &'a [u8],
    cursor: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], DisplayListError> {
        let end = self.cursor.checked_add(len).ok_or(DisplayListError::Truncated)?;
        if end > self.bytes.len() {
            return Err(DisplayListError::Truncated);
        }
        let slice = &self.bytes[self.cursor..end];
        self.cursor = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8, DisplayListError> {
        Ok(self.take(1)?[0])
    }

    fn u32(&mut self) -> Result<u32, DisplayListError> {
        let raw = self.take(4)?;
        Ok(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
    }

    fn f32(&mut self) -> Result<f32, DisplayListError> {
        let raw = self.take(4)?;
        Ok(f32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
    }

    fn color(&mut self) -> Result<Color, DisplayListError> {
        let raw = self.take(4)?;
        Ok(Color { r: raw[0], g: raw[1], b: raw[2], a: raw[3] })
    }

    fn rect(&mut self) -> Result<Rect, DisplayListError> {
        Ok(Rect {
            x: self.f32()?,
            y: self.f32()?,
            width: self.f32()?,
            height: self.f32()?,
        })
    }

    fn path(&mut self) -> Result<Vec<PathVerb>, DisplayListError> {
        let count = self.u32()? as usize;
        if count == 0 || count > MAX_PATH_VERBS {
            return Err(DisplayListError::InvalidPath);
        }
        let mut path = Vec::with_capacity(count);
        for _ in 0..count {
            let verb = match self.u8()? {
                0 => PathVerb::MoveTo { x: self.f32()?, y: self.f32()? },
                1 => PathVerb::LineTo { x: self.f32()?, y: self.f32()? },
                2 => PathVerb::QuadTo { cx: self.f32()?, cy: self.f32()?, x: self.f32()?, y: self.f32()? },
                3 => PathVerb::CubicTo { c1x: self.f32()?, c1y: self.f32()?, c2x: self.f32()?, c2y: self.f32()?, x: self.f32()?, y: self.f32()? },
                4 => PathVerb::Close,
                _ => return Err(DisplayListError::InvalidPath),
            };
            path.push(verb);
        }
        Ok(path)
    }

    fn stops(&mut self) -> Result<Vec<GradientStop>, DisplayListError> {
        let count = self.u32()? as usize;
        if !(2..=MAX_GRADIENT_STOPS).contains(&count) {
            return Err(DisplayListError::InvalidPaint);
        }
        let mut stops = Vec::with_capacity(count);
        for _ in 0..count {
            let offset = self.f32()?;
            let color = self.color()?;
            stops.push(GradientStop { offset, color });
        }
        Ok(stops)
    }

    fn paint(&mut self) -> Result<CanvasPaint, DisplayListError> {
        let kind = self.u8()?;
        match kind {
            0 => Ok(CanvasPaint::Solid(self.color()?)),
            1 => {
                let x0 = self.f32()?; let y0 = self.f32()?; let x1 = self.f32()?; let y1 = self.f32()?;
                let stops = self.stops()?;
                Ok(CanvasPaint::Linear { x0, y0, x1, y1, stops })
            }
            2 => {
                let x0 = self.f32()?; let y0 = self.f32()?; let r0 = self.f32()?;
                let x1 = self.f32()?; let y1 = self.f32()?; let r1 = self.f32()?;
                let stops = self.stops()?;
                Ok(CanvasPaint::Radial { x0, y0, r0, x1, y1, r1, stops })
            }
            _ => Err(DisplayListError::InvalidPaint),
        }
    }

    fn font(&mut self) -> Result<String, DisplayListError> {
        let len = self.u32()? as usize;
        if len == 0 || len > MAX_FONT_ID_BYTES {
            return Err(DisplayListError::InvalidFontId);
        }
        let raw = self.take(len)?;
        let font = std::str::from_utf8(raw).map_err(|_| DisplayListError::InvalidFontId)?;
        if !is_valid_font_id(font) {
            return Err(DisplayListError::InvalidFontId);
        }
        Ok(font.to_owned())
    }

    fn v3_text(&mut self) -> Result<String, DisplayListError> {
        let len = self.u32()? as usize;
        if len == 0 || len > MAX_V3_TEXT_BYTES {
            return Err(DisplayListError::InvalidText);
        }
        let raw = self.take(len)?;
        if raw.contains(&0) {
            return Err(DisplayListError::InvalidText);
        }
        String::from_utf8(raw.to_vec()).map_err(|_| DisplayListError::InvalidText)
    }
}

pub fn decode(bytes: &[u8]) -> Result<DisplayList, DisplayListError> {
    if bytes.len() < HEADER_LEN {
        return Err(DisplayListError::Truncated);
    }
    if bytes[..4] != MAGIC {
        return Err(DisplayListError::BadMagic);
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version != VERSION
        && version != VERSION_V2
        && version != VERSION_V3
        && version != VERSION_V4
        && version != VERSION_V5
        && version != VERSION_V6
    {
        return Err(DisplayListError::UnsupportedVersion(version));
    }
    let mut reader = Reader { bytes, cursor: 6 };
    let width = reader.u32()?;
    let height = reader.u32()?;
    let count = reader.u32()?;
    if width == 0 || width > MAX_DIMENSION || height == 0 || height > MAX_DIMENSION {
        return Err(DisplayListError::InvalidBounds);
    }
    if count > MAX_OPS {
        return Err(DisplayListError::TooManyOps);
    }
    let mut ops = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let tag = reader.u8()?;
        let op = match tag {
            1 => Op::Clear { color: reader.color()? },
            2 => {
                let rect = reader.rect()?;
                let color = reader.color()?;
                Op::FillRect { rect, color }
            }
            3 => {
                let rect = reader.rect()?;
                let width = reader.f32()?;
                let color = reader.color()?;
                Op::StrokeRect { rect, color, width }
            }
            4 => Op::PushClip { rect: reader.rect()? },
            5 => Op::PopClip,
            6 if version >= VERSION_V2 => {
                let id = reader.u32()?;
                let role = NodeRole::from_u8(reader.u8()?, version)?;
                Op::PushNode { id, role }
            }
            7 if version >= VERSION_V2 => Op::PopNode,
            8 if version >= VERSION_V2 => {
                let rect = reader.rect()?;
                let color = reader.color()?;
                let font_size = reader.f32()?;
                let len = reader.u32()? as usize;
                if len == 0 || len > MAX_TEXT_LEN {
                    return Err(DisplayListError::InvalidText);
                }
                let raw = reader.take(len)?;
                if !raw.iter().all(|b| (0x20..=0x7E).contains(b)) {
                    return Err(DisplayListError::InvalidText);
                }
                let text = String::from_utf8(raw.to_vec())
                    .map_err(|_| DisplayListError::InvalidText)?;
                Op::DrawText { rect, color, font_size, text }
            }
            9 if version >= VERSION_V3 => {
                let rect = reader.rect()?;
                let color = reader.color()?;
                let font_size = reader.f32()?;
                let font_len = reader.u32()? as usize;
                if font_len == 0 || font_len > MAX_FONT_ID_BYTES {
                    return Err(DisplayListError::InvalidFontId);
                }
                let font_raw = reader.take(font_len)?;
                let font = std::str::from_utf8(font_raw)
                    .map_err(|_| DisplayListError::InvalidFontId)?;
                if !is_valid_font_id(font) {
                    return Err(DisplayListError::InvalidFontId);
                }
                let text_len = reader.u32()? as usize;
                if text_len == 0 || text_len > MAX_V3_TEXT_BYTES {
                    return Err(DisplayListError::InvalidText);
                }
                let text_raw = reader.take(text_len)?;
                if text_raw.contains(&0) {
                    return Err(DisplayListError::InvalidText);
                }
                let text = String::from_utf8(text_raw.to_vec())
                    .map_err(|_| DisplayListError::InvalidText)?;
                Op::DrawTextV3 {
                    rect,
                    color,
                    font_size,
                    font: font.to_owned(),
                    text,
                }
            }
            10 if version >= VERSION_V4 => {
                let rect = reader.rect()?;
                let color = reader.color()?;
                let radius = reader.f32()?;
                Op::FillRoundRect { rect, radius, color }
            }
            11 if version >= VERSION_V4 => {
                let rect = reader.rect()?;
                let width = reader.f32()?;
                let color = reader.color()?;
                let radius = reader.f32()?;
                Op::StrokeRoundRect { rect, radius, color, width }
            }
            12 if version >= VERSION_V5 => {
                let rect = reader.rect()?;
                let color = reader.color()?;
                let font_size = reader.f32()?;
                let line_height_milli = reader.u32()?;
                let letter_spacing_milli = reader.u32()? as i32;
                let font_len = reader.u32()? as usize;
                if font_len == 0 || font_len > MAX_FONT_ID_BYTES {
                    return Err(DisplayListError::InvalidFontId);
                }
                let font_raw = reader.take(font_len)?;
                let font = std::str::from_utf8(font_raw)
                    .map_err(|_| DisplayListError::InvalidFontId)?;
                if !is_valid_font_id(font) {
                    return Err(DisplayListError::InvalidFontId);
                }
                let text_len = reader.u32()? as usize;
                if text_len == 0 || text_len > MAX_V3_TEXT_BYTES {
                    return Err(DisplayListError::InvalidText);
                }
                let text_raw = reader.take(text_len)?;
                if text_raw.contains(&0) {
                    return Err(DisplayListError::InvalidText);
                }
                let text = String::from_utf8(text_raw.to_vec())
                    .map_err(|_| DisplayListError::InvalidText)?;
                Op::DrawTextV4 {
                    rect,
                    color,
                    font_size,
                    font: font.to_owned(),
                    line_height_milli,
                    letter_spacing_milli,
                    text,
                }
            }
            13 if version >= VERSION_V6 => Op::CanvasPushState,
            14 if version >= VERSION_V6 => Op::CanvasPopState,
            15 if version >= VERSION_V6 => {
                let a = reader.f32()?; let b = reader.f32()?; let c = reader.f32()?;
                let d = reader.f32()?; let e = reader.f32()?; let f = reader.f32()?;
                Op::CanvasSetTransform { a, b, c, d, e, f }
            }
            16 if version >= VERSION_V6 => Op::CanvasClearRect { rect: reader.rect()? },
            17 if version >= VERSION_V6 => {
                let rule = fill_rule_from_u8(reader.u8()?)?;
                let path = reader.path()?;
                Op::CanvasClipPath { rule, path }
            }
            18 if version >= VERSION_V6 => {
                let rule = fill_rule_from_u8(reader.u8()?)?;
                let paint = reader.paint()?;
                let path = reader.path()?;
                Op::CanvasFillPath { rule, paint, path }
            }
            19 if version >= VERSION_V6 => {
                let paint = reader.paint()?;
                let width = reader.f32()?;
                let cap = line_cap_from_u8(reader.u8()?)?;
                let join = line_join_from_u8(reader.u8()?)?;
                let miter_limit = reader.f32()?;
                let dash_len = reader.u32()? as usize;
                if dash_len > MAX_DASH_SEGMENTS {
                    return Err(DisplayListError::InvalidPaint);
                }
                let mut dash = Vec::with_capacity(dash_len);
                for _ in 0..dash_len {
                    dash.push(reader.f32()?);
                }
                let dash_offset = reader.f32()?;
                let path = reader.path()?;
                Op::CanvasStrokePath { paint, width, cap, join, miter_limit, dash, dash_offset, path }
            }
            20 if version >= VERSION_V6 => {
                let x = reader.f32()?; let y = reader.f32()?;
                let paint = reader.paint()?;
                let font_size = reader.f32()?;
                let font = reader.font()?;
                let align = text_align_from_u8(reader.u8()?)?;
                let baseline = text_baseline_from_u8(reader.u8()?)?;
                let letter_spacing = reader.f32()?;
                let text = reader.v3_text()?;
                Op::CanvasFillText { x, y, paint, font_size, font, align, baseline, letter_spacing, text }
            }
            21 if version >= VERSION_V6 => {
                let x = reader.f32()?; let y = reader.f32()?;
                let paint = reader.paint()?;
                let font_size = reader.f32()?;
                let font = reader.font()?;
                let align = text_align_from_u8(reader.u8()?)?;
                let baseline = text_baseline_from_u8(reader.u8()?)?;
                let letter_spacing = reader.f32()?;
                let stroke_width = reader.f32()?;
                let text = reader.v3_text()?;
                Op::CanvasStrokeText { x, y, paint, font_size, font, align, baseline, letter_spacing, stroke_width, text }
            }
            other => return Err(DisplayListError::InvalidOp(other)),
        };
        ops.push(op);
    }
    if reader.cursor != bytes.len() {
        return Err(DisplayListError::TrailingBytes);
    }
    let list = DisplayList { width, height, ops };
    validate(&list)?;
    Ok(list)
}
