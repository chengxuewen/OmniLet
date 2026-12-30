//! Track H D11: clipboard backend contract and internal/system clipboard facade.
use std::fmt;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardError {
    Unavailable(String),
    Io(String),
}
impl fmt::Display for ClipboardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(message) => write!(f, "clipboard unavailable: {message}"),
            Self::Io(message) => write!(f, "clipboard io error: {message}"),
        }
    }
}
impl std::error::Error for ClipboardError {}
pub trait ClipboardBackend: Send {
    fn read_text(&mut self) -> Result<Option<String>, ClipboardError>;
    fn write_text(&mut self, text: &str) -> Result<(), ClipboardError>;
}
pub struct HostClipboard {
    internal: Option<String>,
    backend: Option<Box<dyn ClipboardBackend>>,
}
impl fmt::Debug for HostClipboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HostClipboard")
            .field("internal", &self.internal)
            .field("has_backend", &self.backend.is_some())
            .finish()
    }
}
impl Default for HostClipboard {
    fn default() -> Self {
        Self::new()
    }
}
/// Platform default system clipboard backend.
#[cfg(all(feature = "desktop", target_os = "macos"))]
pub fn platform_clipboard_backend() -> Box<dyn ClipboardBackend> {
    Box::new(crate::macos_clipboard::MacClipboardBackend::new())
}

/// Platform default system clipboard backend.
#[cfg(all(feature = "desktop", not(target_os = "macos")))]
pub fn platform_clipboard_backend() -> Box<dyn ClipboardBackend> {
    Box::new(crate::x11_clipboard::X11ClipboardBackend::new())
}

/// Stable name of the platform default clipboard backend.
pub fn platform_clipboard_backend_name() -> &'static str {
    if !cfg!(feature = "desktop") {
        "none"
    } else if cfg!(target_os = "macos") {
        "nspasteboard"
    } else {
        "x11"
    }
}

impl HostClipboard {
    pub fn new() -> Self {
        Self {
            internal: None,
            backend: None,
        }
    }
    pub fn with_backend(backend: Box<dyn ClipboardBackend>) -> Self {
        Self {
            internal: None,
            backend: Some(backend),
        }
    }
    pub fn internal(&self) -> Option<&str> {
        self.internal.as_deref()
    }
    pub fn write(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.internal = Some(text.to_string());
        if let Some(backend) = self.backend.as_deref_mut() {
            let _ = backend.write_text(text);
        }
    }
    pub fn read(&mut self) -> Option<String> {
        if let Some(backend) = self.backend.as_deref_mut()
            && let Ok(Some(text)) = backend.read_text()
            && !text.is_empty()
        {
            return Some(text);
        }
        self.internal.clone().filter(|text| !text.is_empty())
    }
}
