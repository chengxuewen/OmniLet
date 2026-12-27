use omnilet_hmi_render::dynamic::{InputRenderState, input_offset_at_x};

use super::{DynamicSession, InputOutcome, PendingCall, find_node};
use crate::editor::{EditKey, EditorTransition, InputEditor};
use crate::runtime::DynamicError;

fn finish_transition(
    session: &mut DynamicSession,
    prev_editor: &InputEditor,
    prev_state: &InputRenderState,
    candidate: InputEditor,
    transition: EditorTransition,
) -> Result<InputOutcome, DynamicError> {
    let target = candidate.focused_uid().map(str::to_string);
    let calls: Vec<PendingCall> = transition
        .calls
        .into_iter()
        .map(PendingCall::Editor)
        .collect();
    if calls.is_empty() {
        session.finish_local_or_noop(target, prev_editor, prev_state, candidate)
    } else {
        session.execute_grouped(target, prev_state, candidate, calls)
    }
}

pub(super) fn pointer_tap(
    session: &mut DynamicSession,
    x: f32,
    y: f32,
) -> Result<InputOutcome, DynamicError> {
    let prev_editor = session.editor.clone();
    let prev_state = DynamicSession::render_state(&prev_editor);
    let mut candidate_editor = prev_editor.clone();
    let _ = session.router.down(x, y);
    let hit = session.router.up(x, y);
    let mut calls = Vec::new();
    let mut target = None;
    if let Some(id) = hit {
        if id == 0 || id as usize > session.frame.nodes.len() {
            return Err(DynamicError::InvalidTarget(format!("hit id {id}")));
        }
        let uid = session.frame.nodes[id as usize - 1].uid.clone();
        let Some(node) = find_node(&session.tree, &uid) else {
            return Err(DynamicError::InvalidTarget(uid));
        };
        let is_input = node.input.is_some();
        let tap_method = node.tap.clone();
        if is_input {
            target = Some(uid.clone());
            let transition = candidate_editor.focus_uid(&session.tree, &uid)?;
            calls.extend(transition.calls.into_iter().map(PendingCall::Editor));
            let map_state = DynamicSession::render_state(&candidate_editor);
            let offset =
                input_offset_at_x(&session.tree, &session.frame, &map_state, &session.fonts, x)
                    .map_err(|error| DynamicError::Layout(error.to_string()))?;
            if let Some(offset) = offset {
                candidate_editor.set_caret(&session.tree, offset)?;
            }
        } else if let Some(method) = tap_method {
            target = Some(uid.clone());
            if candidate_editor.focused_uid().is_some() {
                let transition = candidate_editor.blur(&session.tree);
                calls.extend(transition.calls.into_iter().map(PendingCall::Editor));
            }
            calls.push(PendingCall::Tap {
                target: uid,
                method,
            });
        } else if candidate_editor.focused_uid().is_some() {
            let transition = candidate_editor.blur(&session.tree);
            calls.extend(transition.calls.into_iter().map(PendingCall::Editor));
        }
    } else if candidate_editor.focused_uid().is_some() {
        let transition = candidate_editor.blur(&session.tree);
        calls.extend(transition.calls.into_iter().map(PendingCall::Editor));
    }
    if calls.is_empty() {
        session.finish_local_or_noop(target, &prev_editor, &prev_state, candidate_editor)
    } else {
        session.execute_grouped(target, &prev_state, candidate_editor, calls)
    }
}

impl DynamicSession {
    pub fn select_all(&mut self) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let mut candidate = prev_editor.clone();
        let transition = candidate.select_all(&self.tree)?;
        finish_transition(self, &prev_editor, &prev_state, candidate, transition)
    }
    pub fn undo(&mut self) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let mut candidate = prev_editor.clone();
        let transition = candidate.undo(&self.tree)?;
        finish_transition(self, &prev_editor, &prev_state, candidate, transition)
    }
    pub fn redo(&mut self) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let mut candidate = prev_editor.clone();
        let transition = candidate.redo(&self.tree)?;
        finish_transition(self, &prev_editor, &prev_state, candidate, transition)
    }
    pub fn paste_text(&mut self, text: &str) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let mut candidate = prev_editor.clone();
        let transition = candidate.paste_text(&self.tree, text)?;
        finish_transition(self, &prev_editor, &prev_state, candidate, transition)
    }
    pub fn handle_key_extend(&mut self, key: EditKey) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let mut candidate = prev_editor.clone();
        let transition = candidate.handle_key_extend(&self.tree, key)?;
        finish_transition(self, &prev_editor, &prev_state, candidate, transition)
    }
    pub fn pointer_drag(
        &mut self,
        start_x: f32,
        start_y: f32,
        x: f32,
        _y: f32,
    ) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let start_uid = self.frame.nodes.iter().find_map(|rendered| {
            let rect = rendered.rect;
            let right = rect.x as f32 + rect.width as f32;
            let bottom = rect.y as f32 + rect.height as f32;
            let inside_x = start_x >= rect.x as f32 && start_x < right;
            let inside_y = start_y >= rect.y as f32 && start_y < bottom;
            if inside_x
                && inside_y
                && find_node(&self.tree, &rendered.uid).is_some_and(|node| node.input.is_some())
            {
                Some(rendered.uid.clone())
            } else {
                None
            }
        });
        let Some(uid) = start_uid else {
            return self.finish_local_or_noop(None, &prev_editor, &prev_state, prev_editor.clone());
        };
        let mut candidate = prev_editor.clone();
        let mut calls = Vec::new();
        let transition = candidate.focus_uid(&self.tree, &uid)?;
        calls.extend(transition.calls.into_iter().map(PendingCall::Editor));
        let map_state = Self::render_state(&candidate);
        let start_offset =
            input_offset_at_x(&self.tree, &self.frame, &map_state, &self.fonts, start_x)
                .map_err(|error| DynamicError::Layout(error.to_string()))?
                .ok_or_else(|| DynamicError::Layout("focused input missing for drag".into()))?;
        let end_offset = input_offset_at_x(&self.tree, &self.frame, &map_state, &self.fonts, x)
            .map_err(|error| DynamicError::Layout(error.to_string()))?
            .ok_or_else(|| DynamicError::Layout("focused input missing for drag".into()))?;
        candidate.set_selection(&self.tree, start_offset, end_offset)?;
        let target = candidate.focused_uid().map(str::to_string);
        if calls.is_empty() {
            self.finish_local_or_noop(target, &prev_editor, &prev_state, candidate)
        } else {
            self.execute_grouped(target, &prev_state, candidate, calls)
        }
    }
}
