use super::*;
use winit::event::{DeviceId, Modifiers};

fn named(named: NamedKey) -> Key {
    Key::Named(named)
}

#[test]
fn map_key_ignores_release_and_modifier_keys() {
    assert_eq!(
        map_key(
            &named(NamedKey::Enter),
            Some("\r"),
            ElementState::Released,
            false,
            ModifiersState::empty()
        ),
        None
    );
    for key in [NamedKey::Control, NamedKey::Alt, NamedKey::Super] {
        assert_eq!(
            map_key(
                &named(key),
                None,
                ElementState::Pressed,
                false,
                ModifiersState::empty()
            ),
            None
        );
    }
}

#[test]
fn map_key_maps_named_editing_keys_and_shift_tab() {
    let enter = map_key(
        &named(NamedKey::Enter),
        Some("\r"),
        ElementState::Pressed,
        true,
        ModifiersState::empty(),
    );
    assert_eq!(
        enter,
        Some(HostInputEvent::Key {
            key: Some(EditKey::Enter),
            text: None,
            repeat: true,
        })
    );
    assert_eq!(
        map_key(
            &named(NamedKey::Tab),
            Some("\t"),
            ElementState::Pressed,
            false,
            ModifiersState::empty(),
        ),
        Some(HostInputEvent::Key {
            key: Some(EditKey::Tab),
            text: None,
            repeat: false,
        })
    );
    assert_eq!(
        map_key(
            &named(NamedKey::Tab),
            Some("\t"),
            ElementState::Pressed,
            false,
            ModifiersState::SHIFT,
        ),
        Some(HostInputEvent::Key {
            key: Some(EditKey::BackTab),
            text: None,
            repeat: false,
        })
    );
    let cases = [
        (NamedKey::Backspace, EditKey::Backspace),
        (NamedKey::Delete, EditKey::Delete),
        (NamedKey::ArrowLeft, EditKey::Left),
        (NamedKey::ArrowRight, EditKey::Right),
        (NamedKey::Home, EditKey::Home),
        (NamedKey::End, EditKey::End),
        (NamedKey::Escape, EditKey::Escape),
    ];
    for (named_key, edit_key) in cases {
        assert_eq!(
            map_key(
                &named(named_key),
                None,
                ElementState::Pressed,
                false,
                ModifiersState::empty(),
            ),
            Some(HostInputEvent::Key {
                key: Some(edit_key),
                text: None,
                repeat: false,
            })
        );
    }
}

#[test]
fn map_key_uses_text_filters_controls_and_preserves_repeat() {
    let character = Key::Character("a".into());
    assert_eq!(
        map_key(
            &character,
            Some("a"),
            ElementState::Pressed,
            false,
            ModifiersState::empty()
        ),
        Some(HostInputEvent::Key {
            key: None,
            text: Some("a".into()),
            repeat: false,
        })
    );
    assert_eq!(
        map_key(
            &character,
            Some("a"),
            ElementState::Pressed,
            true,
            ModifiersState::empty()
        ),
        Some(HostInputEvent::Key {
            key: None,
            text: Some("a".into()),
            repeat: true,
        })
    );
    assert_eq!(
        map_key(
            &named(NamedKey::Space),
            Some(" "),
            ElementState::Pressed,
            false,
            ModifiersState::empty(),
        ),
        Some(HostInputEvent::Key {
            key: None,
            text: Some(" ".into()),
            repeat: false,
        })
    );
    for control in ["\t", "\u{0}", "\r"] {
        assert_eq!(
            map_key(
                &Key::Character(control.into()),
                Some(control),
                ElementState::Pressed,
                false,
                ModifiersState::empty(),
            ),
            None
        );
    }
    assert_eq!(
        map_key(
            &character,
            None,
            ElementState::Pressed,
            false,
            ModifiersState::empty()
        ),
        None
    );
}

#[test]
fn translate_tracks_cursor_and_emits_pointer_tap_on_left_release() {
    let mut state = WinitInputState::new();
    let moved = WindowEvent::CursorMoved {
        device_id: DeviceId::dummy(),
        position: PhysicalPosition::new(12.0, 34.0),
    };
    assert_eq!(state.translate(&moved), None);
    let left_press = WindowEvent::MouseInput {
        device_id: DeviceId::dummy(),
        state: ElementState::Pressed,
        button: MouseButton::Left,
    };
    assert_eq!(state.translate(&left_press), None);
    let right_release = WindowEvent::MouseInput {
        device_id: DeviceId::dummy(),
        state: ElementState::Released,
        button: MouseButton::Right,
    };
    assert_eq!(state.translate(&right_release), None);
    let left_release = WindowEvent::MouseInput {
        device_id: DeviceId::dummy(),
        state: ElementState::Released,
        button: MouseButton::Left,
    };
    assert_eq!(
        state.translate(&left_release),
        Some(HostInputEvent::PointerTap { x: 12.0, y: 34.0 })
    );
    assert_eq!(state.translate(&left_release), None);
    let mut fresh = WinitInputState::new();
    assert_eq!(fresh.translate(&left_release), None);
}

#[test]
fn translate_maps_modifiers_ime_and_focus() {
    let mut state = WinitInputState::new();
    let modifiers = WindowEvent::ModifiersChanged(Modifiers::from(
        ModifiersState::SHIFT | ModifiersState::CONTROL | ModifiersState::ALT,
    ));
    assert_eq!(
        state.translate(&modifiers),
        Some(HostInputEvent::Modifiers(HostModifiers {
            shift: true,
            control: true,
            alt: true,
            super_key: false,
        }))
    );
    assert_eq!(
        state.translate(&WindowEvent::Ime(Ime::Enabled)),
        Some(HostInputEvent::Ime(HostImeEvent::Enabled))
    );
    assert_eq!(
        state.translate(&WindowEvent::Ime(Ime::Disabled)),
        Some(HostInputEvent::Ime(HostImeEvent::Disabled))
    );
    assert_eq!(
        state.translate(&WindowEvent::Ime(Ime::Commit("hi".into()))),
        Some(HostInputEvent::Ime(HostImeEvent::Commit("hi".into())))
    );
    assert_eq!(
        state.translate(&WindowEvent::Ime(Ime::Preedit("ab".into(), Some((1, 2))))),
        Some(HostInputEvent::Ime(HostImeEvent::Preedit {
            text: "ab".into(),
            cursor: Some(1),
        }))
    );
    assert_eq!(
        state.translate(&WindowEvent::Focused(false)),
        Some(HostInputEvent::Focused(false))
    );
    assert_eq!(
        state.translate(&WindowEvent::Focused(true)),
        Some(HostInputEvent::Focused(true))
    );
    assert_eq!(state.translate(&WindowEvent::RedrawRequested), None);
}
fn chord(
    key: BindingKey,
    shift: bool,
    control: bool,
    alt: bool,
    super_key: bool,
    repeat: bool,
) -> HostInputEvent {
    HostInputEvent::Chord {
        chord: KeyChord::new(
            key,
            HostModifiers {
                shift,
                control,
                alt,
                super_key,
            },
        )
        .expect("valid chord"),
        repeat,
    }
}

#[test]
fn winit_chord_emission_and_case() {
    let character = |text: &str| Key::Character(text.into());
    let control = ModifiersState::CONTROL;
    let shift = ModifiersState::SHIFT;
    let alt = ModifiersState::ALT;
    let super_key = ModifiersState::SUPER;
    assert_eq!(
        map_key(
            &character("a"),
            Some("a"),
            ElementState::Pressed,
            false,
            control,
        ),
        Some(chord(
            BindingKey::Char('a'),
            false,
            true,
            false,
            false,
            false
        ))
    );
    assert_eq!(
        map_key(
            &character("z"),
            Some("z"),
            ElementState::Pressed,
            false,
            control,
        ),
        Some(chord(
            BindingKey::Char('z'),
            false,
            true,
            false,
            false,
            false
        ))
    );
    assert_eq!(
        map_key(
            &character("y"),
            Some("y"),
            ElementState::Pressed,
            true,
            control,
        ),
        Some(chord(
            BindingKey::Char('y'),
            false,
            true,
            false,
            false,
            true
        ))
    );
    assert_eq!(
        map_key(
            &character("z"),
            Some("z"),
            ElementState::Pressed,
            false,
            control | shift,
        ),
        Some(chord(
            BindingKey::Char('z'),
            true,
            true,
            false,
            false,
            false
        ))
    );
    for name in ["c", "x", "v", "q"] {
        let expected = name.chars().next().expect("letter");
        assert_eq!(
            map_key(
                &character(name),
                Some(name),
                ElementState::Pressed,
                false,
                control,
            ),
            Some(chord(
                BindingKey::Char(expected),
                false,
                true,
                false,
                false,
                false
            )),
            "control+{name} must emit a chord"
        );
    }
    assert_eq!(
        map_key(
            &character("A"),
            Some("A"),
            ElementState::Pressed,
            false,
            control | shift,
        ),
        Some(chord(
            BindingKey::Char('a'),
            true,
            true,
            false,
            false,
            false
        ))
    );
    assert_eq!(
        map_key(
            &character("z"),
            Some("z"),
            ElementState::Pressed,
            false,
            control | alt,
        ),
        Some(chord(
            BindingKey::Char('z'),
            false,
            true,
            true,
            false,
            false
        ))
    );
    assert_eq!(
        map_key(
            &character("x"),
            Some("x"),
            ElementState::Pressed,
            false,
            alt,
        ),
        Some(chord(
            BindingKey::Char('x'),
            false,
            false,
            true,
            false,
            false
        ))
    );
    assert_eq!(
        map_key(
            &character("x"),
            Some("x"),
            ElementState::Pressed,
            false,
            super_key,
        ),
        Some(chord(
            BindingKey::Char('x'),
            false,
            false,
            false,
            true,
            false
        ))
    );
    for name in ["ab", "\u{e9}", "1", ""] {
        assert_eq!(
            map_key(
                &character(name),
                None,
                ElementState::Pressed,
                false,
                control,
            ),
            None,
            "control+{name:?} must be swallowed"
        );
    }
    assert_eq!(
        map_key(
            &named(NamedKey::ArrowLeft),
            None,
            ElementState::Pressed,
            false,
            control,
        ),
        Some(chord(
            BindingKey::Named(EditKey::Left),
            false,
            true,
            false,
            false,
            false
        ))
    );
    assert_eq!(
        map_key(
            &named(NamedKey::Backspace),
            None,
            ElementState::Pressed,
            false,
            control,
        ),
        Some(chord(
            BindingKey::Named(EditKey::Backspace),
            false,
            true,
            false,
            false,
            false
        ))
    );
    assert_eq!(
        map_key(
            &named(NamedKey::Delete),
            None,
            ElementState::Pressed,
            false,
            control,
        ),
        Some(chord(
            BindingKey::Named(EditKey::Delete),
            false,
            true,
            false,
            false,
            false
        ))
    );
    assert_eq!(
        map_key(
            &named(NamedKey::Tab),
            None,
            ElementState::Pressed,
            false,
            control | shift,
        ),
        Some(chord(
            BindingKey::Named(EditKey::BackTab),
            true,
            true,
            false,
            false,
            false
        ))
    );
    assert_eq!(
        map_key(
            &named(NamedKey::Tab),
            None,
            ElementState::Pressed,
            false,
            control,
        ),
        Some(chord(
            BindingKey::Named(EditKey::Tab),
            false,
            true,
            false,
            false,
            false
        ))
    );
    assert_eq!(
        map_key(
            &named(NamedKey::Control),
            None,
            ElementState::Pressed,
            false,
            control,
        ),
        None
    );
    assert_eq!(
        map_key(
            &character("a"),
            Some("a"),
            ElementState::Released,
            false,
            control,
        ),
        None
    );
    assert_eq!(
        map_key(
            &named(NamedKey::ArrowLeft),
            None,
            ElementState::Pressed,
            false,
            shift,
        ),
        Some(HostInputEvent::Key {
            key: Some(EditKey::Left),
            text: None,
            repeat: false,
        })
    );
    assert_eq!(
        map_key(
            &character("a"),
            Some("a"),
            ElementState::Pressed,
            false,
            ModifiersState::empty(),
        ),
        Some(HostInputEvent::Key {
            key: None,
            text: Some("a".into()),
            repeat: false,
        })
    );
}

#[test]
fn winit_pointer_tap_vs_live_drag() {
    let cursor_event = |x: f64, y: f64| WindowEvent::CursorMoved {
        device_id: DeviceId::dummy(),
        position: PhysicalPosition::new(x, y),
    };
    let mouse = |state: ElementState, button: MouseButton| WindowEvent::MouseInput {
        device_id: DeviceId::dummy(),
        state,
        button,
    };
    let mut state = WinitInputState::new();
    assert_eq!(state.translate(&cursor_event(10.0, 10.0)), None);
    assert_eq!(
        state.translate(&mouse(ElementState::Pressed, MouseButton::Left)),
        None
    );
    assert_eq!(state.translate(&cursor_event(13.0, 11.0)), None);
    assert_eq!(
        state.translate(&mouse(ElementState::Released, MouseButton::Left)),
        Some(HostInputEvent::PointerTap { x: 13.0, y: 11.0 })
    );
    assert_eq!(
        state.translate(&mouse(ElementState::Released, MouseButton::Left)),
        None
    );

    let mut drag = WinitInputState::new();
    assert_eq!(drag.translate(&cursor_event(20.0, 20.0)), None);
    assert_eq!(
        drag.translate(&mouse(ElementState::Pressed, MouseButton::Left)),
        None
    );
    assert_eq!(
        drag.translate(&cursor_event(20.0 + DRAG_THRESHOLD_PX as f64, 20.0)),
        Some(HostInputEvent::PointerDrag {
            start_x: 20.0,
            start_y: 20.0,
            x: 20.0 + DRAG_THRESHOLD_PX,
            y: 20.0,
        })
    );
    assert_eq!(
        drag.translate(&cursor_event(30.0, 22.0)),
        Some(HostInputEvent::PointerDrag {
            start_x: 20.0,
            start_y: 20.0,
            x: 30.0,
            y: 22.0,
        })
    );
    assert_eq!(
        drag.translate(&mouse(ElementState::Released, MouseButton::Left)),
        Some(HostInputEvent::PointerDrag {
            start_x: 20.0,
            start_y: 20.0,
            x: 30.0,
            y: 22.0,
        })
    );
    assert_eq!(
        drag.translate(&mouse(ElementState::Released, MouseButton::Left)),
        None
    );

    let mut right = WinitInputState::new();
    assert_eq!(right.translate(&cursor_event(5.0, 5.0)), None);
    assert_eq!(
        right.translate(&mouse(ElementState::Pressed, MouseButton::Right)),
        None
    );
    assert_eq!(right.translate(&cursor_event(40.0, 40.0)), None);
    assert_eq!(
        right.translate(&mouse(ElementState::Released, MouseButton::Right)),
        None
    );
    assert_eq!(
        right.translate(&mouse(ElementState::Pressed, MouseButton::Middle)),
        None
    );
}
