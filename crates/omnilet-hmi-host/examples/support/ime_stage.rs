//! D9 IME smoke stage: real ibus preedit/commit, candidate screenshot diff, caret-x checks.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use omnilet_displaylist::encode;
use omnilet_hmi_host::gpu::GpuRenderer;
use omnilet_hmi_host::host_input::{
    HostImeEvent, HostInputAdapter, HostInputEvent, HostWindowAction, ImeCursorArea,
};
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_host::winit_input::WinitInputState;
use omnilet_hmi_render::dynamic::ViewportSize;
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;
use omnilet_render::{DamageReport, RenderCommands, Renderer};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

use crate::edit_helpers;
use crate::host_stage::{HostSmokeEvent, HostStage, Tick};
use crate::x11_inject;

const IME_TIMEOUT: Duration = Duration::from_secs(8);
const FOCUS_POLL: Duration = Duration::from_millis(25);
const INITIAL_DELAY: Duration = Duration::from_millis(150);
const CANDIDATE_MIN_OUTSIDE_PIXELS: u64 = 16;
const IME_SMOKE_LINE: &str = "IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact";

pub(crate) struct ImeStage {
    session: DynamicSession,
    adapter: HostInputAdapter,
    input: WinitInputState,
    started: bool,
    helper_completed: bool,
    deadline: Instant,
    next_focus_poll: Instant,
    before: PathBuf,
    during: PathBuf,
    before_origin: Option<PhysicalPosition<i32>>,
    preedit_seen: bool,
    commit_text: Option<String>,
    candidate_ok: bool,
    candidate_captured: bool,
    last_caret: Option<ImeCursorArea>,
}

impl ImeStage {
    pub(crate) fn new(renderer: &mut GpuRenderer) -> Result<Self, String> {
        precheck_tools()?;
        let session = DynamicSession::load(
            crate::EDIT_SCRIPT,
            ViewportSize {
                width: 360,
                height: 240,
            },
        )
        .map_err(|error| format!("load={error}"))?;
        let bytes =
            encode(session.display_list()).map_err(|error| format!("initial encode={error:?}"))?;
        renderer.report_damage(DamageReport { full_redraw: true });
        renderer
            .submit(RenderCommands { payload: &bytes })
            .map_err(|error| format!("initial submit={error:?}"))?;
        let now = Instant::now();
        let pid = std::process::id();
        let tmp = std::env::temp_dir();
        Ok(Self {
            session,
            adapter: HostInputAdapter::new(),
            input: WinitInputState::new(),
            started: false,
            helper_completed: false,
            deadline: now + IME_TIMEOUT,
            next_focus_poll: now,
            before: tmp.join(format!("omnilet-d9-ime-{pid}-before.png")),
            during: tmp.join(format!("omnilet-d9-ime-{pid}-during.png")),
            before_origin: None,
            preedit_seen: false,
            commit_text: None,
            candidate_ok: false,
            candidate_captured: false,
            last_caret: None,
        })
    }

    pub(crate) fn paths(&self) -> String {
        format!(
            "before={} during={}",
            self.before.display(),
            self.during.display()
        )
    }

    pub(crate) fn mark_completed(&mut self) {
        self.helper_completed = true;
    }

    pub(crate) fn tick(
        &mut self,
        window: &Window,
        proxy: EventLoopProxy<HostSmokeEvent>,
        now: Instant,
    ) -> Result<Tick, String> {
        self.tick_inner(window, proxy, now)
            .map_err(|error| format!("{error} {}", self.paths()))
    }

    fn tick_inner(
        &mut self,
        window: &Window,
        proxy: EventLoopProxy<HostSmokeEvent>,
        now: Instant,
    ) -> Result<Tick, String> {
        if now >= self.deadline {
            let reason = if self.started {
                "timeout waiting for IME preedit/commit"
            } else {
                "timeout waiting for IME focus"
            };
            return Err(reason.into());
        }
        if !self.started {
            if now >= self.next_focus_poll {
                self.next_focus_poll = now + FOCUS_POLL;
                if window.has_focus() {
                    self.spawn_helper(window, proxy)?;
                    self.started = true;
                }
            }
            if !self.started {
                return Ok(Tick::Wait(self.deadline.min(self.next_focus_poll)));
            }
        }
        if self.helper_completed
            && let Some(line) = self.complete_line()?
        {
            return Ok(Tick::Complete(line));
        }
        Ok(Tick::Wait(self.deadline))
    }

    pub(crate) fn handle_window_event(
        &mut self,
        event: &WindowEvent,
        window: &Window,
        renderer: &mut GpuRenderer,
    ) -> Result<Option<String>, String> {
        let Some(host_event) = self.input.translate(event) else {
            return Ok(None);
        };
        let preedit_now = matches!(
            &host_event,
            HostInputEvent::Ime(HostImeEvent::Preedit { text, .. }) if !text.is_empty()
        );
        let commit_now = match &host_event {
            HostInputEvent::Ime(HostImeEvent::Commit(text))
                if !text.is_empty() && !text.is_ascii() =>
            {
                Some(text.clone())
            }
            _ => None,
        };
        let outcome = self
            .adapter
            .handle(&mut self.session, host_event)
            .map_err(|error| format!("adapter={error}"))?;
        for action in outcome.actions {
            match action {
                HostWindowAction::SetImeAllowed(allowed) => window.set_ime_allowed(allowed),
                HostWindowAction::SetImeCursorArea(area) => {
                    let expected = current_caret(&self.session)?;
                    if area != expected {
                        return Err(format!("caret action={area:?} expected={expected:?}"));
                    }
                    let x =
                        i32::try_from(area.x).map_err(|_| "cursor area x overflow".to_owned())?;
                    let y =
                        i32::try_from(area.y).map_err(|_| "cursor area y overflow".to_owned())?;
                    window.set_ime_cursor_area(
                        PhysicalPosition::new(x, y),
                        PhysicalSize::new(area.width, area.height),
                    );
                    self.last_caret = Some(area);
                }
            }
        }
        if let Some(input) = outcome.input.as_ref()
            && (!input.damage_rects.is_empty() || input.outcome.is_some())
        {
            edit_helpers::submit_edit_partial(&self.session, renderer)?;
        }
        if preedit_now {
            self.preedit_seen = true;
            if !self.candidate_captured {
                self.capture_during(window)?;
            }
        }
        if let Some(text) = commit_now {
            self.commit_text = Some(text);
        }
        Ok(None)
    }

    fn spawn_helper(
        &mut self,
        window: &Window,
        proxy: EventLoopProxy<HostSmokeEvent>,
    ) -> Result<(), String> {
        let scale = window.scale_factor();
        if scale != 1.0 {
            return Err(format!("scale={scale}"));
        }
        let origin = window
            .inner_position()
            .map_err(|error| format!("inner_position={error:?}"))?;
        thread::sleep(INITIAL_DELAY);
        capture_screenshot(&self.before)?;
        self.before_origin = Some(origin);
        let handle = window
            .window_handle()
            .map_err(|error| format!("xid={error:?}"))?;
        let xid = match handle.as_raw() {
            RawWindowHandle::Xlib(handle) => handle.window,
            RawWindowHandle::Xcb(handle) => u64::from(handle.window.get()),
            _ => return Err("xid unsupported window handle".into()),
        };
        let node = self
            .session
            .frame()
            .nodes
            .iter()
            .find(|node| node.uid == "2")
            .ok_or_else(|| "missing first input node".to_owned())?;
        let width = i32::try_from(node.rect.width).map_err(|_| "node width overflow")?;
        let height = i32::try_from(node.rect.height).map_err(|_| "node height overflow")?;
        let center_x = node
            .rect
            .x
            .checked_add(width / 2)
            .ok_or_else(|| "node x overflow".to_owned())?;
        let center_y = node
            .rect
            .y
            .checked_add(height / 2)
            .ok_or_else(|| "node y overflow".to_owned())?;
        let viewport = self.session.viewport();
        let viewport_width =
            i32::try_from(viewport.width).map_err(|_| "viewport width overflow")?;
        let viewport_height =
            i32::try_from(viewport.height).map_err(|_| "viewport height overflow")?;
        if center_x < 0 || center_y < 0 || center_x >= viewport_width || center_y >= viewport_height
        {
            return Err(format!(
                "target outside viewport center={center_x},{center_y}"
            ));
        }
        let target_x = origin
            .x
            .checked_add(center_x)
            .ok_or_else(|| "target x overflow".to_owned())?;
        let target_y = origin
            .y
            .checked_add(center_y)
            .ok_or_else(|| "target y overflow".to_owned())?;
        thread::spawn(move || {
            x11_inject::run_ime_sequence(proxy, xid, (target_x, target_y));
        });
        Ok(())
    }

    fn capture_during(&mut self, window: &Window) -> Result<(), String> {
        let origin = window
            .inner_position()
            .map_err(|error| format!("inner_position={error:?}"))?;
        if self.before_origin != Some(origin) {
            return Err(format!(
                "window origin changed before={:?} during={origin:?}",
                self.before_origin
            ));
        }
        capture_screenshot(&self.during)?;
        let uid = self
            .session
            .editor()
            .focused_uid()
            .ok_or_else(|| "candidate capture without focused input".to_owned())?;
        let node = self
            .session
            .frame()
            .nodes
            .iter()
            .find(|node| node.uid == uid)
            .ok_or_else(|| "focused input node missing".to_owned())?;
        let root_x = origin
            .x
            .checked_add(node.rect.x)
            .ok_or_else(|| "input rect x overflow".to_owned())?;
        let root_y = origin
            .y
            .checked_add(node.rect.y)
            .ok_or_else(|| "input rect y overflow".to_owned())?;
        if root_x < 0 || root_y < 0 || node.rect.width == 0 || node.rect.height == 0 {
            return Err(format!(
                "invalid input rect x={root_x} y={root_y} width={} height={}",
                node.rect.width, node.rect.height
            ));
        }
        let input_rect = format!("{root_x},{root_y},{},{}", node.rect.width, node.rect.height);
        let parsed = screenshot_diff(&self.before, &self.during, &input_rect)?;
        let outside_bbox = parse_bbox(&parsed["outside_bbox"]);
        let outside_pixels = parsed["outside_pixels"].as_u64().unwrap_or(0);
        let inside_pixels = parsed["inside_pixels"].as_u64().unwrap_or(0);
        let offset = outside_bbox
            .map(|bbox| {
                (
                    bbox[0].saturating_sub(i64::from(root_x)),
                    bbox[1].saturating_sub(i64::from(root_y)),
                )
            })
            .map(|(dx, dy)| format!("{dx},{dy}"))
            .unwrap_or_else(|| "none".into());
        eprintln!(
            "IME_CANDIDATE input_rect={input_rect} bbox={} outside_bbox={} inside_pixels={inside_pixels} outside_pixels={outside_pixels} offset={offset}",
            dump_json(&parsed["bbox"]),
            dump_json(&parsed["outside_bbox"])
        );
        self.candidate_captured = true;
        if outside_bbox.is_none() || outside_pixels < CANDIDATE_MIN_OUTSIDE_PIXELS {
            return Err(format!(
                "candidate outside_bbox={} outside_pixels={outside_pixels}",
                dump_json(&parsed["outside_bbox"])
            ));
        }
        self.candidate_ok = true;
        Ok(())
    }

    fn complete_line(&self) -> Result<Option<String>, String> {
        if !self.preedit_seen || !self.candidate_ok || self.last_caret.is_none() {
            return Ok(None);
        }
        let Some(committed) = self.commit_text.as_deref() else {
            return Ok(None);
        };
        if self.session.editor().focused_uid() != Some("2") {
            return Ok(None);
        }
        let Some(first) = edit_helpers::find_input_value(self.session.tree(), "2") else {
            return Ok(None);
        };
        if first != committed {
            return Ok(None);
        }
        let state: serde_json::Value = serde_json::from_str(self.session.state_json())
            .map_err(|error| format!("state={error}"))?;
        if state["inputCalls"].as_u64() != Some(1) {
            return Ok(None);
        }
        let expected = current_caret(&self.session)?;
        if self.last_caret != Some(expected) {
            return Err(format!(
                "last caret={:?} expected={expected:?}",
                self.last_caret
            ));
        }
        let full = rasterize_pixels_with_fonts(self.session.display_list(), &FontRegistry::new())
            .map_err(|error| format!("full raster={error:?}"))?;
        if self.session.frame_rgba() != full.rgba.as_slice() {
            return Err("session pixels differ from full raster".into());
        }
        let _ = fs::remove_file(&self.before);
        let _ = fs::remove_file(&self.during);
        Ok(Some(IME_SMOKE_LINE.to_string()))
    }
}

fn current_caret(session: &DynamicSession) -> Result<ImeCursorArea, String> {
    let pixels = session
        .input_caret()
        .map_err(|error| format!("caret query={error}"))?
        .ok_or_else(|| "caret action without focused caret".to_owned())?;
    Ok(ImeCursorArea {
        x: pixels.x,
        y: pixels.y,
        width: pixels.width,
        height: pixels.height,
    })
}

fn python_bin() -> String {
    std::env::var("OMNILET_IME_PYTHON").unwrap_or_else(|_| "python3".into())
}

fn diff_script() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/ime_screenshot_diff.py")
}

fn precheck_tools() -> Result<(), String> {
    let status = Command::new(python_bin())
        .args(["-c", "import PIL"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| format!("python precheck={error}"))?;
    if !status.success() {
        return Err("Python Pillow precheck failed".into());
    }
    let status = Command::new("gnome-screenshot")
        .arg("--help")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| format!("screenshot precheck={error}"))?;
    if !status.success() {
        return Err(format!("gnome-screenshot precheck failed status={status}"));
    }
    let script = diff_script();
    if !script.is_file() {
        return Err(format!("diff script missing path={}", script.display()));
    }
    Ok(())
}

fn capture_screenshot(path: &Path) -> Result<(), String> {
    let status = Command::new("gnome-screenshot")
        .arg("-f")
        .arg(path)
        .stdout(Stdio::null())
        .status()
        .map_err(|error| format!("screenshot spawn={error}"))?;
    if !status.success() {
        return Err(format!("screenshot failed status={status}"));
    }
    if !path.exists() {
        return Err(format!("screenshot missing path={}", path.display()));
    }
    Ok(())
}

fn screenshot_diff(
    before: &Path,
    during: &Path,
    input_rect: &str,
) -> Result<serde_json::Value, String> {
    let output = Command::new(python_bin())
        .arg(diff_script())
        .arg("--before")
        .arg(before)
        .arg("--during")
        .arg(during)
        .arg("--input-rect")
        .arg(input_rect)
        .output()
        .map_err(|error| format!("diff spawn={error}"))?;
    if !output.status.success() {
        return Err(format!(
            "diff failed status={} stderr={}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    serde_json::from_str(&stdout).map_err(|error| format!("diff json={error} line={stdout}"))
}

fn parse_bbox(value: &serde_json::Value) -> Option<[i64; 4]> {
    let array = value.as_array()?;
    if array.len() != 4 {
        return None;
    }
    Some([
        array[0].as_i64()?,
        array[1].as_i64()?,
        array[2].as_i64()?,
        array[3].as_i64()?,
    ])
}

fn dump_json(value: &serde_json::Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".into())
}

pub(crate) fn start(
    host: &mut Option<HostStage>,
    ime: &mut Option<ImeStage>,
    renderer: &mut Option<GpuRenderer>,
    window: Option<&Arc<Window>>,
    event_loop: &ActiveEventLoop,
) -> Result<(), String> {
    let renderer = renderer
        .as_mut()
        .ok_or_else(|| "renderer missing".to_owned())?;
    let stage = ImeStage::new(renderer)?;
    let window = window.ok_or_else(|| "window missing".to_owned())?;
    *host = None;
    *ime = Some(stage);
    window.focus_window();
    event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now()));
    Ok(())
}

pub(crate) fn process_event(
    ime: &mut Option<ImeStage>,
    window: Option<&Window>,
    renderer: &mut Option<GpuRenderer>,
    event: &WindowEvent,
) -> Result<Option<String>, String> {
    let (Some(stage), Some(window), Some(renderer)) = (ime.as_mut(), window, renderer.as_mut())
    else {
        return Ok(None);
    };
    stage
        .handle_window_event(event, window, renderer)
        .map_err(|error| format!("{error} {}", stage.paths()))
}
