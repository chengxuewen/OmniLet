//! Track H D5: dynamic tree layout to DisplayList v3, hit regions, and damage rects.

use std::collections::{HashMap, HashSet};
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
use crate::font::FontRegistry;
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicStyle {
    pub width: u32,
    pub height: u32,
    pub flex_direction: FlexDirection,
    pub padding: u32,
    pub gap: u32,
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<u32>,
    pub text_color: Option<String>,
    pub font_size: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicNode {
    pub uid: String,
    pub role: NodeRole,
    pub style: DynamicStyle,
    pub text: Option<String>,
    pub tap: Option<String>,
    pub input: Option<DynamicInput>,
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
    if style.width == 0 || style.height == 0 {
        return Err(DynamicLayoutError::InvalidStyle(format!(
            "zero size for uid {}",
            node.uid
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
            if width == 0 || width > style.width.min(style.height) {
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

fn emit_node(
    node: &DynamicNode,
    x: i32,
    y: i32,
    emitter: &mut Emitter<'_>,
) -> Result<(), DynamicLayoutError> {
    let style = &node.style;
    let rect = Rect {
        x: x as f32,
        y: y as f32,
        width: style.width as f32,
        height: style.height as f32,
    };
    let id =
        u32::try_from(emitter.nodes.len() + 1).map_err(|_| DynamicLayoutError::LayoutOverflow)?;
    emitter.nodes.push(RenderedNode {
        uid: node.uid.clone(),
        rect: DamageRect {
            x,
            y,
            width: style.width,
            height: style.height,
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
    if let Some(fill) = &style.fill {
        push_op(
            &mut emitter.ops,
            Op::FillRect {
                rect,
                color: hex_color(fill),
            },
        )?;
    }
    if let (Some(stroke), Some(width)) = (&style.stroke, style.stroke_width) {
        push_op(
            &mut emitter.ops,
            Op::StrokeRect {
                rect,
                color: hex_color(stroke),
                width: width as f32,
            },
        )?;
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
        if !emitter.fonts.contains(DEFAULT_FONT_ID) {
            return Err(DynamicLayoutError::InvalidStyle(
                "default font unavailable".into(),
            ));
        }
        let pad = style.padding as f32;
        let text_rect = Rect {
            x: rect.x + pad,
            y: rect.y + pad,
            width: (rect.width - 2.0 * pad).max(0.0),
            height: (rect.height - 2.0 * pad).max(0.0),
        };
        push_op(
            &mut emitter.ops,
            Op::DrawTextV3 {
                rect: text_rect,
                color: hex_color(color),
                font_size: style.font_size.unwrap_or(DEFAULT_FONT_SIZE) as f32,
                font: DEFAULT_FONT_ID.to_string(),
                text: text.clone(),
            },
        )?;
    }
    let pad = i64::from(style.padding);
    let gap = i64::from(style.gap);
    let dir_row = matches!(style.flex_direction, FlexDirection::Row);
    let content_main = if dir_row {
        i64::from(style.width) - 2 * pad
    } else {
        i64::from(style.height) - 2 * pad
    };
    if content_main < 0 {
        return Err(DynamicLayoutError::LayoutOverflow);
    }
    let mut total_main: i64 = 0;
    for (idx, child) in node.children.iter().enumerate() {
        total_main += if dir_row {
            i64::from(child.style.width)
        } else {
            i64::from(child.style.height)
        };
        if idx + 1 < node.children.len() {
            total_main += gap;
        }
    }
    if total_main > content_main {
        return Err(DynamicLayoutError::LayoutOverflow);
    }
    let mut offset = pad;
    for child in &node.children {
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
        emit_node(child, cx, cy, emitter)?;
        offset += i64::from(if dir_row {
            child.style.width
        } else {
            child.style.height
        }) + gap;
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
    emit_node(root, 0, 0, &mut emitter)?;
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
            "padding",
            "gap",
            "fill",
            "stroke",
            "strokeWidth",
            "textColor",
            "fontSize",
        ],
        "style",
    )?;
    let width = parse_u32(require_field(obj, "width")?, "width")?;
    let height = parse_u32(require_field(obj, "height")?, "height")?;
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
    Ok(DynamicStyle {
        width,
        height,
        flex_direction,
        padding,
        gap,
        fill: parse_opt_string(obj, "fill")?,
        stroke: parse_opt_string(obj, "stroke")?,
        stroke_width,
        text_color: parse_opt_string(obj, "textColor")?,
        font_size,
    })
}

fn parse_node(value: &Value) -> Result<DynamicNode, DynamicLayoutError> {
    let obj = value
        .as_object()
        .ok_or_else(|| DynamicLayoutError::InvalidTree("node must be an object".into()))?;
    reject_unknown_fields(
        obj,
        &["uid", "role", "style", "text", "tap", "input", "children"],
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
        other => return Err(DynamicLayoutError::UnknownRole(other.to_string())),
    };
    let style = parse_style(require_field(obj, "style")?)?;
    let text = parse_opt_string(obj, "text")?;
    let tap = parse_opt_string(obj, "tap")?;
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
    let children_value = require_field(obj, "children")?;
    let children_arr = children_value
        .as_array()
        .ok_or_else(|| DynamicLayoutError::InvalidTree("children must be an array".into()))?;
    let mut children = Vec::with_capacity(children_arr.len());
    for child in children_arr {
        children.push(parse_node(child)?);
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
