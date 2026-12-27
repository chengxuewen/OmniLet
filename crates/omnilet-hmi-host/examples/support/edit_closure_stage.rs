//! D10 editing closure smoke stage: deterministic XTEST selection/undo/redo.
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use omnilet_displaylist::encode;
use omnilet_hmi_host::gpu::GpuRenderer;
use omnilet_hmi_host::host_input::{HostInputAdapter, HostWindowAction, ImeCursorArea};
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_host::winit_input::WinitInputState;
use omnilet_hmi_render::dynamic::{DynamicNode, ViewportSize};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::{FrameMode, rasterize_pixels_with_fonts};
use omnilet_render::{DamageReport, RenderCommands, Renderer};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

use crate::edit_helpers;
use crate::host_stage::{HostSmokeEvent, Tick};
use crate::ime_stage::ImeStage;
use crate::x11_inject;

const EDIT_CLOSURE_TIMEOUT: Duration = Duration::from_secs(8);
const FOCUS_POLL: Duration = Duration::from_millis(25);
const INITIAL_DELAY: Duration = Duration::from_millis(150);
const EDIT_CLOSURE_LINE: &str =
    "EDIT_CLOSURE_SMOKE select_all=3 shift=2 drag=3 undo=ok redo=ok caret=exact";

pub(crate) struct EditClosureStage {
    session: DynamicSession,
    adapter: HostInputAdapter,
    input: WinitInputState,
    started: bool,
    helper_completed: bool,
    deadline: Instant,
    next_focus_poll: Instant,
    last_caret: Option<ImeCursorArea>,
    saw_typed: bool,
    undo_seen: bool,
    redo_seen: bool,
    select_all_seen: bool,
    shift_seen: bool,
    drag_seen: bool,
    partial_steps: u32,
}

fn find_node<'a>(node: &'a DynamicNode, uid: &str) -> Option<&'a DynamicNode> {
    if node.uid == uid {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_node(child, uid))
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

impl EditClosureStage {
    pub(crate) fn new(renderer: &mut GpuRenderer) -> Result<Self, String> {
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
        Ok(Self {
            session,
            adapter: HostInputAdapter::new(),
            input: WinitInputState::new(),
            started: false,
            helper_completed: false,
            deadline: now + EDIT_CLOSURE_TIMEOUT,
            next_focus_poll: now,
            last_caret: None,
            saw_typed: false,
            undo_seen: false,
            redo_seen: false,
            select_all_seen: false,
            shift_seen: false,
            drag_seen: false,
            partial_steps: 0,
        })
    }

    pub(crate) fn paths(&self) -> String {
        "stage=edit_closure".into()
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
        if now >= self.deadline {
            let reason = if self.started {
                "timeout waiting for editing closure"
            } else {
                "timeout waiting for edit closure focus"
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
        self.observe();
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
        let outcome = self
            .adapter
            .handle(&mut self.session, host_event)
            .map_err(|error| format!("adapter={error}"))?;
        for action in outcome.actions {
            match action {
                HostWindowAction::SetImeAllowed(_) => {}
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
            && edit_helpers::submit_edit_partial(&self.session, renderer)?
                == Some(FrameMode::Partial)
        {
            self.partial_steps += 1;
        }
        self.observe();
        Ok(None)
    }

    fn observe(&mut self) {
        let editor = self.session.editor();
        let value = editor.value();
        let selection = editor.selection();
        let cursor = editor.cursor();
        if !self.saw_typed && value == "abc" && selection.is_none() && cursor == 3 {
            self.saw_typed = true;
        }
        if self.saw_typed
            && !self.undo_seen
            && value.is_empty()
            && selection.is_none()
            && cursor == 0
        {
            self.undo_seen = true;
        }
        if self.undo_seen && !self.redo_seen && value == "abc" && selection.is_none() && cursor == 3
        {
            self.redo_seen = true;
        }
        if self.redo_seen
            && !self.select_all_seen
            && value == "abc"
            && selection == Some((0, 3))
            && cursor == 3
        {
            self.select_all_seen = true;
        }
        if self.select_all_seen
            && !self.shift_seen
            && value == "abc"
            && selection == Some((0, 2))
            && cursor == 2
        {
            self.shift_seen = true;
        }
        if self.shift_seen
            && !self.drag_seen
            && value == "abc"
            && selection == Some((0, 3))
            && cursor == 0
        {
            self.drag_seen = true;
        }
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
        let handle = window
            .window_handle()
            .map_err(|error| format!("xid={error:?}"))?;
        let xid = match handle.as_raw() {
            RawWindowHandle::Xlib(handle) => handle.window,
            RawWindowHandle::Xcb(handle) => u64::from(handle.window.get()),
            _ => return Err("xid unsupported window handle".into()),
        };
        let origin = window
            .inner_position()
            .map_err(|error| format!("inner_position={error:?}"))?;
        let node = self
            .session
            .frame()
            .nodes
            .iter()
            .find(|node| node.uid == "2")
            .ok_or_else(|| "edit closure missing first input".to_owned())?;
        let tree_node = find_node(self.session.tree(), "2")
            .ok_or_else(|| "edit closure missing first tree input".to_owned())?;
        let pad = i32::try_from(tree_node.style.padding)
            .map_err(|_| "input padding overflow".to_owned())?;
        let width = i32::try_from(node.rect.width).map_err(|_| "input width overflow")?;
        let height = i32::try_from(node.rect.height).map_err(|_| "input height overflow")?;
        if width <= 2 * pad || height <= 2 * pad {
            return Err("input inner area non-positive".into());
        }
        let click_x = node
            .rect
            .x
            .checked_add(width / 2)
            .ok_or_else(|| "click x overflow".to_owned())?;
        let click_y = node
            .rect
            .y
            .checked_add(height / 2)
            .ok_or_else(|| "click y overflow".to_owned())?;
        let inner_left = node
            .rect
            .x
            .checked_add(pad)
            .ok_or_else(|| "inner left overflow".to_owned())?;
        let inner_right = node
            .rect
            .x
            .checked_add(width)
            .and_then(|value| value.checked_sub(pad))
            .ok_or_else(|| "inner right overflow".to_owned())?;
        let viewport = self.session.viewport();
        let viewport_width =
            i32::try_from(viewport.width).map_err(|_| "viewport width overflow")?;
        let viewport_height =
            i32::try_from(viewport.height).map_err(|_| "viewport height overflow")?;
        let to_abs = |x: i32, y: i32| -> Result<(i32, i32), String> {
            if x < 0 || y < 0 || x >= viewport_width || y >= viewport_height {
                return Err(format!("edit closure target outside viewport {x},{y}"));
            }
            let abs_x = origin
                .x
                .checked_add(x)
                .ok_or_else(|| "absolute target x overflow".to_owned())?;
            let abs_y = origin
                .y
                .checked_add(y)
                .ok_or_else(|| "absolute target y overflow".to_owned())?;
            Ok((abs_x, abs_y))
        };
        let click = to_abs(click_x, click_y)?;
        let drag_from = to_abs(inner_right, click_y)?;
        let drag_to = to_abs(inner_left, click_y)?;
        thread::spawn(move || {
            thread::sleep(INITIAL_DELAY);
            x11_inject::run_edit_closure_sequence(proxy, xid, click, drag_from, drag_to);
        });
        Ok(())
    }

    fn complete_line(&self) -> Result<Option<String>, String> {
        if !(self.saw_typed
            && self.undo_seen
            && self.redo_seen
            && self.select_all_seen
            && self.shift_seen
            && self.drag_seen)
        {
            return Ok(None);
        }
        let editor = self.session.editor();
        if editor.focused_uid() != Some("2") {
            return Err(format!("final focused={:?}", editor.focused_uid()));
        }
        if editor.value() != "abc" {
            return Err(format!("final value={:?}", editor.value()));
        }
        if editor.selection() != Some((0, 3)) {
            return Err(format!("final selection={:?}", editor.selection()));
        }
        if editor.cursor() != 0 {
            return Err(format!("final cursor={}", editor.cursor()));
        }
        let first = edit_helpers::find_input_value(self.session.tree(), "2")
            .ok_or_else(|| "final first input missing".to_owned())?;
        if first != "abc" {
            return Err(format!("final tree value={first}"));
        }
        let state: serde_json::Value = serde_json::from_str(self.session.state_json())
            .map_err(|error| format!("final state={error}"))?;
        if state["first"].as_str() != Some("abc") || state["inputCalls"].as_u64() != Some(5) {
            return Err(format!(
                "final state first={} inputCalls={}",
                state["first"], state["inputCalls"]
            ));
        }
        let expected = current_caret(&self.session)?;
        if self.last_caret != Some(expected) {
            return Err(format!(
                "final caret={:?} expected={expected:?}",
                self.last_caret
            ));
        }
        if self.partial_steps == 0 {
            return Err("no partial edit updates observed".into());
        }
        let full = rasterize_pixels_with_fonts(self.session.display_list(), &FontRegistry::new())
            .map_err(|error| format!("final full raster={error:?}"))?;
        if self.session.frame_rgba() != full.rgba.as_slice() {
            return Err("final pixels differ from full raster".into());
        }
        Ok(Some(EDIT_CLOSURE_LINE.to_string()))
    }
}

pub(crate) fn start(
    ime: &mut Option<ImeStage>,
    edit_closure: &mut Option<EditClosureStage>,
    renderer: &mut Option<GpuRenderer>,
    window: Option<&Arc<Window>>,
    event_loop: &ActiveEventLoop,
) -> Result<(), String> {
    let renderer = renderer
        .as_mut()
        .ok_or_else(|| "renderer missing".to_owned())?;
    let stage = EditClosureStage::new(renderer)?;
    let window = window.ok_or_else(|| "window missing".to_owned())?;
    *ime = None;
    *edit_closure = Some(stage);
    window.set_ime_allowed(false);
    window.focus_window();
    event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now()));
    Ok(())
}

pub(crate) fn process_event(
    edit_closure: &mut Option<EditClosureStage>,
    window: Option<&Window>,
    renderer: &mut Option<GpuRenderer>,
    event: &WindowEvent,
) -> Result<Option<String>, String> {
    let (Some(stage), Some(window), Some(renderer)) =
        (edit_closure.as_mut(), window, renderer.as_mut())
    else {
        return Ok(None);
    };
    stage.handle_window_event(event, window, renderer)
}
