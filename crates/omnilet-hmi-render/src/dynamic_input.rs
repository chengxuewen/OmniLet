//! Track H D7: dynamic input metadata, parsing, rendering, and local damage.
use crate::dynamic::{
    DEFAULT_FONT_SIZE, DEFAULT_TEXT_COLOR, DynamicLayoutError, DynamicNode, RenderedNode,
    hex_color, merge_damage_rects, push_op,
};
use crate::font::{FontRegistry, shape_text};
use omnilet_displaylist::{Color, DEFAULT_FONT_ID, NodeRole, Op, Rect};
use omnilet_render::DamageRect;
use serde_json::Value;
const MAX_INPUT_VALUE_BYTES: usize = 1024;
const MAX_PREEDIT_BYTES: usize = 256;
const PLACEHOLDER_COLOR: Color = Color {
    r: 0x88,
    g: 0x88,
    b: 0x88,
    a: 255,
};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicInput {
    pub value: String,
    pub placeholder: Option<String>,
    pub input: String,
    pub confirm: Option<String>,
    pub focus: Option<String>,
    pub blur: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputRenderState {
    pub focused_uid: Option<String>,
    pub cursor: usize,
    pub preedit: Option<String>,
}
fn is_bare_handler(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_' || first == '$') {
        return false;
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$')
}
fn valid_value(value: &str) -> bool {
    value.len() <= MAX_INPUT_VALUE_BYTES && !value.contains('\0')
}
fn valid_placeholder(value: &str) -> bool {
    !value.is_empty() && value.len() <= MAX_INPUT_VALUE_BYTES && !value.contains('\0')
}
fn validate_optional_handler(
    field: &str,
    value: Option<&String>,
) -> Result<(), DynamicLayoutError> {
    if let Some(name) = value
        && !is_bare_handler(name)
    {
        return Err(DynamicLayoutError::InvalidInput(format!(
            "invalid {field} handler '{name}'"
        )));
    }
    Ok(())
}
fn validate_input_fields(input: &DynamicInput) -> Result<(), DynamicLayoutError> {
    if !valid_value(&input.value) {
        return Err(DynamicLayoutError::InvalidInput(
            "value must be 0..=1024 UTF-8 bytes without NUL".into(),
        ));
    }
    if let Some(placeholder) = &input.placeholder
        && !valid_placeholder(placeholder)
    {
        return Err(DynamicLayoutError::InvalidInput(
            "placeholder must be 1..=1024 UTF-8 bytes without NUL".into(),
        ));
    }
    if !is_bare_handler(&input.input) {
        return Err(DynamicLayoutError::InvalidInput(format!(
            "invalid input handler '{}'",
            input.input
        )));
    }
    validate_optional_handler("confirm", input.confirm.as_ref())?;
    validate_optional_handler("focus", input.focus.as_ref())?;
    validate_optional_handler("blur", input.blur.as_ref())?;
    Ok(())
}
pub(crate) fn parse_dynamic_input(value: &Value) -> Result<DynamicInput, DynamicLayoutError> {
    let obj = value
        .as_object()
        .ok_or_else(|| DynamicLayoutError::InvalidInput("input must be an object".into()))?;
    for key in obj.keys() {
        if !["value", "placeholder", "input", "confirm", "focus", "blur"].contains(&key.as_str()) {
            return Err(DynamicLayoutError::InvalidInput(format!(
                "unknown field {key} in input"
            )));
        }
    }
    let required_string = |field: &str| -> Result<String, DynamicLayoutError> {
        match obj.get(field) {
            Some(Value::String(text)) => Ok(text.clone()),
            None => Err(DynamicLayoutError::InvalidInput(format!(
                "missing field {field} in input"
            ))),
            Some(_) => Err(DynamicLayoutError::InvalidInput(format!(
                "input field {field} must be a string"
            ))),
        }
    };
    let optional_string = |field: &str| -> Result<Option<String>, DynamicLayoutError> {
        match obj.get(field) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err(DynamicLayoutError::InvalidInput(format!(
                "input field {field} must be a string"
            ))),
        }
    };
    let input = DynamicInput {
        value: required_string("value")?,
        placeholder: optional_string("placeholder")?,
        input: required_string("input")?,
        confirm: optional_string("confirm")?,
        focus: optional_string("focus")?,
        blur: optional_string("blur")?,
    };
    validate_input_fields(&input)?;
    Ok(input)
}
pub(crate) fn validate_node_input(node: &DynamicNode) -> Result<(), DynamicLayoutError> {
    let Some(input) = &node.input else {
        return Ok(());
    };
    if node.role != NodeRole::Box
        || node.text.is_some()
        || node.tap.is_some()
        || !node.children.is_empty()
    {
        return Err(DynamicLayoutError::InvalidInput(
            "input nodes must be childless box leaves without text or tap".into(),
        ));
    }
    validate_input_fields(input)?;
    let pad = node.style.padding;
    if node.style.width <= 2 * pad || node.style.height <= 2 * pad {
        return Err(DynamicLayoutError::InvalidInput(
            "input padding leaves non-positive inner area".into(),
        ));
    }
    Ok(())
}
fn find_node<'a>(node: &'a DynamicNode, uid: &str) -> Option<&'a DynamicNode> {
    if node.uid == uid {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_node(child, uid))
}
pub(crate) fn validate_input_state(
    root: &DynamicNode,
    state: Option<&InputRenderState>,
    fonts: Option<&FontRegistry>,
) -> Result<(), DynamicLayoutError> {
    let Some(state) = state else {
        return Ok(());
    };
    if let Some(preedit) = &state.preedit
        && (preedit.len() > MAX_PREEDIT_BYTES || preedit.contains('\0'))
    {
        return Err(DynamicLayoutError::InvalidInput(
            "preedit must be 0..=256 UTF-8 bytes without NUL".into(),
        ));
    }
    match &state.focused_uid {
        Some(uid) => {
            let node = find_node(root, uid).ok_or_else(|| {
                DynamicLayoutError::InvalidInput(format!("focused input {uid} not found"))
            })?;
            let input = node.input.as_ref().ok_or_else(|| {
                DynamicLayoutError::InvalidInput(format!("focused node {uid} is not an input"))
            })?;
            if state.cursor > input.value.len() || !input.value.is_char_boundary(state.cursor) {
                return Err(DynamicLayoutError::InvalidInput(
                    "cursor is not on a UTF-8 character boundary".into(),
                ));
            }
            let fonts = fonts.ok_or_else(|| {
                DynamicLayoutError::InvalidInput(
                    "focused input layout requires a font registry".into(),
                )
            })?;
            if !fonts.contains(DEFAULT_FONT_ID) {
                return Err(DynamicLayoutError::InvalidInput(
                    "default font unavailable for focused input".into(),
                ));
            }
        }
        None => {
            if state.preedit.as_deref().is_some_and(|p| !p.is_empty()) {
                return Err(DynamicLayoutError::InvalidInput(
                    "preedit requires a focused input".into(),
                ));
            }
        }
    }
    Ok(())
}
fn measure_width(
    fonts: &FontRegistry,
    text: &str,
    font_size: f32,
) -> Result<f32, DynamicLayoutError> {
    if text.is_empty() {
        return Ok(0.0);
    }
    let shaped =
        shape_text(fonts, DEFAULT_FONT_ID, text, font_size, f32::INFINITY).map_err(|err| {
            DynamicLayoutError::InvalidInput(format!("input text shaping failed: {err:?}"))
        })?;
    if !shaped.width.is_finite() || shaped.width < 0.0 {
        return Err(DynamicLayoutError::InvalidInput(
            "input text width must be finite and non-negative".into(),
        ));
    }
    Ok(shaped.width)
}
fn push_text(
    ops: &mut Vec<Op>,
    rect: Rect,
    color: Color,
    font_size: f32,
    text: &str,
) -> Result<(), DynamicLayoutError> {
    if text.is_empty() {
        return Ok(());
    }
    push_op(
        ops,
        Op::DrawTextV3 {
            rect,
            color,
            font_size,
            font: DEFAULT_FONT_ID.to_string(),
            text: text.to_string(),
        },
    )
}
pub(crate) fn emit_input_content(
    node: &DynamicNode,
    input: &DynamicInput,
    rect: Rect,
    state: Option<&InputRenderState>,
    fonts: Option<&FontRegistry>,
    ops: &mut Vec<Op>,
) -> Result<(), DynamicLayoutError> {
    let pad = node.style.padding as f32;
    let inner = Rect {
        x: rect.x + pad,
        y: rect.y + pad,
        width: rect.width - 2.0 * pad,
        height: rect.height - 2.0 * pad,
    };
    let value_color = hex_color(
        node.style
            .text_color
            .as_deref()
            .unwrap_or(DEFAULT_TEXT_COLOR),
    );
    let font_size = node.style.font_size.unwrap_or(DEFAULT_FONT_SIZE) as f32;
    let focused = state.filter(|s| s.focused_uid.as_deref() == Some(node.uid.as_str()));
    let preedit = focused
        .and_then(|s| s.preedit.as_deref())
        .filter(|p| !p.is_empty());
    push_op(ops, Op::PushClip { rect: inner })?;
    if input.value.is_empty()
        && preedit.is_none()
        && let Some(placeholder) = &input.placeholder
    {
        push_text(ops, inner, PLACEHOLDER_COLOR, font_size, placeholder)?;
    }
    if let Some(st) = focused {
        let fonts = fonts.ok_or_else(|| {
            DynamicLayoutError::InvalidInput("focused input layout requires fonts".into())
        })?;
        let prefix = &input.value[..st.cursor];
        let suffix = &input.value[st.cursor..];
        // Caret/preedit measurement uses prefix-segment shaping with the default font;
        // complex ligature/bidi caret accuracy is an explicit D7 non-goal.
        let prefix_width = measure_width(fonts, prefix, font_size)?;
        let preedit_width = match preedit {
            Some(text) => measure_width(fonts, text, font_size)?,
            None => 0.0,
        };
        push_text(
            ops,
            Rect {
                x: inner.x,
                y: inner.y,
                width: inner.width,
                height: inner.height,
            },
            value_color,
            font_size,
            prefix,
        )?;
        if let Some(text) = preedit {
            push_text(
                ops,
                Rect {
                    x: inner.x + prefix_width,
                    y: inner.y,
                    width: (inner.width - prefix_width).max(0.0),
                    height: inner.height,
                },
                value_color,
                font_size,
                text,
            )?;
        }
        let suffix_x = inner.x + prefix_width + preedit_width;
        push_text(
            ops,
            Rect {
                x: suffix_x,
                y: inner.y,
                width: (inner.width - prefix_width - preedit_width).max(0.0),
                height: inner.height,
            },
            value_color,
            font_size,
            suffix,
        )?;
        if preedit.is_some() {
            push_op(
                ops,
                Op::FillRect {
                    rect: Rect {
                        x: inner.x + prefix_width,
                        y: inner.y + inner.height - 1.0,
                        width: preedit_width,
                        height: 1.0,
                    },
                    color: value_color,
                },
            )?;
        }
        push_op(
            ops,
            Op::FillRect {
                rect: Rect {
                    x: suffix_x,
                    y: inner.y,
                    width: 1.0,
                    height: inner.height,
                },
                color: value_color,
            },
        )?;
    } else if !input.value.is_empty() {
        push_text(ops, inner, value_color, font_size, &input.value)?;
    }
    push_op(ops, Op::PopClip)?;
    Ok(())
}
pub fn input_damage_rects(
    prev_state: Option<&InputRenderState>,
    next_state: Option<&InputRenderState>,
    prev_nodes: &[RenderedNode],
    next_nodes: &[RenderedNode],
    width: u32,
    height: u32,
) -> Vec<DamageRect> {
    if prev_state == next_state {
        return Vec::new();
    }
    let mut raw = Vec::new();
    if let Some(uid) = prev_state.and_then(|state| state.focused_uid.as_deref())
        && let Some(node) = prev_nodes.iter().find(|node| node.uid == uid)
    {
        raw.push(node.rect);
    }
    if let Some(uid) = next_state.and_then(|state| state.focused_uid.as_deref())
        && let Some(node) = next_nodes.iter().find(|node| node.uid == uid)
    {
        raw.push(node.rect);
    }
    merge_damage_rects(&raw, width, height)
}
