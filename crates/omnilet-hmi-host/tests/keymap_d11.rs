use omnilet_hmi_host::editor::EditKey;
use omnilet_hmi_host::host_input::HostModifiers;
use omnilet_hmi_host::keymap::{BindingKey, EditAction, KeyChord, KeybindingError, KeybindingSet};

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

fn chord(key: BindingKey, modifiers: HostModifiers) -> KeyChord {
    KeyChord::new(key, modifiers).expect("valid chord")
}

#[test]
fn keymap_defaults_preserve_and_extend() {
    let set = KeybindingSet::default_editing();
    let cases = [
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
    for (key, modifiers, expected) in cases {
        assert_eq!(
            set.action_for(&chord(key, modifiers)),
            Some(expected),
            "default binding for {key:?}"
        );
    }
    assert_eq!(set.action_for(&chord(BindingKey::Char('b'), ctrl())), None);
    assert_eq!(
        set.action_for(&chord(BindingKey::Named(EditKey::Left), ctrl_shift())),
        None
    );
}

#[test]
fn keymap_bind_unbind_rejects_duplicates() {
    let mut set = KeybindingSet::default_editing();
    let custom = chord(BindingKey::Char('c'), ctrl_shift());
    assert_eq!(set.action_for(&custom), None);
    set.bind(custom, EditAction::Copy).expect("custom bind");
    assert_eq!(set.action_for(&custom), Some(EditAction::Copy));
    assert_eq!(
        set.bind(custom, EditAction::Cut),
        Err(KeybindingError::DuplicateChord)
    );
    assert_eq!(
        set.bind(chord(BindingKey::Char('v'), ctrl()), EditAction::Paste),
        Err(KeybindingError::DuplicateChord)
    );
    assert!(set.unbind(&custom));
    assert_eq!(set.action_for(&custom), None);
    assert!(!set.unbind(&custom));
    set.bind(custom, EditAction::Cut)
        .expect("rebind after unbind");
    assert_eq!(set.action_for(&custom), Some(EditAction::Cut));
}

#[test]
fn keymap_case_and_modifier_exactness() {
    let upper = chord(BindingKey::Char('Z'), ctrl());
    let lower = chord(BindingKey::Char('z'), ctrl());
    assert_eq!(upper, lower);
    let alt = HostModifiers {
        control: true,
        alt: true,
        ..Default::default()
    };
    let set = KeybindingSet::default_editing();
    assert_eq!(set.action_for(&upper), Some(EditAction::Undo));
    assert_eq!(
        set.action_for(&KeyChord::new(BindingKey::Char('z'), alt).expect("valid")),
        None
    );
    let super_combo = HostModifiers {
        control: true,
        super_key: true,
        ..Default::default()
    };
    assert_eq!(
        set.action_for(&KeyChord::new(BindingKey::Char('a'), super_combo).expect("valid")),
        None
    );
}

#[test]
fn keymap_rejects_invalid_keys() {
    for invalid in ['1', ' ', '_', 'é', '中'] {
        assert_eq!(
            KeyChord::new(BindingKey::Char(invalid), ctrl()),
            Err(KeybindingError::InvalidKey),
            "char {invalid:?}"
        );
    }
    let named = KeyChord::new(BindingKey::Named(EditKey::Home), ctrl()).expect("named valid");
    assert_eq!(named.key(), BindingKey::Named(EditKey::Home));
    assert_eq!(named.modifiers(), ctrl());
}
