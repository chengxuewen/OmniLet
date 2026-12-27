//! Track H D11: deterministic word movement and deletion helpers.
use crate::editor::{EditorTransition, InputEditor};
use crate::runtime::DynamicError;
use omnilet_hmi_render::dynamic::DynamicNode;
pub(super) fn floor_boundary(value: &str, offset: usize) -> usize {
    let mut offset = offset.min(value.len());
    while offset > 0 && !value.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}
pub(super) fn prev_boundary(value: &str, offset: usize) -> usize {
    value[..offset]
        .char_indices()
        .next_back()
        .map(|(index, _)| index)
        .unwrap_or(0)
}
pub(super) fn next_boundary(value: &str, offset: usize) -> usize {
    if let Some(ch) = value[offset..].chars().next() {
        offset + ch.len_utf8()
    } else {
        offset
    }
}
fn is_ascii_word(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}
fn is_ascii_separator(ch: char) -> bool {
    ch.is_ascii() && !is_ascii_word(ch)
}
fn prev_char(value: &str, offset: usize) -> char {
    value[..offset].chars().next_back().unwrap_or('\0')
}
pub(super) fn word_left_index(value: &str, cursor: usize) -> usize {
    let mut pos = floor_boundary(value, cursor);
    while pos > 0 {
        let ch = prev_char(value, pos);
        if is_ascii_separator(ch) {
            pos -= 1;
        } else {
            break;
        }
    }
    if pos == 0 {
        return 0;
    }
    let ch = prev_char(value, pos);
    if !ch.is_ascii() {
        pos - ch.len_utf8()
    } else {
        while pos > 0 {
            let ch = prev_char(value, pos);
            if is_ascii_word(ch) {
                pos -= 1;
            } else {
                break;
            }
        }
        pos
    }
}
pub(super) fn word_right_index(value: &str, cursor: usize) -> usize {
    let mut pos = floor_boundary(value, cursor);
    if pos >= value.len() {
        return value.len();
    }
    let first = value[pos..].chars().next().unwrap_or('\0');
    if is_ascii_separator(first) {
        while pos < value.len() {
            let ch = value[pos..].chars().next().unwrap_or('\0');
            if is_ascii_separator(ch) {
                pos += ch.len_utf8();
            } else {
                break;
            }
        }
        if pos >= value.len() {
            return value.len();
        }
        let ch = value[pos..].chars().next().unwrap_or('\0');
        return word_end_at(value, pos, ch);
    }
    word_end_at(value, pos, first)
}
fn word_end_at(value: &str, pos: usize, first: char) -> usize {
    if !first.is_ascii() {
        return pos + first.len_utf8();
    }
    let mut end = pos;
    while end < value.len() {
        let ch = value[end..].chars().next().unwrap_or('\0');
        if is_ascii_word(ch) {
            end += 1;
        } else {
            break;
        }
    }
    end
}
impl InputEditor {
    pub(super) fn move_word(&mut self, left: bool) -> EditorTransition {
        self.break_coalescing();
        if let Some((start, end)) = self.selection() {
            self.cursor = if left { start } else { end };
        } else {
            self.cursor = if left {
                word_left_index(&self.value, self.cursor)
            } else {
                word_right_index(&self.value, self.cursor)
            };
        }
        self.selection_anchor = None;
        EditorTransition::default()
    }
    pub(super) fn delete_word(
        &mut self,
        tree: &DynamicNode,
        left: bool,
    ) -> Result<EditorTransition, DynamicError> {
        let Some(node) = self.require_focused_input(tree)? else {
            return Ok(EditorTransition::default());
        };
        let Some(input) = node.input.as_ref() else {
            return Err(DynamicError::Input("focused input metadata missing".into()));
        };
        let uid = self.focused_uid.clone().unwrap_or_default();
        let method = input.input.clone();
        self.break_coalescing();
        let range = if let Some((start, end)) = self.selection() {
            (start, end)
        } else if left {
            (word_left_index(&self.value, self.cursor), self.cursor)
        } else {
            (self.cursor, word_right_index(&self.value, self.cursor))
        };
        if range.0 >= range.1 {
            return Ok(EditorTransition::default());
        }
        self.record_edit(&uid);
        self.value.replace_range(range.0..range.1, "");
        self.cursor = range.0;
        self.selection_anchor = None;
        self.ime.cancel();
        Ok(self.input_transition(&uid, &method))
    }
}
