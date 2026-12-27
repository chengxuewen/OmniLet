//! D11 editing follow-up smoke stage: word editing, custom keybinding and clipboard.
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use omnilet_displaylist::encode;
use omnilet_hmi_host::clipboard::ClipboardBackend;
use omnilet_hmi_host::gpu::GpuRenderer;
use omnilet_hmi_host::host_input::{
    HostInputAdapter, HostModifiers, HostWindowAction, ImeCursorArea,
};
use omnilet_hmi_host::keymap::{BindingKey, EditAction, KeyChord, KeybindingSet};
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_host::winit_input::WinitInputState;
use omnilet_hmi_host::x11_clipboard::X11ClipboardBackend;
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
use crate::x11_inject;

const EDIT_FOLLOWUP_TIMEOUT: Duration = Duration::from_secs(8);
const FOCUS_POLL: Duration = Duration::from_millis(25);
const INITIAL_DELAY: Duration = Duration::from_millis(150);
const FINAL_VALUE: &str = "ab cdab cd";
const EDIT_FOLLOWUP_LINE: &str =
    "EDIT_FOLLOWUP_SMOKE word=ok copy=ok cut=ok paste=ok keymap=ok caret=exact";

pub(crate) struct InputFollowupStage {
    session: DynamicSession,
    adapter: HostInputAdapter,
    input: WinitInputState,
    started: bool,
    helper_completed: bool,
    deadline: Instant,
    next_focus_poll: Instant,
    last_caret: Option<ImeCursorArea>,
    saw_typed: bool,
    word_left_seen: bool,
    word_right_seen: bool,
    delete_left_seen: bool,
    delete_right_seen: bool,
    cleared_seen: bool,
    retyped_seen: bool,
    selected_seen: bool,
    pasted_seen: bool,
    cut_seen: bool,
    final_paste_seen: bool,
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

impl InputFollowupStage {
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
        let mut clear = X11ClipboardBackend::new();
        clear
            .write_text("")
            .map_err(|error| format!("clear clipboard={error}"))?;
        drop(clear);
        let mut keybindings = KeybindingSet::default_editing();
        let custom = KeyChord::new(
            BindingKey::Char('c'),
            HostModifiers {
                control: true,
                shift: true,
                ..Default::default()
            },
        )
        .map_err(|error| format!("custom keybinding={error}"))?;
        keybindings
            .bind(custom, EditAction::Copy)
            .map_err(|error| format!("custom keybinding={error}"))?;
        let adapter = HostInputAdapter::new()
            .with_keybindings(keybindings)
            .with_clipboard_backend(Box::new(X11ClipboardBackend::new()));
        let now = Instant::now();
        Ok(Self {
            session,
            adapter,
            input: WinitInputState::new(),
            started: false,
            helper_completed: false,
            deadline: now + EDIT_FOLLOWUP_TIMEOUT,
            next_focus_poll: now,
            last_caret: None,
            saw_typed: false,
            word_left_seen: false,
            word_right_seen: false,
            delete_left_seen: false,
            delete_right_seen: false,
            cleared_seen: false,
            retyped_seen: false,
            selected_seen: false,
            pasted_seen: false,
            cut_seen: false,
            final_paste_seen: false,
            partial_steps: 0,
        })
    }

    pub(crate) fn paths(&self) -> String {
        "stage=input_followup".into()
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
                "timeout waiting for input followup"
            } else {
                "timeout waiting for input followup focus"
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
        if !self.saw_typed && value == "ab cd" && selection.is_none() && cursor == 5 {
            self.saw_typed = true;
        }
        if self.saw_typed
            && !self.word_left_seen
            && value == "ab cd"
            && selection.is_none()
            && cursor == 3
        {
            self.word_left_seen = true;
        }
        if self.word_left_seen
            && !self.word_right_seen
            && value == "ab cd"
            && selection.is_none()
            && cursor == 5
        {
            self.word_right_seen = true;
        }
        if self.word_right_seen
            && !self.delete_left_seen
            && value == "ab "
            && selection.is_none()
            && cursor == 3
        {
            self.delete_left_seen = true;
        }
        if self.delete_left_seen
            && !self.delete_right_seen
            && value == " "
            && selection.is_none()
            && cursor == 0
        {
            self.delete_right_seen = true;
        }
        if self.delete_right_seen
            && !self.cleared_seen
            && value.is_empty()
            && selection.is_none()
            && cursor == 0
        {
            self.cleared_seen = true;
        }
        if self.cleared_seen
            && !self.retyped_seen
            && value == "ab cd"
            && selection.is_none()
            && cursor == 5
        {
            self.retyped_seen = true;
        }
        if self.retyped_seen
            && !self.selected_seen
            && value == "ab cd"
            && selection == Some((0, 5))
            && cursor == 5
        {
            self.selected_seen = true;
        }
        if self.selected_seen
            && !self.pasted_seen
            && value == FINAL_VALUE
            && selection.is_none()
            && cursor == 10
        {
            self.pasted_seen = true;
        }
        if self.pasted_seen
            && !self.cut_seen
            && value.is_empty()
            && selection.is_none()
            && cursor == 0
        {
            self.cut_seen = true;
        }
        if self.cut_seen
            && !self.final_paste_seen
            && value == FINAL_VALUE
            && selection.is_none()
            && cursor == 10
        {
            self.final_paste_seen = true;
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
            .ok_or_else(|| "input followup missing first input".to_owned())?;
        let tree_node = find_node(self.session.tree(), "2")
            .ok_or_else(|| "input followup missing first tree input".to_owned())?;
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
        let viewport = self.session.viewport();
        let viewport_width =
            i32::try_from(viewport.width).map_err(|_| "viewport width overflow")?;
        let viewport_height =
            i32::try_from(viewport.height).map_err(|_| "viewport height overflow")?;
        if click_x < 0 || click_y < 0 || click_x >= viewport_width || click_y >= viewport_height {
            return Err(format!(
                "input followup target outside viewport {click_x},{click_y}"
            ));
        }
        let abs_x = origin
            .x
            .checked_add(click_x)
            .ok_or_else(|| "absolute target x overflow".to_owned())?;
        let abs_y = origin
            .y
            .checked_add(click_y)
            .ok_or_else(|| "absolute target y overflow".to_owned())?;
        thread::spawn(move || {
            thread::sleep(INITIAL_DELAY);
            x11_inject::run_input_followup_sequence(proxy, xid, (abs_x, abs_y));
        });
        Ok(())
    }

    fn complete_line(&self) -> Result<Option<String>, String> {
        if !(self.saw_typed
            && self.word_left_seen
            && self.word_right_seen
            && self.delete_left_seen
            && self.delete_right_seen
            && self.cleared_seen
            && self.retyped_seen
            && self.selected_seen
            && self.pasted_seen
            && self.cut_seen
            && self.final_paste_seen)
        {
            return Ok(None);
        }
        let editor = self.session.editor();
        if editor.focused_uid() != Some("2") {
            return Err(format!("final focused={:?}", editor.focused_uid()));
        }
        if editor.value() != FINAL_VALUE {
            return Err(format!("final value={:?}", editor.value()));
        }
        if editor.selection().is_some() {
            return Err(format!("final selection={:?}", editor.selection()));
        }
        if editor.cursor() != 10 {
            return Err(format!("final cursor={}", editor.cursor()));
        }
        let first = edit_helpers::find_input_value(self.session.tree(), "2")
            .ok_or_else(|| "final first input missing".to_owned())?;
        if first != FINAL_VALUE {
            return Err(format!("final tree value={first}"));
        }
        let state: serde_json::Value = serde_json::from_str(self.session.state_json())
            .map_err(|error| format!("final state={error}"))?;
        if state["first"].as_str() != Some(FINAL_VALUE) || state["inputCalls"].as_u64() != Some(16)
        {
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
        let internal = self.adapter.clipboard_internal().map(str::to_string);
        if internal.as_deref() != Some(FINAL_VALUE) {
            return Err(format!("final internal clipboard={internal:?}"));
        }
        let mut probe = X11ClipboardBackend::new();
        let system = probe
            .read_text()
            .map_err(|error| format!("system clipboard read={error}"))?;
        drop(probe);
        if system.as_deref() != Some(FINAL_VALUE) {
            return Err(format!("final system clipboard={system:?}"));
        }
        Ok(Some(EDIT_FOLLOWUP_LINE.to_string()))
    }
}

pub(crate) fn start(
    edit_closure: &mut Option<crate::edit_closure_stage::EditClosureStage>,
    input_followup: &mut Option<InputFollowupStage>,
    renderer: &mut Option<GpuRenderer>,
    window: Option<&Arc<Window>>,
    event_loop: &ActiveEventLoop,
) -> Result<(), String> {
    let renderer = renderer
        .as_mut()
        .ok_or_else(|| "renderer missing".to_owned())?;
    let stage = InputFollowupStage::new(renderer)?;
    let window = window.ok_or_else(|| "window missing".to_owned())?;
    *edit_closure = None;
    *input_followup = Some(stage);
    window.set_ime_allowed(false);
    window.focus_window();
    event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now()));
    Ok(())
}

pub(crate) fn process_event(
    input_followup: &mut Option<InputFollowupStage>,
    window: Option<&Window>,
    renderer: &mut Option<GpuRenderer>,
    event: &WindowEvent,
) -> Result<Option<String>, String> {
    let (Some(stage), Some(window), Some(renderer)) =
        (input_followup.as_mut(), window, renderer.as_mut())
    else {
        return Ok(None);
    };
    stage.handle_window_event(event, window, renderer)
}
