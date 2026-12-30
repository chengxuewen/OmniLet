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
//! `encode` writes the lowest version that covers the op list; older payload
//! versions reject ops newer than themselves.

#![forbid(unsafe_code)]

use std::collections::HashSet;

pub const MAGIC: [u8; 4] = *b"OMDL";
pub const VERSION: u16 = 1;
pub const VERSION_V2: u16 = 2;
pub const VERSION_V3: u16 = 3;
pub const VERSION_V4: u16 = 4;
pub const VERSION_V5: u16 = 5;
pub const MAX_DIMENSION: u32 = 8192;
pub const MAX_OPS: u32 = 65536;
pub const MAX_TEXT_LEN: usize = 256;
pub const MAX_FONT_ID_BYTES: usize = 64;
pub const MAX_V3_TEXT_BYTES: usize = 1024;
pub const DEFAULT_FONT_ID: &str = "default";
pub const MAX_FONT_SIZE: f32 = 128.0;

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
}

impl NodeRole {
    fn to_u8(self) -> u8 {
        match self {
            Self::Box => 0,
            Self::Text => 1,
            Self::Button => 2,
        }
    }

    fn from_u8(raw: u8) -> Result<Self, DisplayListError> {
        match raw {
            0 => Ok(Self::Box),
            1 => Ok(Self::Text),
            2 => Ok(Self::Button),
            other => Err(DisplayListError::InvalidRole(other)),
        }
    }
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
        }
    }
    if clip_depth != 0 {
        return Err(DisplayListError::UnbalancedClip);
    }
    if node_depth != 0 {
        return Err(DisplayListError::UnbalancedNode);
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

fn push_f32(out: &mut Vec<u8>, value: f32) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub fn encode(list: &DisplayList) -> Result<Vec<u8>, DisplayListError> {
    validate(list)?;
    let version = if contains_v5_op(list) {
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
                let role = NodeRole::from_u8(reader.u8()?)?;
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
