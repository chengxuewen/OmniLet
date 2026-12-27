//! Host-input smoke stage coordinator (focus gate, helper spawn, deadline).
use super::x11_inject;
use omnilet_displaylist::encode;
use omnilet_hmi_host::gpu::GpuRenderer;
use omnilet_hmi_host::host_input::{HostInputAdapter, HostWindowAction};
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_host::winit_input::WinitInputState;
use omnilet_hmi_render::dynamic::ViewportSize;
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;
use omnilet_render::{DamageReport, RenderCommands, Renderer};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

const HOST_TIMEOUT: Duration = Duration::from_secs(5);
const FOCUS_POLL: Duration = Duration::from_millis(25);
const INITIAL_DELAY: Duration = Duration::from_millis(150);

#[derive(Debug)]
pub(crate) enum HostSmokeEvent {
    Failed(String),
    Completed,
}

pub(crate) enum Tick {
    Wait(Instant),
    Complete(String),
}

pub(crate) struct HostStage {
    session: DynamicSession,
    adapter: HostInputAdapter,
    input: WinitInputState,
    started: bool,
    helper_completed: bool,
    deadline: Instant,
    next_focus_poll: Instant,
}

impl HostStage {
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
            deadline: now + HOST_TIMEOUT,
            next_focus_poll: now,
        })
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
                "timeout waiting for input"
            } else {
                "timeout waiting for focus"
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
        if self.helper_completed {
            if let Some(line) = self.complete_line()? {
                return Ok(Tick::Complete(line));
            }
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
                // D9 runs this stage with real ibus active; only ImeStage applies
                // SetImeAllowed so D8 keyboard injection stays deterministic.
                HostWindowAction::SetImeAllowed(_) => {}
                HostWindowAction::SetImeCursorArea(area) => {
                    let x =
                        i32::try_from(area.x).map_err(|_| "cursor area x overflow".to_owned())?;
                    let y =
                        i32::try_from(area.y).map_err(|_| "cursor area y overflow".to_owned())?;
                    window.set_ime_cursor_area(
                        PhysicalPosition::new(x, y),
                        PhysicalSize::new(area.width, area.height),
                    );
                }
            }
        }
        if let Some(input) = outcome.input.as_ref()
            && (!input.damage_rects.is_empty() || input.outcome.is_some())
        {
            crate::edit_helpers::submit_edit_partial(&self.session, renderer)?;
        }
        Ok(None)
    }

    fn complete_line(&self) -> Result<Option<String>, String> {
        if self.session.editor().focused_uid() != Some("3") {
            return Ok(None);
        }
        let Some(first) = crate::edit_helpers::find_input_value(self.session.tree(), "2") else {
            return Ok(None);
        };
        let Some(second) = crate::edit_helpers::find_input_value(self.session.tree(), "3") else {
            return Ok(None);
        };
        if first != "ac" || second != "d" {
            return Ok(None);
        }
        let state: serde_json::Value = serde_json::from_str(self.session.state_json())
            .map_err(|error| format!("state={error}"))?;
        let Some(input_calls) = state["inputCalls"].as_u64() else {
            return Ok(None);
        };
        let Some(confirm_calls) = state["confirmCalls"].as_u64() else {
            return Ok(None);
        };
        if input_calls != 5 || confirm_calls != 1 || state["lastConfirm"].as_str() != Some("d") {
            return Ok(None);
        }
        let full = rasterize_pixels_with_fonts(self.session.display_list(), &FontRegistry::new())
            .map_err(|error| format!("full raster={error:?}"))?;
        if self.session.frame_rgba() != full.rgba.as_slice() {
            return Err("session pixels differ from full raster".into());
        }
        Ok(Some(format!(
            "HOST_INPUT_SMOKE focus=3 first={first} second={second} input={input_calls} confirm={confirm_calls}"
        )))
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
            .ok_or_else(|| "target missing first input".to_owned())?;
        let width = i32::try_from(node.rect.width).map_err(|_| "target width overflow")?;
        let height = i32::try_from(node.rect.height).map_err(|_| "target height overflow")?;
        let center_x = node
            .rect
            .x
            .checked_add(width / 2)
            .ok_or_else(|| "target x overflow".to_owned())?;
        let center_y = node
            .rect
            .y
            .checked_add(height / 2)
            .ok_or_else(|| "target y overflow".to_owned())?;
        let viewport = self.session.viewport();
        let viewport_width =
            i32::try_from(viewport.width).map_err(|_| "viewport width overflow".to_owned())?;
        let viewport_height =
            i32::try_from(viewport.height).map_err(|_| "viewport height overflow".to_owned())?;
        if center_x < 0 || center_y < 0 || center_x >= viewport_width || center_y >= viewport_height
        {
            return Err(format!(
                "target outside viewport center={center_x},{center_y} size={}x{}",
                viewport.width, viewport.height
            ));
        }
        let target_x = origin
            .x
            .checked_add(center_x)
            .ok_or_else(|| "absolute target x overflow".to_owned())?;
        let target_y = origin
            .y
            .checked_add(center_y)
            .ok_or_else(|| "absolute target y overflow".to_owned())?;
        thread::spawn(move || {
            thread::sleep(INITIAL_DELAY);
            x11_inject::run(proxy, xid, (target_x, target_y));
        });
        Ok(())
    }
}

pub(crate) fn start(
    host: &mut Option<HostStage>,
    renderer: &mut Option<GpuRenderer>,
    window: Option<&Arc<Window>>,
    event_loop: &ActiveEventLoop,
) -> Result<(), String> {
    let renderer = renderer
        .as_mut()
        .ok_or_else(|| "renderer missing".to_owned())?;
    let stage = HostStage::new(renderer)?;
    let window = window.ok_or_else(|| "window missing".to_owned())?;
    *host = Some(stage);
    window.focus_window();
    event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now()));
    Ok(())
}

pub(crate) fn process_event(
    host: &mut Option<HostStage>,
    window: Option<&Window>,
    renderer: &mut Option<GpuRenderer>,
    event: &WindowEvent,
) -> Result<Option<String>, String> {
    match (host.as_mut(), window, renderer.as_mut()) {
        (Some(host), Some(window), Some(renderer)) => {
            host.handle_window_event(event, window, renderer)
        }
        _ => Ok(None),
    }
}
