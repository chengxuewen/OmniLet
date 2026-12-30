//! Track H D5: dynamic tree layout to DisplayList v3, hit regions, and damage rects.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;

use omnilet_displaylist::{
    Color, DEFAULT_FONT_ID, DisplayList, MAX_DIMENSION, MAX_OPS, MAX_V3_TEXT_BYTES, NodeRole, Op,
    Rect,
};
use omnilet_render::DamageRect;
use serde_json::Value;

pub use crate::dynamic_input::{
    DynamicInput, InputCaretPixels, InputCaretRect, InputRenderState, input_caret_pixels,
    input_caret_rect, input_damage_rects, input_offset_at_x,
};
use crate::font::{BOLD_FONT_ID, FontRegistry};
use crate::layout::HitRegion;

const MAX_FONT_SIZE: u32 = 128;
pub(crate) const DEFAULT_FONT_SIZE: u32 = 16;
pub(crate) const DEFAULT_TEXT_COLOR: &str = "#000000";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewportSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexDirection {
    Row,
    Column,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    Px(u32),
    Percent(u16),
    Fill,
}

impl Dimension {
    fn is_zero(self) -> bool {
        matches!(self, Dimension::Px(0) | Dimension::Percent(0))
    }

    fn resolve(self, basis: u32) -> Result<u32, DynamicLayoutError> {
        match self {
            Dimension::Px(value) => Ok(value),
            Dimension::Percent(percent) => {
                if percent == 0 || percent > 100 {
                    return Err(DynamicLayoutError::InvalidStyle(format!(
                        "percent {percent} out of range"
                    )));
                }
                Ok(((basis as u64 * percent as u64) / 100) as u32)
            }
            Dimension::Fill => Ok(basis),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicStyle {
    pub width: Dimension,
    pub height: Dimension,
    pub flex_direction: FlexDirection,
    pub flex_grow: u32,
    pub hidden: bool,
    pub radius: u32,
    pub padding: u32,
    pub gap: u32,
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<u32>,
    pub text_color: Option<String>,
    pub font_size: Option<u32>,
    pub line_height_milli: Option<u32>,
    pub letter_spacing_milli: Option<i32>,
    pub font_weight: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DynamicNode {
    pub uid: String,
    pub role: NodeRole,
    pub style: DynamicStyle,
    pub text: Option<String>,
    pub tap: Option<String>,
    pub input: Option<DynamicInput>,
    pub canvas: Option<Vec<Op>>,
    pub pointer: Option<BTreeMap<String, String>>,
    pub children: Vec<DynamicNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedNode {
    pub uid: String,
    pub rect: DamageRect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DynamicFrame {
    pub list: DisplayList,
    pub hits: Vec<HitRegion>,
    pub nodes: Vec<RenderedNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DynamicLayoutError {
    InvalidViewport,
    InvalidTree(String),
    UnknownRole(String),
    InvalidUid(String),
    DuplicateUid(String),
    InvalidStyle(String),
    InvalidText(String),
    InvalidInput(String),
    LayoutOverflow,
}

impl fmt::Display for DynamicLayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidViewport => write!(f, "invalid dynamic viewport"),
            Self::InvalidTree(msg) => write!(f, "invalid dynamic tree: {msg}"),
            Self::UnknownRole(role) => write!(f, "unknown dynamic role: {role}"),
            Self::InvalidUid(uid) => write!(f, "invalid dynamic uid: {uid}"),
            Self::DuplicateUid(uid) => write!(f, "duplicate dynamic uid: {uid}"),
            Self::InvalidStyle(msg) => write!(f, "invalid dynamic style: {msg}"),
            Self::InvalidText(uid) => write!(f, "invalid dynamic text for uid {uid}"),
            Self::InvalidInput(msg) => write!(f, "invalid dynamic input: {msg}"),
            Self::LayoutOverflow => write!(f, "dynamic layout overflow"),
        }
    }
}

impl std::error::Error for DynamicLayoutError {}

fn is_canonical_hex(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..]
            .iter()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
}

pub(crate) fn hex_color(value: &str) -> Color {
    let byte =
        |offset: usize| -> u8 { u8::from_str_radix(&value[offset..offset + 2], 16).unwrap_or(0) };
    Color {
        r: byte(1),
        g: byte(3),
        b: byte(5),
        a: 255,
    }
}

fn validate_node(node: &DynamicNode, seen: &mut HashSet<String>) -> Result<(), DynamicLayoutError> {
    if node.uid.is_empty() || node.uid.contains('\0') {
        return Err(DynamicLayoutError::InvalidUid(node.uid.clone()));
    }
    if !seen.insert(node.uid.clone()) {
        return Err(DynamicLayoutError::DuplicateUid(node.uid.clone()));
    }
    let style = &node.style;
    if style.width.is_zero() || style.height.is_zero() {
        return Err(DynamicLayoutError::InvalidStyle(format!(
            "zero size for uid {}",
            node.uid
        )));
    }
    if style.flex_grow > 1 {
        return Err(DynamicLayoutError::InvalidStyle(format!(
            "flexGrow {} out of range for uid {}",
            style.flex_grow, node.uid
        )));
    }
    if let Some(fill) = &style.fill
        && !is_canonical_hex(fill)
    {
        return Err(DynamicLayoutError::InvalidStyle(format!("bad fill {fill}")));
    }
    if let Some(stroke) = &style.stroke
        && !is_canonical_hex(stroke)
    {
        return Err(DynamicLayoutError::InvalidStyle(format!(
            "bad stroke {stroke}"
        )));
    }
    match (&style.stroke, style.stroke_width) {
        (Some(_), None) => {
            return Err(DynamicLayoutError::InvalidStyle(
                "stroke requires strokeWidth".into(),
            ));
        }
        (None, Some(_)) => {
            return Err(DynamicLayoutError::InvalidStyle(
                "strokeWidth requires stroke".into(),
            ));
        }
        (Some(_), Some(width)) => {
            let limit = match (style.width, style.height) {
                (Dimension::Px(w), Dimension::Px(h)) => Some(w.min(h)),
                _ => None,
            };
            if width == 0 || limit.is_some_and(|max| width > max) {
                return Err(DynamicLayoutError::InvalidStyle(format!(
                    "stroke width {width} out of range"
                )));
            }
        }
        (None, None) => {}
    }
    if let Some(color) = &style.text_color
        && !is_canonical_hex(color)
    {
        return Err(DynamicLayoutError::InvalidStyle(format!(
            "bad textColor {color}"
        )));
    }
    if let Some(size) = style.font_size
        && (!(1..=MAX_FONT_SIZE).contains(&size))
    {
        return Err(DynamicLayoutError::InvalidStyle(format!(
            "fontSize {size} out of range"
        )));
    }
    if let Some(line_height) = style.line_height_milli
        && !(1000..=512000).contains(&line_height)
    {
        return Err(DynamicLayoutError::InvalidStyle(format!(
            "lineHeightMilli {line_height} out of range"
        )));
    }
    if let Some(spacing) = style.letter_spacing_milli
        && !(-32000..=32000).contains(&spacing)
    {
        return Err(DynamicLayoutError::InvalidStyle(format!(
            "letterSpacingMilli {spacing} out of range"
        )));
    }
    if let Some(weight) = style.font_weight
        && !(weight == 400 || weight == 700)
    {
        return Err(DynamicLayoutError::InvalidStyle(format!(
            "fontWeight {weight} unsupported"
        )));
    }
    if let Some(text) = &node.text {
        let bytes = text.as_bytes();
        if bytes.is_empty() || bytes.len() > MAX_V3_TEXT_BYTES || bytes.contains(&0) {
            return Err(DynamicLayoutError::InvalidText(node.uid.clone()));
        }
    }
    crate::dynamic_input::validate_node_input(node)?;
    for child in &node.children {
        validate_node(child, seen)?;
    }
    Ok(())
}

pub(crate) fn push_op(ops: &mut Vec<Op>, op: Op) -> Result<(), DynamicLayoutError> {
    if ops.len() as u64 >= u64::from(MAX_OPS) {
        return Err(DynamicLayoutError::LayoutOverflow);
    }
    ops.push(op);
    Ok(())
}

struct Emitter<'a> {
    ops: Vec<Op>,
    hits: Vec<HitRegion>,
    nodes: Vec<RenderedNode>,
    fonts: &'a HashSet<String>,
    input_state: Option<&'a InputRenderState>,
    font_registry: Option<&'a FontRegistry>,
}

fn validate_effective(
    node: &DynamicNode,
    width: u32,
    height: u32,
) -> Result<(), DynamicLayoutError> {
    if width == 0 || height == 0 {
        return Err(DynamicLayoutError::InvalidStyle(format!(
            "zero resolved size for uid {}",
            node.uid
        )));
    }
    if let (Some(_), Some(stroke)) = (&node.style.stroke, node.style.stroke_width)
        && (stroke == 0 || stroke > width.min(height))
    {
        return Err(DynamicLayoutError::InvalidStyle(format!(
            "stroke width {stroke} out of range for uid {}",
            node.uid
        )));
    }
    if node.input.is_some() {
        let pad = node.style.padding;
        if width <= 2 * pad || height <= 2 * pad {
            return Err(DynamicLayoutError::InvalidInput(
                "input padding leaves non-positive inner area".into(),
            ));
        }
    }
    Ok(())
}

fn resolve_children(
    node: &DynamicNode,
    width: u32,
    height: u32,
) -> Result<Vec<(u32, u32)>, DynamicLayoutError> {
    let style = &node.style;
    let pad = style.padding.checked_mul(2).ok_or(DynamicLayoutError::LayoutOverflow)?;
    let content_w = width.checked_sub(pad).ok_or(DynamicLayoutError::LayoutOverflow)?;
    let content_h = height.checked_sub(pad).ok_or(DynamicLayoutError::LayoutOverflow)?;
    let dir_row = matches!(style.flex_direction, FlexDirection::Row);
    let main_content = if dir_row { content_w } else { content_h };
    let cross_content = if dir_row { content_h } else { content_w };
    let visible: Vec<&DynamicNode> = node
        .children
        .iter()
        .filter(|child| !child.style.hidden)
        .collect();
    let count = visible.len();
    if count == 0 {
        return Ok(Vec::new());
    }
    let gaps = u64::from(style.gap) * (count as u64 - 1);
    let mut fixed_total = 0u64;
    let mut fill_count = 0u64;
    for child in visible.iter().copied() {
        if child.style.flex_grow > 0 {
            fill_count += 1;
            continue;
        }
        let main_dim = if dir_row {
            child.style.width
        } else {
            child.style.height
        };
        match main_dim {
            Dimension::Fill => fill_count += 1,
            Dimension::Px(value) => fixed_total += u64::from(value),
            Dimension::Percent(percent) => {
                let resolved = Dimension::Percent(percent).resolve(main_content)?;
                fixed_total += u64::from(resolved);
            }
        }
    }
    let used_without_fill = fixed_total
        .checked_add(gaps)
        .ok_or(DynamicLayoutError::LayoutOverflow)?;
    if used_without_fill > u64::from(main_content) {
        return Err(DynamicLayoutError::LayoutOverflow);
    }
    let remaining = u64::from(main_content) - used_without_fill;
    let fill_each = if fill_count == 0 {
        0
    } else {
        if remaining < fill_count {
            return Err(DynamicLayoutError::LayoutOverflow);
        }
        remaining / fill_count
    };
    let mut sizes = Vec::with_capacity(count);
    for child in visible {
        let main_dim = if dir_row {
            child.style.width
        } else {
            child.style.height
        };
        let cross_dim = if dir_row {
            child.style.height
        } else {
            child.style.width
        };
        let main_size = if child.style.flex_grow > 0 {
            fill_each
        } else {
            match main_dim {
                Dimension::Fill => fill_each,
                Dimension::Px(value) => u64::from(value),
                Dimension::Percent(percent) => {
                    u64::from(Dimension::Percent(percent).resolve(main_content)?)
                }
            }
        };
        let cross_size = match cross_dim {
            Dimension::Fill => u64::from(cross_content),
            other => u64::from(other.resolve(cross_content)?),
        };
        if main_size == 0 || cross_size == 0 {
            return Err(DynamicLayoutError::InvalidStyle(format!(
                "zero resolved size for child of uid {}",
                node.uid
            )));
        }
        let main_size = u32::try_from(main_size).map_err(|_| DynamicLayoutError::LayoutOverflow)?;
        let cross_size =
            u32::try_from(cross_size).map_err(|_| DynamicLayoutError::LayoutOverflow)?;
        sizes.push(if dir_row {
            (main_size, cross_size)
        } else {
            (cross_size, main_size)
        });
    }
    Ok(sizes)
}

fn emit_node(
    node: &DynamicNode,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    emitter: &mut Emitter<'_>,
) -> Result<(), DynamicLayoutError> {
    if node.style.hidden {
        return Ok(());
    }
    validate_effective(node, width, height)?;
    let style = &node.style;
    let rect = Rect {
        x: x as f32,
        y: y as f32,
        width: width as f32,
        height: height as f32,
    };
    let id =
        u32::try_from(emitter.nodes.len() + 1).map_err(|_| DynamicLayoutError::LayoutOverflow)?;
    emitter.nodes.push(RenderedNode {
        uid: node.uid.clone(),
        rect: DamageRect {
            x,
            y,
            width,
            height,
        },
    });
    emitter.hits.push(HitRegion { id, rect });
    push_op(
        &mut emitter.ops,
        Op::PushNode {
            id,
            role: node.role,
        },
    )?;
    let radius = style.radius.min(width.min(height) / 2) as f32;
    if let Some(fill) = &style.fill {
        let op = if radius > 0.0 {
            Op::FillRoundRect {
                rect,
                radius,
                color: hex_color(fill),
            }
        } else {
            Op::FillRect {
                rect,
                color: hex_color(fill),
            }
        };
        push_op(&mut emitter.ops, op)?;
    }
    if let (Some(stroke), Some(stroke_width)) = (&style.stroke, style.stroke_width) {
        let op = if radius > 0.0 {
            Op::StrokeRoundRect {
                rect,
                radius,
                color: hex_color(stroke),
                width: stroke_width as f32,
            }
        } else {
            Op::StrokeRect {
                rect,
                color: hex_color(stroke),
                width: stroke_width as f32,
            }
        };
        push_op(&mut emitter.ops, op)?;
    }
    if let Some(input) = &node.input {
        crate::dynamic_input::emit_input_content(
            node,
            input,
            rect,
            emitter.input_state,
            emitter.font_registry,
            &mut emitter.ops,
        )?;
    } else if let Some(text) = &node.text {
        let color = style.text_color.as_deref().unwrap_or(DEFAULT_TEXT_COLOR);
        let font_id = if style.font_weight == Some(700) {
            BOLD_FONT_ID
        } else {
            DEFAULT_FONT_ID
        };
        if !emitter.fonts.contains(font_id) {
            return Err(DynamicLayoutError::InvalidStyle(
                "text font unavailable".into(),
            ));
        }
        let pad = style.padding as f32;
        let text_rect = Rect {
            x: rect.x + pad,
            y: rect.y + pad,
            width: (rect.width - 2.0 * pad).max(0.0),
            height: (rect.height - 2.0 * pad).max(0.0),
        };
        let font_size = style.font_size.unwrap_or(DEFAULT_FONT_SIZE) as f32;
        let has_metrics = style.line_height_milli.is_some()
            || style.letter_spacing_milli.is_some()
            || style.font_weight.is_some();
        let op = if has_metrics {
            Op::DrawTextV4 {
                rect: text_rect,
                color: hex_color(color),
                font_size,
                font: font_id.to_string(),
                line_height_milli: style
                    .line_height_milli
                    .unwrap_or_else(|| (font_size * 1200.0).round() as u32),
                letter_spacing_milli: style.letter_spacing_milli.unwrap_or(0),
                text: text.clone(),
            }
        } else {
            Op::DrawTextV3 {
                rect: text_rect,
                color: hex_color(color),
                font_size,
                font: font_id.to_string(),
                text: text.clone(),
            }
        };
        push_op(&mut emitter.ops, op)?;
    }
    if let Some(canvas_ops) = &node.canvas {
        crate::canvas::emit_canvas(canvas_ops, rect.x, rect.y, rect, &mut emitter.ops)?;
    }
    let pad = i64::from(style.padding);
    let gap = i64::from(style.gap);
    let dir_row = matches!(style.flex_direction, FlexDirection::Row);
    let sizes = resolve_children(node, width, height)?;
    let mut offset = pad;
    let visible_children = node.children.iter().filter(|child| !child.style.hidden);
    for (child, (cw, ch)) in visible_children.zip(sizes) {
        let child_x = if dir_row {
            i64::from(x) + offset
        } else {
            i64::from(x) + pad
        };
        let child_y = if dir_row {
            i64::from(y) + pad
        } else {
            i64::from(y) + offset
        };
        let cx = i32::try_from(child_x).map_err(|_| DynamicLayoutError::LayoutOverflow)?;
        let cy = i32::try_from(child_y).map_err(|_| DynamicLayoutError::LayoutOverflow)?;
        emit_node(child, cx, cy, cw, ch, emitter)?;
        offset += i64::from(if dir_row { cw } else { ch }) + gap;
    }
    push_op(&mut emitter.ops, Op::PopNode)
}

/// Lay out a validated dynamic tree into a deterministic DisplayList v3 and hit regions.
pub fn layout_dynamic(
    root: &DynamicNode,
    viewport: ViewportSize,
) -> Result<DynamicFrame, DynamicLayoutError> {
    layout_dynamic_with_input(root, viewport, None, None)
}

/// Lay out a dynamic tree with optional focused/cursor/preedit input render state.
pub fn layout_dynamic_with_input(
    root: &DynamicNode,
    viewport: ViewportSize,
    input_state: Option<&InputRenderState>,
    font_registry: Option<&FontRegistry>,
) -> Result<DynamicFrame, DynamicLayoutError> {
    if viewport.width == 0
        || viewport.height == 0
        || viewport.width > MAX_DIMENSION
        || viewport.height > MAX_DIMENSION
    {
        return Err(DynamicLayoutError::InvalidViewport);
    }
    let mut seen = HashSet::new();
    validate_node(root, &mut seen)?;
    crate::dynamic_input::validate_input_state(root, input_state, font_registry)?;
    let mut fonts = HashSet::new();
    fonts.insert(DEFAULT_FONT_ID.to_string());
    fonts.insert(BOLD_FONT_ID.to_string());
    let mut emitter = Emitter {
        ops: Vec::new(),
        hits: Vec::new(),
        nodes: Vec::new(),
        fonts: &fonts,
        input_state,
        font_registry,
    };
    push_op(
        &mut emitter.ops,
        Op::Clear {
            color: Color {
                r: 255,
                g: 255,
                b: 255,
                a: 255,
            },
        },
    )?;
    let root_width = root.style.width.resolve(viewport.width)?;
    let root_height = root.style.height.resolve(viewport.height)?;
    emit_node(root, 0, 0, root_width, root_height, &mut emitter)?;
    let list = DisplayList {
        width: viewport.width,
        height: viewport.height,
        ops: emitter.ops,
    };
    Ok(DynamicFrame {
        list,
        hits: emitter.hits,
        nodes: emitter.nodes,
    })
}

fn rect_union(a: DamageRect, b: DamageRect) -> DamageRect {
    let left = i64::from(a.x).min(i64::from(b.x));
    let top = i64::from(a.y).min(i64::from(b.y));
    let right = (i64::from(a.x) + i64::from(a.width)).max(i64::from(b.x) + i64::from(b.width));
    let bottom = (i64::from(a.y) + i64::from(a.height)).max(i64::from(b.y) + i64::from(b.height));
    DamageRect {
        x: left as i32,
        y: top as i32,
        width: (right - left) as u32,
        height: (bottom - top) as u32,
    }
}

fn clamp_rect(rect: DamageRect, width: u32, height: u32) -> Option<DamageRect> {
    let x1 = i64::from(rect.x).clamp(0, i64::from(width));
    let y1 = i64::from(rect.y).clamp(0, i64::from(height));
    let x2 = (i64::from(rect.x) + i64::from(rect.width)).clamp(0, i64::from(width));
    let y2 = (i64::from(rect.y) + i64::from(rect.height)).clamp(0, i64::from(height));
    if x2 <= x1 || y2 <= y1 {
        return None;
    }
    Some(DamageRect {
        x: x1 as i32,
        y: y1 as i32,
        width: (x2 - x1) as u32,
        height: (y2 - y1) as u32,
    })
}

fn overlaps_or_touches(a: DamageRect, b: DamageRect) -> bool {
    let ar = i64::from(a.x) + i64::from(a.width);
    let ab = i64::from(a.y) + i64::from(a.height);
    let br = i64::from(b.x) + i64::from(b.width);
    let bb = i64::from(b.y) + i64::from(b.height);
    i64::from(a.x) <= br && i64::from(b.x) <= ar && i64::from(a.y) <= bb && i64::from(b.y) <= ab
}

fn sort_rects(rects: &mut [DamageRect]) {
    rects.sort_by_key(|r| (r.x, r.y, r.width, r.height));
}

/// Clamp, merge overlapping/touching rects, drop empty rectangles, and sort.
pub fn merge_damage_rects(rects: &[DamageRect], width: u32, height: u32) -> Vec<DamageRect> {
    let mut clamped: Vec<DamageRect> = rects
        .iter()
        .copied()
        .filter_map(|rect| clamp_rect(rect, width, height))
        .collect();
    if clamped.is_empty() {
        return Vec::new();
    }
    loop {
        sort_rects(&mut clamped);
        let mut merged: Vec<DamageRect> = Vec::new();
        let mut changed = false;
        for rect in clamped {
            let mut current = rect;
            let mut i = 0;
            while i < merged.len() {
                if overlaps_or_touches(current, merged[i]) {
                    current = rect_union(current, merged.remove(i));
                    changed = true;
                    i = 0;
                } else {
                    i += 1;
                }
            }
            merged.push(current);
        }
        clamped = merged;
        if !changed {
            break;
        }
    }
    sort_rects(&mut clamped);
    clamped
}

/// Compute deterministic damage rects between two rendered node snapshots.
pub fn damage_rects(
    prev: &[RenderedNode],
    next: &[RenderedNode],
    width: u32,
    height: u32,
) -> Vec<DamageRect> {
    if prev.is_empty() && next.is_empty() {
        return Vec::new();
    }
    let prev_map: HashMap<&str, DamageRect> =
        prev.iter().map(|n| (n.uid.as_str(), n.rect)).collect();
    let next_map: HashMap<&str, DamageRect> =
        next.iter().map(|n| (n.uid.as_str(), n.rect)).collect();
    let mut raw: Vec<DamageRect> = Vec::new();
    for node in prev {
        match next_map.get(node.uid.as_str()) {
            None => raw.push(node.rect),
            Some(next_rect) if *next_rect != node.rect => {
                raw.push(rect_union(node.rect, *next_rect));
            }
            Some(_) => {}
        }
    }
    for node in next {
        if !prev_map.contains_key(node.uid.as_str()) {
            raw.push(node.rect);
        }
    }
    merge_damage_rects(&raw, width, height)
}

fn parse_u32(value: &Value, field: &str) -> Result<u32, DynamicLayoutError> {
    let n = value.as_u64().ok_or_else(|| {
        DynamicLayoutError::InvalidTree(format!("{field} must be a non-negative integer"))
    })?;
    u32::try_from(n).map_err(|_| DynamicLayoutError::InvalidTree(format!("{field} out of range")))
}

fn require_field<'a>(
    obj: &'a serde_json::Map<String, Value>,
    field: &str,
) -> Result<&'a Value, DynamicLayoutError> {
    obj.get(field)
        .ok_or_else(|| DynamicLayoutError::InvalidTree(format!("missing field {field}")))
}

fn reject_unknown_fields(
    obj: &serde_json::Map<String, Value>,
    allowed: &[&str],
    context: &str,
) -> Result<(), DynamicLayoutError> {
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(DynamicLayoutError::InvalidTree(format!(
                "unknown field {key} in {context}"
            )));
        }
    }
    Ok(())
}

fn parse_opt_string(
    obj: &serde_json::Map<String, Value>,
    field: &str,
) -> Result<Option<String>, DynamicLayoutError> {
    match obj.get(field) {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(DynamicLayoutError::InvalidTree(format!(
            "{field} must be a string"
        ))),
    }
}

fn parse_dimension(value: &Value, field: &str) -> Result<Dimension, DynamicLayoutError> {
    match value {
        Value::Number(_) => {
            let n = value.as_u64().ok_or_else(|| {
                DynamicLayoutError::InvalidTree(format!("{field} must be a non-negative integer"))
            })?;
            let n = u32::try_from(n)
                .map_err(|_| DynamicLayoutError::InvalidTree(format!("{field} out of range")))?;
            Ok(Dimension::Px(n))
        }
        Value::String(text) => {
            if text == "fill" {
                return Ok(Dimension::Fill);
            }
            if let Some(raw) = text.strip_suffix('%') {
                let percent: u16 = raw.parse().map_err(|_| {
                    DynamicLayoutError::InvalidTree(format!("{field} has invalid percent {text}"))
                })?;
                return Ok(Dimension::Percent(percent));
            }
            Err(DynamicLayoutError::InvalidTree(format!(
                "{field} must be px, percent, or fill"
            )))
        }
        _ => Err(DynamicLayoutError::InvalidTree(format!(
            "{field} must be px, percent, or fill"
        ))),
    }
}

fn parse_style(value: &Value) -> Result<DynamicStyle, DynamicLayoutError> {
    let obj = value
        .as_object()
        .ok_or_else(|| DynamicLayoutError::InvalidTree("style must be an object".into()))?;
    reject_unknown_fields(
        obj,
        &[
            "width",
            "height",
            "flexDirection",
            "flexGrow",
            "display",
            "radius",
            "padding",
            "gap",
            "fill",
            "stroke",
            "strokeWidth",
            "textColor",
            "fontSize",
            "lineHeightMilli",
            "letterSpacingMilli",
            "fontWeight",
        ],
        "style",
    )?;
    let width = parse_dimension(require_field(obj, "width")?, "width")?;
    let height = parse_dimension(require_field(obj, "height")?, "height")?;
    let flex = require_field(obj, "flexDirection")?
        .as_str()
        .ok_or_else(|| DynamicLayoutError::InvalidTree("flexDirection must be a string".into()))?;
    let flex_direction = match flex {
        "row" => FlexDirection::Row,
        "column" => FlexDirection::Column,
        other => {
            return Err(DynamicLayoutError::InvalidTree(format!(
                "unknown flexDirection {other}"
            )));
        }
    };
    let flex_grow = match obj.get("flexGrow") {
        None => 0,
        Some(v) => parse_u32(v, "flexGrow")?,
    };
    let hidden = match obj.get("display") {
        None => false,
        Some(Value::String(text)) if text == "flex" => false,
        Some(Value::String(text)) if text == "none" => true,
        Some(_) => {
            return Err(DynamicLayoutError::InvalidTree(
                "display must be flex or none".into(),
            ));
        }
    };
    let radius = match obj.get("radius") {
        None => 0,
        Some(v) => parse_u32(v, "radius")?,
    };
    let padding = parse_u32(require_field(obj, "padding")?, "padding")?;
    let gap = parse_u32(require_field(obj, "gap")?, "gap")?;
    let stroke_width = match obj.get("strokeWidth") {
        None => None,
        Some(v) => Some(parse_u32(v, "strokeWidth")?),
    };
    let font_size = match obj.get("fontSize") {
        None => None,
        Some(v) => Some(parse_u32(v, "fontSize")?),
    };
    let line_height_milli = match obj.get("lineHeightMilli") {
        None => None,
        Some(v) => Some(parse_u32(v, "lineHeightMilli")?),
    };
    let letter_spacing_milli = match obj.get("letterSpacingMilli") {
        None => None,
        Some(v) => Some(parse_i32(v, "letterSpacingMilli")?),
    };
    let font_weight = match obj.get("fontWeight") {
        None => None,
        Some(v) => Some(parse_u32(v, "fontWeight")?),
    };
    Ok(DynamicStyle {
        width,
        height,
        flex_direction,
        flex_grow,
        hidden,
        radius,
        padding,
        gap,
        fill: parse_opt_string(obj, "fill")?,
        stroke: parse_opt_string(obj, "stroke")?,
        stroke_width,
        text_color: parse_opt_string(obj, "textColor")?,
        font_size,
        line_height_milli,
        letter_spacing_milli,
        font_weight,
    })
}

fn parse_i32(value: &Value, field: &str) -> Result<i32, DynamicLayoutError> {
    let number = value
        .as_i64()
        .ok_or_else(|| DynamicLayoutError::InvalidTree(format!("{field} must be an integer")))?;
    i32::try_from(number)
        .map_err(|_| DynamicLayoutError::InvalidTree(format!("{field} out of range")))
}

fn parse_node(value: &Value) -> Result<DynamicNode, DynamicLayoutError> {
    let obj = value
        .as_object()
        .ok_or_else(|| DynamicLayoutError::InvalidTree("node must be an object".into()))?;
    reject_unknown_fields(
        obj,
        &["uid", "role", "style", "text", "tap", "input", "canvas", "pointer", "children"],
        "node",
    )?;
    let uid = require_field(obj, "uid")?
        .as_str()
        .ok_or_else(|| DynamicLayoutError::InvalidTree("uid must be a string".into()))?
        .to_string();
    let role_str = require_field(obj, "role")?
        .as_str()
        .ok_or_else(|| DynamicLayoutError::InvalidTree("role must be a string".into()))?;
    let (role, is_input) = match role_str {
        "box" => (NodeRole::Box, false),
        "text" => (NodeRole::Text, false),
        "button" => (NodeRole::Button, false),
        "input" => (NodeRole::Box, true),
        "canvas" => (NodeRole::Canvas, false),
        other => return Err(DynamicLayoutError::UnknownRole(other.to_string())),
    };
    let style = parse_style(require_field(obj, "style")?)?;
    let text = parse_opt_string(obj, "text")?;
    let tap = parse_opt_string(obj, "tap")?;
    let canvas = if role == NodeRole::Canvas {
        match obj.get("canvas") {
            Some(value) => Some(crate::canvas::parse_canvas(value)?),
            None => Some(Vec::new()),
        }
    } else {
        if obj.contains_key("canvas") {
            return Err(DynamicLayoutError::InvalidTree("canvas ops only allowed on canvas nodes".into()));
        }
        None
    };
    let input = if is_input {
        let value = obj.get("input").ok_or_else(|| {
            DynamicLayoutError::InvalidInput("input role requires input metadata".into())
        })?;
        Some(crate::dynamic_input::parse_dynamic_input(value)?)
    } else {
        if obj.contains_key("input") {
            return Err(DynamicLayoutError::InvalidInput(
                "input metadata is only allowed on input roles".into(),
            ));
        }
        None
    };
    let pointer = match obj.get("pointer") {
        Some(value) => {
            let map = value.as_object().ok_or_else(|| DynamicLayoutError::InvalidTree("pointer must be object".into()))?;
            if role != NodeRole::Canvas {
                return Err(DynamicLayoutError::InvalidTree("pointer metadata only allowed on canvas nodes".into()));
            }
            let mut out = BTreeMap::new();
            for (k, v) in map {
                let method = v.as_str().ok_or_else(|| DynamicLayoutError::InvalidTree("pointer handler must be string".into()))?;
                out.insert(k.clone(), method.to_owned());
            }
            Some(out)
        }
        None => None,
    };
    let children_value = require_field(obj, "children")?;
    let children_arr = children_value
        .as_array()
        .ok_or_else(|| DynamicLayoutError::InvalidTree("children must be an array".into()))?;
    let mut children = Vec::with_capacity(children_arr.len());
    for child in children_arr {
        children.push(parse_node(child)?);
    }
    if role == NodeRole::Canvas && (text.is_some() || input.is_some() || !children.is_empty()) {
        return Err(DynamicLayoutError::InvalidTree("canvas nodes must be childless and textless".into()));
    }
    if is_input && (text.is_some() || tap.is_some() || !children.is_empty()) {
        return Err(DynamicLayoutError::InvalidInput(
            "input nodes must be childless without text or tap".into(),
        ));
    }
    Ok(DynamicNode {
        uid,
        role,
        style,
        text,
        tap,
        input,
        canvas,
        pointer,
        children,
    })
}

/// Parse and validate a Task 1 normalized dynamic tree JSON document.
pub fn parse_dynamic_tree(json: &str) -> Result<DynamicNode, DynamicLayoutError> {
    let value: Value = serde_json::from_str(json)
        .map_err(|e| DynamicLayoutError::InvalidTree(format!("json parse failed: {e}")))?;
    let node = parse_node(&value)?;
    let mut seen = HashSet::new();
    validate_node(&node, &mut seen)?;
    Ok(node)
}
