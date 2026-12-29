//! CEF OSR frame and input forwarding APIs.

use cef::*;
use omnilet_webview::WebviewError;

use crate::CefBackend;

mod boot;
pub mod input_map;
#[cfg(test)]
mod tests;

pub use boot::{injected_boot_failure, map_initialize_result};
pub use input_map::{
    OsrClickSpec, OsrKey, OsrKeyMapping, OsrModifiers, OsrMouseButton, OsrMouseSpec,
    OsrPreeditSpec, map_ime_commit, map_ime_preedit, map_key_event, map_mouse_click,
    map_mouse_event,
};

/// Full offscreen-painted frame converted from CEF BGRA to RGBA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OsrFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl OsrFrame {
    pub fn len(&self) -> usize {
        self.rgba.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rgba.is_empty()
    }
}

/// Validate a CEF OSR device scale factor.
pub fn validate_device_scale(scale: f32) -> Result<f32, String> {
    if !scale.is_finite() || scale <= 0.0 {
        return Err("invalid device scale factor".into());
    }
    Ok(scale)
}

/// Physical OSR paint dimensions for logical view bounds at a device scale.
pub fn physical_osr_size(width: u32, height: u32, scale: f32) -> Result<(u32, u32), String> {
    let scale = validate_device_scale(scale)?;
    Ok((
        (width as f64 * scale as f64).round() as u32,
        (height as f64 * scale as f64).round() as u32,
    ))
}

/// Convert CEF's BGRA paint buffer to RGBA with strict dimension/length checks.
pub fn bgra_to_rgba(width: i32, height: i32, bytes: &[u8]) -> Option<Vec<u8>> {
    if width <= 0 || height <= 0 {
        return None;
    }
    let pixels = (width as usize).checked_mul(height as usize)?;
    let expected = pixels.checked_mul(4)?;
    if bytes.len() != expected {
        return None;
    }
    let mut rgba = Vec::with_capacity(expected);
    for chunk in bytes.chunks_exact(4) {
        rgba.push(chunk[2]);
        rgba.push(chunk[1]);
        rgba.push(chunk[0]);
        rgba.push(chunk[3]);
    }
    Some(rgba)
}

fn lifecycle(message: impl Into<String>) -> WebviewError {
    WebviewError::Lifecycle(message.into())
}

impl CefBackend {
    pub fn osr_frame_rgba(&self) -> Option<OsrFrame> {
        let guard = self.last_frame.lock().ok()?;
        let (bytes, width, height) = guard.as_ref()?;
        let rgba = bgra_to_rgba(*width, *height, bytes)?;
        Some(OsrFrame {
            width: *width as u32,
            height: *height as u32,
            rgba,
        })
    }

    pub fn osr_mouse_move(
        &self,
        x: i32,
        y: i32,
        modifiers: OsrModifiers,
    ) -> Result<(), WebviewError> {
        let spec = map_mouse_event(x, y, modifiers).map_err(lifecycle)?;
        let event = MouseEvent {
            x: spec.x,
            y: spec.y,
            modifiers: spec.modifiers,
        };
        self.host()?.send_mouse_move_event(Some(&event), 0);
        Ok(())
    }

    pub fn osr_mouse_leave(
        &self,
        x: i32,
        y: i32,
        modifiers: OsrModifiers,
    ) -> Result<(), WebviewError> {
        let spec = map_mouse_event(x, y, modifiers).map_err(lifecycle)?;
        let event = MouseEvent {
            x: spec.x,
            y: spec.y,
            modifiers: spec.modifiers,
        };
        self.host()?.send_mouse_move_event(Some(&event), 1);
        Ok(())
    }

    pub fn osr_mouse_click(
        &self,
        button: OsrMouseButton,
        x: i32,
        y: i32,
        modifiers: OsrModifiers,
        down: bool,
    ) -> Result<(), WebviewError> {
        let spec = map_mouse_event(x, y, modifiers).map_err(lifecycle)?;
        let click = map_mouse_click(button, down);
        let event = MouseEvent {
            x: spec.x,
            y: spec.y,
            modifiers: spec.modifiers,
        };
        let cef_button = match button {
            OsrMouseButton::Left => MouseButtonType::LEFT,
            OsrMouseButton::Middle => MouseButtonType::MIDDLE,
            OsrMouseButton::Right => MouseButtonType::RIGHT,
        };
        self.host()?
            .send_mouse_click_event(Some(&event), cef_button, click.mouse_up, 1);
        Ok(())
    }

    pub fn osr_key_raw(
        &self,
        key: OsrKey,
        modifiers: OsrModifiers,
        kind: OsrKeyKind,
    ) -> Result<(), WebviewError> {
        let mapping = map_key_event(key, modifiers).map_err(lifecycle)?;
        let event = KeyEvent {
            type_: match kind {
                OsrKeyKind::RawKeyDown => KeyEventType::RAWKEYDOWN,
                OsrKeyKind::KeyDown => KeyEventType::KEYDOWN,
                OsrKeyKind::Char => KeyEventType::CHAR,
                OsrKeyKind::KeyUp => KeyEventType::KEYUP,
            },
            modifiers: mapping.modifiers,
            windows_key_code: mapping.windows_key_code,
            character: match kind {
                OsrKeyKind::Char | OsrKeyKind::KeyDown => mapping.character,
                _ => 0,
            },
            unmodified_character: mapping.unmodified_character,
            ..Default::default()
        };
        self.host()?.send_key_event(Some(&event));
        Ok(())
    }

    pub fn osr_key_press(
        &self,
        key: OsrKey,
        modifiers: OsrModifiers,
    ) -> Result<(), WebviewError> {
        match key {
            OsrKey::Char(_) => {
                self.osr_key_raw(key, modifiers, OsrKeyKind::KeyDown)?;
                self.osr_key_raw(key, modifiers, OsrKeyKind::Char)?;
            }
            _ => self.osr_key_raw(key, modifiers, OsrKeyKind::RawKeyDown)?,
        }
        self.osr_key_raw(key, modifiers, OsrKeyKind::KeyUp)
    }

    pub fn osr_ime_preedit(
        &self,
        text: &str,
        cursor: Option<usize>,
    ) -> Result<(), WebviewError> {
        if text.is_empty() {
            return self.osr_ime_cancel();
        }
        let spec = map_ime_preedit(text, cursor).map_err(lifecycle)?;
        let cef_text = CefString::from(spec.text.as_str());
        let underline = CompositionUnderline {
            range: Range {
                from: spec.underline_from,
                to: spec.underline_to,
            },
            color: 0xFF00_0000,
            background_color: 0,
            thick: 1,
            style: CompositionUnderlineStyle::SOLID,
            ..Default::default()
        };
        let underlines = [underline];
        let selection = Range {
            from: spec.selection_from,
            to: spec.selection_to,
        };
        self.host()?.ime_set_composition(
            Some(&cef_text),
            Some(&underlines),
            None,
            Some(&selection),
        );
        Ok(())
    }

    pub fn osr_ime_commit(&self, text: &str) -> Result<(), WebviewError> {
        let text = map_ime_commit(text).map_err(lifecycle)?;
        let cef_text = CefString::from(text.as_str());
        self.host()?.ime_commit_text(Some(&cef_text), None, -1);
        Ok(())
    }

    pub fn osr_ime_cancel(&self) -> Result<(), WebviewError> {
        self.host()?.ime_cancel_composition();
        Ok(())
    }

    pub fn osr_set_focus(&mut self, focused: bool) -> Result<(), WebviewError> {
        if let Ok(host) = self.host() {
            host.set_focus(i32::from(focused));
        } else if self.has_live_or_pending() {
            self.pending_focus = Some(focused);
        } else {
            return Err(WebviewError::Lifecycle("no browser".into()));
        }
        Ok(())
    }

    pub fn osr_set_hidden(&mut self, hidden: bool) -> Result<(), WebviewError> {
        if let Ok(host) = self.host() {
            host.was_hidden(i32::from(hidden));
        } else if self.has_live_or_pending() {
            self.pending_hidden = Some(hidden);
        } else {
            return Err(WebviewError::Lifecycle("no browser".into()));
        }
        Ok(())
    }

    pub fn osr_pump(&mut self) -> Result<(), WebviewError> {
        do_message_loop_work();
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsrKeyKind {
    RawKeyDown,
    KeyDown,
    Char,
    KeyUp,
}
