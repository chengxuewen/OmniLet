//! Mode router: whole-body Native/Web switching, focus release and fallback.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use omnilet_hmi_host::host_input::{HostInputEvent, HostWindowAction};

use crate::backend;
use crate::native_view::NativeView;
use crate::shell::{
    AppMode, BODY_HEIGHT, BODY_WIDTH, Shell, TOP_BAR_HEIGHT, WINDOW_HEIGHT, WINDOW_WIDTH, UiRect,
};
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
    /// Whether the engine has produced real content (false while loading).
    fn has_content(&self) -> bool {
        true
    }
    /// Native subviews hide while a shell overlay is open so the overlay is clickable.
    fn set_overlay_open(&mut self, _open: bool) -> Result<(), GalleryError> {
        Ok(())
    }
    /// Evaluate a JS expression that returns a JSON-serializable value.
    fn eval_script(&mut self, _script: &str) -> Result<(), GalleryError> {
        Ok(())
    }
    /// Take the latest evaluated JS result (JSON text).
    fn take_eval_result(&mut self) -> Option<String> {
        None
    }
    /// Monotonic frame counter for on-demand redraw decisions.
    fn paint_generation(&self) -> u64 {
        0
    }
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

pub type WebEngineFactory =
    Box<dyn FnMut(&str) -> Result<Box<dyn WebBackendPort>, GalleryError>>;

struct EngineSlot {
    backend: Box<dyn WebBackendPort>,
    loaded: bool,
}

pub struct ModeRouter {
    shell: Shell,
    native: NativeView,
    engines: BTreeMap<String, EngineSlot>,
    factory: Option<WebEngineFactory>,
    web_dir: PathBuf,
    scale: f32,
}

impl ModeRouter {
    pub fn new(
        mut shell: Shell,
        native: NativeView,
        web: Box<dyn WebBackendPort>,
        web_dir: PathBuf,
    ) -> Self {
        if shell.web_engines().is_empty() {
            shell.set_web_engines(vec![backend::default_web_engine_entry()]);
        }
        let engine_id = shell
            .active_engine_id()
            .unwrap_or(backend::default_web_engine_id())
            .to_string();
        let mut engines = BTreeMap::new();
        engines.insert(
            engine_id,
            EngineSlot {
                backend: web,
                loaded: false,
            },
        );
        Self {
            shell,
            native,
            engines,
            factory: None,
            web_dir,
            scale: 1.0,
        }
    }

    /// Construct a router that lazily creates engines through the supplied factory.
    pub fn with_engine_factory(
        mut shell: Shell,
        native: NativeView,
        factory: WebEngineFactory,
        web_dir: PathBuf,
    ) -> Self {
        if shell.web_engines().is_empty() {
            shell.set_web_engines(backend::probe_web_engines());
        }
        Self {
            shell,
            native,
            engines: BTreeMap::new(),
            factory: Some(factory),
            web_dir,
            scale: 1.0,
        }
    }

    pub fn set_scale(&mut self, scale: f32) {
        self.scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
    }

    pub fn scale(&self) -> f32 {
        self.scale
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

    fn current_engine_id(&self) -> String {
        self.shell
            .active_engine_id()
            .unwrap_or(backend::default_web_engine_id())
            .to_string()
    }

    pub fn web_loaded(&self) -> bool {
        self.engines
            .get(&self.current_engine_id())
            .is_some_and(|slot| slot.loaded)
    }

    pub fn mode(&self) -> AppMode {
        self.shell.mode()
    }

    pub fn web_backend_label(&self) -> &'static str {
        crate::anim_loop::backend_label(&self.current_engine_id())
    }

    fn body_bounds() -> UiRect {
        UiRect::new(0, TOP_BAR_HEIGHT as i32, BODY_WIDTH, BODY_HEIGHT)
    }

    fn ensure_engine_loaded(&mut self, id: &str) -> Result<(), GalleryError> {
        if self.engines.get(id).is_some_and(|slot| slot.loaded) {
            return Ok(());
        }
        if !self.engines.contains_key(id) {
            let backend = match self.factory.as_mut() {
                Some(factory) => factory(id)?,
                None => {
                    return Err(GalleryError::Web(format!(
                        "no web engine factory for {id}"
                    )));
                }
            };
            self.engines.insert(
                id.to_string(),
                EngineSlot {
                    backend,
                    loaded: false,
                },
            );
        }
        let slot = self
            .engines
            .get_mut(id)
            .ok_or_else(|| GalleryError::Web(format!("web engine {id} missing")))?;
        slot.backend.load(&self.web_dir)?;
        slot.backend.set_body_bounds(Self::body_bounds())?;
        slot.loaded = true;
        Ok(())
    }

    fn deactivate_engine(&mut self, id: &str) -> Result<(), GalleryError> {
        if let Some(slot) = self.engines.get_mut(id)
            && slot.loaded
        {
            slot.backend.set_active(false)?;
            slot.backend.focus(false)?;
        }
        Ok(())
    }

    fn activate_engine(&mut self, id: &str) -> Result<(), GalleryError> {
        let slot = self
            .engines
            .get_mut(id)
            .ok_or_else(|| GalleryError::Web(format!("web engine {id} missing")))?;
        slot.backend.set_body_bounds(Self::body_bounds())?;
        slot.backend.set_active(true)?;
        slot.backend.focus(true)?;
        Ok(())
    }

    fn fallback_to_native(&mut self, reason: &str) {
        let id = self.current_engine_id();
        let _ = self.deactivate_engine(&id);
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
                let id = self.current_engine_id();
                if let Err(error) = self.deactivate_engine(&id) {
                    self.fallback_to_native(&error.to_string());
                    return Err(error);
                }
            }
        }
        match target {
            AppMode::Web => {
                let id = self.current_engine_id();
                if let Err(error) = self.ensure_engine_loaded(&id) {
                    self.fallback_to_native(&error.to_string());
                    return Err(error);
                }
                if let Err(error) = self.activate_engine(&id) {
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

    /// Switch the active web engine, releasing focus/input on the previous one.
    pub fn select_web_engine(&mut self, id: &str) -> Result<bool, GalleryError> {
        let Some(entry) = self
            .shell
            .web_engines()
            .iter()
            .find(|entry| entry.id == id)
            .cloned()
        else {
            self.shell
                .set_status(format!("Web engine rejected: unknown engine '{id}'"));
            return Ok(false);
        };
        if !entry.enabled {
            self.shell.set_engine_overlay_open(false);
            self.shell.set_status(format!(
                "Web engine '{}' unavailable: {}",
                entry.label, entry.reason
            ));
            return Ok(false);
        }
        let previous = self.shell.active_engine_id().map(str::to_string);
        if previous.as_deref() == Some(id) {
            self.shell.set_engine_overlay_open(false);
            return Ok(true);
        }
        if self.shell.mode() == AppMode::Web
            && let Some(previous_id) = previous.as_deref()
            && let Err(error) = self.deactivate_engine(previous_id)
        {
            self.fallback_to_native(&error.to_string());
            return Err(error);
        }
        if !self.shell.select_engine(id) {
            self.shell.set_engine_overlay_open(false);
            self.shell
                .set_status(format!("Web engine '{id}' unavailable"));
            return Ok(false);
        }
        self.shell.set_engine_overlay_open(false);
        if self.shell.mode() == AppMode::Web {
            if let Err(error) = self
                .ensure_engine_loaded(id)
                .and_then(|()| self.activate_engine(id))
            {
                self.fallback_to_native(&error.to_string());
                return Err(error);
            }
            self.shell.set_status("");
        }
        Ok(true)
    }

    pub fn select_engine_entry(&mut self, index: usize) -> Result<bool, GalleryError> {
        let Some(entry) = self.shell.web_engines().get(index).cloned() else {
            self.shell.set_engine_overlay_open(false);
            return Ok(false);
        };
        if !entry.enabled {
            self.shell.set_engine_overlay_open(false);
            self.shell.set_status(format!(
                "Web engine '{}' unavailable: {}",
                entry.label, entry.reason
            ));
            return Ok(false);
        }
        self.select_web_engine(&entry.id)
    }

    pub fn pump(&mut self) -> Result<(), GalleryError> {
        if self.mode() != AppMode::Web {
            return Ok(());
        }
        let id = self.current_engine_id();
        let result = match self.engines.get_mut(&id) {
            Some(slot) if slot.loaded => slot.backend.pump(),
            _ => Ok(()),
        };
        if let Err(error) = result {
            self.fallback_to_native(&error.to_string());
            return Err(error);
        }
        Ok(())
    }

    /// Return the active body's RGBA frame, falling back to Native on web frame loss.
    pub fn active_body_frame(&mut self) -> Vec<u8> {
        if self.mode() == AppMode::Web {
            let id = self.current_engine_id();
            enum FrameOutcome {
                Frame(Vec<u8>),
                NativeView,
                Loading,
                SizeMismatch,
                Missing,
            }
            let (expected_width, expected_height) = (
                (f64::from(BODY_WIDTH) * f64::from(self.scale)).round() as usize,
                (f64::from(BODY_HEIGHT) * f64::from(self.scale)).round() as usize,
            );
            let expected_len = expected_width * expected_height * 4;
            let outcome = match self.engines.get(&id) {
                Some(slot) if slot.loaded => {
                    if slot.backend.presentation() == WebPresentation::NativeView {
                        FrameOutcome::NativeView
                    } else {
                        match slot.backend.frame_rgba() {
                            Some(frame) if frame.len() == expected_len => {
                                FrameOutcome::Frame(frame.to_vec())
                            }
                            Some(_) => FrameOutcome::SizeMismatch,
                            None if !slot.backend.has_content() => FrameOutcome::Loading,
                            None => FrameOutcome::Missing,
                        }
                    }
                }
                _ => FrameOutcome::Missing,
            };
            match outcome {
                FrameOutcome::Frame(frame) => return frame,
                FrameOutcome::NativeView | FrameOutcome::Loading => {
                    return self.native.frame_rgba().to_vec();
                }
                FrameOutcome::SizeMismatch => self.fallback_to_native("web frame size mismatch"),
                FrameOutcome::Missing => self.fallback_to_native("web frame missing"),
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
                let id = self.current_engine_id();
                let result = match self.engines.get_mut(&id) {
                    Some(slot) if slot.loaded => slot.backend.handle_input(event),
                    _ => Err(GalleryError::Web("web engine not loaded".into())),
                };
                if let Err(error) = result {
                    self.fallback_to_native(&error.to_string());
                    return Err(error);
                }
                Ok(Vec::new())
            }
        }
    }

    pub fn web_served_hits(&self) -> usize {
        let id = self.current_engine_id();
        self.engines
            .get(&id)
            .filter(|slot| slot.loaded)
            .map_or(0, |slot| slot.backend.served_hits())
    }

    pub fn active_paint_generation(&self) -> u64 {
        let id = self.current_engine_id();
        self.engines
            .get(&id)
            .filter(|slot| slot.loaded)
            .map_or(0, |slot| slot.backend.paint_generation())
    }

    /// Sync active engine native subview visibility with shell overlay state.
    pub fn sync_overlay_visibility(&mut self) {
        let open = self.shell.overlay_open();
        let id = self.current_engine_id();
        if let Some(slot) = self.engines.get_mut(&id)
            && slot.loaded
        {
            let _ = slot.backend.set_overlay_open(open);
        }
    }

    pub fn web_probe_state(&mut self) -> Result<WebProbe, GalleryError> {
        let id = self.current_engine_id();
        let slot = self
            .engines
            .get_mut(&id)
            .filter(|slot| slot.loaded)
            .ok_or_else(|| GalleryError::Web("web engine not loaded".into()))?;
        slot.backend.probe_state()
    }

    pub fn eval_web_script(&mut self, script: &str) -> Result<(), GalleryError> {
        let id = self.current_engine_id();
        let slot = self
            .engines
            .get_mut(&id)
            .filter(|slot| slot.loaded)
            .ok_or_else(|| GalleryError::Web("web engine not loaded".into()))?;
        slot.backend.eval_script(script)
    }

    pub fn take_web_eval_result(&mut self) -> Option<String> {
        let id = self.current_engine_id();
        self.engines
            .get_mut(&id)
            .and_then(|slot| slot.backend.take_eval_result())
    }
}
