//! Track H D11: configurable editing keybinding contract.
use crate::editor::EditKey;
use crate::host_input::HostModifiers;
use std::fmt;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingKey {
    Char(char),
    Named(EditKey),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyChord {
    key: BindingKey,
    modifiers: HostModifiers,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditAction {
    SelectAll,
    Undo,
    Redo,
    Copy,
    Cut,
    Paste,
    WordLeft,
    WordRight,
    DeleteWordLeft,
    DeleteWordRight,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeybindingError {
    InvalidKey,
    DuplicateChord,
}
impl fmt::Display for KeybindingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidKey => write!(f, "keybinding key must be an ASCII letter or named key"),
            Self::DuplicateChord => write!(f, "keybinding chord is already bound"),
        }
    }
}
impl std::error::Error for KeybindingError {}
impl KeyChord {
    pub fn new(key: BindingKey, modifiers: HostModifiers) -> Result<Self, KeybindingError> {
        let key = match key {
            BindingKey::Char(ch) if ch.is_ascii_alphabetic() => {
                BindingKey::Char(ch.to_ascii_lowercase())
            }
            BindingKey::Char(_) => return Err(KeybindingError::InvalidKey),
            BindingKey::Named(named) => BindingKey::Named(named),
        };
        Ok(Self { key, modifiers })
    }
    fn valid(key: BindingKey, modifiers: HostModifiers) -> Self {
        let key = match key {
            BindingKey::Char(ch) => BindingKey::Char(ch.to_ascii_lowercase()),
            BindingKey::Named(named) => BindingKey::Named(named),
        };
        Self { key, modifiers }
    }
    pub fn key(&self) -> BindingKey {
        self.key
    }
    pub fn modifiers(&self) -> HostModifiers {
        self.modifiers
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeybindingSet {
    bindings: Vec<(KeyChord, EditAction)>,
}
fn ctrl() -> HostModifiers {
    HostModifiers {
        control: true,
        ..Default::default()
    }
}
fn ctrl_shift() -> HostModifiers {
    HostModifiers {
        control: true,
        shift: true,
        ..Default::default()
    }
}
impl KeybindingSet {
    pub fn empty() -> Self {
        Self {
            bindings: Vec::new(),
        }
    }
    pub fn default_editing() -> Self {
        let entries = [
            (BindingKey::Char('a'), ctrl(), EditAction::SelectAll),
            (BindingKey::Char('z'), ctrl(), EditAction::Undo),
            (BindingKey::Char('y'), ctrl(), EditAction::Redo),
            (BindingKey::Char('z'), ctrl_shift(), EditAction::Redo),
            (BindingKey::Char('c'), ctrl(), EditAction::Copy),
            (BindingKey::Char('x'), ctrl(), EditAction::Cut),
            (BindingKey::Char('v'), ctrl(), EditAction::Paste),
            (
                BindingKey::Named(EditKey::Left),
                ctrl(),
                EditAction::WordLeft,
            ),
            (
                BindingKey::Named(EditKey::Right),
                ctrl(),
                EditAction::WordRight,
            ),
            (
                BindingKey::Named(EditKey::Backspace),
                ctrl(),
                EditAction::DeleteWordLeft,
            ),
            (
                BindingKey::Named(EditKey::Delete),
                ctrl(),
                EditAction::DeleteWordRight,
            ),
        ];
        Self {
            bindings: entries
                .into_iter()
                .map(|(key, modifiers, action)| (KeyChord::valid(key, modifiers), action))
                .collect(),
        }
    }
    pub fn bind(&mut self, chord: KeyChord, action: EditAction) -> Result<(), KeybindingError> {
        if self.action_for(&chord).is_some() {
            return Err(KeybindingError::DuplicateChord);
        }
        self.bindings.push((chord, action));
        Ok(())
    }
    pub fn unbind(&mut self, chord: &KeyChord) -> bool {
        let before = self.bindings.len();
        self.bindings.retain(|(bound, _)| bound != chord);
        self.bindings.len() != before
    }
    pub fn action_for(&self, chord: &KeyChord) -> Option<EditAction> {
        self.bindings
            .iter()
            .find(|(bound, _)| bound == chord)
            .map(|(_, action)| *action)
    }
}
