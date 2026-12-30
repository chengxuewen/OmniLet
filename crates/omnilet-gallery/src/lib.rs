//! HMI gallery demo: single-window native/web gallery application.

pub mod anim_loop;
pub mod backend;
pub mod cli;
pub mod interactive_states;
#[cfg(target_os = "macos")]
pub mod macos_smoke;
pub mod mode_router;
pub mod native_view;
pub mod presenter;
pub mod shell;
pub mod smoke;
#[cfg(target_os = "macos")]
pub mod smoke_macos;
pub mod web_view;
#[cfg(target_os = "macos")]
pub mod web_wkwebview;
#[cfg(target_os = "linux")]
pub mod xtest_smoke;

pub use mode_router::{CapturedFrame, WebPresentation, WebProbe};

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GalleryError {
    NativeLoad(String),
    NativeInput(String),
    Web(String),
    WebEngine(String),
    Backend(String),
    Cli(String),
    Render(String),
    Io(String),
}

impl fmt::Display for GalleryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NativeLoad(message) => write!(f, "native load failed: {message}"),
            Self::NativeInput(message) => write!(f, "native input failed: {message}"),
            Self::Web(message) => write!(f, "web failed: {message}"),
            Self::WebEngine(message) => write!(f, "{message}"),
            Self::Backend(message) => write!(f, "backend failed: {message}"),
            Self::Cli(message) => write!(f, "{message}"),
            Self::Render(message) => write!(f, "render failed: {message}"),
            Self::Io(message) => write!(f, "io failed: {message}"),
        }
    }
}

impl std::error::Error for GalleryError {}

/// Canonical decimal scale without trailing zeros (`1`, `2`, `1.5`).
pub fn format_scale(scale: f32) -> String {
    if !scale.is_finite() || scale <= 0.0 {
        return "1".to_string();
    }
    let formatted = format!("{scale:.4}");
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}
