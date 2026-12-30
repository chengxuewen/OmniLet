//! Native HMI package view: DynamicSession + HostInputAdapter.

use std::fs;
use std::path::Path;

use omnilet_hmi_host::host_input::{
    HostInputAdapter, HostInputEvent, HostInputOutcome, HostModifiers,
};
use omnilet_hmi_host::keymap::KeymapPlatform;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::{InputCaretPixels, ViewportSize};

use crate::{GalleryError, shell};

pub const BODY_VIEWPORT: ViewportSize = ViewportSize {
    width: shell::BODY_WIDTH,
    height: shell::BODY_HEIGHT,
};

pub struct NativeView {
    session: DynamicSession,
    adapter: HostInputAdapter,
}

fn platform_adapter() -> HostInputAdapter {
    let adapter = HostInputAdapter::new_for_platform(KeymapPlatform::current());
    #[cfg(target_os = "macos")]
    let adapter = adapter.with_clipboard_backend(
        omnilet_hmi_host::clipboard::platform_clipboard_backend(),
    );
    adapter
}

impl NativeView {
    pub fn load(hmi_dir: &Path) -> Result<Self, GalleryError> {
        Self::load_with_scale(hmi_dir, 1.0)
    }

    pub fn load_with_scale(hmi_dir: &Path, scale: f32) -> Result<Self, GalleryError> {
        let script_path = hmi_dir.join("pages/index/index.hmi.js");
        let script = fs::read_to_string(&script_path).map_err(|error| {
            GalleryError::NativeLoad(format!("missing {}: {error}", script_path.display()))
        })?;
        if script.trim().is_empty() {
            return Err(GalleryError::NativeLoad(format!(
                "empty script {}",
                script_path.display()
            )));
        }
        let session = if scale == 1.0 {
            DynamicSession::load(&script, BODY_VIEWPORT)
        } else {
            DynamicSession::load_with_scale(&script, BODY_VIEWPORT, scale)
        }
        .map_err(|error| GalleryError::NativeLoad(format!("load failed: {error}")))?;
        Ok(Self {
            session,
            adapter: platform_adapter(),
        })
    }

    pub fn load_script(script: &str) -> Result<Self, GalleryError> {
        let session = DynamicSession::load(script, BODY_VIEWPORT)
            .map_err(|error| GalleryError::NativeLoad(format!("load failed: {error}")))?;
        Ok(Self {
            session,
            adapter: platform_adapter(),
        })
    }

    pub fn handle(&mut self, event: HostInputEvent) -> Result<HostInputOutcome, GalleryError> {
        self.adapter
            .handle(&mut self.session, event)
            .map_err(|error| GalleryError::NativeInput(error.to_string()))
    }

    pub fn release_focus(&mut self) -> Result<HostInputOutcome, GalleryError> {
        let mut outcome = self.handle(HostInputEvent::Focused(false))?;
        if self.session.editor().preedit().is_some() {
            let cancelled = self
                .session
                .ime_cancel()
                .map_err(|error| GalleryError::NativeInput(error.to_string()))?;
            outcome.input = Some(cancelled);
        }
        let cleared = self.handle(HostInputEvent::Modifiers(HostModifiers::default()))?;
        outcome.actions.extend(cleared.actions);
        Ok(outcome)
    }

    pub fn modifiers(&self) -> HostModifiers {
        self.adapter.modifiers()
    }

    pub fn ime_allowed(&self) -> bool {
        self.adapter.ime_allowed()
    }

    pub fn composing(&self) -> bool {
        self.adapter.composing()
    }

    pub fn frame_rgba(&self) -> &[u8] {
        self.session.frame_rgba()
    }

    pub fn state_json(&self) -> &str {
        self.session.state_json()
    }

    pub fn caret(&self) -> Result<Option<InputCaretPixels>, GalleryError> {
        self.session
            .input_caret()
            .map_err(|error| GalleryError::NativeInput(error.to_string()))
    }

    pub fn session(&self) -> &DynamicSession {
        &self.session
    }

    pub fn wants_animation_frame(&self) -> Result<bool, GalleryError> {
        self.session
            .wants_animation_frame()
            .map_err(|error| GalleryError::NativeInput(error.to_string()))
    }

    pub fn animation_tick(&mut self, timestamp_ms: u64) -> Result<bool, GalleryError> {
        self.session
            .animation_tick(timestamp_ms)
            .map(|frame| frame.is_some())
            .map_err(|error| GalleryError::NativeInput(error.to_string()))
    }

    /// Test hook: find a node by tap method and dispatch it.
    pub fn tap_method(&mut self, method: &str) -> Result<(), GalleryError> {
        let uid = find_tap_uid(self.session.tree(), method).ok_or_else(|| {
            GalleryError::NativeInput(format!("tap method {method} not found"))
        })?;
        self.session
            .apply_event(&uid)
            .map(|_| ())
            .map_err(|error| GalleryError::NativeInput(error.to_string()))
    }
}

fn find_tap_uid(node: &omnilet_hmi_render::dynamic::DynamicNode, method: &str) -> Option<String> {
    if node.tap.as_deref() == Some(method) {
        return Some(node.uid.clone());
    }
    node.children
        .iter()
        .find_map(|child| find_tap_uid(child, method))
}
