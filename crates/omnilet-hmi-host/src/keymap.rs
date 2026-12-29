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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeymapPlatform {
    Linux,
    Macos,
}

impl KeymapPlatform {
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Macos
        } else {
            Self::Linux
        }
    }
}

fn cmd() -> HostModifiers {
    HostModifiers {
        super_key: true,
        ..Default::default()
    }
}

fn cmd_shift() -> HostModifiers {
    HostModifiers {
        super_key: true,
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
        Self::default_editing_for(KeymapPlatform::Linux)
    }
    pub fn default_editing_for(platform: KeymapPlatform) -> Self {
        let mut entries = vec![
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
        if platform == KeymapPlatform::Macos {
            entries.extend([
                (BindingKey::Char('a'), cmd(), EditAction::SelectAll),
                (BindingKey::Char('z'), cmd(), EditAction::Undo),
                (BindingKey::Char('y'), cmd(), EditAction::Redo),
                (BindingKey::Char('z'), cmd_shift(), EditAction::Redo),
                (BindingKey::Char('c'), cmd(), EditAction::Copy),
                (BindingKey::Char('x'), cmd(), EditAction::Cut),
                (BindingKey::Char('v'), cmd(), EditAction::Paste),
                (
                    BindingKey::Named(EditKey::Left),
                    cmd(),
                    EditAction::WordLeft,
                ),
                (
                    BindingKey::Named(EditKey::Right),
                    cmd(),
                    EditAction::WordRight,
                ),
                (
                    BindingKey::Named(EditKey::Backspace),
                    cmd(),
                    EditAction::DeleteWordLeft,
                ),
                (
                    BindingKey::Named(EditKey::Delete),
                    cmd(),
                    EditAction::DeleteWordRight,
                ),
            ]);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn command_chords() -> Vec<(KeyChord, EditAction)> {
        vec![
            (KeyChord::new(BindingKey::Char('a'), cmd()).unwrap(), EditAction::SelectAll),
            (KeyChord::new(BindingKey::Char('z'), cmd()).unwrap(), EditAction::Undo),
            (KeyChord::new(BindingKey::Char('y'), cmd()).unwrap(), EditAction::Redo),
            (
                KeyChord::new(BindingKey::Char('z'), cmd_shift()).unwrap(),
                EditAction::Redo,
            ),
            (KeyChord::new(BindingKey::Char('c'), cmd()).unwrap(), EditAction::Copy),
            (KeyChord::new(BindingKey::Char('x'), cmd()).unwrap(), EditAction::Cut),
            (KeyChord::new(BindingKey::Char('v'), cmd()).unwrap(), EditAction::Paste),
            (
                KeyChord::new(BindingKey::Named(EditKey::Left), cmd()).unwrap(),
                EditAction::WordLeft,
            ),
            (
                KeyChord::new(BindingKey::Named(EditKey::Right), cmd()).unwrap(),
                EditAction::WordRight,
            ),
            (
                KeyChord::new(BindingKey::Named(EditKey::Backspace), cmd()).unwrap(),
                EditAction::DeleteWordLeft,
            ),
            (
                KeyChord::new(BindingKey::Named(EditKey::Delete), cmd()).unwrap(),
                EditAction::DeleteWordRight,
            ),
        ]
    }

    #[test]
    fn macos_default_keymap_binds_command_aliases() {
        let set = KeybindingSet::default_editing_for(KeymapPlatform::Macos);
        for (chord, action) in command_chords() {
            assert_eq!(set.action_for(&chord), Some(action), "{chord:?}");
        }
    }

    #[test]
    fn macos_default_keymap_keeps_ctrl_bindings() {
        let mac = KeybindingSet::default_editing_for(KeymapPlatform::Macos);
        let linux = KeybindingSet::default_editing_for(KeymapPlatform::Linux);
        for action in [
            EditAction::SelectAll,
            EditAction::Undo,
            EditAction::Redo,
            EditAction::Copy,
            EditAction::Cut,
            EditAction::Paste,
            EditAction::WordLeft,
            EditAction::WordRight,
            EditAction::DeleteWordLeft,
            EditAction::DeleteWordRight,
        ] {
            let found_linux = linux
                .bindings
                .iter()
                .any(|(chord, bound)| *bound == action && !chord.modifiers.super_key);
            assert!(found_linux, "linux missing {action:?}");
            for (chord, bound) in &linux.bindings {
                if *bound == action {
                    assert_eq!(mac.action_for(chord), Some(action), "mac lost {chord:?}");
                }
            }
        }
    }

    #[test]
    fn linux_default_keymap_has_no_command_aliases() {
        let linux = KeybindingSet::default_editing_for(KeymapPlatform::Linux);
        assert_eq!(linux, KeybindingSet::default_editing());
        for (chord, _) in command_chords() {
            assert_eq!(linux.action_for(&chord), None, "{chord:?}");
        }
        assert!(linux.bindings.iter().all(|(chord, _)| !chord.modifiers.super_key));
    }

    #[test]
    fn unbound_command_chord_returns_none() {
        let mac = KeybindingSet::default_editing_for(KeymapPlatform::Macos);
        let unbound = KeyChord::new(BindingKey::Char('q'), cmd()).unwrap();
        assert_eq!(mac.action_for(&unbound), None);
        let alt = KeyChord::new(BindingKey::Char('a'), HostModifiers { super_key: true, alt: true, ..Default::default() }).unwrap();
        assert_eq!(mac.action_for(&alt), None);
    }
}
