//! Mode router: whole-body Native/Web switching, focus release and fallback.

use std::path::{Path, PathBuf};

use omnilet_hmi_host::host_input::{HostInputEvent, HostWindowAction};

use crate::native_view::NativeView;
use crate::shell::{AppMode, Shell, TOP_BAR_HEIGHT, WINDOW_HEIGHT, WINDOW_WIDTH, UiRect};
use crate::GalleryError;

/// How a web engine presents its content in the gallery window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebPresentation {
    /// CPU-rendered RGBA frames composed into the gallery body (CEF OSR).
    Frame,
    /// Native platform subview clipped to the body rect (WKWebView).
    NativeView,
}

/// Probe result reported by a web engine.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WebProbe {
    pub loaded: bool,
    pub served: usize,
    pub bridge_ok: bool,
    pub state: Option<String>,
}

/// A physical-pixel frame captured from a web engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub trait WebBackendPort {
    fn load(&mut self, web_dir: &Path) -> Result<(), GalleryError>;
    fn pump(&mut self) -> Result<(), GalleryError>;
    fn frame_rgba(&self) -> Option<&[u8]>;
    fn set_active(&mut self, active: bool) -> Result<(), GalleryError>;
    fn handle_input(&mut self, event: HostInputEvent) -> Result<(), GalleryError>;
    fn served_hits(&self) -> usize;
    fn presentation(&self) -> WebPresentation;
    fn set_body_bounds(&mut self, bounds: UiRect) -> Result<(), GalleryError>;
    fn focus(&mut self, focused: bool) -> Result<(), GalleryError>;
    fn probe_state(&mut self) -> Result<WebProbe, GalleryError>;
    fn snapshot_rgba(&mut self) -> Result<CapturedFrame, GalleryError>;
}

/// Translate window coordinates to body-relative coordinates below the top bar.
pub fn to_body_coords(x: f64, y: f64) -> Option<(f32, f32)> {
    if x < 0.0
        || x >= f64::from(WINDOW_WIDTH)
        || y < f64::from(TOP_BAR_HEIGHT)
        || y >= f64::from(WINDOW_HEIGHT)
    {
        return None;
    }
    Some((x as f32, (y - f64::from(TOP_BAR_HEIGHT)) as f32))
}

pub struct ModeRouter {
    shell: Shell,
    native: NativeView,
    web: Box<dyn WebBackendPort>,
    web_dir: PathBuf,
    web_loaded: bool,
}

impl ModeRouter {
    pub fn new(
        shell: Shell,
        native: NativeView,
        web: Box<dyn WebBackendPort>,
        web_dir: PathBuf,
    ) -> Self {
        Self {
            shell,
            native,
            web,
            web_dir,
            web_loaded: false,
        }
    }

    pub fn shell(&self) -> &Shell {
        &self.shell
    }

    pub fn shell_mut(&mut self) -> &mut Shell {
        &mut self.shell
    }

    pub fn native(&self) -> &NativeView {
        &self.native
    }

    pub fn native_mut(&mut self) -> &mut NativeView {
        &mut self.native
    }

    pub fn web_loaded(&self) -> bool {
        self.web_loaded
    }

    pub fn mode(&self) -> AppMode {
        self.shell.mode()
    }

    fn fallback_to_native(&mut self, reason: &str) {
        if self.web_loaded {
            let _ = self.web.set_active(false);
        }
        self.shell.set_mode(AppMode::Native);
        self.shell.set_status(format!("Web fallback: {reason}"));
        let _ = self.native.handle(HostInputEvent::Focused(true));
    }

    pub fn switch_mode(&mut self, target: AppMode) -> Result<Vec<HostWindowAction>, GalleryError> {
        let current = self.shell.mode();
        if current == target {
            return Ok(Vec::new());
        }
        let mut actions = Vec::new();
        match current {
            AppMode::Native => {
                let released = self.native.release_focus()?;
                actions.extend(released.actions);
            }
            AppMode::Web => {
                if let Err(error) = self.web.set_active(false) {
                    self.fallback_to_native(&error.to_string());
                    return Err(error);
                }
            }
        }
        match target {
            AppMode::Web => {
                if !self.web_loaded {
                    if let Err(error) = self.web.load(&self.web_dir) {
                        self.fallback_to_native(&error.to_string());
                        return Err(error);
                    }
                    self.web_loaded = true;
                }
                if let Err(error) = self.web.set_active(true) {
                    self.fallback_to_native(&error.to_string());
                    return Err(error);
                }
                self.shell.set_mode(AppMode::Web);
                if !self.shell.status().is_empty() {
                    self.shell.set_status("");
                }
            }
            AppMode::Native => {
                let focused = self.native.handle(HostInputEvent::Focused(true))?;
                actions.extend(focused.actions);
                self.shell.set_mode(AppMode::Native);
            }
        }
        Ok(actions)
    }

    pub fn pump(&mut self) -> Result<(), GalleryError> {
        if self.mode() != AppMode::Web {
            return Ok(());
        }
        if let Err(error) = self.web.pump() {
            self.fallback_to_native(&error.to_string());
            return Err(error);
        }
        Ok(())
    }

    /// Return the active body's RGBA frame, falling back to Native on web frame loss.
    pub fn active_body_frame(&mut self) -> Vec<u8> {
        if self.mode() == AppMode::Web {
            match self.web.frame_rgba() {
                Some(frame) if frame.len() == (crate::shell::BODY_WIDTH * crate::shell::BODY_HEIGHT * 4) as usize => {
                    return frame.to_vec();
                }
                Some(_) => self.fallback_to_native("web frame size mismatch"),
                None => self.fallback_to_native("web frame missing"),
            }
        }
        self.native.frame_rgba().to_vec()
    }

    pub fn route_body_input(
        &mut self,
        event: HostInputEvent,
    ) -> Result<Vec<HostWindowAction>, GalleryError> {
        match self.mode() {
            AppMode::Native => {
                let outcome = self.native.handle(event)?;
                Ok(outcome.actions)
            }
            AppMode::Web => {
                if let Err(error) = self.web.handle_input(event) {
                    self.fallback_to_native(&error.to_string());
                    return Err(error);
                }
                Ok(Vec::new())
            }
        }
    }

    pub fn web_served_hits(&self) -> usize {
        self.web.served_hits()
    }
}
