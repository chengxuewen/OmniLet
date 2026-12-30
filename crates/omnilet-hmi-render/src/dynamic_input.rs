//! Track H D7: dynamic input metadata, parsing, rendering, and local damage.
use crate::dynamic::{
    DEFAULT_FONT_SIZE, DEFAULT_TEXT_COLOR, DynamicFrame, DynamicLayoutError, DynamicNode,
    RenderedNode, hex_color, merge_damage_rects, push_op,
};
use crate::font::{BOLD_FONT_ID, FontRegistry, shape_text_with_metrics};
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
const SELECTION_BACKGROUND: Color = Color {
    r: 0xB3,
    g: 0xD4,
    b: 0xFF,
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
    pub selection: Option<(usize, usize)>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InputCaretRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputCaretPixels {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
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
    if let (crate::dynamic::Dimension::Px(width), crate::dynamic::Dimension::Px(height)) =
        (node.style.width, node.style.height)
        && (width <= 2 * pad || height <= 2 * pad)
    {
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
            if let Some((start, end)) = state.selection
                && (start >= end
                    || end > input.value.len()
                    || !input.value.is_char_boundary(start)
                    || !input.value.is_char_boundary(end))
            {
                return Err(DynamicLayoutError::InvalidInput(
                    "selection must be normalized UTF-8 boundaries within input".into(),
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
            if state.selection.is_some() {
                return Err(DynamicLayoutError::InvalidInput(
                    "selection requires a focused input".into(),
                ));
            }
        }
    }
    Ok(())
}
fn measure_width(
    fonts: &FontRegistry,
    font: &str,
    text: &str,
    font_size: f32,
    letter_spacing: f32,
) -> Result<f32, DynamicLayoutError> {
    if text.is_empty() {
        return Ok(0.0);
    }
    let shaped = shape_text_with_metrics(
        fonts,
        font,
        text,
        font_size,
        f32::INFINITY,
        font_size * 1.2,
        letter_spacing,
    )
    .map_err(|err| {
        DynamicLayoutError::InvalidInput(format!("input text shaping failed: {err:?}"))
    })?;
    if !shaped.width.is_finite() || shaped.width < 0.0 {
        return Err(DynamicLayoutError::InvalidInput(
            "input text width must be finite and non-negative".into(),
        ));
    }
    Ok(shaped.width)
}
#[allow(clippy::too_many_arguments)]
fn push_text(
    ops: &mut Vec<Op>,
    rect: Rect,
    color: Color,
    font_size: f32,
    font: &str,
    text: &str,
    use_v4: bool,
    line_height_milli: u32,
    letter_spacing_milli: i32,
) -> Result<(), DynamicLayoutError> {
    if text.is_empty() {
        return Ok(());
    }
    let op = if use_v4 {
        Op::DrawTextV4 {
            rect,
            color,
            font_size,
            font: font.to_string(),
            line_height_milli,
            letter_spacing_milli,
            text: text.to_string(),
        }
    } else {
        Op::DrawTextV3 {
            rect,
            color,
            font_size,
            font: font.to_string(),
            text: text.to_string(),
        }
    };
    push_op(ops, op)
}
fn input_inner_rect(node: &DynamicNode, rect: Rect) -> Rect {
    let pad = node.style.padding as f32;
    Rect {
        x: rect.x + pad,
        y: rect.y + pad,
        width: rect.width - 2.0 * pad,
        height: rect.height - 2.0 * pad,
    }
}
struct CaretMetrics {
    caret: InputCaretRect,
    prefix_width: f32,
    preedit_width: f32,
}
struct TextMeasure<'a> {
    fonts: &'a FontRegistry,
    font: &'a str,
    font_size: f32,
    letter_spacing: f32,
}
fn caret_metrics(
    input: &DynamicInput,
    inner: Rect,
    state: &InputRenderState,
    preedit: Option<&str>,
    measure: &TextMeasure<'_>,
) -> Result<CaretMetrics, DynamicLayoutError> {
    let prefix = &input.value[..state.cursor];
    // Caret/preedit measurement uses prefix-segment shaping with the active font;
    // complex ligature/bidi caret accuracy is an explicit D7 non-goal.
    let prefix_width = measure_width(
        measure.fonts,
        measure.font,
        prefix,
        measure.font_size,
        measure.letter_spacing,
    )?;
    let preedit_width = match preedit {
        Some(text) => measure_width(
            measure.fonts,
            measure.font,
            text,
            measure.font_size,
            measure.letter_spacing,
        )?,
        None => 0.0,
    };
    Ok(CaretMetrics {
        caret: InputCaretRect {
            x: inner.x + prefix_width + preedit_width,
            y: inner.y,
            width: 1.0,
            height: inner.height,
        },
        prefix_width,
        preedit_width,
    })
}
type FocusedInputLayout<'a> = (&'a DynamicInput, Rect, f32, f32, &'static str);
fn focused_input_layout<'a>(
    tree: &'a DynamicNode,
    frame: &DynamicFrame,
    state: &InputRenderState,
    fonts: &FontRegistry,
) -> Result<Option<FocusedInputLayout<'a>>, DynamicLayoutError> {
    validate_input_state(tree, Some(state), Some(fonts))?;
    let Some(uid) = state.focused_uid.as_deref() else {
        return Ok(None);
    };
    let node = find_node(tree, uid).ok_or_else(|| {
        DynamicLayoutError::InvalidInput(format!("focused input {uid} not found"))
    })?;
    let input = node.input.as_ref().ok_or_else(|| {
        DynamicLayoutError::InvalidInput(format!("focused node {uid} is not an input"))
    })?;
    let rendered = frame
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .ok_or_else(|| {
            DynamicLayoutError::InvalidInput(format!("focused input {uid} missing from frame"))
        })?;
    let rect = Rect {
        x: rendered.rect.x as f32,
        y: rendered.rect.y as f32,
        width: rendered.rect.width as f32,
        height: rendered.rect.height as f32,
    };
    let inner = input_inner_rect(node, rect);
    if !inner.width.is_finite()
        || inner.width <= 0.0
        || !inner.height.is_finite()
        || inner.height <= 0.0
    {
        return Err(DynamicLayoutError::InvalidInput(
            "focused input inner area must be finite and positive".into(),
        ));
    }
    let font_size = node.style.font_size.unwrap_or(DEFAULT_FONT_SIZE) as f32;
    let letter_spacing = node.style.letter_spacing_milli.unwrap_or(0) as f32 / 1000.0;
    let font = if node.style.font_weight == Some(700) { BOLD_FONT_ID } else { DEFAULT_FONT_ID };
    Ok(Some((input, inner, font_size, letter_spacing, font)))
}
pub fn input_caret_rect(
    tree: &DynamicNode,
    frame: &DynamicFrame,
    state: &InputRenderState,
    fonts: &FontRegistry,
) -> Result<Option<InputCaretRect>, DynamicLayoutError> {
    let Some((input, inner, font_size, letter_spacing, font)) =
        focused_input_layout(tree, frame, state, fonts)?
    else {
        return Ok(None);
    };
    let preedit = state.preedit.as_deref().filter(|p| !p.is_empty());
    let measure = TextMeasure {
        fonts,
        font,
        font_size,
        letter_spacing,
    };
    let metrics = caret_metrics(input, inner, state, preedit, &measure)?;
    Ok(Some(metrics.caret))
}
pub fn input_offset_at_x(
    tree: &DynamicNode,
    frame: &DynamicFrame,
    state: &InputRenderState,
    fonts: &FontRegistry,
    x: f32,
) -> Result<Option<usize>, DynamicLayoutError> {
    let Some((input, inner, font_size, letter_spacing, font)) =
        focused_input_layout(tree, frame, state, fonts)?
    else {
        return Ok(None);
    };
    if !x.is_finite() {
        return Err(DynamicLayoutError::InvalidInput(
            "pointer x must be finite".into(),
        ));
    }
    let rel = x.clamp(inner.x, inner.x + inner.width) - inner.x;
    let value = &input.value;
    if value.is_empty() {
        return Ok(Some(0));
    }
    let mut prev_offset = 0usize;
    let mut prev_width = 0.0f32;
    for (idx, ch) in value.char_indices() {
        let next_offset = idx + ch.len_utf8();
        let next_width = measure_width(fonts, font, &value[..next_offset], font_size, letter_spacing)?;
        if rel <= next_width {
            let d_prev = rel - prev_width;
            let d_next = next_width - rel;
            let chosen = if d_prev <= d_next + 1e-6 {
                prev_offset
            } else {
                next_offset
            };
            return Ok(Some(chosen));
        }
        prev_offset = next_offset;
        prev_width = next_width;
    }
    Ok(Some(value.len()))
}
pub fn input_caret_pixels(caret: InputCaretRect) -> Result<InputCaretPixels, DynamicLayoutError> {
    let x = round_caret_value(caret.x, "x", false)?;
    let y = round_caret_value(caret.y, "y", false)?;
    let width = round_caret_value(caret.width, "width", true)?;
    let height = round_caret_value(caret.height, "height", true)?;
    if x.checked_add(width).is_none() || y.checked_add(height).is_none() {
        return Err(DynamicLayoutError::InvalidInput(
            "caret pixel rectangle overflows u32".into(),
        ));
    }
    Ok(InputCaretPixels {
        x,
        y,
        width,
        height,
    })
}
fn round_caret_value(value: f32, name: &str, positive: bool) -> Result<u32, DynamicLayoutError> {
    if !value.is_finite() {
        return Err(DynamicLayoutError::InvalidInput(format!(
            "caret {name} must be finite"
        )));
    }
    if positive && value <= 0.0 {
        return Err(DynamicLayoutError::InvalidInput(format!(
            "caret {name} must be positive"
        )));
    }
    if !positive && value < 0.0 {
        return Err(DynamicLayoutError::InvalidInput(format!(
            "caret {name} must be non-negative"
        )));
    }
    let rounded = f64::from(value).round();
    if rounded < 0.0 || rounded > f64::from(u32::MAX) {
        return Err(DynamicLayoutError::InvalidInput(format!(
            "caret {name} overflows u32"
        )));
    }
    let result = rounded as u32;
    if positive && result == 0 {
        return Err(DynamicLayoutError::InvalidInput(format!(
            "caret {name} rounds to zero"
        )));
    }
    Ok(result)
}
pub(crate) fn emit_input_content(
    node: &DynamicNode,
    input: &DynamicInput,
    rect: Rect,
    state: Option<&InputRenderState>,
    fonts: Option<&FontRegistry>,
    ops: &mut Vec<Op>,
) -> Result<(), DynamicLayoutError> {
    let inner = input_inner_rect(node, rect);
    let value_color = hex_color(
        node.style
            .text_color
            .as_deref()
            .unwrap_or(DEFAULT_TEXT_COLOR),
    );
    let font_size = node.style.font_size.unwrap_or(DEFAULT_FONT_SIZE) as f32;
    let use_v4 = node.style.line_height_milli.is_some()
        || node.style.letter_spacing_milli.is_some()
        || node.style.font_weight.is_some();
    let line_height_milli = node
        .style
        .line_height_milli
        .unwrap_or_else(|| (font_size * 1200.0).round() as u32);
    let letter_spacing_milli = node.style.letter_spacing_milli.unwrap_or(0);
    let letter_spacing = letter_spacing_milli as f32 / 1000.0;
    let font_id = if node.style.font_weight == Some(700) { BOLD_FONT_ID } else { DEFAULT_FONT_ID };
    let focused = state.filter(|s| s.focused_uid.as_deref() == Some(node.uid.as_str()));
    let preedit = focused
        .and_then(|s| s.preedit.as_deref())
        .filter(|p| !p.is_empty());
    push_op(ops, Op::PushClip { rect: inner })?;
    if input.value.is_empty()
        && preedit.is_none()
        && let Some(placeholder) = &input.placeholder
    {
        push_text(
            ops,
            inner,
            PLACEHOLDER_COLOR,
            font_size,
            font_id,
            placeholder,
            use_v4,
            line_height_milli,
            letter_spacing_milli,
        )?;
    }
    if let Some(st) = focused {
        let fonts = fonts.ok_or_else(|| {
            DynamicLayoutError::InvalidInput("focused input layout requires fonts".into())
        })?;
        let prefix = &input.value[..st.cursor];
        let suffix = &input.value[st.cursor..];
        let measure = TextMeasure {
            fonts,
            font: font_id,
            font_size,
            letter_spacing,
        };
        let metrics = caret_metrics(input, inner, st, preedit, &measure)?;
        let prefix_width = metrics.prefix_width;
        let preedit_width = metrics.preedit_width;
        if let Some((start, end)) = st.selection {
            let x =
                inner.x + measure_width(fonts, font_id, &input.value[..start], font_size, letter_spacing)?;
            let width =
                measure_width(fonts, font_id, &input.value[start..end], font_size, letter_spacing)?;
            push_op(
                ops,
                Op::FillRect {
                    rect: Rect {
                        x,
                        y: inner.y,
                        width,
                        height: inner.height,
                    },
                    color: SELECTION_BACKGROUND,
                },
            )?;
        }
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
            font_id,
            prefix,
            use_v4,
            line_height_milli,
            letter_spacing_milli,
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
                font_id,
                text,
                use_v4,
                line_height_milli,
                letter_spacing_milli,
            )?;
        }
        let suffix_x = metrics.caret.x;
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
            font_id,
            suffix,
            use_v4,
            line_height_milli,
            letter_spacing_milli,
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
                    x: metrics.caret.x,
                    y: metrics.caret.y,
                    width: metrics.caret.width,
                    height: metrics.caret.height,
                },
                color: value_color,
            },
        )?;
    } else if !input.value.is_empty() {
        push_text(
            ops,
            inner,
            value_color,
            font_size,
            font_id,
            &input.value,
            use_v4,
            line_height_milli,
            letter_spacing_milli,
        )?;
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
