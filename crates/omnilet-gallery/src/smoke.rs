//! Check and smoke mode helpers plus pinned output lines.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use omnilet_hmi_host::editor::EditKey;
use omnilet_hmi_host::host_input::{
    HostImeEvent, HostInputEvent, HostModifiers, HostShortcut, HostWindowAction,
};
use omnilet_hmi_host::keymap::{BindingKey, KeyChord};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;
use winit::window::Window;

use crate::backend::{self, BackendEntry, BackendKind};
use crate::mode_router::{ModeRouter, WebBackendPort};
use crate::native_view::NativeView;
use crate::shell::{self, AppMode};
use crate::web_view::WebView;
#[cfg(target_os = "linux")]
use crate::xtest_smoke::XtestSmoke;
use crate::GalleryError;

pub const SMOKE_SUCCESS_LINE: &str =
    "GALLERY_WINDOW_SMOKE native=ok web=ok toggle=ok sections=7 caret=exact input=xtest";

pub fn smoke_success_line() -> &'static str {
    SMOKE_SUCCESS_LINE
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageError {
    pub stage: &'static str,
    pub reason: String,
}

impl StageError {
    pub fn new(stage: &'static str, reason: impl Into<String>) -> Self {
        Self {
            stage,
            reason: reason.into(),
        }
    }
}

pub fn backend_lines(entries: &[BackendEntry]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| {
            let status = if entry.enabled { "enabled" } else { "disabled" };
            let reason = if entry.reason.is_empty() {
                String::new()
            } else {
                format!(" reason={}", entry.reason)
            };
            format!(
                "BACKEND id={} kind={} label={} status={}{}",
                entry.id,
                match entry.kind {
                    BackendKind::Native => "native",
                    BackendKind::Web => "web",
                },
                entry.label,
                status,
                reason
            )
        })
        .collect()
}

pub fn print_backends(entries: &[BackendEntry]) {
    for line in backend_lines(entries) {
        println!("{line}");
    }
}

pub fn list_backends() -> Result<(), GalleryError> {
    let entries = backend::probe_native_entries();
    print_backends(&entries);
    #[cfg(target_os = "macos")]
    {
        for line in backend::web_engine_lines(&backend::probe_web_engines()) {
            println!("{line}");
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckReport {
    pub native_sections: usize,
    pub input_ok: bool,
    pub edit_ok: bool,
    pub painted: bool,
    pub served: usize,
    pub click_ok: bool,
    pub key_ok: bool,
    pub native_enabled: usize,
}

impl CheckReport {
    pub fn lines(&self) -> Vec<String> {
        vec![
            format!(
                "GALLERY_NATIVE sections={} input={} edit={}",
                self.native_sections,
                if self.input_ok { "ok" } else { "missing" },
                if self.edit_ok { "ok" } else { "missing" }
            ),
            format!(
                "GALLERY_WEB painted={} served={} click={} key={}",
                usize::from(self.painted),
                self.served,
                if self.click_ok { "ok" } else { "missing" },
                if self.key_ok { "ok" } else { "missing" }
            ),
            format!(
                "GALLERY_BACKENDS native_enabled={} webgl=disabled webgpu=disabled",
                self.native_enabled
            ),
            "GALLERY_CHECK ok".to_string(),
        ]
    }
}

fn state_value(view: &NativeView) -> Result<serde_json::Value, StageError> {
    serde_json::from_str(view.state_json())
        .map_err(|error| StageError::new("native", format!("state json invalid: {error}")))
}

fn find_input_uid(
    node: &omnilet_hmi_render::dynamic::DynamicNode,
) -> Option<String> {
    if node.input.is_some() {
        return Some(node.uid.clone());
    }
    node.children.iter().find_map(find_input_uid)
}

fn node_center(view: &NativeView, uid: &str) -> Result<(f32, f32), StageError> {
    let node = view
        .session()
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .ok_or_else(|| StageError::new("native", format!("node {uid} missing from frame")))?;
    Ok((
        node.rect.x as f32 + node.rect.width as f32 / 2.0,
        node.rect.y as f32 + node.rect.height as f32 / 2.0,
    ))
}

fn chord(ch: char, modifiers: HostModifiers) -> Result<HostInputEvent, StageError> {
    let chord = KeyChord::new(BindingKey::Char(ch), modifiers)
        .map_err(|error| StageError::new("native", format!("bad chord: {error}")))?;
    Ok(HostInputEvent::Chord {
        chord,
        repeat: false,
    })
}

pub fn run_native_stage(hmi_dir: &Path) -> Result<(), StageError> {
    run_native_stage_scaled(hmi_dir, 1.0)
}

pub fn run_native_stage_scaled(hmi_dir: &Path, scale: f32) -> Result<(), StageError> {
    let mut view = NativeView::load_with_scale(hmi_dir, scale)
        .map_err(|error| StageError::new("native", error.to_string()))?;
    let expected_width = (f64::from(shell::BODY_WIDTH) * f64::from(scale)).round() as usize;
    let expected_height = (f64::from(shell::BODY_HEIGHT) * f64::from(scale)).round() as usize;
    if view.frame_rgba().len() != expected_width * expected_height * 4 {
        return Err(StageError::new("render", "SCALE_DIMENSION_MISMATCH"));
    }
    let sections = [
        ("selectLayout", "layout"),
        ("selectText", "text"),
        ("selectButtons", "buttons"),
        ("selectLists", "lists"),
        ("selectState", "state"),
        ("selectInput", "input"),
        ("selectUpdates", "updates"),
    ];
    for (method, expected) in sections {
        view.tap_method(method)
            .map_err(|error| StageError::new("native", error.to_string()))?;
        let state = state_value(&view)?;
        if state["activeSection"] != expected {
            return Err(StageError::new(
                "native",
                format!("section {method} expected {expected} got {}", state["activeSection"]),
            ));
        }
    }

    view.tap_method("selectInput")
        .map_err(|error| StageError::new("native", error.to_string()))?;
    let uid = find_input_uid(view.session().tree())
        .ok_or_else(|| StageError::new("native", "first input missing"))?;
    let (cx, cy) = node_center(&view, &uid)?;
    let focused = view
        .handle(HostInputEvent::PointerTap { x: cx, y: cy })
        .map_err(|error| StageError::new("native", error.to_string()))?;
    if !focused
        .actions
        .iter()
        .any(|action| matches!(action, HostWindowAction::SetImeAllowed(true)))
    {
        return Err(StageError::new("native", "input focus did not enable IME"));
    }
    view.handle(HostInputEvent::Key {
        key: None,
        text: Some("A".into()),
        repeat: false,
    })
    .map_err(|error| StageError::new("native", error.to_string()))?;
    view.handle(HostInputEvent::Ime(HostImeEvent::Preedit {
        text: "ni".into(),
        cursor: Some(2),
    }))
    .map_err(|error| StageError::new("native", error.to_string()))?;
    view.handle(HostInputEvent::Ime(HostImeEvent::Commit("你".into())))
        .map_err(|error| StageError::new("native", error.to_string()))?;
    view.handle(HostInputEvent::Key {
        key: Some(EditKey::Enter),
        text: None,
        repeat: false,
    })
    .map_err(|error| StageError::new("native", error.to_string()))?;
    let state = state_value(&view)?;
    if state["first"] != "A你"
        || state["lastEvent"] != "confirm"
        || state["confirmCount"] != 1
    {
        return Err(StageError::new(
            "native",
            format!("input echo mismatch: {state}"),
        ));
    }

    view.handle(HostInputEvent::Shortcut {
        shortcut: HostShortcut::SelectAll,
        repeat: false,
    })
    .map_err(|error| StageError::new("native", error.to_string()))?;
    view.handle(chord('c', HostModifiers { control: true, ..Default::default() })?)
        .map_err(|error| StageError::new("native", error.to_string()))?;
    view.handle(HostInputEvent::Key {
        key: Some(EditKey::End),
        text: None,
        repeat: false,
    })
    .map_err(|error| StageError::new("native", error.to_string()))?;
    view.handle(HostInputEvent::Key {
        key: Some(EditKey::Right),
        text: None,
        repeat: false,
    })
    .map_err(|error| StageError::new("native", error.to_string()))?;
    view.handle(chord('v', HostModifiers { control: true, ..Default::default() })?)
        .map_err(|error| StageError::new("native", error.to_string()))?;
    let pasted = state_value(&view)?;
    if pasted["first"] != "A你A你" {
        return Err(StageError::new(
            "native",
            format!("clipboard paste mismatch: {}", pasted["first"]),
        ));
    }
    let cursor_before = view.session().editor().cursor();
    let word_left = KeyChord::new(
        BindingKey::Named(EditKey::Left),
        HostModifiers { control: true, ..Default::default() },
    )
    .map_err(|error| StageError::new("native", error.to_string()))?;
    view.handle(HostInputEvent::Chord {
        chord: word_left,
        repeat: false,
    })
    .map_err(|error| StageError::new("native", error.to_string()))?;
    if view.session().editor().cursor() == cursor_before {
        return Err(StageError::new("native", "word-left did not move cursor"));
    }
    view.handle(HostInputEvent::Shortcut {
        shortcut: HostShortcut::Undo,
        repeat: false,
    })
    .map_err(|error| StageError::new("native", error.to_string()))?;
    view.handle(HostInputEvent::Shortcut {
        shortcut: HostShortcut::Redo,
        repeat: false,
    })
    .map_err(|error| StageError::new("native", error.to_string()))?;
    let final_state = state_value(&view)?;
    if !final_state["first"].as_str().is_some_and(|v| v.contains("A你")) {
        return Err(StageError::new("native", "edit state lost"));
    }
    Ok(())
}

fn frame_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn pump_web_until(
    web: &mut WebView,
    timeout: Duration,
    mut predicate: impl FnMut(&WebView) -> bool,
) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    loop {
        web.pump()
            .map_err(|error| format!("pump failed: {error}"))?;
        if predicate(web) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!("timeout after {}ms", timeout.as_millis()));
        }
        std::thread::sleep(Duration::from_millis(16));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebCheck {
    pub painted: bool,
    pub served: usize,
    pub click_ok: bool,
    pub key_ok: bool,
}

pub fn run_web_stage(web_dir: &Path) -> Result<WebCheck, StageError> {
    run_web_stage_with_dimensions(web_dir).map(|(check, _, _)| check)
}

pub fn run_web_stage_with_dimensions(
    web_dir: &Path,
) -> Result<(WebCheck, u32, u32), StageError> {
    let mut web = WebView::new(None);
    WebBackendPort::load(&mut web, web_dir)
        .map_err(|error| StageError::new("web", error.to_string()))?;
    WebBackendPort::set_active(&mut web, true)
        .map_err(|error| StageError::new("web", error.to_string()))?;
    pump_web_until(&mut web, Duration::from_secs(15), |web| {
        WebBackendPort::frame_rgba(web).is_some() && web.served_hits() >= 1
    })
    .map_err(|error| StageError::new("web", format!("initial paint: {error}")))?;
    pump_web_until(&mut web, Duration::from_secs(15), |web| web.served_hits() >= 4)
        .map_err(|error| StageError::new("web", format!("assets served: {error}")))?;
    // Small settle window so the DOM adapter has bound events before clicking.
    let settle = Instant::now() + Duration::from_millis(150);
    while Instant::now() < settle {
        WebBackendPort::pump(&mut web)
            .map_err(|error| StageError::new("web", format!("settle pump: {error}")))?;
        std::thread::sleep(Duration::from_millis(16));
    }
    let initial = WebBackendPort::frame_rgba(&web)
        .ok_or_else(|| StageError::new("web", "OSR frame missing"))?;
    let initial_hash = frame_hash(initial);
    WebBackendPort::handle_input(
        &mut web,
        HostInputEvent::PointerTap { x: 90.0, y: 126.0 },
    )
    .map_err(|error| StageError::new("web", format!("click Text: {error}")))?;
    pump_web_until(&mut web, Duration::from_secs(8), |web| {
        WebBackendPort::frame_rgba(web).is_some_and(|frame| frame_hash(frame) != initial_hash)
    })
    .map_err(|error| StageError::new("web", format!("click frame unchanged: {error}")))?;

    WebBackendPort::handle_input(
        &mut web,
        HostInputEvent::PointerTap { x: 90.0, y: 334.0 },
    )
    .map_err(|error| StageError::new("web", format!("click Input: {error}")))?;
    pump_web_until(&mut web, Duration::from_secs(8), |web| {
        WebBackendPort::frame_rgba(web).is_some_and(|frame| frame_hash(frame) != initial_hash)
    })
    .map_err(|error| StageError::new("web", format!("input section frame: {error}")))?;
    let before_key = WebBackendPort::frame_rgba(&web)
        .ok_or_else(|| StageError::new("web", "OSR frame missing before key"))?
        .to_vec();
    let before_key_hash = frame_hash(&before_key);
    let input_click = HostInputEvent::PointerTap { x: 600.0, y: 96.0 };
    WebBackendPort::handle_input(&mut web, input_click)
        .map_err(|error| StageError::new("web", format!("click field: {error}")))?;
    WebBackendPort::handle_input(
        &mut web,
        HostInputEvent::Key {
            key: None,
            text: Some("a".into()),
            repeat: false,
        },
    )
    .map_err(|error| StageError::new("web", format!("key a: {error}")))?;
    pump_web_until(&mut web, Duration::from_secs(8), |web| {
        WebBackendPort::frame_rgba(web).is_some_and(|frame| frame_hash(frame) != before_key_hash)
    })
    .map_err(|error| StageError::new("web", format!("key frame unchanged: {error}")))?;
    let served = web.served_hits();
    if served == 0 {
        return Err(StageError::new("web", "offline serving count is zero"));
    }
    let snapshot = WebBackendPort::snapshot_rgba(&mut web)
        .map_err(|error| StageError::new("web", error.to_string()))?;
    Ok((
        WebCheck {
            painted: true,
            served,
            click_ok: true,
            key_ok: true,
        },
        snapshot.width,
        snapshot.height,
    ))
}

pub fn run_backend_stage() -> Result<usize, StageError> {
    let entries = backend::probe_native_entries();
    let enabled = entries
        .iter()
        .filter(|entry| entry.kind == BackendKind::Native && entry.enabled)
        .count();
    if enabled == 0 {
        return Err(StageError::new(
            "backend",
            "no enabled native backend probed",
        ));
    }
    for id in ["webgl", "webgpu"] {
        let entry = entries
            .iter()
            .find(|entry| entry.id == id)
            .ok_or_else(|| StageError::new("backend", format!("missing {id} entry")))?;
        if entry.enabled {
            return Err(StageError::new(
                "backend",
                format!("{id} must stay disabled"),
            ));
        }
    }
    Ok(enabled)
}

pub fn run_check(web_dir: &Path, hmi_dir: &Path) -> Result<CheckReport, StageError> {
    run_native_stage(hmi_dir)?;
    let web = run_web_stage(web_dir)?;
    let native_enabled = run_backend_stage()?;
    Ok(CheckReport {
        native_sections: 7,
        input_ok: true,
        edit_ok: true,
        painted: web.painted,
        served: web.served,
        click_ok: web.click_ok,
        key_ok: web.key_ok,
        native_enabled,
    })
}

const SECTION_NAMES: [&str; 7] = [
    "layout", "text", "buttons", "lists", "state", "input", "updates",
];
const MENU_CENTERS_BODY: [i32; 7] = [74, 126, 178, 230, 282, 334, 386];
const WEB_ORDER: [usize; 7] = [1, 2, 3, 4, 5, 6, 0];
const TOP_NATIVE: (i32, i32) = (62, 28);
const TOP_WEB: (i32, i32) = (170, 28);

fn menu_window_point(index: usize) -> (i32, i32) {
    (
        90,
        shell::TOP_BAR_HEIGHT as i32 + MENU_CENTERS_BODY[index],
    )
}

#[derive(Debug)]
enum SmokeStage {
    WaitStart,
    ClickNative(usize),
    WaitNative(usize, Instant),
    ClickWebButton,
    WaitWeb(Option<Instant>, Instant),
    ClickWeb(usize),
    WaitWebSection(usize, u64, Instant),
    ClickNativeButton,
    WaitNativeReturn(String, Instant),
    ClickInputMenu,
    WaitInputMenu(Instant),
    CaretCheck,
    Done,
}

pub struct SmokeDriver {
    stage: SmokeStage,
    started: Instant,
    #[cfg(target_os = "linux")]
    xtest: Option<XtestSmoke>,
    saved_state: Option<String>,
    last_web_hash: Option<u64>,
}

impl Default for SmokeDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl SmokeDriver {
    pub fn new() -> Self {
        Self {
            stage: SmokeStage::WaitStart,
            started: Instant::now(),
            #[cfg(target_os = "linux")]
            xtest: None,
            saved_state: None,
            last_web_hash: None,
        }
    }

    #[cfg(target_os = "linux")]
    fn click(&mut self, point: (i32, i32)) -> Result<(), String> {
        let xtest = self
            .xtest
            .as_mut()
            .ok_or_else(|| "xtest helper unavailable".to_string())?;
        xtest.click_client(point.0, point.1)
    }

    #[cfg(not(target_os = "linux"))]
    fn click(&mut self, _point: (i32, i32)) -> Result<(), String> {
        Err("xtest helper unavailable on this platform".into())
    }

    fn native_section(router: &ModeRouter) -> Option<String> {
        let value: serde_json::Value = serde_json::from_str(router.native().state_json()).ok()?;
        value["activeSection"].as_str().map(str::to_string)
    }

    fn web_hash(router: &mut ModeRouter) -> Result<u64, String> {
        let frame = router.active_body_frame();
        if router.mode() != AppMode::Web {
            return Err("web mode fell back to native".into());
        }
        Ok(frame_hash(&frame))
    }

    /// One non-blocking state machine tick.
    pub fn tick(
        &mut self,
        router: &mut ModeRouter,
        window: &Arc<Window>,
    ) -> Option<Result<String, String>> {
        self.tick_inner(router, window)
    }

    fn tick_inner(
        &mut self,
        router: &mut ModeRouter,
        window: &Arc<Window>,
    ) -> Option<Result<String, String>> {
        #[cfg(not(target_os = "linux"))]
        let _ = window;
        match &mut self.stage {
            SmokeStage::WaitStart => {
                if self.started.elapsed() < Duration::from_millis(200) {
                    return None;
                }
                #[cfg(target_os = "linux")]
                if self.xtest.is_none() {
                    match XtestSmoke::new(window) {
                        Ok(xtest) => self.xtest = Some(xtest),
                        Err(error) => {
                            if self.started.elapsed() > Duration::from_secs(5) {
                                return Some(Err(error));
                            }
                            return None;
                        }
                    }
                }
                self.stage = SmokeStage::ClickNative(0);
                None
            }
            SmokeStage::ClickNative(index) => {
                let index = *index;
                let point = menu_window_point(index);
                if let Err(error) = self.click(point) {
                    return Some(Err(format!("native menu click {index}: {error}")));
                }
                self.stage = SmokeStage::WaitNative(index, Instant::now() + Duration::from_secs(3));
                None
            }
            SmokeStage::WaitNative(index, deadline) => {
                let index = *index;
                let expected = SECTION_NAMES[index];
                if Self::native_section(router).as_deref() == Some(expected) {
                    if index + 1 < 7 {
                        self.stage = SmokeStage::ClickNative(index + 1);
                    } else {
                        let saved = router.native().state_json().to_string();
                        self.saved_state = Some(saved);
                        self.stage = SmokeStage::ClickWebButton;
                    }
                } else if Instant::now() >= *deadline {
                    return Some(Err(format!(
                        "native section {expected} not reached (state={:?})",
                        Self::native_section(router)
                    )));
                }
                None
            }
            SmokeStage::ClickWebButton => {
                if let Err(error) = self.click(TOP_WEB) {
                    return Some(Err(format!("web button click: {error}")));
                }
                self.stage = SmokeStage::WaitWeb(None, Instant::now() + Duration::from_secs(10));
                None
            }
            SmokeStage::WaitWeb(ready_since, deadline) => {
                if router.mode() != AppMode::Web {
                    if Instant::now() >= *deadline {
                        return Some(Err("web mode was not entered".into()));
                    }
                    return None;
                }
                if router.web_served_hits() < 4 {
                    if Instant::now() >= *deadline {
                        return Some(Err("web offline assets were not served".into()));
                    }
                    return None;
                }
                let ready = *ready_since.get_or_insert_with(Instant::now);
                if ready.elapsed() < Duration::from_millis(350) {
                    return None;
                }
                let hash = match Self::web_hash(router) {
                    Ok(hash) => hash,
                    Err(reason) => return Some(Err(reason)),
                };
                self.last_web_hash = Some(hash);
                self.stage = SmokeStage::ClickWeb(0);
                None
            }
            SmokeStage::ClickWeb(index) => {
                let index = *index;
                if index >= WEB_ORDER.len() {
                    self.stage = SmokeStage::ClickNativeButton;
                    return None;
                }
                let point = menu_window_point(WEB_ORDER[index]);
                if let Err(error) = self.click(point) {
                    return Some(Err(format!("web menu click {index}: {error}")));
                }
                let prev = self.last_web_hash.unwrap_or(0);
                self.stage =
                    SmokeStage::WaitWebSection(index, prev, Instant::now() + Duration::from_secs(6));
                None
            }
            SmokeStage::WaitWebSection(index, prev, deadline) => {
                let index = *index;
                let prev = *prev;
                match Self::web_hash(router) {
                    Ok(hash) if hash != prev => {
                        self.last_web_hash = Some(hash);
                        if index + 1 < WEB_ORDER.len() {
                            self.stage = SmokeStage::ClickWeb(index + 1);
                        } else {
                            self.stage = SmokeStage::ClickNativeButton;
                        }
                    }
                    Ok(_) => {
                        if Instant::now() >= *deadline {
                            return Some(Err(format!("web section click {index} unchanged")));
                        }
                    }
                    Err(reason) => return Some(Err(reason)),
                }
                None
            }
            SmokeStage::ClickNativeButton => {
                if let Err(error) = self.click(TOP_NATIVE) {
                    return Some(Err(format!("native button click: {error}")));
                }
                let saved = self.saved_state.clone().unwrap_or_default();
                self.stage = SmokeStage::WaitNativeReturn(
                    saved,
                    Instant::now() + Duration::from_secs(5),
                );
                None
            }
            SmokeStage::WaitNativeReturn(saved, deadline) => {
                if router.mode() == AppMode::Native {
                    if router.native().state_json() != saved.as_str() {
                        return Some(Err("native state not preserved across mode switch".into()));
                    }
                    let body = router.active_body_frame();
                    if body != router.native().frame_rgba() {
                        return Some(Err("native body frame mismatch after return".into()));
                    }
                    self.stage = SmokeStage::ClickInputMenu;
                } else if Instant::now() >= *deadline {
                    return Some(Err("native mode was not re-entered".into()));
                }
                None
            }
            SmokeStage::ClickInputMenu => {
                if let Err(error) = self.click(menu_window_point(5)) {
                    return Some(Err(format!("input menu click: {error}")));
                }
                self.stage = SmokeStage::WaitInputMenu(Instant::now() + Duration::from_secs(3));
                None
            }
            SmokeStage::WaitInputMenu(deadline) => {
                if Self::native_section(router).as_deref() == Some("input") {
                    self.stage = SmokeStage::CaretCheck;
                } else if Instant::now() >= *deadline {
                    return Some(Err("input section not reached".into()));
                }
                None
            }
            SmokeStage::CaretCheck => {
                let uid = match find_input_uid(router.native().session().tree()) {
                    Some(uid) => uid,
                    None => return Some(Err("first input missing".into())),
                };
                let (cx, cy) = match node_center(router.native(), &uid) {
                    Ok(center) => center,
                    Err(error) => return Some(Err(error.reason)),
                };
                let actions = match router.route_body_input(HostInputEvent::PointerTap {
                    x: cx,
                    y: cy,
                }) {
                    Ok(actions) => actions,
                    Err(error) => return Some(Err(format!("focus input: {error}"))),
                };
                let caret = match router.native().caret() {
                    Ok(Some(caret)) => caret,
                    Ok(None) => return Some(Err("caret pixels missing".into())),
                    Err(error) => return Some(Err(error.to_string())),
                };
                let expected = omnilet_hmi_host::host_input::ImeCursorArea {
                    x: caret.x,
                    y: caret.y,
                    width: caret.width,
                    height: caret.height,
                };
                if !actions.iter().any(|action| {
                    matches!(action, HostWindowAction::SetImeCursorArea(area) if *area == expected)
                }) {
                    return Some(Err("caret action does not equal session caret".into()));
                }
                for event in [
                    HostInputEvent::Key {
                        key: None,
                        text: Some("A".into()),
                        repeat: false,
                    },
                    HostInputEvent::Ime(HostImeEvent::Preedit {
                        text: "ni".into(),
                        cursor: Some(2),
                    }),
                    HostInputEvent::Ime(HostImeEvent::Commit("你".into())),
                ] {
                    if let Err(error) = router.route_body_input(event) {
                        return Some(Err(format!("native input action: {error}")));
                    }
                }
                let state: serde_json::Value = match serde_json::from_str(router.native().state_json())
                {
                    Ok(value) => value,
                    Err(error) => return Some(Err(format!("native state json: {error}"))),
                };
                if state["first"] != "A你" {
                    return Some(Err(format!("native input echo mismatch: {}", state["first"])));
                }
                let fonts = FontRegistry::new();
                let full = match rasterize_pixels_with_fonts(
                    router.native().session().display_list(),
                    &fonts,
                ) {
                    Ok(pixels) => pixels,
                    Err(error) => return Some(Err(format!("full raster: {error:?}"))),
                };
                if router.native().frame_rgba() != full.rgba.as_slice() {
                    return Some(Err("full-vs-partial pixels mismatch".into()));
                }
                self.stage = SmokeStage::Done;
                None
            }
            SmokeStage::Done => Some(Ok(SMOKE_SUCCESS_LINE.to_string())),
        }
    }
}
