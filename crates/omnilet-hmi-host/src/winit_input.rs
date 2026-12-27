//! Track H D8: thin winit event conversion edge for the host input adapter.
pub use crate::host_input::DRAG_THRESHOLD_PX;
use crate::host_input::{EditKey, HostImeEvent, HostInputEvent, HostModifiers, HostShortcut};
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, Ime, MouseButton, WindowEvent};
use winit::keyboard::{Key, ModifiersState, NamedKey};

pub struct WinitInputState {
    cursor: PhysicalPosition<f64>,
    left_pressed: bool,
    press_position: Option<PhysicalPosition<f64>>,
    drag_active: bool,
    modifiers: ModifiersState,
}

impl Default for WinitInputState {
    fn default() -> Self {
        Self::new()
    }
}

fn clean_text(text: &str) -> Option<String> {
    if text.is_empty() || text.chars().any(char::is_control) {
        None
    } else {
        Some(text.to_string())
    }
}

fn map_shortcut(
    logical_key: &Key,
    repeat: bool,
    modifiers: ModifiersState,
) -> Option<HostInputEvent> {
    let Key::Character(name) = logical_key else {
        return None;
    };
    let mut chars = name.chars();
    let ch = chars.next()?.to_ascii_lowercase();
    if chars.next().is_some() {
        return None;
    }
    let shortcut = match (ch, modifiers.shift_key()) {
        ('a', false) => HostShortcut::SelectAll,
        ('z', false) => HostShortcut::Undo,
        ('z', true) => HostShortcut::Redo,
        ('y', false) => HostShortcut::Redo,
        _ => return None,
    };
    Some(HostInputEvent::Shortcut { shortcut, repeat })
}

fn map_key(
    logical_key: &Key,
    text: Option<&str>,
    state: ElementState,
    repeat: bool,
    modifiers: ModifiersState,
) -> Option<HostInputEvent> {
    if state == ElementState::Released {
        return None;
    }
    if modifiers.control_key() {
        if modifiers.alt_key() || modifiers.super_key() {
            return None;
        }
        return map_shortcut(logical_key, repeat, modifiers);
    }
    if modifiers.alt_key() || modifiers.super_key() {
        return None;
    }
    let key = match logical_key {
        Key::Named(NamedKey::Enter) => Some(EditKey::Enter),
        Key::Named(NamedKey::Tab) => {
            if modifiers.shift_key() {
                Some(EditKey::BackTab)
            } else {
                Some(EditKey::Tab)
            }
        }
        Key::Named(NamedKey::Backspace) => Some(EditKey::Backspace),
        Key::Named(NamedKey::Delete) => Some(EditKey::Delete),
        Key::Named(NamedKey::ArrowLeft) => Some(EditKey::Left),
        Key::Named(NamedKey::ArrowRight) => Some(EditKey::Right),
        Key::Named(NamedKey::Home) => Some(EditKey::Home),
        Key::Named(NamedKey::End) => Some(EditKey::End),
        Key::Named(NamedKey::Escape) => Some(EditKey::Escape),
        Key::Named(NamedKey::Alt | NamedKey::Control | NamedKey::Super) => return None,
        _ => None,
    };
    if let Some(key) = key {
        return Some(HostInputEvent::Key {
            key: Some(key),
            text: None,
            repeat,
        });
    }
    let text = text.and_then(clean_text)?;
    Some(HostInputEvent::Key {
        key: None,
        text: Some(text),
        repeat,
    })
}

impl WinitInputState {
    pub fn new() -> Self {
        Self {
            cursor: PhysicalPosition::new(0.0, 0.0),
            left_pressed: false,
            press_position: None,
            drag_active: false,
            modifiers: ModifiersState::empty(),
        }
    }

    pub fn translate(&mut self, event: &WindowEvent) -> Option<HostInputEvent> {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = *position;
                if !self.left_pressed {
                    return None;
                }
                let start = self.press_position.unwrap_or(*position);
                if self.drag_active {
                    return Some(HostInputEvent::PointerDrag {
                        start_x: start.x as f32,
                        start_y: start.y as f32,
                        x: position.x as f32,
                        y: position.y as f32,
                    });
                }
                let dx = position.x - start.x;
                let dy = position.y - start.y;
                let threshold = f64::from(DRAG_THRESHOLD_PX);
                if dx * dx + dy * dy >= threshold * threshold {
                    self.drag_active = true;
                    return Some(HostInputEvent::PointerDrag {
                        start_x: start.x as f32,
                        start_y: start.y as f32,
                        x: position.x as f32,
                        y: position.y as f32,
                    });
                }
                None
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                ElementState::Pressed => {
                    self.left_pressed = true;
                    self.press_position = Some(self.cursor);
                    self.drag_active = false;
                    None
                }
                ElementState::Released => {
                    if self.left_pressed {
                        self.left_pressed = false;
                        let start = self.press_position.take();
                        let was_drag = self.drag_active;
                        self.drag_active = false;
                        if was_drag && let Some(start) = start {
                            Some(HostInputEvent::PointerDrag {
                                start_x: start.x as f32,
                                start_y: start.y as f32,
                                x: self.cursor.x as f32,
                                y: self.cursor.y as f32,
                            })
                        } else {
                            Some(HostInputEvent::PointerTap {
                                x: self.cursor.x as f32,
                                y: self.cursor.y as f32,
                            })
                        }
                    } else {
                        None
                    }
                }
            },
            WindowEvent::MouseInput { .. } => None,
            WindowEvent::KeyboardInput { event, .. } => map_key(
                &event.logical_key,
                event.text.as_deref(),
                event.state,
                event.repeat,
                self.modifiers,
            ),
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
                Some(HostInputEvent::Modifiers(HostModifiers {
                    shift: self.modifiers.shift_key(),
                    control: self.modifiers.control_key(),
                    alt: self.modifiers.alt_key(),
                    super_key: self.modifiers.super_key(),
                }))
            }
            WindowEvent::Ime(ime) => Some(HostInputEvent::Ime(match ime {
                Ime::Enabled => HostImeEvent::Enabled,
                Ime::Preedit(text, cursor) => HostImeEvent::Preedit {
                    text: text.clone(),
                    cursor: cursor.map(|(start, _end)| start),
                },
                Ime::Commit(text) => HostImeEvent::Commit(text.clone()),
                Ime::Disabled => HostImeEvent::Disabled,
            })),
            WindowEvent::Focused(focused) => Some(HostInputEvent::Focused(*focused)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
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
    #[test]
    fn winit_shortcut_allowlist_and_ctrl_noop() {
        use crate::host_input::HostShortcut;
        let character = |text: &str| Key::Character(text.into());
        let control = ModifiersState::CONTROL;
        let shift = ModifiersState::SHIFT;
        assert_eq!(
            map_key(
                &character("a"),
                Some("a"),
                ElementState::Pressed,
                false,
                control,
            ),
            Some(HostInputEvent::Shortcut {
                shortcut: HostShortcut::SelectAll,
                repeat: false,
            })
        );
        assert_eq!(
            map_key(
                &character("z"),
                Some("z"),
                ElementState::Pressed,
                false,
                control,
            ),
            Some(HostInputEvent::Shortcut {
                shortcut: HostShortcut::Undo,
                repeat: false,
            })
        );
        assert_eq!(
            map_key(
                &character("y"),
                Some("y"),
                ElementState::Pressed,
                true,
                control,
            ),
            Some(HostInputEvent::Shortcut {
                shortcut: HostShortcut::Redo,
                repeat: true,
            })
        );
        assert_eq!(
            map_key(
                &character("z"),
                Some("z"),
                ElementState::Pressed,
                false,
                control | shift,
            ),
            Some(HostInputEvent::Shortcut {
                shortcut: HostShortcut::Redo,
                repeat: false,
            })
        );
        for key in ["c", "x", "v", "q"] {
            assert_eq!(
                map_key(
                    &character(key),
                    Some(key),
                    ElementState::Pressed,
                    false,
                    control,
                ),
                None,
                "control+{key} must be swallowed"
            );
        }
        assert_eq!(
            map_key(
                &character("a"),
                Some("A"),
                ElementState::Pressed,
                false,
                control | shift,
            ),
            None
        );
        assert_eq!(
            map_key(
                &character("y"),
                Some("Y"),
                ElementState::Pressed,
                false,
                control | shift,
            ),
            None
        );
        assert_eq!(
            map_key(
                &character("z"),
                Some("z"),
                ElementState::Pressed,
                false,
                control | ModifiersState::ALT,
            ),
            None
        );
        for modifier in [ModifiersState::ALT, ModifiersState::SUPER] {
            assert_eq!(
                map_key(
                    &character("x"),
                    Some("x"),
                    ElementState::Pressed,
                    false,
                    modifier,
                ),
                None
            );
            assert_eq!(
                map_key(
                    &character("x"),
                    Some("x"),
                    ElementState::Pressed,
                    false,
                    modifier | shift,
                ),
                None
            );
        }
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
}
