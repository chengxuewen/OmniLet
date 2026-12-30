//! Track H D8: platform-neutral host input adapter over the D7 editor session.
use crate::clipboard::{ClipboardBackend, HostClipboard};
pub use crate::editor::EditKey;
use crate::keymap::{EditAction, KeyChord, KeybindingSet, KeymapPlatform};
use crate::runtime::DynamicError;
use crate::session::{DynamicSession, InputOutcome};
pub const DRAG_THRESHOLD_PX: f32 = 4.0;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostShortcut {
    SelectAll,
    Undo,
    Redo,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HostModifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub super_key: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostImeEvent {
    Enabled,
    Preedit { text: String, cursor: Option<usize> },
    Commit(String),
    Disabled,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HostInputEvent {
    PointerTap {
        x: f32,
        y: f32,
    },
    PointerDown { x: f32, y: f32 },
    PointerMove { x: f32, y: f32 },
    PointerUp { x: f32, y: f32 },
    PointerDrag {
        start_x: f32,
        start_y: f32,
        x: f32,
        y: f32,
    },
    Shortcut {
        shortcut: HostShortcut,
        repeat: bool,
    },
    Chord {
        chord: KeyChord,
        repeat: bool,
    },
    Modifiers(HostModifiers),
    Key {
        key: Option<EditKey>,
        text: Option<String>,
        repeat: bool,
    },
    Ime(HostImeEvent),
    Focused(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImeCursorArea {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostWindowAction {
    SetImeAllowed(bool),
    SetImeCursorArea(ImeCursorArea),
}

#[derive(Debug, Clone, PartialEq)]
pub struct HostInputOutcome {
    pub input: Option<InputOutcome>,
    pub actions: Vec<HostWindowAction>,
}

#[derive(Debug)]
pub struct HostInputAdapter {
    modifiers: HostModifiers,
    window_focused: bool,
    focused_uid: Option<String>,
    composing: bool,
    ime_allowed: bool,
    last_area: Option<ImeCursorArea>,
    keybindings: KeybindingSet,
    clipboard: HostClipboard,
}

impl Default for HostInputAdapter {
    fn default() -> Self {
        Self::new()
    }
}

fn caret_area(session: &DynamicSession) -> Result<ImeCursorArea, DynamicError> {
    let pixels = session
        .input_caret()?
        .ok_or_else(|| DynamicError::InvalidTarget("focused input caret missing".into()))?;
    Ok(ImeCursorArea {
        x: pixels.x,
        y: pixels.y,
        width: pixels.width,
        height: pixels.height,
    })
}
impl HostInputAdapter {
    pub fn new() -> Self {
        Self::new_for_platform(KeymapPlatform::current())
    }
    pub fn new_for_platform(platform: KeymapPlatform) -> Self {
        Self {
            modifiers: HostModifiers::default(),
            window_focused: true,
            focused_uid: None,
            composing: false,
            ime_allowed: false,
            last_area: None,
            keybindings: KeybindingSet::default_editing_for(platform),
            clipboard: HostClipboard::new(),
        }
    }
    pub fn with_keybindings(mut self, keybindings: KeybindingSet) -> Self {
        self.keybindings = keybindings;
        self
    }
    pub fn with_clipboard_backend(mut self, backend: Box<dyn ClipboardBackend>) -> Self {
        self.clipboard = HostClipboard::with_backend(backend);
        self
    }
    pub fn keybindings(&self) -> &KeybindingSet {
        &self.keybindings
    }
    pub fn clipboard_internal(&self) -> Option<&str> {
        self.clipboard.internal()
    }

    pub fn handle(
        &mut self,
        session: &mut DynamicSession,
        event: HostInputEvent,
    ) -> Result<HostInputOutcome, DynamicError> {
        let result = self.dispatch(session, event);
        if result.is_err() {
            self.ime_allowed = false;
            self.last_area = None;
        }
        result
    }

    fn dispatch(
        &mut self,
        session: &mut DynamicSession,
        event: HostInputEvent,
    ) -> Result<HostInputOutcome, DynamicError> {
        match event {
            HostInputEvent::Modifiers(modifiers) => {
                self.modifiers = modifiers;
                self.resync(session, None)
            }
            HostInputEvent::PointerTap { x, y } => {
                let input = session.pointer_tap(x, y)?;
                self.resync(session, Some(input))
            }
            HostInputEvent::PointerDown { x, y } => { let input = session.pointer_down(x, y)?; self.resync(session, Some(input)) }
            HostInputEvent::PointerMove { x, y } => { let input = session.pointer_move(x, y)?; self.resync(session, Some(input)) }
            HostInputEvent::PointerUp { x, y } => { let input = session.pointer_up(x, y)?; self.resync(session, Some(input)) }
            HostInputEvent::PointerDrag {
                start_x,
                start_y,
                x,
                y,
            } => {
                let input = session.pointer_drag(start_x, start_y, x, y)?;
                self.resync(session, Some(input))
            }
            HostInputEvent::Shortcut { shortcut, repeat } => {
                let input = self.dispatch_shortcut(session, shortcut, repeat)?;
                self.resync(session, input)
            }
            HostInputEvent::Chord { chord, repeat } => {
                let input = self.dispatch_chord(session, chord, repeat)?;
                self.resync(session, input)
            }
            HostInputEvent::Focused(focused) => {
                self.window_focused = focused;
                let input = if focused {
                    None
                } else {
                    Some(session.blur_input()?)
                };
                self.resync(session, input)
            }
            HostInputEvent::Key { key, text, repeat } => {
                let input = self.dispatch_key(session, key, text, repeat)?;
                self.resync(session, input)
            }
            HostInputEvent::Ime(event) => self.dispatch_ime(session, event),
        }
    }

    fn dispatch_shortcut(
        &mut self,
        session: &mut DynamicSession,
        shortcut: HostShortcut,
        repeat: bool,
    ) -> Result<Option<InputOutcome>, DynamicError> {
        if repeat || self.modifiers.alt || self.modifiers.super_key {
            return Ok(None);
        }
        if session.editor().preedit().is_some() {
            return Ok(None);
        }
        let action = match shortcut {
            HostShortcut::SelectAll => EditAction::SelectAll,
            HostShortcut::Undo => EditAction::Undo,
            HostShortcut::Redo => EditAction::Redo,
        };
        self.dispatch_action(session, action)
    }
    fn dispatch_chord(
        &mut self,
        session: &mut DynamicSession,
        chord: KeyChord,
        repeat: bool,
    ) -> Result<Option<InputOutcome>, DynamicError> {
        let Some(action) = self.keybindings.action_for(&chord) else {
            return Ok(None);
        };
        if repeat || session.editor().preedit().is_some() {
            return Ok(None);
        }
        self.dispatch_action(session, action)
    }
    fn dispatch_action(
        &mut self,
        session: &mut DynamicSession,
        action: EditAction,
    ) -> Result<Option<InputOutcome>, DynamicError> {
        match action {
            EditAction::SelectAll => Ok(Some(session.select_all()?)),
            EditAction::Undo => Ok(Some(session.undo()?)),
            EditAction::Redo => Ok(Some(session.redo()?)),
            EditAction::WordLeft => Ok(Some(session.handle_key(EditKey::WordLeft)?)),
            EditAction::WordRight => Ok(Some(session.handle_key(EditKey::WordRight)?)),
            EditAction::DeleteWordLeft => Ok(Some(session.handle_key(EditKey::DeleteWordLeft)?)),
            EditAction::DeleteWordRight => Ok(Some(session.handle_key(EditKey::DeleteWordRight)?)),
            EditAction::Copy => {
                self.copy_selection(session);
                Ok(None)
            }
            EditAction::Cut => self.cut_selection(session),
            EditAction::Paste => self.paste_clipboard(session),
        }
    }
    fn copy_selection(&mut self, session: &DynamicSession) {
        if let Some(text) = session
            .editor()
            .selected_text()
            .filter(|text| !text.is_empty())
            .map(str::to_string)
        {
            self.clipboard.write(&text);
        }
    }
    fn cut_selection(
        &mut self,
        session: &mut DynamicSession,
    ) -> Result<Option<InputOutcome>, DynamicError> {
        let Some(text) = session
            .editor()
            .selected_text()
            .filter(|text| !text.is_empty())
            .map(str::to_string)
        else {
            return Ok(None);
        };
        let outcome = session.handle_key(EditKey::Backspace)?;
        self.clipboard.write(&text);
        Ok(Some(outcome))
    }
    fn paste_clipboard(
        &mut self,
        session: &mut DynamicSession,
    ) -> Result<Option<InputOutcome>, DynamicError> {
        let Some(text) = self.clipboard.read() else {
            return Ok(None);
        };
        if text.is_empty() {
            return Ok(None);
        }
        let outcome = session.paste_text(&text)?;
        Ok(Some(outcome))
    }
    fn dispatch_key(
        &mut self,
        session: &mut DynamicSession,
        key: Option<EditKey>,
        text: Option<String>,
        repeat: bool,
    ) -> Result<Option<InputOutcome>, DynamicError> {
        if self.modifiers.control || self.modifiers.alt || self.modifiers.super_key {
            return Ok(None);
        }
        if session.editor().preedit().is_some() {
            if key == Some(EditKey::Escape) && !repeat {
                return Ok(Some(session.handle_key(EditKey::Escape)?));
            }
            return Ok(None);
        }
        if let Some(key) = key {
            if repeat
                && matches!(
                    key,
                    EditKey::Enter | EditKey::Escape | EditKey::Tab | EditKey::BackTab
                )
            {
                return Ok(None);
            }
            if self.modifiers.shift
                && matches!(
                    key,
                    EditKey::Left | EditKey::Right | EditKey::Home | EditKey::End
                )
            {
                return Ok(Some(session.handle_key_extend(key)?));
            }
            return Ok(Some(session.handle_key(key)?));
        }
        if let Some(text) = text.as_deref() {
            if text.is_empty() || text.chars().any(char::is_control) {
                return Ok(None);
            }
            return Ok(Some(session.insert_text(text)?));
        }
        Ok(None)
    }

    fn dispatch_ime(
        &mut self,
        session: &mut DynamicSession,
        event: HostImeEvent,
    ) -> Result<HostInputOutcome, DynamicError> {
        match event {
            HostImeEvent::Enabled => {
                let new_focused = session.editor().focused_uid().map(str::to_string);
                let new_composing = session.editor().preedit().is_some();
                let actions = if self.window_focused && new_focused.is_some() {
                    let area = caret_area(session)?;
                    if self.last_area == Some(area) {
                        Vec::new()
                    } else {
                        self.last_area = Some(area);
                        vec![HostWindowAction::SetImeCursorArea(area)]
                    }
                } else {
                    Vec::new()
                };
                self.focused_uid = new_focused;
                self.composing = new_composing;
                Ok(HostInputOutcome {
                    input: None,
                    actions,
                })
            }
            HostImeEvent::Disabled => {
                let input = session.ime_cancel()?;
                self.focused_uid = session.editor().focused_uid().map(str::to_string);
                self.composing = session.editor().preedit().is_some();
                self.last_area = None;
                Ok(HostInputOutcome {
                    input: Some(input),
                    actions: Vec::new(),
                })
            }
            HostImeEvent::Preedit { text, cursor } => {
                let input = if text.is_empty() {
                    session.ime_cancel()?
                } else {
                    session.ime_preedit(&text, cursor)?
                };
                self.resync(session, Some(input))
            }
            HostImeEvent::Commit(text) => {
                let input = session.ime_commit(&text)?;
                self.resync(session, Some(input))
            }
        }
    }

    fn resync(
        &mut self,
        session: &DynamicSession,
        input: Option<InputOutcome>,
    ) -> Result<HostInputOutcome, DynamicError> {
        let new_focused = session.editor().focused_uid().map(str::to_string);
        let new_composing = session.editor().preedit().is_some();
        let mut actions = Vec::new();
        let mut allowed = self.ime_allowed;
        let mut area_marker = self.last_area;
        if self.window_focused
            && let Some(uid) = new_focused.as_deref()
        {
            let area = caret_area(session)?;
            let switched = matches!(self.focused_uid.as_deref(), Some(previous) if previous != uid);
            if switched && allowed {
                actions.push(HostWindowAction::SetImeAllowed(false));
                allowed = false;
                area_marker = None;
            }
            if !allowed {
                actions.push(HostWindowAction::SetImeAllowed(true));
                allowed = true;
                area_marker = None;
            }
            if area_marker != Some(area) {
                actions.push(HostWindowAction::SetImeCursorArea(area));
                area_marker = Some(area);
            }
        } else {
            if allowed {
                actions.push(HostWindowAction::SetImeAllowed(false));
                allowed = false;
            }
            area_marker = None;
        }
        self.focused_uid = new_focused;
        self.composing = new_composing;
        self.ime_allowed = allowed;
        self.last_area = area_marker;
        Ok(HostInputOutcome { input, actions })
    }

    pub fn ime_allowed(&self) -> bool {
        self.ime_allowed
    }

    pub fn composing(&self) -> bool {
        self.composing
    }

    pub fn modifiers(&self) -> HostModifiers {
        self.modifiers
    }
}
