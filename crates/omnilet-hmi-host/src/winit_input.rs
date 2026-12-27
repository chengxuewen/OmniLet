//! Track H D8: thin winit event conversion edge for the host input adapter.
pub use crate::host_input::DRAG_THRESHOLD_PX;
use crate::host_input::{EditKey, HostImeEvent, HostInputEvent, HostModifiers};
use crate::keymap::{BindingKey, KeyChord};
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

fn host_modifiers(modifiers: ModifiersState) -> HostModifiers {
    HostModifiers {
        shift: modifiers.shift_key(),
        control: modifiers.control_key(),
        alt: modifiers.alt_key(),
        super_key: modifiers.super_key(),
    }
}

fn map_chord(logical_key: &Key, repeat: bool, modifiers: ModifiersState) -> Option<HostInputEvent> {
    let key = match logical_key {
        Key::Character(name) => {
            let mut chars = name.chars();
            let ch = chars.next()?;
            if chars.next().is_some() || !ch.is_ascii_alphabetic() {
                return None;
            }
            BindingKey::Char(ch.to_ascii_lowercase())
        }
        Key::Named(NamedKey::Enter) => BindingKey::Named(EditKey::Enter),
        Key::Named(NamedKey::Tab) => BindingKey::Named(if modifiers.shift_key() {
            EditKey::BackTab
        } else {
            EditKey::Tab
        }),
        Key::Named(NamedKey::Backspace) => BindingKey::Named(EditKey::Backspace),
        Key::Named(NamedKey::Delete) => BindingKey::Named(EditKey::Delete),
        Key::Named(NamedKey::ArrowLeft) => BindingKey::Named(EditKey::Left),
        Key::Named(NamedKey::ArrowRight) => BindingKey::Named(EditKey::Right),
        Key::Named(NamedKey::Home) => BindingKey::Named(EditKey::Home),
        Key::Named(NamedKey::End) => BindingKey::Named(EditKey::End),
        Key::Named(NamedKey::Escape) => BindingKey::Named(EditKey::Escape),
        _ => return None,
    };
    let chord = KeyChord::new(key, host_modifiers(modifiers)).ok()?;
    Some(HostInputEvent::Chord { chord, repeat })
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
    if modifiers.control_key() || modifiers.alt_key() || modifiers.super_key() {
        return map_chord(logical_key, repeat, modifiers);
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
                Some(HostInputEvent::Modifiers(host_modifiers(self.modifiers)))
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
mod tests;
