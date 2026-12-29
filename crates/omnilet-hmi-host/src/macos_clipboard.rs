//! macOS NSPasteboard clipboard backend.

use std::sync::{Mutex, OnceLock};

use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::NSString;

use crate::clipboard::{ClipboardBackend, ClipboardError};

fn pasteboard_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

pub const NO_TEXT_MESSAGE: &str = "macos pasteboard has no text";

/// Native macOS clipboard backend over one named or general NSPasteboard.
pub struct MacClipboardBackend {
    name: Option<String>,
}

impl MacClipboardBackend {
    pub fn new() -> Self {
        Self { name: None }
    }

    pub fn with_pasteboard_name(name: &str) -> Self {
        Self {
            name: Some(name.to_string()),
        }
    }

    pub fn pasteboard_name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    fn pasteboard(&self) -> objc2::rc::Retained<NSPasteboard> {
        match self.name.as_deref() {
            Some(name) => {
                let ns_name = NSString::from_str(name);
                NSPasteboard::pasteboardWithName(&ns_name)
            }
            None => NSPasteboard::generalPasteboard(),
        }
    }
}

impl Default for MacClipboardBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl ClipboardBackend for MacClipboardBackend {
    fn read_text(&mut self) -> Result<Option<String>, ClipboardError> {
        let _guard = pasteboard_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let pasteboard = self.pasteboard();
        let string_type = unsafe { NSPasteboardTypeString };
        match pasteboard.stringForType(string_type) {
            Some(text) => Ok(Some(text.to_string())),
            None => Err(ClipboardError::Unavailable(NO_TEXT_MESSAGE.to_string())),
        }
    }

    fn write_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        let _guard = pasteboard_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let pasteboard = self.pasteboard();
        pasteboard.clearContents();
        let ns_text = NSString::from_str(text);
        let string_type = unsafe { NSPasteboardTypeString };
        if pasteboard.setString_forType(&ns_text, string_type) {
            Ok(())
        } else {
            Err(ClipboardError::Io(
                "failed to write macOS pasteboard".to_string(),
            ))
        }
    }
}
