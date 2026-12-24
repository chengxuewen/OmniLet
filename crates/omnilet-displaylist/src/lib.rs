//! DisplayList v1 — the append-only binary render-command contract (D55).
//!
//! Wire layout: magic `OMDL` (4 bytes) + version `u16` LE + width `u32` LE +
//! height `u32` LE + op count `u32` LE, followed by op-count records. Every
//! float is an IEEE-754 `f32` stored as little-endian bits.

#![forbid(unsafe_code)]

pub const MAGIC: [u8; 4] = *b"OMDL";
pub const VERSION: u16 = 1;
pub const MAX_DIMENSION: u32 = 8192;
pub const MAX_OPS: u32 = 65536;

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

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Clear { color: Color },
    FillRect { rect: Rect, color: Color },
    StrokeRect { rect: Rect, color: Color, width: f32 },
    PushClip { rect: Rect },
    PopClip,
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
    let mut depth = 0usize;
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
            Op::PushClip { rect } => {
                validate_rect(rect)?;
                depth += 1;
            }
            Op::PopClip => {
                if depth == 0 {
                    return Err(DisplayListError::UnbalancedClip);
                }
                depth -= 1;
            }
        }
    }
    if depth != 0 {
        return Err(DisplayListError::UnbalancedClip);
    }
    Ok(())
}

fn push_f32(out: &mut Vec<u8>, value: f32) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub fn encode(list: &DisplayList) -> Result<Vec<u8>, DisplayListError> {
    validate(list)?;
    let mut out = Vec::with_capacity(HEADER_LEN + list.ops.len() * 17);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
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
            Op::PushClip { rect } => {
                out.push(4);
                push_f32(&mut out, rect.x);
                push_f32(&mut out, rect.y);
                push_f32(&mut out, rect.width);
                push_f32(&mut out, rect.height);
            }
            Op::PopClip => out.push(5),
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
        Ok(u32::from_le_bytes(raw.try_into().expect("4 bytes")))
    }

    fn f32(&mut self) -> Result<f32, DisplayListError> {
        let raw = self.take(4)?;
        Ok(f32::from_le_bytes(raw.try_into().expect("4 bytes")))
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
    let version = u16::from_le_bytes(bytes[4..6].try_into().expect("2 bytes"));
    if version != VERSION {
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
