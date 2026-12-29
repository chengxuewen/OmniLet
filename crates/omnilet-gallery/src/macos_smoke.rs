//! macOS real-window smoke driver using the Swift input helper (CGEvent + real IME).

use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use omnilet_hmi_host::clipboard::ClipboardBackend as _;
use omnilet_hmi_host::macos_clipboard::MacClipboardBackend;

use crate::mode_router::ModeRouter;
use crate::shell::AppMode;
use crate::smoke::StageError;

pub const SCIM_SOURCE: &str = "com.apple.inputmethod.SCIM.ITABC";
pub const ASCII_SOURCE: &str = "com.apple.keylayout.ABC";
pub const MENU_CENTERS_BODY: [i32; 7] = [74, 126, 178, 230, 282, 334, 386];
const MENU_X: i32 = 90;
const TOP_BAR: i32 = 56;
const TOP_NATIVE: (i32, i32) = (62, 28);
const TOP_WEB: (i32, i32) = (170, 28);
const TOP_ENGINE: (i32, i32) = (566, 28);
const ENGINE_ROW_WK: (i32, i32) = (666, 84);
const ENGINE_ROW_CEF: (i32, i32) = (666, 128);
const WEB_ORDER: [usize; 7] = [1, 2, 3, 4, 5, 6, 0];
const WEB_STATE_SCRIPT: &str = r#"({ text: (typeof document !== "undefined" && document.body && document.body.innerText) ? document.body.innerText : "" })"#;

pub const FAILURE_TOKENS: [(&str, &str); 10] = [
    ("input", "AX_TRUSTED_MISSING"),
    ("ime", "INPUT_SOURCE_MISSING"),
    ("ime", "HELPER_FAILED"),
    ("smoke", "WINDOW_NOT_FOUND"),
    ("smoke", "RELEASE_INPUT_FAILED"),
    ("smoke", "EDIT_ASSERTION_FAILED"),
    ("smoke", "STATE_ASSERTION_FAILED"),
    ("smoke", "IME_ASSERTION_FAILED"),
    ("smoke", "CLIPBOARD_ASSERTION_FAILED"),
    ("smoke", "KEYMAP_ASSERTION_FAILED"),
];

pub fn macos_smoke_success_line(scale: f32) -> String {
    format!(
        "GALLERY_WINDOW_SMOKE native=ok web=ok cef=ok toggle=ok sections=7 caret=exact edit=ok state=ok ime=ok clipboard=ok keymap=ok input=cgevent scale={}",
        crate::format_scale(scale)
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelperStatus {
    pub ax_trusted: bool,
    pub input_source: String,
    pub sources: Vec<String>,
}

/// Validate helper status JSON and fail closed with pinned tokens.
pub fn validate_helper_status(json: &str) -> Result<HelperStatus, StageError> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|_| StageError::new("ime", "HELPER_FAILED"))?;
    let ax_trusted = value
        .get("axTrusted")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !ax_trusted {
        return Err(StageError::new("input", "AX_TRUSTED_MISSING"));
    }
    let input_source = value
        .get("inputSource")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let sources: Vec<String> = value
        .get("sources")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    if !sources.iter().any(|source| source == SCIM_SOURCE) {
        return Err(StageError::new("ime", "INPUT_SOURCE_MISSING"));
    }
    Ok(HelperStatus {
        ax_trusted,
        input_source,
        sources,
    })
}

#[derive(Debug, Clone)]
pub struct MacInputHelper {
    pub path: PathBuf,
    pub content_offset: (f64, f64),
}

impl MacInputHelper {
    pub fn default_path() -> PathBuf {
        std::env::var_os("OMNILET_MACOS_INPUT_HELPER")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("build/gallery/macos_input"))
    }

    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            content_offset: (0.0, 0.0),
        }
    }

    pub fn with_content_offset(mut self, x: f64, y: f64) -> Self {
        self.content_offset = (
            if x.is_finite() { x } else { 0.0 },
            if y.is_finite() { y } else { 0.0 },
        );
        self
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(&self.path);
        command
            .args(args)
            .env("OMNILET_MACOS_WINDOW_PID", std::process::id().to_string())
            .env(
                "OMNILET_MACOS_CONTENT_OFFSET_X",
                self.content_offset.0.to_string(),
            )
            .env(
                "OMNILET_MACOS_CONTENT_OFFSET_Y",
                self.content_offset.1.to_string(),
            );
        command
    }

    pub fn call(&self, args: &[&str]) -> Result<serde_json::Value, StageError> {
        let output = self
            .command(args)
            .output()
            .map_err(|_| StageError::new("ime", "HELPER_FAILED"))?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let parsed = stdout
            .lines()
            .rev()
            .find_map(|line| serde_json::from_str::<serde_json::Value>(line.trim()).ok());
        if !output.status.success() {
            let code = parsed
                .as_ref()
                .and_then(|value| value.get("error"))
                .and_then(|value| value.as_str())
                .unwrap_or("");
            return Err(match code {
                "AX_TRUSTED_MISSING" => StageError::new("input", "AX_TRUSTED_MISSING"),
                "INPUT_SOURCE_MISSING" => StageError::new("ime", "INPUT_SOURCE_MISSING"),
                "WINDOW_NOT_FOUND" => StageError::new("smoke", "WINDOW_NOT_FOUND"),
                "EVENT_POST_FAILED" => StageError::new("input", "EVENT_POST_FAILED"),
                _ => StageError::new("ime", "HELPER_FAILED"),
            });
        }
        parsed.ok_or_else(|| StageError::new("ime", "HELPER_FAILED"))
    }

    pub fn status(&self) -> Result<HelperStatus, StageError> {
        let output = self
            .command(&["status"])
            .output()
            .map_err(|_| StageError::new("ime", "HELPER_FAILED"))?;
        if !output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(stdout.trim())
                && let Some(code) = value.get("error").and_then(|v| v.as_str())
            {
                return Err(match code {
                    "AX_TRUSTED_MISSING" => StageError::new("input", "AX_TRUSTED_MISSING"),
                    _ => StageError::new("ime", "HELPER_FAILED"),
                });
            }
            return Err(StageError::new("ime", "HELPER_FAILED"));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        validate_helper_status(stdout.trim())
    }

    pub fn click(&self, x: i32, y: i32) -> Result<(), StageError> {
        let xs = x.to_string();
        let ys = y.to_string();
        self.call(&["click", &xs, &ys]).map(|_| ())
    }

    pub fn key(&self, name: &str) -> Result<(), StageError> {
        self.call(&["key", name]).map(|_| ())
    }

    pub fn chord(&self, modifier: &str, key: &str) -> Result<(), StageError> {
        self.call(&["chord", modifier, key]).map(|_| ())
    }

    pub fn text(&self, text: &str) -> Result<(), StageError> {
        self.call(&["text", text]).map(|_| ())
    }

    pub fn ime_select(&self, source: &str) -> Result<(), StageError> {
        self.call(&["ime-select", source]).map(|_| ())
    }

    pub fn ime_restore(&self) -> Result<(), StageError> {
        self.call(&["ime-restore"]).map(|_| ())
    }
}

/// Restore the saved input source and verify it on every exit path.
pub fn release_inputs(
    helper: &MacInputHelper,
    original_source: &str,
) -> Result<(), StageError> {
    helper
        .ime_restore()
        .map_err(|_| smoke_failure("RELEASE_INPUT_FAILED"))?;
    if !original_source.is_empty() {
        let status = helper
            .status()
            .map_err(|_| smoke_failure("RELEASE_INPUT_FAILED"))?;
        if status.input_source != original_source {
            return Err(smoke_failure("RELEASE_INPUT_FAILED"));
        }
    }
    Ok(())
}

#[derive(Debug, Clone)]
struct SavedState {
    value: String,
    cursor: usize,
}

#[derive(Debug, Clone, Copy)]
enum Slot {
    CursorA,
    CursorB,
    Undo,
    Ime,
}

#[derive(Debug, Clone)]
enum WaitCondition {
    Delay,
    NativeSection(&'static str),
    Mode(AppMode),
    Engine(&'static str),
    EngineOverlay(bool),
    WebLoaded,
    EditorFocused,
    CaretPresent,
    NativeValue(&'static str, &'static str),
    Selection(Option<(usize, usize)>),
    Pasteboard(String, &'static str),
    CursorChangedFromSlot(Slot, &'static str),
    StateChangedFromSlot(Slot, &'static str),
    StateRestoredFromSlot(Slot, &'static str),
    PreeditNonEmpty,
    ImeCommit,
    EvalCapture,
    EvalContains(String, &'static str),
    EvalChanged,
    NativeStateUnchanged,
}

#[derive(Debug)]
enum SmokeOp {
    Call(Vec<&'static str>),
    Click(i32, i32),
    ClickCaptured(&'static str),
    CaptureNode(&'static str, &'static str),
    SaveSlot(Slot),
    SaveNativeState,
    Wait(WaitCondition, Duration),
    Delay(u64),
    RestoreIme,
}

pub fn smoke_failure(token: &'static str) -> StageError {
    StageError::new("smoke", token)
}

fn menu_point(index: usize) -> (i32, i32) {
    (MENU_X, TOP_BAR + MENU_CENTERS_BODY[index])
}

fn trace(message: impl AsRef<str>) {
    if std::env::var_os("OMNILET_SMOKE_TRACE").is_some() {
        eprintln!("SMOKE_TRACE {}", message.as_ref());
    }
}

fn find_tap_uid(node: &omnilet_hmi_render::dynamic::DynamicNode, tap: &str) -> Option<String> {
    if node.tap.as_deref() == Some(tap) {
        return Some(node.uid.clone());
    }
    node.children
        .iter()
        .find_map(|child| find_tap_uid(child, tap))
}

fn find_input_uid(node: &omnilet_hmi_render::dynamic::DynamicNode) -> Option<String> {
    if node.input.is_some() {
        return Some(node.uid.clone());
    }
    node.children.iter().find_map(find_input_uid)
}

fn frame_node_center(router: &ModeRouter, uid: &str) -> Option<(i32, i32)> {
    let node = router
        .native()
        .session()
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)?;
    Some((
        (node.rect.x as f32 + node.rect.width as f32 / 2.0).round() as i32,
        (node.rect.y as f32 + node.rect.height as f32 / 2.0).round() as i32,
    ))
}

fn native_value(router: &ModeRouter) -> String {
    serde_json::from_str::<serde_json::Value>(router.native().state_json())
        .ok()
        .and_then(|value| value.get("first").and_then(|v| v.as_str()).map(str::to_string))
        .unwrap_or_default()
}

fn native_cursor(router: &ModeRouter) -> usize {
    router.native().session().editor().cursor()
}

fn native_selection(router: &ModeRouter) -> Option<(usize, usize)> {
    router.native().session().editor().selection()
}

/// Native page state without focus-transition bookkeeping keys.
pub fn native_shown_state(json: &str) -> Option<serde_json::Value> {
    let mut value: serde_json::Value = serde_json::from_str(json).ok()?;
    if let Some(object) = value.as_object_mut() {
        object.remove("blurCount");
        object.remove("lastEvent");
    }
    Some(value)
}

fn has_cjk(text: &str) -> bool {
    text.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch))
}

pub struct MacSmokeDriver {
    helper: MacInputHelper,
    scale: f32,
    ops: std::collections::VecDeque<SmokeOp>,
    pending_wait: Option<(WaitCondition, Instant)>,
    started: Instant,
    original_source: String,
    points: std::collections::BTreeMap<String, (i32, i32)>,
    slots: std::collections::BTreeMap<String, SavedState>,
    native_state: String,
    last_eval_text: String,
    pending_eval: Option<String>,
    next_eval_at: Instant,
    done: bool,
}

impl MacSmokeDriver {
    pub fn new(scale: f32) -> Result<Self, StageError> {
        Self::with_content_offset(scale, (0.0, 0.0))
    }

    pub fn with_content_offset(
        scale: f32,
        content_offset: (f64, f64),
    ) -> Result<Self, StageError> {
        let helper = MacInputHelper::new(MacInputHelper::default_path())
            .with_content_offset(content_offset.0, content_offset.1);
        // Clear any stale saved source from a previous aborted run.
        let _ = helper.ime_restore();
        let status = helper.status()?;
        let mut driver = Self {
            helper,
            scale,
            ops: std::collections::VecDeque::new(),
            pending_wait: None,
            started: Instant::now(),
            original_source: status.input_source,
            points: std::collections::BTreeMap::new(),
            slots: std::collections::BTreeMap::new(),
            native_state: String::new(),
            last_eval_text: String::new(),
            pending_eval: None,
            next_eval_at: Instant::now(),
            done: false,
        };
        driver.build_script();
        Ok(driver)
    }

    fn push(&mut self, op: SmokeOp) {
        self.ops.push_back(op);
    }

    fn build_script(&mut self) {
        // Let the window reach the screen and take key focus before first click.
        self.push(SmokeOp::Delay(600));
        // Native: click all 7 sections, capture inputs/buttons centers.
        for (index, name) in [
            "layout", "text", "buttons", "lists", "state", "input", "updates",
        ]
        .into_iter()
        .enumerate()
        {
            let (x, y) = menu_point(index);
            self.push(SmokeOp::Click(x, y));
            self.push(SmokeOp::Wait(
                WaitCondition::NativeSection(name),
                Duration::from_secs(3),
            ));
            if index == 2 {
                self.push(SmokeOp::CaptureNode("incButton", "inc"));
            }
            if index == 5 {
                self.push(SmokeOp::CaptureNode("__input__", "input"));
            }
        }
        // Focus native input and verify caret.
        let (ix, iy) = menu_point(5);
        self.push(SmokeOp::Click(ix, iy));
        self.push(SmokeOp::Wait(
            WaitCondition::NativeSection("input"),
            Duration::from_secs(3),
        ));
        self.push(SmokeOp::ClickCaptured("input"));
        self.push(SmokeOp::Wait(
            WaitCondition::EditorFocused,
            Duration::from_secs(3),
        ));
        self.push(SmokeOp::Wait(
            WaitCondition::CaretPresent,
            Duration::from_secs(3),
        ));
        // ASCII layout for deterministic edit/keymap/clipboard closure.
        self.push(SmokeOp::Call(vec!["ime-select", ASCII_SOURCE]));
        self.push(SmokeOp::Delay(250));
        self.push(SmokeOp::ClickCaptured("input"));
        self.push(SmokeOp::Call(vec!["chord", "cmd", "a"]));
        self.push(SmokeOp::Call(vec!["key", "backspace"]));
        for key in ["a", "b", "space", "c", "d"] {
            self.push(SmokeOp::Call(vec!["key", key]));
        }
        self.push(SmokeOp::Wait(
            WaitCondition::NativeValue("ab cd", "EDIT_ASSERTION_FAILED"),
            Duration::from_secs(4),
        ));
        // Select-all with both Command and Ctrl aliases.
        self.push(SmokeOp::Call(vec!["chord", "cmd", "a"]));
        self.push(SmokeOp::Wait(
            WaitCondition::Selection(Some((0, 5))),
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::Call(vec!["chord", "ctrl", "a"]));
        self.push(SmokeOp::Wait(
            WaitCondition::Selection(Some((0, 5))),
            Duration::from_secs(2),
        ));
        // Copy with both aliases and direct NSPasteboard assertion.
        self.push(SmokeOp::Call(vec!["chord", "cmd", "c"]));
        self.push(SmokeOp::Wait(
            WaitCondition::Pasteboard("ab cd".into(), "CLIPBOARD_ASSERTION_FAILED"),
            Duration::from_secs(3),
        ));
        self.push(SmokeOp::Call(vec!["chord", "ctrl", "c"]));
        self.push(SmokeOp::Wait(
            WaitCondition::Pasteboard("ab cd".into(), "CLIPBOARD_ASSERTION_FAILED"),
            Duration::from_secs(3),
        ));
        // Cut / paste.
        self.push(SmokeOp::Call(vec!["chord", "cmd", "x"]));
        self.push(SmokeOp::Wait(
            WaitCondition::NativeValue("", "EDIT_ASSERTION_FAILED"),
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::Call(vec!["chord", "ctrl", "v"]));
        self.push(SmokeOp::Wait(
            WaitCondition::NativeValue("ab cd", "EDIT_ASSERTION_FAILED"),
            Duration::from_secs(2),
        ));
        // Word-left / word-right with Command and Ctrl aliases.
        self.push(SmokeOp::SaveSlot(Slot::CursorA));
        self.push(SmokeOp::Call(vec!["chord", "cmd", "left"]));
        self.push(SmokeOp::Wait(
            WaitCondition::CursorChangedFromSlot(Slot::CursorA, "EDIT_ASSERTION_FAILED"),
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::SaveSlot(Slot::CursorB));
        self.push(SmokeOp::Call(vec!["chord", "ctrl", "right"]));
        self.push(SmokeOp::Wait(
            WaitCondition::CursorChangedFromSlot(Slot::CursorB, "EDIT_ASSERTION_FAILED"),
            Duration::from_secs(2),
        ));
        // Undo / redo.
        self.push(SmokeOp::SaveSlot(Slot::Undo));
        self.push(SmokeOp::Call(vec!["chord", "cmd", "z"]));
        self.push(SmokeOp::Wait(
            WaitCondition::StateChangedFromSlot(Slot::Undo, "EDIT_ASSERTION_FAILED"),
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::Call(vec!["chord", "cmd", "y"]));
        self.push(SmokeOp::Wait(
            WaitCondition::StateRestoredFromSlot(Slot::Undo, "EDIT_ASSERTION_FAILED"),
            Duration::from_secs(2),
        ));
        // Unbound chords are swallowed without changing text.
        self.push(SmokeOp::Call(vec!["chord", "cmd", "k"]));
        self.push(SmokeOp::Wait(
            WaitCondition::NativeValue("ab cd", "KEYMAP_ASSERTION_FAILED"),
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::Call(vec!["chord", "ctrl", "k"]));
        self.push(SmokeOp::Wait(
            WaitCondition::NativeValue("ab cd", "KEYMAP_ASSERTION_FAILED"),
            Duration::from_secs(2),
        ));
        // Real IME: SCIM Pinyin preedit -> space commit CJK -> caret advance.
        self.push(SmokeOp::Call(vec!["chord", "cmd", "a"]));
        self.push(SmokeOp::Call(vec!["key", "backspace"]));
        self.push(SmokeOp::Wait(
            WaitCondition::NativeValue("", "EDIT_ASSERTION_FAILED"),
            Duration::from_secs(2),
        ));
        // Release native input focus through a real Web/Native mode round-trip
        // before switching the system input source, so the new input context
        // picks up SCIM when the field is focused again.
        self.push(SmokeOp::Click(TOP_WEB.0, TOP_WEB.1));
        self.push(SmokeOp::Wait(
            WaitCondition::Mode(AppMode::Web),
            Duration::from_secs(5),
        ));
        self.push(SmokeOp::Click(TOP_NATIVE.0, TOP_NATIVE.1));
        self.push(SmokeOp::Wait(
            WaitCondition::Mode(AppMode::Native),
            Duration::from_secs(3),
        ));
        self.push(SmokeOp::Call(vec!["ime-select", SCIM_SOURCE]));
        self.push(SmokeOp::Delay(400));
        let (ix, iy) = menu_point(5);
        self.push(SmokeOp::Click(ix, iy));
        self.push(SmokeOp::Wait(
            WaitCondition::NativeSection("input"),
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::ClickCaptured("input"));
        self.push(SmokeOp::Wait(
            WaitCondition::EditorFocused,
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::Call(vec!["key", "n"]));
        self.push(SmokeOp::Call(vec!["key", "i"]));
        self.push(SmokeOp::Wait(WaitCondition::PreeditNonEmpty, Duration::from_secs(4)));
        self.push(SmokeOp::SaveSlot(Slot::Ime));
        self.push(SmokeOp::Call(vec!["key", "space"]));
        self.push(SmokeOp::Wait(WaitCondition::ImeCommit, Duration::from_secs(4)));
        self.push(SmokeOp::RestoreIme);
        // Native state snapshot before web entry.
        self.push(SmokeOp::SaveNativeState);
        // Web: enter WKWebView and click all 7 sections.
        self.push(SmokeOp::Click(TOP_WEB.0, TOP_WEB.1));
        self.push(SmokeOp::Wait(WaitCondition::Mode(AppMode::Web), Duration::from_secs(5)));
        self.push(SmokeOp::Wait(
            WaitCondition::Engine("wkwebview"),
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::Wait(WaitCondition::WebLoaded, Duration::from_secs(8)));
        self.push(SmokeOp::Wait(WaitCondition::EvalCapture, Duration::from_secs(4)));
        for index in WEB_ORDER {
            let (x, y) = menu_point(index);
            self.push(SmokeOp::Click(x, y));
            self.push(SmokeOp::Wait(WaitCondition::EvalChanged, Duration::from_secs(4)));
        }
        // WKWebView state: Buttons section, increment twice -> Count: 2.
        let (bx, by) = menu_point(2);
        self.push(SmokeOp::Click(bx, by));
        self.push(SmokeOp::Wait(WaitCondition::EvalCapture, Duration::from_secs(3)));
        self.push(SmokeOp::Wait(
            WaitCondition::EvalContains("Count: 0".into(), "STATE_ASSERTION_FAILED"),
            Duration::from_secs(3),
        ));
        self.push(SmokeOp::ClickCaptured("inc"));
        self.push(SmokeOp::Wait(
            WaitCondition::EvalContains("Count: 1".into(), "STATE_ASSERTION_FAILED"),
            Duration::from_secs(3),
        ));
        self.push(SmokeOp::ClickCaptured("inc"));
        self.push(SmokeOp::Wait(
            WaitCondition::EvalContains("Count: 2".into(), "STATE_ASSERTION_FAILED"),
            Duration::from_secs(3),
        ));
        // Switch to CEF: starts fresh Count: 0, increment -> Count: 1.
        self.push(SmokeOp::Click(TOP_ENGINE.0, TOP_ENGINE.1));
        self.push(SmokeOp::Wait(
            WaitCondition::EngineOverlay(true),
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::Click(ENGINE_ROW_CEF.0, ENGINE_ROW_CEF.1));
        self.push(SmokeOp::Wait(
            WaitCondition::Engine("cef"),
            Duration::from_secs(3),
        ));
        self.push(SmokeOp::Wait(WaitCondition::WebLoaded, Duration::from_secs(10)));
        self.push(SmokeOp::Wait(WaitCondition::EvalCapture, Duration::from_secs(4)));
        self.push(SmokeOp::Delay(200));
        let (bx, by) = menu_point(2);
        self.push(SmokeOp::Click(bx, by));
        self.push(SmokeOp::Wait(
            WaitCondition::EvalContains("Count: 0".into(), "STATE_ASSERTION_FAILED"),
            Duration::from_secs(4),
        ));
        self.push(SmokeOp::ClickCaptured("inc"));
        self.push(SmokeOp::Wait(
            WaitCondition::EvalContains("Count: 1".into(), "STATE_ASSERTION_FAILED"),
            Duration::from_secs(4),
        ));
        // Switch back to WKWebView: retained Count: 2.
        self.push(SmokeOp::Click(TOP_ENGINE.0, TOP_ENGINE.1));
        self.push(SmokeOp::Wait(
            WaitCondition::EngineOverlay(true),
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::Click(ENGINE_ROW_WK.0, ENGINE_ROW_WK.1));
        self.push(SmokeOp::Wait(
            WaitCondition::Engine("wkwebview"),
            Duration::from_secs(3),
        ));
        self.push(SmokeOp::Wait(WaitCondition::EvalCapture, Duration::from_secs(4)));
        self.push(SmokeOp::Wait(
            WaitCondition::EvalContains("Count: 2".into(), "STATE_ASSERTION_FAILED"),
            Duration::from_secs(4),
        ));
        // Native round-trip: native state unchanged, then both engines retained.
        self.push(SmokeOp::Click(TOP_NATIVE.0, TOP_NATIVE.1));
        self.push(SmokeOp::Wait(WaitCondition::Mode(AppMode::Native), Duration::from_secs(3)));
        self.push(SmokeOp::Wait(
            WaitCondition::NativeStateUnchanged,
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::Click(TOP_WEB.0, TOP_WEB.1));
        self.push(SmokeOp::Wait(WaitCondition::Mode(AppMode::Web), Duration::from_secs(5)));
        self.push(SmokeOp::Wait(
            WaitCondition::Engine("wkwebview"),
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::Wait(WaitCondition::EvalCapture, Duration::from_secs(4)));
        self.push(SmokeOp::Wait(
            WaitCondition::EvalContains("Count: 2".into(), "STATE_ASSERTION_FAILED"),
            Duration::from_secs(4),
        ));
        self.push(SmokeOp::Click(TOP_ENGINE.0, TOP_ENGINE.1));
        self.push(SmokeOp::Wait(
            WaitCondition::EngineOverlay(true),
            Duration::from_secs(2),
        ));
        self.push(SmokeOp::Click(ENGINE_ROW_CEF.0, ENGINE_ROW_CEF.1));
        self.push(SmokeOp::Wait(
            WaitCondition::Engine("cef"),
            Duration::from_secs(3),
        ));
        self.push(SmokeOp::Wait(WaitCondition::EvalCapture, Duration::from_secs(4)));
        self.push(SmokeOp::Wait(
            WaitCondition::EvalContains("Count: 1".into(), "STATE_ASSERTION_FAILED"),
            Duration::from_secs(4),
        ));
        self.push(SmokeOp::Click(TOP_NATIVE.0, TOP_NATIVE.1));
        self.push(SmokeOp::Wait(WaitCondition::Mode(AppMode::Native), Duration::from_secs(3)));
    }

    fn cleanup(&mut self) -> Result<(), StageError> {
        release_inputs(&self.helper, &self.original_source)
    }

    fn settle(&mut self, router: &mut ModeRouter) {
        let _ = router.pump();
    }

    fn check_wait(
        &mut self,
        router: &mut ModeRouter,
        condition: &WaitCondition,
    ) -> Result<bool, StageError> {
        match condition {
            WaitCondition::Delay => Ok(true),
            WaitCondition::NativeSection(expected) => {
                let value: serde_json::Value = serde_json::from_str(router.native().state_json())
                    .map_err(|_| smoke_failure("STATE_ASSERTION_FAILED"))?;
                let actual = value["activeSection"].as_str().unwrap_or("?");
                if actual != *expected {
                    trace(format!("native section actual={actual} expected={expected}"));
                }
                Ok(actual == *expected)
            }
            WaitCondition::Mode(mode) => Ok(router.mode() == *mode),
            WaitCondition::Engine(engine) => {
                let actual = router.shell().active_engine_id().unwrap_or("none");
                if actual != *engine {
                    trace(format!(
                        "engine wait actual={actual} expected={engine} mode={:?} status={:?}",
                        router.mode(),
                        router.shell().status()
                    ));
                }
                Ok(actual == *engine)
            }
            WaitCondition::EngineOverlay(open) => {
                Ok(router.shell().engine_overlay_open() == *open)
            }
            WaitCondition::WebLoaded => {
                self.settle(router);
                let probe = router.web_probe_state();
                let loaded = probe
                    .as_ref()
                    .map(|p| p.loaded && p.served >= 4)
                    .unwrap_or(false);
                if !loaded && self.wait_expired() {
                    trace(format!(
                        "web loaded wait expired mode={:?} engine={:?} status={:?} probe={probe:?}",
                        router.mode(),
                        router.shell().active_engine_id(),
                        router.shell().status()
                    ));
                }
                Ok(loaded)
            }
            WaitCondition::EditorFocused => {
                Ok(router.native().session().editor().focused_uid().is_some())
            }
            WaitCondition::CaretPresent => Ok(router.native().caret().ok().flatten().is_some()),
            WaitCondition::NativeValue(expected, token) => {
                let actual = native_value(router);
                if actual == *expected {
                    Ok(true)
                } else if self.wait_expired() {
                    trace(format!(
                        "native value actual={actual:?} editor={:?} expected={expected:?}",
                        router.native().session().editor().value()
                    ));
                    Err(smoke_failure(token))
                } else {
                    Ok(false)
                }
            }
            WaitCondition::Selection(expected) => Ok(native_selection(router) == *expected),
            WaitCondition::Pasteboard(expected, token) => {
                let mut backend = MacClipboardBackend::new();
                let matches = backend
                    .read_text()
                    .ok()
                    .flatten()
                    .is_some_and(|text| text == *expected);
                if matches {
                    Ok(true)
                } else if self.wait_expired() {
                    Err(smoke_failure(token))
                } else {
                    Ok(false)
                }
            }
            WaitCondition::CursorChangedFromSlot(slot, token) => {
                let Some(saved) = self.slot(*slot) else {
                    return Ok(false);
                };
                if native_cursor(router) != saved.cursor {
                    Ok(true)
                } else if self.wait_expired() {
                    Err(smoke_failure(token))
                } else {
                    Ok(false)
                }
            }
            WaitCondition::StateChangedFromSlot(slot, token) => {
                let Some(saved) = self.slot(*slot) else {
                    return Ok(false);
                };
                if native_value(router) != saved.value || native_cursor(router) != saved.cursor {
                    Ok(true)
                } else if self.wait_expired() {
                    Err(smoke_failure(token))
                } else {
                    Ok(false)
                }
            }
            WaitCondition::StateRestoredFromSlot(slot, token) => {
                let Some(saved) = self.slot(*slot) else {
                    return Ok(false);
                };
                if native_value(router) == saved.value {
                    Ok(true)
                } else if self.wait_expired() {
                    Err(smoke_failure(token))
                } else {
                    Ok(false)
                }
            }
            WaitCondition::PreeditNonEmpty => {
                let editor = router.native().session().editor();
                let preedit_ok = editor.preedit().is_some_and(|preedit| !preedit.text.is_empty());
                if !preedit_ok && self.wait_expired() {
                    trace(format!(
                        "preedit wait expired source={:?} preedit={:?} value={:?} ime_allowed={} composing={}",
                        self.helper.status().ok().map(|s| s.input_source),
                        editor.preedit().map(|p| p.text.clone()),
                        editor.value(),
                        router.native().ime_allowed(),
                        router.native().composing()
                    ));
                }
                Ok(preedit_ok && router.native().caret().ok().flatten().is_some())
            }
            WaitCondition::ImeCommit => {
                let Some(saved) = self.slot(Slot::Ime) else {
                    return Ok(false);
                };
                let editor = router.native().session().editor();
                let value = native_value(router);
                let cursor = editor.cursor();
                let committed_units = value.len().saturating_sub(saved.value.len());
                let caret_ok = router.native().caret().ok().flatten().is_some();
                let ok = editor.preedit().is_none()
                    && has_cjk(&value)
                    && committed_units > 0
                    && cursor == saved.cursor + committed_units
                    && caret_ok;
                if ok {
                    Ok(true)
                } else if self.wait_expired() {
                    trace(format!(
                        "ime commit saved={saved:?} value={value:?} cursor={cursor} preedit={:?} editor={:?}",
                        editor.preedit().map(|p| p.text.clone()),
                        editor.value()
                    ));
                    Err(smoke_failure("IME_ASSERTION_FAILED"))
                } else {
                    Ok(false)
                }
            }
            WaitCondition::EvalCapture => self.poll_eval(router, |_| Ok(true)),
            WaitCondition::EvalContains(expected, token) => {
                let expected = expected.clone();
                let token = *token;
                let matched = self.poll_eval(router, move |text| {
                    if text.contains(&expected) {
                        Ok(true)
                    } else {
                        Ok(false)
                    }
                })?;
                if !matched && self.wait_expired() {
                    return Err(smoke_failure(token));
                }
                Ok(matched)
            }
            WaitCondition::EvalChanged => {
                let last = self.last_eval_text.clone();
                let changed = self.poll_eval(router, move |text| Ok(text != last))?;
                if !changed && self.wait_expired() {
                    return Err(smoke_failure("STATE_ASSERTION_FAILED"));
                }
                Ok(changed)
            }
            WaitCondition::NativeStateUnchanged => {
                if native_shown_state(router.native().state_json())
                    == native_shown_state(&self.native_state)
                {
                    Ok(true)
                } else if self.wait_expired() {
                    Err(smoke_failure("STATE_ASSERTION_FAILED"))
                } else {
                    Ok(false)
                }
            }
        }
    }

    fn wait_expired(&self) -> bool {
        self.pending_wait
            .as_ref()
            .is_some_and(|(_, deadline)| Instant::now() >= *deadline)
    }

    fn slot(&self, slot: Slot) -> Option<SavedState> {
        let key = match slot {
            Slot::CursorA => "cursor_a",
            Slot::CursorB => "cursor_b",
            Slot::Undo => "undo",
            Slot::Ime => "ime",
        };
        self.slots.get(key).cloned()
    }

    fn set_slot(&mut self, slot: Slot, value: SavedState) {
        let key = match slot {
            Slot::CursorA => "cursor_a",
            Slot::CursorB => "cursor_b",
            Slot::Undo => "undo",
            Slot::Ime => "ime",
        };
        self.slots.insert(key.to_string(), value);
    }

    fn poll_eval(
        &mut self,
        router: &mut ModeRouter,
        check: impl FnOnce(&str) -> Result<bool, StageError>,
    ) -> Result<bool, StageError> {
        self.settle(router);
        if self.pending_eval.is_none() && Instant::now() >= self.next_eval_at {
            router
                .eval_web_script(WEB_STATE_SCRIPT)
                .map_err(|_| StageError::new("web_engine", "UNAVAILABLE"))?;
            self.pending_eval = Some("sent".into());
        }
        if self.pending_eval.is_some()
            && let Some(raw) = router.take_web_eval_result()
        {
            self.pending_eval = None;
            self.next_eval_at = Instant::now() + Duration::from_millis(120);
            let text = serde_json::from_str::<serde_json::Value>(&raw)
                .ok()
                .and_then(|value| value.get("text").and_then(|v| v.as_str()).map(str::to_string))
                .unwrap_or_default();
            let matched = check(&text)?;
            if matched {
                self.last_eval_text = text;
            }
            return Ok(matched);
        }
        Ok(false)
    }

    fn execute(&mut self, router: &mut ModeRouter, op: SmokeOp) -> Result<Option<()>, StageError> {
        match op {
            SmokeOp::Call(args) => {
                let owned: Vec<String> = args.into_iter().map(str::to_string).collect();
                let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
                let _ = self.helper.call(&refs)?;
                if refs.first() == Some(&"ime-select") {
                    if let Some(mtm) = objc2::MainThreadMarker::new() {
                        let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
                        app.deactivate();
                        #[allow(deprecated)]
                        app.activateIgnoringOtherApps(true);
                    }
                }
                self.pending_wait = Some((
                    WaitCondition::Delay,
                    Instant::now() + Duration::from_millis(90),
                ));
                Ok(None)
            }
            SmokeOp::Click(x, y) => {
                self.helper.click(x, y)?;
                self.pending_wait = Some((
                    WaitCondition::Delay,
                    Instant::now() + Duration::from_millis(90),
                ));
                Ok(None)
            }
            SmokeOp::ClickCaptured(which) => {
                let Some(&(x, y)) = self.points.get(which) else {
                    return Err(smoke_failure("WINDOW_NOT_FOUND"));
                };
                self.helper.click(x, TOP_BAR + y)?;
                self.pending_wait = Some((
                    WaitCondition::Delay,
                    Instant::now() + Duration::from_millis(90),
                ));
                Ok(None)
            }
            SmokeOp::CaptureNode(tap, which) => {
                let uid = if tap == "__input__" {
                    find_input_uid(router.native().session().tree())
                } else {
                    find_tap_uid(router.native().session().tree(), tap)
                };
                let Some(center) = uid.and_then(|uid| frame_node_center(router, &uid)) else {
                    return Err(smoke_failure("STATE_ASSERTION_FAILED"));
                };
                self.points.insert(which.to_string(), center);
                Ok(Some(()))
            }
            SmokeOp::SaveSlot(slot) => {
                self.set_slot(
                    slot,
                    SavedState {
                        value: native_value(router),
                        cursor: native_cursor(router),
                    },
                );
                Ok(Some(()))
            }
            SmokeOp::SaveNativeState => {
                self.native_state = router.native().state_json().to_string();
                Ok(Some(()))
            }
            SmokeOp::Wait(condition, timeout) => {
                trace(format!("wait {condition:?}"));
                self.pending_wait = Some((condition, Instant::now() + timeout));
                Ok(None)
            }
            SmokeOp::Delay(ms) => {
                self.pending_wait = Some((
                    WaitCondition::Delay,
                    Instant::now() + Duration::from_millis(ms),
                ));
                Ok(None)
            }
            SmokeOp::RestoreIme => {
                self.helper
                    .ime_restore()
                    .map_err(|_| smoke_failure("RELEASE_INPUT_FAILED"))?;
                Ok(Some(()))
            }
        }
    }

    pub fn tick(&mut self, router: &mut ModeRouter) -> Option<Result<String, StageError>> {
        if self.done {
            return None;
        }
        self.settle(router);
        if self.started.elapsed() > Duration::from_secs(60) {
            let _ = self.cleanup();
            self.done = true;
            return Some(Err(smoke_failure("STATE_ASSERTION_FAILED")));
        }
        if let Some((condition, deadline)) = self.pending_wait.clone() {
            if matches!(condition, WaitCondition::Delay) {
                if Instant::now() >= deadline {
                    self.pending_wait = None;
                } else {
                    return None;
                }
            } else {
                match self.check_wait(router, &condition) {
                    Ok(true) => self.pending_wait = None,
                    Ok(false) => {
                        if Instant::now() >= deadline {
                            let token = self.timeout_token(&condition);
                            let _ = self.cleanup();
                            self.done = true;
                            return Some(Err(token));
                        }
                        return None;
                    }
                    Err(error) => {
                        trace(format!("wait failed {condition:?}: {} {}", error.stage, error.reason));
                        let cleanup = self.cleanup();
                        self.done = true;
                        return Some(Err(cleanup.err().unwrap_or(error)));
                    }
                }
            }
        }
        loop {
            let Some(op) = self.ops.pop_front() else {
                if let Err(error) = self.cleanup() {
                    self.done = true;
                    return Some(Err(error));
                }
                self.done = true;
                return Some(Ok(macos_smoke_success_line(self.scale)));
            };
            trace(format!("op {op:?}"));
            match self.execute(router, op) {
                Ok(Some(())) => continue,
                Ok(None) => return None,
                Err(error) => {
                    let cleanup = self.cleanup();
                    self.done = true;
                    return Some(Err(cleanup.err().unwrap_or(error)));
                }
            }
        }
    }

    fn timeout_token(&self, condition: &WaitCondition) -> StageError {
        match condition {
            WaitCondition::NativeValue(_, token)
            | WaitCondition::Pasteboard(_, token)
            | WaitCondition::CursorChangedFromSlot(_, token)
            | WaitCondition::StateChangedFromSlot(_, token)
            | WaitCondition::StateRestoredFromSlot(_, token) => smoke_failure(token),
            WaitCondition::EvalContains(_, token) => smoke_failure(token),
            WaitCondition::EvalChanged => {
                smoke_failure("STATE_ASSERTION_FAILED")
            }
            WaitCondition::EditorFocused
            | WaitCondition::CaretPresent
            | WaitCondition::Selection(_) => smoke_failure("EDIT_ASSERTION_FAILED"),
            WaitCondition::PreeditNonEmpty | WaitCondition::ImeCommit => {
                smoke_failure("IME_ASSERTION_FAILED")
            }
            WaitCondition::Engine("cef") | WaitCondition::WebLoaded => {
                StageError::new("web_engine", "CEF_BOOT_FAILED")
            }
            WaitCondition::Engine("wkwebview") => {
                StageError::new("web_engine", "WKWEBVIEW_UNAVAILABLE")
            }
            _ => smoke_failure("STATE_ASSERTION_FAILED"),
        }
    }
}
