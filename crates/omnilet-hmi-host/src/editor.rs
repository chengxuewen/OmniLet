//! Track H D7: logical focus and single-line input editor state machine.
use omnilet_hmi_render::dynamic::DynamicNode;
use crate::ime::{IME_MAX_BYTES, ImeComposition, ImeError, ImeState};
use crate::runtime::DynamicError;
const MAX_VALUE_BYTES: usize = 1024;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditKey {
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    Enter,
    Escape,
    Tab,
    BackTab,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEventType {
    Input,
    Confirm,
    Focus,
    Blur,
}
impl InputEventType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Confirm => "confirm",
            Self::Focus => "focus",
            Self::Blur => "blur",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputEvent {
    pub event_type: InputEventType,
    pub value: String,
}
impl InputEvent {
    pub fn to_json(&self) -> String {
        let value = match serde_json::to_string(&self.value) {
            Ok(encoded) => encoded,
            Err(_) => "\"\"".to_string(),
        };
        format!("{{\"type\":\"{}\",\"value\":{}}}", self.event_type.as_str(), value)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorCall {
    pub uid: String,
    pub method: String,
    pub event: InputEvent,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EditorTransition {
    pub calls: Vec<EditorCall>,
    pub focus_changed: bool,
    pub value_changed: bool,
}
#[derive(Debug, Clone)]
pub struct InputEditor {
    focused_uid: Option<String>,
    value: String,
    cursor: usize,
    ime: ImeState,
}
impl Default for InputEditor {
    fn default() -> Self {
        Self::new()
    }
}
fn find_node<'a>(node: &'a DynamicNode, uid: &str) -> Option<&'a DynamicNode> {
    if node.uid == uid {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_node(child, uid))
}
fn collect_input_uids<'a>(node: &'a DynamicNode, out: &mut Vec<&'a str>) {
    if node.input.is_some() {
        out.push(node.uid.as_str());
    }
    for child in &node.children {
        collect_input_uids(child, out);
    }
}
fn make_call(
    uid: &str,
    method: &str,
    event_type: InputEventType,
    value: &str,
) -> EditorCall {
    EditorCall {
        uid: uid.to_string(),
        method: method.to_string(),
        event: InputEvent { event_type, value: value.to_string() },
    }
}
impl InputEditor {
    pub fn new() -> Self {
        Self {
            focused_uid: None,
            value: String::new(),
            cursor: 0,
            ime: ImeState::new(),
        }
    }
    pub fn focused_uid(&self) -> Option<&str> {
        self.focused_uid.as_deref()
    }
    pub fn value(&self) -> &str {
        &self.value
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn preedit(&self) -> Option<&ImeComposition> {
        self.ime.composition()
    }
    fn clear_focus(&mut self) {
        self.focused_uid = None;
        self.value.clear();
        self.cursor = 0;
        self.ime.cancel();
    }
    fn require_focused_input<'a>(
        &self,
        tree: &'a DynamicNode,
    ) -> Result<Option<&'a DynamicNode>, DynamicError> {
        let Some(uid) = self.focused_uid.as_deref() else {
            return Ok(None);
        };
        match find_node(tree, uid) {
            Some(node) if node.input.is_some() => Ok(Some(node)),
            _ => Err(DynamicError::Input(format!("focused input {uid} not found"))),
        }
    }
    fn focus_internal(
        &mut self,
        tree: &DynamicNode,
        uid: &str,
    ) -> Result<EditorTransition, DynamicError> {
        let target = find_node(tree, uid)
            .filter(|node| node.input.is_some())
            .ok_or_else(|| DynamicError::InvalidTarget(format!("input uid {uid}")))?;
        if self.focused_uid.as_deref() == Some(uid) {
            return Ok(EditorTransition::default());
        }
        let Some(target_input) = target.input.as_ref() else {
            return Err(DynamicError::InvalidTarget(format!("input uid {uid}")));
        };
        let mut calls = Vec::new();
        if let Some(old_uid) = self.focused_uid.clone()
            && let Some(old_node) = find_node(tree, &old_uid)
            && let Some(old_input) = old_node.input.as_ref()
            && let Some(method) = old_input.blur.as_deref()
        {
            calls.push(make_call(&old_uid, method, InputEventType::Blur, &self.value));
        }
        let new_value = target_input.value.clone();
        if let Some(method) = target_input.focus.as_deref() {
            calls.push(make_call(uid, method, InputEventType::Focus, &new_value));
        }
        let value_changed = self.value != new_value;
        self.focused_uid = Some(uid.to_string());
        self.value = new_value;
        self.cursor = self.value.len();
        self.ime.cancel();
        Ok(EditorTransition { calls, focus_changed: true, value_changed })
    }
    pub fn focus_uid(
        &mut self,
        tree: &DynamicNode,
        uid: &str,
    ) -> Result<EditorTransition, DynamicError> {
        self.focus_internal(tree, uid)
    }
    pub fn blur(&mut self, tree: &DynamicNode) -> EditorTransition {
        let Some(uid) = self.focused_uid.clone() else {
            return EditorTransition::default();
        };
        let mut calls = Vec::new();
        if let Some(node) = find_node(tree, &uid)
            && let Some(input) = node.input.as_ref()
            && let Some(method) = input.blur.as_deref()
        {
            calls.push(make_call(&uid, method, InputEventType::Blur, &self.value));
        }
        let value_changed = !self.value.is_empty();
        self.clear_focus();
        EditorTransition { calls, focus_changed: true, value_changed }
    }
    pub fn focus_next(&mut self, tree: &DynamicNode, backward: bool) -> EditorTransition {
        let mut uids = Vec::new();
        collect_input_uids(tree, &mut uids);
        if uids.is_empty() {
            return EditorTransition::default();
        }
        let target = if let Some(current) = self.focused_uid.as_deref() {
            if let Some(index) = uids.iter().position(|uid| *uid == current) {
                if backward {
                    uids[(index + uids.len() - 1) % uids.len()]
                } else {
                    uids[(index + 1) % uids.len()]
                }
            } else if backward {
                uids[uids.len() - 1]
            } else {
                uids[0]
            }
        } else if backward {
            uids[uids.len() - 1]
        } else {
            uids[0]
        };
        self.focus_internal(tree, target).unwrap_or_default()
    }
    fn input_transition(&self, uid: &str, method: &str) -> EditorTransition {
        EditorTransition {
            calls: vec![make_call(uid, method, InputEventType::Input, &self.value)],
            focus_changed: false,
            value_changed: true,
        }
    }
    fn insert_at_cursor(
        &mut self,
        method: &str,
        text: &str,
    ) -> Result<EditorTransition, DynamicError> {
        if text.is_empty() {
            return Ok(EditorTransition::default());
        }
        if text.contains('\0') {
            return Err(DynamicError::Input("input text must not contain NUL".into()));
        }
        if self.value.len().saturating_add(text.len()) > MAX_VALUE_BYTES {
            return Err(DynamicError::Input(
                "input value must not exceed 1024 UTF-8 bytes".into(),
            ));
        }
        let Some(uid) = self.focused_uid.clone() else {
            return Ok(EditorTransition::default());
        };
        self.value.insert_str(self.cursor, text);
        self.cursor += text.len();
        self.ime.cancel();
        Ok(self.input_transition(&uid, method))
    }
    pub fn handle_key(
        &mut self,
        tree: &DynamicNode,
        key: EditKey,
    ) -> Result<EditorTransition, DynamicError> {
        match key {
            EditKey::Tab => return Ok(self.focus_next(tree, false)),
            EditKey::BackTab => return Ok(self.focus_next(tree, true)),
            _ => {}
        }
        let Some(node) = self.require_focused_input(tree)? else {
            return Ok(EditorTransition::default());
        };
        let Some(input) = node.input.as_ref() else {
            return Err(DynamicError::Input("focused input metadata missing".into()));
        };
        let uid = self.focused_uid.clone().unwrap_or_default();
        let input_method = input.input.clone();
        let confirm_method = input.confirm.clone();
        match key {
            EditKey::Left => {
                self.cursor = self.value[..self.cursor]
                    .char_indices()
                    .next_back()
                    .map(|(index, _)| index)
                    .unwrap_or(0);
                Ok(EditorTransition::default())
            }
            EditKey::Right => {
                if let Some(ch) = self.value[self.cursor..].chars().next() {
                    self.cursor += ch.len_utf8();
                }
                Ok(EditorTransition::default())
            }
            EditKey::Home => {
                self.cursor = 0;
                Ok(EditorTransition::default())
            }
            EditKey::End => {
                self.cursor = self.value.len();
                Ok(EditorTransition::default())
            }
            EditKey::Backspace => {
                if self.cursor == 0 {
                    return Ok(EditorTransition::default());
                }
                let start = self.value[..self.cursor]
                    .char_indices()
                    .next_back()
                    .map(|(index, _)| index)
                    .unwrap_or(0);
                self.value.replace_range(start..self.cursor, "");
                self.cursor = start;
                self.ime.cancel();
                Ok(self.input_transition(&uid, &input_method))
            }
            EditKey::Delete => {
                if self.cursor >= self.value.len() {
                    return Ok(EditorTransition::default());
                }
                let Some(ch) = self.value[self.cursor..].chars().next() else {
                    return Ok(EditorTransition::default());
                };
                let end = self.cursor + ch.len_utf8();
                self.value.replace_range(self.cursor..end, "");
                self.ime.cancel();
                Ok(self.input_transition(&uid, &input_method))
            }
            EditKey::Enter => {
                let Some(method) = confirm_method else {
                    return Ok(EditorTransition::default());
                };
                Ok(EditorTransition {
                    calls: vec![make_call(
                        &uid,
                        &method,
                        InputEventType::Confirm,
                        &self.value,
                    )],
                    focus_changed: false,
                    value_changed: false,
                })
            }
            EditKey::Escape => {
                if self.ime.composition().is_some() {
                    self.ime.cancel();
                }
                Ok(EditorTransition::default())
            }
            EditKey::Tab | EditKey::BackTab => unreachable!("handled before focus check"),
        }
    }
    pub fn insert_text(
        &mut self,
        tree: &DynamicNode,
        text: &str,
    ) -> Result<EditorTransition, DynamicError> {
        let Some(node) = self.require_focused_input(tree)? else {
            return Ok(EditorTransition::default());
        };
        let Some(input) = node.input.as_ref() else {
            return Err(DynamicError::Input("focused input metadata missing".into()));
        };
        let method = input.input.clone();
        self.insert_at_cursor(&method, text)
    }
    pub fn ime_preedit(&mut self, text: &str, cursor: Option<usize>) -> Result<(), DynamicError> {
        if self.focused_uid.is_none() {
            return Ok(());
        }
        if text.contains('\0') {
            return Err(DynamicError::Input("preedit must not contain NUL".into()));
        }
        self.ime.preedit(text, cursor).map_err(|err| match err {
            ImeError::TooLong { max_bytes } => {
                DynamicError::Input(format!("preedit exceeds {max_bytes} UTF-8 bytes"))
            }
            ImeError::InvalidCursor => DynamicError::Input("invalid preedit cursor".into()),
        })
    }
    pub fn ime_commit(
        &mut self,
        tree: &DynamicNode,
        text: &str,
    ) -> Result<EditorTransition, DynamicError> {
        let Some(node) = self.require_focused_input(tree)? else {
            return Ok(EditorTransition::default());
        };
        let Some(input) = node.input.as_ref() else {
            return Err(DynamicError::Input("focused input metadata missing".into()));
        };
        let method = input.input.clone();
        if text.contains('\0') {
            return Err(DynamicError::Input("IME commit must not contain NUL".into()));
        }
        if text.len() > IME_MAX_BYTES {
            return Err(DynamicError::Input(format!(
                "IME commit exceeds {IME_MAX_BYTES} UTF-8 bytes"
            )));
        }
        if self.value.len().saturating_add(text.len()) > MAX_VALUE_BYTES {
            return Err(DynamicError::Input(
                "input value must not exceed 1024 UTF-8 bytes".into(),
            ));
        }
        let committed = self.ime.commit(text).map_err(|err| match err {
            ImeError::TooLong { max_bytes } => {
                DynamicError::Input(format!("IME commit exceeds {max_bytes} UTF-8 bytes"))
            }
            ImeError::InvalidCursor => DynamicError::Input("invalid IME commit".into()),
        })?;
        match committed {
            Some(insert) => self.insert_at_cursor(&method, &insert),
            None => Ok(EditorTransition::default()),
        }
    }
    pub fn ime_cancel(&mut self) -> bool {
        if self.ime.composition().is_some() {
            self.ime.cancel();
            true
        } else {
            false
        }
    }
    pub fn reconcile(&mut self, tree: &DynamicNode) -> bool {
        let Some(uid) = self.focused_uid.clone() else {
            return false;
        };
        let Some(node) = find_node(tree, &uid) else {
            self.clear_focus();
            return true;
        };
        let Some(input) = node.input.as_ref() else {
            self.clear_focus();
            return true;
        };
        if input.value != self.value {
            self.value = input.value.clone();
            self.cursor = self.value.len();
            self.ime.cancel();
            return true;
        }
        let len = self.value.len();
        let mut cursor = self.cursor.min(len);
        while cursor > 0 && !self.value.is_char_boundary(cursor) {
            cursor -= 1;
        }
        if cursor != self.cursor {
            self.cursor = cursor;
            return true;
        }
        false
    }
}
