//! Pure input mapping helpers for the CEF OSR forwarding layer.

pub const MAX_MOUSE_COORD: i32 = 8192;
pub const OSR_EVENTFLAG_SHIFT_DOWN: u32 = 2;
pub const OSR_EVENTFLAG_CONTROL_DOWN: u32 = 4;
pub const OSR_EVENTFLAG_ALT_DOWN: u32 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OsrModifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
}

impl OsrModifiers {
    pub fn flags(self) -> u32 {
        let mut flags = 0;
        if self.shift {
            flags |= OSR_EVENTFLAG_SHIFT_DOWN;
        }
        if self.control {
            flags |= OSR_EVENTFLAG_CONTROL_DOWN;
        }
        if self.alt {
            flags |= OSR_EVENTFLAG_ALT_DOWN;
        }
        flags
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsrMouseButton {
    Left,
    Middle,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OsrMouseSpec {
    pub x: i32,
    pub y: i32,
    pub modifiers: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OsrClickSpec {
    pub button: OsrMouseButton,
    pub mouse_up: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsrKey {
    Char(char),
    Enter,
    Backspace,
    Delete,
    Tab,
    Escape,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OsrKeyMapping {
    pub windows_key_code: i32,
    pub character: u16,
    pub unmodified_character: u16,
    pub modifiers: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OsrPreeditSpec {
    pub text: String,
    pub selection_from: u32,
    pub selection_to: u32,
    pub underline_from: u32,
    pub underline_to: u32,
}

fn named_key_code(key: OsrKey) -> Option<i32> {
    match key {
        OsrKey::Enter => Some(0x0D),
        OsrKey::Backspace => Some(0x08),
        OsrKey::Delete => Some(0x2E),
        OsrKey::Tab => Some(0x09),
        OsrKey::Escape => Some(0x1B),
        OsrKey::Left => Some(0x25),
        OsrKey::Up => Some(0x26),
        OsrKey::Right => Some(0x27),
        OsrKey::Down => Some(0x28),
        OsrKey::Home => Some(0x24),
        OsrKey::End => Some(0x23),
        OsrKey::Char(_) => None,
    }
}

pub fn map_mouse_event(
    x: i32,
    y: i32,
    modifiers: OsrModifiers,
) -> Result<OsrMouseSpec, String> {
    if !(0..=MAX_MOUSE_COORD).contains(&x) || !(0..=MAX_MOUSE_COORD).contains(&y) {
        return Err(format!("mouse coordinate out of range: ({x}, {y})"));
    }
    Ok(OsrMouseSpec {
        x,
        y,
        modifiers: modifiers.flags(),
    })
}

pub fn map_mouse_click(button: OsrMouseButton, down: bool) -> OsrClickSpec {
    OsrClickSpec {
        button,
        mouse_up: i32::from(!down),
    }
}

pub fn map_key_event(
    key: OsrKey,
    modifiers: OsrModifiers,
) -> Result<OsrKeyMapping, String> {
    let flags = modifiers.flags();
    if let Some(code) = named_key_code(key) {
        return Ok(OsrKeyMapping {
            windows_key_code: code,
            character: 0,
            unmodified_character: 0,
            modifiers: flags,
        });
    }
    let OsrKey::Char(ch) = key else {
        unreachable!();
    };
    if !ch.is_ascii() || ch.is_ascii_control() {
        return Err(format!(
            "key char {ch:?} is not a printable ASCII character (use IME for Unicode)"
        ));
    }
    let code = if ch.is_ascii_alphabetic() {
        ch.to_ascii_uppercase() as i32
    } else {
        ch as i32
    };
    let unit = ch as u16;
    let character = if modifiers.control || modifiers.alt {
        0
    } else if modifiers.shift && ch.is_ascii_alphabetic() {
        ch.to_ascii_uppercase() as u16
    } else {
        unit
    };
    Ok(OsrKeyMapping {
        windows_key_code: code,
        character,
        unmodified_character: unit,
        modifiers: flags,
    })
}

pub fn map_ime_preedit(text: &str, cursor: Option<usize>) -> Result<OsrPreeditSpec, String> {
    if text.is_empty() {
        return Err("empty preedit text".into());
    }
    if text.contains('\0') {
        return Err("preedit text contains NUL".into());
    }
    let char_count = text.chars().count();
    let cursor_chars = cursor.unwrap_or(char_count);
    if cursor_chars > char_count {
        return Err(format!(
            "preedit cursor {cursor_chars} exceeds char count {char_count}"
        ));
    }
    let selection: u32 = text
        .chars()
        .take(cursor_chars)
        .map(|ch| ch.len_utf16() as u32)
        .sum();
    let total: u32 = text.chars().map(|ch| ch.len_utf16() as u32).sum();
    Ok(OsrPreeditSpec {
        text: text.to_string(),
        selection_from: selection,
        selection_to: selection,
        underline_from: 0,
        underline_to: total,
    })
}

pub fn map_ime_commit(text: &str) -> Result<String, String> {
    if text.is_empty() {
        return Err("empty IME commit text".into());
    }
    if text.contains('\0') {
        return Err("IME commit text contains NUL".into());
    }
    Ok(text.to_string())
}
