//! Track H D7: logical focus and single-line input editor state machine.
use std::collections::{HashMap, VecDeque};
use omnilet_hmi_render::dynamic::DynamicNode;
use crate::ime::{IME_MAX_BYTES, ImeComposition, ImeError, ImeState};
use crate::runtime::DynamicError;
const MAX_VALUE_BYTES: usize = 1024;
pub const MAX_HISTORY_ENTRIES: usize = 64;
pub const MAX_HISTORY_BYTES: usize = 64 * 1024;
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
        format!(
            "{{\"type\":\"{}\",\"value\":{}}}",
            self.event_type.as_str(),
            value
        )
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
#[derive(Debug, Clone, PartialEq, Eq)]
struct HistorySnapshot {
    value: String,
    cursor: usize,
    selection: Option<(usize, usize)>,
}
#[derive(Debug, Clone, Default)]
struct InputHistory {
    undo: VecDeque<HistorySnapshot>,
    redo: VecDeque<HistorySnapshot>,
}
impl InputHistory {
    fn total_bytes(&self) -> usize {
        self.undo
            .iter()
            .chain(self.redo.iter())
            .map(|snapshot| snapshot.value.len())
            .sum()
    }
    fn enforce_bounds(&mut self) {
        while self.undo.len() + self.redo.len() > MAX_HISTORY_ENTRIES
            || self.total_bytes() > MAX_HISTORY_BYTES
        {
            if self.undo.pop_front().is_none() && self.redo.pop_front().is_none() {
                break;
            }
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum EditOrigin {
    Typing,
    ImeCommit,
}
#[derive(Debug, Clone)]
pub struct InputEditor {
    focused_uid: Option<String>,
    value: String,
    cursor: usize,
    selection_anchor: Option<usize>,
    ime: ImeState,
    histories: HashMap<String, InputHistory>,
    coalescing_uid: Option<String>,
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
fn make_call(uid: &str, method: &str, event_type: InputEventType, value: &str) -> EditorCall {
    EditorCall {
        uid: uid.to_string(),
        method: method.to_string(),
        event: InputEvent {
            event_type,
            value: value.to_string(),
        },
    }
}
fn floor_boundary(value: &str, offset: usize) -> usize {
    let mut offset = offset.min(value.len());
    while offset > 0 && !value.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}
fn prev_boundary(value: &str, offset: usize) -> usize {
    value[..offset]
        .char_indices()
        .next_back()
        .map(|(index, _)| index)
        .unwrap_or(0)
}
fn next_boundary(value: &str, offset: usize) -> usize {
    if let Some(ch) = value[offset..].chars().next() {
        offset + ch.len_utf8()
    } else {
        offset
    }
}
impl InputEditor {
    pub fn new() -> Self {
        Self {
            focused_uid: None,
            value: String::new(),
            cursor: 0,
            selection_anchor: None,
            ime: ImeState::new(),
            histories: HashMap::new(),
            coalescing_uid: None,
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
    pub fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.selection_anchor?;
        if anchor == self.cursor {
            None
        } else if anchor < self.cursor {
            Some((anchor, self.cursor))
        } else {
            Some((self.cursor, anchor))
        }
    }
    pub fn preedit(&self) -> Option<&ImeComposition> {
        self.ime.composition()
    }
    fn break_coalescing(&mut self) {
        self.coalescing_uid = None;
    }
    fn snapshot(&self) -> HistorySnapshot {
        HistorySnapshot {
            value: self.value.clone(),
            cursor: self.cursor,
            selection: self.selection(),
        }
    }
    fn restore_snapshot(&mut self, snapshot: HistorySnapshot) {
        self.value = snapshot.value;
        let cursor = floor_boundary(&self.value, snapshot.cursor);
        self.cursor = cursor;
        self.selection_anchor = match snapshot.selection {
            Some((start, end)) => {
                let start = floor_boundary(&self.value, start);
                let end = floor_boundary(&self.value, end);
                if start >= end {
                    None
                } else if cursor == start {
                    Some(end)
                } else if cursor == end {
                    Some(start)
                } else {
                    self.cursor = end;
                    Some(start)
                }
            }
            None => None,
        };
        self.ime.cancel();
        self.break_coalescing();
    }
    fn record_edit(&mut self, uid: &str) {
        let snapshot = self.snapshot();
        let history = self.histories.entry(uid.to_string()).or_default();
        history.undo.push_back(snapshot);
        history.redo.clear();
        history.enforce_bounds();
    }
    fn clear_focus(&mut self) {
        self.focused_uid = None;
        self.value.clear();
        self.cursor = 0;
        self.selection_anchor = None;
        self.ime.cancel();
        self.break_coalescing();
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
            _ => Err(DynamicError::Input(format!(
                "focused input {uid} not found"
            ))),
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
            calls.push(make_call(
                &old_uid,
                method,
                InputEventType::Blur,
                &self.value,
            ));
        }
        let new_value = target_input.value.clone();
        if let Some(method) = target_input.focus.as_deref() {
            calls.push(make_call(uid, method, InputEventType::Focus, &new_value));
        }
        let value_changed = self.value != new_value;
        self.focused_uid = Some(uid.to_string());
        self.value = new_value;
        self.cursor = self.value.len();
        self.selection_anchor = None;
        self.ime.cancel();
        self.break_coalescing();
        Ok(EditorTransition {
            calls,
            focus_changed: true,
            value_changed,
        })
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
        EditorTransition {
            calls,
            focus_changed: true,
            value_changed,
        }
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
    pub fn set_caret(
        &mut self,
        tree: &DynamicNode,
        offset: usize,
    ) -> Result<EditorTransition, DynamicError> {
        let Some(_node) = self.require_focused_input(tree)? else {
            return Ok(EditorTransition::default());
        };
        if offset > self.value.len() || !self.value.is_char_boundary(offset) {
            return Err(DynamicError::Input(
                "caret offset is not a UTF-8 character boundary".into(),
            ));
        }
        self.cursor = offset;
        self.selection_anchor = None;
        self.ime.cancel();
        self.break_coalescing();
        Ok(EditorTransition::default())
    }
    pub fn set_selection(
        &mut self,
        tree: &DynamicNode,
        anchor: usize,
        head: usize,
    ) -> Result<EditorTransition, DynamicError> {
        let Some(_node) = self.require_focused_input(tree)? else {
            return Ok(EditorTransition::default());
        };
        for offset in [anchor, head] {
            if offset > self.value.len() || !self.value.is_char_boundary(offset) {
                return Err(DynamicError::Input(
                    "selection offset is not a UTF-8 character boundary".into(),
                ));
            }
        }
        self.selection_anchor = if anchor == head { None } else { Some(anchor) };
        self.cursor = head;
        self.ime.cancel();
        self.break_coalescing();
        Ok(EditorTransition::default())
    }
    pub fn select_all(&mut self, tree: &DynamicNode) -> Result<EditorTransition, DynamicError> {
        let Some(_node) = self.require_focused_input(tree)? else {
            return Ok(EditorTransition::default());
        };
        if self.ime.composition().is_some() {
            return Ok(EditorTransition::default());
        }
        self.break_coalescing();
        if self.value.is_empty() {
            self.selection_anchor = None;
            self.cursor = 0;
        } else {
            self.selection_anchor = Some(0);
            self.cursor = self.value.len();
        }
        Ok(EditorTransition::default())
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
                self.break_coalescing();
                if let Some((start, _)) = self.selection() {
                    self.cursor = start;
                } else {
                    self.cursor = prev_boundary(&self.value, self.cursor);
                }
                self.selection_anchor = None;
                Ok(EditorTransition::default())
            }
            EditKey::Right => {
                self.break_coalescing();
                if let Some((_, end)) = self.selection() {
                    self.cursor = end;
                } else {
                    self.cursor = next_boundary(&self.value, self.cursor);
                }
                self.selection_anchor = None;
                Ok(EditorTransition::default())
            }
            EditKey::Home => {
                self.break_coalescing();
                self.cursor = 0;
                self.selection_anchor = None;
                Ok(EditorTransition::default())
            }
            EditKey::End => {
                self.break_coalescing();
                self.cursor = self.value.len();
                self.selection_anchor = None;
                Ok(EditorTransition::default())
            }
            EditKey::Backspace => {
                self.break_coalescing();
                if let Some((start, end)) = self.selection() {
                    self.record_edit(&uid);
                    self.value.replace_range(start..end, "");
                    self.cursor = start;
                    self.selection_anchor = None;
                    self.ime.cancel();
                    return Ok(self.input_transition(&uid, &input_method));
                }
                if self.cursor == 0 {
                    return Ok(EditorTransition::default());
                }
                let start = prev_boundary(&self.value, self.cursor);
                self.record_edit(&uid);
                self.value.replace_range(start..self.cursor, "");
                self.cursor = start;
                self.ime.cancel();
                Ok(self.input_transition(&uid, &input_method))
            }
            EditKey::Delete => {
                self.break_coalescing();
                if let Some((start, end)) = self.selection() {
                    self.record_edit(&uid);
                    self.value.replace_range(start..end, "");
                    self.cursor = start;
                    self.selection_anchor = None;
                    self.ime.cancel();
                    return Ok(self.input_transition(&uid, &input_method));
                }
                if self.cursor >= self.value.len() {
                    return Ok(EditorTransition::default());
                }
                let end = next_boundary(&self.value, self.cursor);
                if end == self.cursor {
                    return Ok(EditorTransition::default());
                }
                self.record_edit(&uid);
                self.value.replace_range(self.cursor..end, "");
                self.ime.cancel();
                Ok(self.input_transition(&uid, &input_method))
            }
            EditKey::Enter => {
                self.break_coalescing();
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
                self.break_coalescing();
                if self.ime.composition().is_some() {
                    self.ime.cancel();
                }
                Ok(EditorTransition::default())
            }
            EditKey::Tab | EditKey::BackTab => unreachable!("handled before focus check"),
        }
    }
    pub fn handle_key_extend(
        &mut self,
        tree: &DynamicNode,
        key: EditKey,
    ) -> Result<EditorTransition, DynamicError> {
        if !matches!(
            key,
            EditKey::Left | EditKey::Right | EditKey::Home | EditKey::End
        ) {
            return self.handle_key(tree, key);
        }
        let Some(_node) = self.require_focused_input(tree)? else {
            return Ok(EditorTransition::default());
        };
        if self.ime.composition().is_some() {
            return Ok(EditorTransition::default());
        }
        let anchor = self.selection_anchor.unwrap_or(self.cursor);
        let head = match key {
            EditKey::Left => prev_boundary(&self.value, self.cursor),
            EditKey::Right => next_boundary(&self.value, self.cursor),
            EditKey::Home => 0,
            EditKey::End => self.value.len(),
            _ => unreachable!("movement keys filtered above"),
        };
        self.selection_anchor = if anchor == head { None } else { Some(anchor) };
        self.cursor = head;
        self.break_coalescing();
        Ok(EditorTransition::default())
    }
    fn insert_at_cursor(
        &mut self,
        method: &str,
        text: &str,
        origin: EditOrigin,
    ) -> Result<EditorTransition, DynamicError> {
        if text.is_empty() {
            return Ok(EditorTransition::default());
        }
        if text.contains('\0') {
            return Err(DynamicError::Input(
                "input text must not contain NUL".into(),
            ));
        }
        let Some(uid) = self.focused_uid.clone() else {
            return Ok(EditorTransition::default());
        };
        let selection = self.selection();
        let removed = selection.map(|(start, end)| end - start).unwrap_or(0);
        if (self.value.len() - removed).saturating_add(text.len()) > MAX_VALUE_BYTES {
            return Err(DynamicError::Input(
                "input value must not exceed 1024 UTF-8 bytes".into(),
            ));
        }
        let preedit_active = self.ime.composition().is_some();
        let plain_group = origin == EditOrigin::Typing && selection.is_none() && !preedit_active;
        let coalesce = plain_group && self.coalescing_uid.as_deref() == Some(uid.as_str());
        if coalesce {
            if let Some(history) = self.histories.get_mut(&uid) {
                history.redo.clear();
                history.enforce_bounds();
            }
        } else {
            self.record_edit(&uid);
        }
        if let Some((start, end)) = selection {
            self.value.replace_range(start..end, text);
            self.cursor = start + text.len();
        } else {
            self.value.insert_str(self.cursor, text);
            self.cursor += text.len();
        }
        self.selection_anchor = None;
        self.ime.cancel();
        if plain_group {
            self.coalescing_uid = Some(uid.clone());
        } else {
            self.coalescing_uid = None;
        }
        Ok(self.input_transition(&uid, method))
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
        self.insert_at_cursor(&method, text, EditOrigin::Typing)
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
        })?;
        self.break_coalescing();
        Ok(())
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
            return Err(DynamicError::Input(
                "IME commit must not contain NUL".into(),
            ));
        }
        if text.len() > IME_MAX_BYTES {
            return Err(DynamicError::Input(format!(
                "IME commit exceeds {IME_MAX_BYTES} UTF-8 bytes"
            )));
        }
        let selection = self.selection();
        let removed = selection.map(|(start, end)| end - start).unwrap_or(0);
        if (self.value.len() - removed).saturating_add(text.len()) > MAX_VALUE_BYTES {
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
        self.break_coalescing();
        match committed {
            Some(insert) => self.insert_at_cursor(&method, &insert, EditOrigin::ImeCommit),
            None => Ok(EditorTransition::default()),
        }
    }
    pub fn ime_cancel(&mut self) -> bool {
        if self.ime.composition().is_some() {
            self.ime.cancel();
            self.break_coalescing();
            true
        } else {
            false
        }
    }
    fn step_history(
        &mut self,
        tree: &DynamicNode,
        redo: bool,
    ) -> Result<EditorTransition, DynamicError> {
        if self.ime.composition().is_some() {
            return Ok(EditorTransition::default());
        }
        let Some(node) = self.require_focused_input(tree)? else {
            return Ok(EditorTransition::default());
        };
        let Some(input) = node.input.as_ref() else {
            return Err(DynamicError::Input("focused input metadata missing".into()));
        };
        let uid = self.focused_uid.clone().unwrap_or_default();
        let method = input.input.clone();
        let current = self.snapshot();
        let restored = {
            let Some(history) = self.histories.get_mut(&uid) else {
                return Ok(EditorTransition::default());
            };
            let snapshot = if redo {
                history.redo.pop_back()
            } else {
                history.undo.pop_back()
            };
            let Some(snapshot) = snapshot else {
                return Ok(EditorTransition::default());
            };
            if redo {
                history.undo.push_back(current);
            } else {
                history.redo.push_back(current);
            }
            history.enforce_bounds();
            snapshot
        };
        let previous_value = self.value.clone();
        self.restore_snapshot(restored);
        let value_changed = self.value != previous_value;
        let calls = if value_changed {
            vec![make_call(&uid, &method, InputEventType::Input, &self.value)]
        } else {
            Vec::new()
        };
        Ok(EditorTransition {
            calls,
            focus_changed: false,
            value_changed,
        })
    }
    pub fn undo(&mut self, tree: &DynamicNode) -> Result<EditorTransition, DynamicError> {
        self.step_history(tree, false)
    }
    pub fn redo(&mut self, tree: &DynamicNode) -> Result<EditorTransition, DynamicError> {
        self.step_history(tree, true)
    }
    pub fn reconcile(&mut self, tree: &DynamicNode) -> bool {
        let Some(uid) = self.focused_uid.clone() else {
            return false;
        };
        let Some(node) = find_node(tree, &uid) else {
            self.histories.remove(&uid);
            self.clear_focus();
            return true;
        };
        let Some(input) = node.input.as_ref() else {
            self.histories.remove(&uid);
            self.clear_focus();
            return true;
        };
        if input.value != self.value {
            self.histories.remove(&uid);
            self.value = input.value.clone();
            self.cursor = self.value.len();
            self.selection_anchor = None;
            self.ime.cancel();
            self.break_coalescing();
            return true;
        }
        let old_cursor = self.cursor;
        let old_anchor = self.selection_anchor;
        let cursor = floor_boundary(&self.value, self.cursor);
        let anchor = self
            .selection_anchor
            .map(|anchor| floor_boundary(&self.value, anchor));
        self.cursor = cursor;
        self.selection_anchor = match anchor {
            Some(anchor) if anchor != cursor => Some(anchor),
            _ => None,
        };
        if self.cursor == old_cursor && self.selection_anchor == old_anchor {
            false
        } else {
            self.break_coalescing();
            true
        }
    }
}
