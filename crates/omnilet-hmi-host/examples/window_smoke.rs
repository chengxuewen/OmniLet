//! Minimal X11 windowed smoke over the wgpu host surface.

use std::sync::Arc;
use std::time::Instant;

use omnilet_displaylist::encode;
use omnilet_hmi_host::gpu::{GpuRenderer, GpuSurface};
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_host::window::{HostAction, HostWindowEvent, WindowState};
use omnilet_hmi_render::dynamic::ViewportSize;
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::{FrameMode, rasterize_pixels_with_fonts};
use omnilet_render::{DamageReport, RenderCommands, Renderer, SurfaceHandle, SurfaceSize};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{Window, WindowId};

#[path = "support/edit_closure_stage.rs"]
mod edit_closure_stage;
#[path = "support/edit_helpers.rs"]
mod edit_helpers;
#[path = "support/host_stage.rs"]
mod host_stage;
#[path = "support/ime_stage.rs"]
mod ime_stage;
#[path = "support/smoke_basics.rs"]
mod smoke_basics;
#[path = "support/x11_inject.rs"]
mod x11_inject;
use edit_closure_stage::EditClosureStage;
use edit_helpers::{edit_center, find_input_value, fixture, submit_edit_step};
use host_stage::{HostSmokeEvent, HostStage, Tick};
use ime_stage::ImeStage;

const DYNAMIC_SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({ count: 0 })
createPage({
  state,
  methods: { inc() { state.count++ } },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: { width: 360, height: 240, flexDirection: 'column', padding: 8, gap: 8, fill: '#f0f0f0' },
    children: [{
      uid: '2',
      role: 'button',
      style: { width: 120, height: 40, flexDirection: 'row', padding: 0, gap: 0, fill: '#3366ff', textColor: '#ffffff', fontSize: 16 },
      text: 'Count: ' + String(s.count),
      tap: 'inc',
      children: [],
    }],
  })
}
"#;

const EDIT_SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({
  first: '',
  second: '',
  inputCalls: 0,
  confirmCalls: 0,
  lastConfirm: '',
})
createPage({
  state,
  methods: {
    onFirstInput(ev) { state.inputCalls++; state.first = ev.value },
    onFirstConfirm(ev) { state.confirmCalls++; state.lastConfirm = ev.value },
    onSecondInput(ev) { state.inputCalls++; state.second = ev.value },
    onSecondConfirm(ev) { state.confirmCalls++; state.lastConfirm = ev.value },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  function inputNode(uid, value, placeholder, inputMethod, confirmMethod) {
    return {
      uid: uid,
      role: 'input',
      style: {
        width: 344,
        height: 40,
        flexDirection: 'row',
        padding: 8,
        gap: 0,
        fill: '#ffffff',
        stroke: '#cccccc',
        strokeWidth: 1,
        textColor: '#112233',
        fontSize: 16,
      },
      input: {
        value: value,
        placeholder: placeholder,
        input: inputMethod,
        confirm: confirmMethod,
      },
      children: [],
    }
  }
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: {
      width: 360,
      height: 240,
      flexDirection: 'column',
      padding: 8,
      gap: 8,
      fill: '#f0f0f0',
    },
    children: [
      inputNode('2', s.first, 'First', 'onFirstInput', 'onFirstConfirm'),
      inputNode('3', s.second, 'Second', 'onSecondInput', 'onSecondConfirm'),
      {
        uid: '4',
        role: 'text',
        style: {
          width: 344,
          height: 24,
          flexDirection: 'column',
          padding: 0,
          gap: 0,
          textColor: '#112233',
          fontSize: 14,
        },
        text: 'Confirm: ' + String(s.confirmCalls),
        children: [],
      },
    ],
  })
}
"#;

struct Smoke {
    state: WindowState,
    renderer: Option<GpuRenderer>,
    window: Option<Arc<Window>>,
    frames: u32,
    width: u32,
    height: u32,
    last_submitted: Option<(u32, u32)>,
    resized: bool,
    done: bool,
    failed: bool,
    host: Option<HostStage>,
    ime: Option<ImeStage>,
    edit_closure: Option<EditClosureStage>,
    proxy: EventLoopProxy<HostSmokeEvent>,
}

impl Smoke {
    fn new(proxy: EventLoopProxy<HostSmokeEvent>) -> Result<Self, String> {
        let state = WindowState::new(320, 240).map_err(|error| format!("{error:?}"))?;
        Ok(Self {
            state,
            renderer: None,
            window: None,
            frames: 0,
            width: 320,
            height: 240,
            last_submitted: None,
            resized: false,
            done: false,
            failed: false,
            host: None,
            ime: None,
            edit_closure: None,
            proxy,
        })
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, message: &str) {
        eprintln!("WINDOW_SMOKE_ERROR {message}");
        self.failed = true;
        event_loop.exit();
    }

    fn submit_size(&mut self, width: u32, height: u32, event_loop: &ActiveEventLoop) {
        if self.done
            || self.failed
            || self.host.is_some()
            || self.ime.is_some()
            || self.edit_closure.is_some()
        {
            return;
        }
        if self.last_submitted == Some((width, height)) && self.frames > 0 {
            return;
        }
        let list = fixture(width, height);
        let bytes = match encode(&list) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.fail(event_loop, &format!("encode={error:?}"));
                return;
            }
        };
        let Some(renderer) = self.renderer.as_mut() else {
            self.fail(event_loop, "renderer missing");
            return;
        };
        match renderer.submit(RenderCommands { payload: &bytes }) {
            Ok(()) => {
                self.frames += 1;
                self.last_submitted = Some((width, height));
                if self.frames == 2 && self.resized {
                    if let Err(error) = smoke_basics::input_smoke() {
                        self.fail(event_loop, &error);
                        return;
                    }
                    if let Err(error) = smoke_basics::a11y_smoke(self.width, self.height) {
                        self.fail(event_loop, &error);
                        return;
                    }
                    if let Err(error) = smoke_basics::font_smoke(self.width, self.height) {
                        self.fail(event_loop, &error);
                        return;
                    }
                    if let Err(error) = self.dynamic_smoke() {
                        self.fail(event_loop, &error);
                        return;
                    }
                    if let Err(error) = self.edit_smoke() {
                        self.fail(event_loop, &error);
                        return;
                    }
                    println!(
                        "WINDOW_SMOKE frames={} resized={} size={}x{}",
                        self.frames, self.resized, width, height
                    );
                    if let Err(error) = host_stage::start(
                        &mut self.host,
                        &mut self.renderer,
                        self.window.as_ref(),
                        event_loop,
                    ) {
                        self.fail(event_loop, &format!("host_input {error}"));
                    }
                }
            }
            Err(error) => {
                let actions = self.state.handle_render_error(&error);
                eprintln!("WINDOW_SMOKE_ERROR submit={error:?} actions={actions:?}");
                self.failed = true;
                event_loop.exit();
            }
        }
    }

    fn dynamic_smoke(&mut self) -> Result<(), String> {
        let mut session = DynamicSession::load(
            DYNAMIC_SCRIPT,
            ViewportSize {
                width: 360,
                height: 240,
            },
        )
        .map_err(|error| format!("dynamic load={error}"))?;
        let initial_frame = session.frame().clone();
        let initial_bytes = encode(session.display_list())
            .map_err(|error| format!("dynamic initial encode={error:?}"))?;
        {
            let Some(renderer) = self.renderer.as_mut() else {
                return Err("renderer missing".to_owned());
            };
            renderer.report_damage(DamageReport { full_redraw: true });
            renderer
                .submit(RenderCommands {
                    payload: &initial_bytes,
                })
                .map_err(|error| format!("dynamic initial submit={error:?}"))?;
        }

        let tap = session
            .tap_at(20.0, 20.0)
            .map_err(|error| format!("dynamic tap={error}"))?;
        let target = tap
            .target
            .ok_or_else(|| "dynamic tap missed button".to_owned())?;
        let outcome = tap
            .outcome
            .ok_or_else(|| "dynamic tap produced no frame".to_owned())?;
        if target != "2" || outcome.seq != 1 || outcome.patch.ops.len() != 1 {
            return Err(format!(
                "dynamic target={target} seq={} ops={}",
                outcome.seq,
                outcome.patch.ops.len()
            ));
        }
        if session.frame() == &initial_frame || session.frame_rgba().is_empty() {
            return Err("dynamic frame did not update".to_owned());
        }
        let updated_bytes = encode(session.display_list())
            .map_err(|error| format!("dynamic updated encode={error:?}"))?;
        let Some(renderer) = self.renderer.as_mut() else {
            return Err("renderer missing".to_owned());
        };
        let before = renderer.stats();
        let expected_uploaded: u64 = session
            .damage_rects()
            .iter()
            .map(|rect| u64::from(rect.width) * u64::from(rect.height) * 4)
            .sum();
        session.report_damage_to(renderer);
        renderer
            .submit(RenderCommands {
                payload: &updated_bytes,
            })
            .map_err(|error| format!("dynamic partial submit={error:?}"))?;
        let after = renderer.stats();
        let partial_delta = after.partial - before.partial;
        let empty_delta = after.empty - before.empty;
        let full_delta = after.full - before.full;
        let uploaded_delta = after.uploaded_bytes - before.uploaded_bytes;
        if partial_delta != 1
            || empty_delta != 0
            || full_delta != 0
            || renderer.last_mode() != Some(FrameMode::Partial)
            || uploaded_delta != expected_uploaded
        {
            return Err(format!(
                "partial smoke partial={partial_delta} empty={empty_delta} full={full_delta} uploaded={uploaded_delta} expected_uploaded={expected_uploaded} mode={:?}",
                renderer.last_mode()
            ));
        }
        println!("DYNAMIC_SMOKE taps=1 patches=1");
        println!("PARTIAL_SMOKE partial=1 empty=0 full=0");
        Ok(())
    }
    fn edit_smoke(&mut self) -> Result<(), String> {
        let mut session = DynamicSession::load(
            EDIT_SCRIPT,
            ViewportSize {
                width: 360,
                height: 240,
            },
        )
        .map_err(|error| format!("edit load={error}"))?;
        let initial_bytes = encode(session.display_list())
            .map_err(|error| format!("edit initial encode={error:?}"))?;
        {
            let renderer = self
                .renderer
                .as_mut()
                .ok_or_else(|| "renderer missing".to_owned())?;
            renderer.report_damage(DamageReport { full_redraw: true });
            renderer
                .submit(RenderCommands {
                    payload: &initial_bytes,
                })
                .map_err(|error| format!("edit initial submit={error:?}"))?;
        }
        let stats_before = self
            .renderer
            .as_ref()
            .ok_or_else(|| "renderer missing".to_owned())?
            .stats();
        let full_before = stats_before.full;
        let partial_before = stats_before.partial;
        let mut partial_steps = 0u32;

        let (x, y) = edit_center(&session, "2")?;
        let focus = session
            .pointer_tap(x, y)
            .map_err(|error| format!("edit focus={error}"))?;
        if focus.focused.as_deref() != Some("2") {
            return Err(format!("edit focus target={:?}", focus.focused));
        }
        submit_edit_step(&session, &mut self.renderer, &mut partial_steps)?;

        session
            .insert_text("ab")
            .map_err(|error| format!("edit insert ab={error}"))?;
        submit_edit_step(&session, &mut self.renderer, &mut partial_steps)?;

        session
            .ime_preedit("ni", None)
            .map_err(|error| format!("edit preedit={error}"))?;
        let preedit_before_commit = session.editor().preedit().is_some();
        submit_edit_step(&session, &mut self.renderer, &mut partial_steps)?;

        session
            .ime_commit("\u{4f60}")
            .map_err(|error| format!("edit ime commit={error}"))?;
        let preedit_after_commit = session.editor().preedit().is_none();
        submit_edit_step(&session, &mut self.renderer, &mut partial_steps)?;

        session
            .handle_key(omnilet_hmi_host::editor::EditKey::Backspace)
            .map_err(|error| format!("edit backspace={error}"))?;
        submit_edit_step(&session, &mut self.renderer, &mut partial_steps)?;

        session
            .insert_text("c")
            .map_err(|error| format!("edit insert c={error}"))?;
        submit_edit_step(&session, &mut self.renderer, &mut partial_steps)?;

        session
            .handle_key(omnilet_hmi_host::editor::EditKey::Tab)
            .map_err(|error| format!("edit tab={error}"))?;
        submit_edit_step(&session, &mut self.renderer, &mut partial_steps)?;

        session
            .handle_key(omnilet_hmi_host::editor::EditKey::Enter)
            .map_err(|error| format!("edit enter={error}"))?;
        submit_edit_step(&session, &mut self.renderer, &mut partial_steps)?;

        let focused = session
            .editor()
            .focused_uid()
            .ok_or_else(|| "edit focused uid missing".to_owned())?;
        let first = find_input_value(session.tree(), "2")
            .ok_or_else(|| "edit first input missing".to_owned())?;
        let state_json: serde_json::Value = serde_json::from_str(session.state_json())
            .map_err(|error| format!("edit state parse={error}"))?;
        let input_calls = state_json["inputCalls"].as_u64().unwrap_or(0);
        let confirm_calls = state_json["confirmCalls"].as_u64().unwrap_or(0);
        let ime_commits = u32::from(preedit_before_commit && preedit_after_commit);
        if focused != "3"
            || first != "abc"
            || input_calls != 4
            || confirm_calls != 1
            || ime_commits != 1
        {
            return Err(format!(
                "edit focus={focused} first={first} input={input_calls} confirm={confirm_calls} ime={ime_commits}"
            ));
        }
        let full = rasterize_pixels_with_fonts(session.display_list(), &FontRegistry::new())
            .map_err(|error| format!("edit full raster={error:?}"))?;
        if session.frame_rgba() != full.rgba.as_slice() {
            return Err("edit session pixels differ from full raster".to_owned());
        }
        let renderer = self
            .renderer
            .as_ref()
            .ok_or_else(|| "renderer missing".to_owned())?;
        if renderer.last_mode() != Some(FrameMode::Partial) {
            return Err(format!("edit final mode={:?}", renderer.last_mode()));
        }
        let stats = renderer.stats();
        if partial_steps == 0 || stats.full != full_before || stats.partial <= partial_before {
            return Err(format!(
                "edit partial={partial_steps} partial_delta={} full_delta={}",
                stats.partial - partial_before,
                stats.full - full_before
            ));
        }
        println!(
            "EDIT_SMOKE focus={focused} first={first} input={input_calls} confirm={confirm_calls} ime={ime_commits}"
        );
        Ok(())
    }

    fn reattach(&mut self, event_loop: &ActiveEventLoop) {
        let Some(window) = self.window.as_ref() else {
            self.fail(event_loop, "window missing for recreate");
            return;
        };
        let Some(renderer) = self.renderer.as_mut() else {
            self.fail(event_loop, "renderer missing for recreate");
            return;
        };
        let surface = GpuSurface::Window {
            window: Arc::clone(window),
            width: self.width,
            height: self.height,
        };
        if let Err(error) = renderer.attach(SurfaceHandle(Box::new(surface))) {
            self.fail(event_loop, &format!("reattach={error:?}"));
            return;
        }
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    fn apply_actions(&mut self, actions: Vec<HostAction>, event_loop: &ActiveEventLoop) {
        for action in actions {
            if self.done || self.failed {
                break;
            }
            match action {
                HostAction::Configure { width, height } => {
                    if let Some(renderer) = self.renderer.as_mut() {
                        if let Err(error) = renderer.resize(SurfaceSize { width, height }) {
                            self.fail(event_loop, &format!("resize={error:?}"));
                            break;
                        }
                    }
                }
                HostAction::Submit { width, height } => self.submit_size(width, height, event_loop),
                HostAction::RecreateSurface => self.reattach(event_loop),
                HostAction::Exit => event_loop.exit(),
            }
        }
    }

    fn route(&mut self, event: HostWindowEvent, event_loop: &ActiveEventLoop) {
        match self.state.handle(event) {
            Ok(actions) => self.apply_actions(actions, event_loop),
            Err(error) => self.fail(event_loop, &format!("event={error:?}")),
        }
    }
}

impl ApplicationHandler<HostSmokeEvent> for Smoke {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("OmniLet D3 window smoke")
            .with_inner_size(PhysicalSize::new(self.width, self.height));
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                self.fail(event_loop, &format!("create_window={error}"));
                return;
            }
        };
        let scale = window.scale_factor();
        if scale != 1.0 {
            self.fail(event_loop, &format!("host_input scale={scale}"));
            return;
        }
        let mut renderer = match GpuRenderer::new() {
            Ok(renderer) => renderer,
            Err(error) => {
                self.fail(event_loop, &format!("renderer={error:?}"));
                return;
            }
        };
        let surface = GpuSurface::Window {
            window: Arc::clone(&window),
            width: self.width,
            height: self.height,
        };
        if let Err(error) = renderer.attach(SurfaceHandle(Box::new(surface))) {
            self.fail(event_loop, &format!("attach={error:?}"));
            return;
        }
        self.renderer = Some(renderer);
        self.window = Some(window);
        self.submit_size(self.width, self.height, event_loop);
        if self.done || self.failed {
            return;
        }
        if let Some(window) = self.window.as_ref() {
            let _ = window.request_inner_size(PhysicalSize::new(360, 240));
            window.request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if self.ime.is_some() && !self.done && !self.failed {
            let result = ime_stage::process_event(
                &mut self.ime,
                self.window.as_deref(),
                &mut self.renderer,
                &event,
            );
            match result {
                Ok(Some(line)) => {
                    println!("{line}");
                    self.done = true;
                    event_loop.exit();
                }
                Ok(None) => {}
                Err(error) => self.fail(event_loop, &format!("ime {error}")),
            }
            if self.done || self.failed {
                return;
            }
        }
        if self.host.is_some() && !self.done && !self.failed {
            let result = host_stage::process_event(
                &mut self.host,
                self.window.as_deref(),
                &mut self.renderer,
                &event,
            );
            match result {
                Ok(Some(line)) => {
                    println!("{line}");
                    self.done = true;
                    event_loop.exit();
                }
                Ok(None) => {}
                Err(error) => self.fail(event_loop, &format!("host_input {error}")),
            }
            if self.done || self.failed {
                return;
            }
        }
        if self.edit_closure.is_some() && !self.done && !self.failed {
            let result = edit_closure_stage::process_event(
                &mut self.edit_closure,
                self.window.as_deref(),
                &mut self.renderer,
                &event,
            );
            match result {
                Ok(Some(line)) => {
                    println!("{line}");
                    self.done = true;
                    event_loop.exit();
                }
                Ok(None) => {}
                Err(error) => self.fail(event_loop, &format!("edit_closure {error}")),
            }
            if self.done || self.failed {
                return;
            }
        }
        match event {
            WindowEvent::Resized(size) => {
                self.width = size.width;
                self.height = size.height;
                if let Some(window) = self.window.as_ref() {
                    let scale = window.scale_factor();
                    if scale != 1.0 {
                        self.fail(event_loop, &format!("host_input scale={scale}"));
                        return;
                    }
                }
                if size.width == 360 && size.height == 240 {
                    self.resized = true;
                }
                self.route(
                    HostWindowEvent::Resized {
                        width: size.width,
                        height: size.height,
                    },
                    event_loop,
                );
            }
            WindowEvent::RedrawRequested => {
                self.route(HostWindowEvent::RedrawRequested, event_loop)
            }
            WindowEvent::CloseRequested => self.route(HostWindowEvent::CloseRequested, event_loop),
            _ => {}
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: HostSmokeEvent) {
        if self.done || self.failed {
            return;
        }
        match event {
            HostSmokeEvent::Failed(message) => {
                if let Some(stage) = self.edit_closure.as_ref() {
                    eprintln!(
                        "WINDOW_SMOKE_ERROR edit_closure {message} {}",
                        stage.paths()
                    );
                } else if self.host.is_some() {
                    let paths = self.ime.as_ref().map(|ime| ime.paths()).unwrap_or_default();
                    eprintln!("WINDOW_SMOKE_ERROR host_input {message} {paths}");
                } else {
                    let paths = self.ime.as_ref().map(|ime| ime.paths()).unwrap_or_default();
                    eprintln!("WINDOW_SMOKE_ERROR ime {message} {paths}");
                }
                self.failed = true;
                event_loop.exit();
            }
            HostSmokeEvent::Completed => {
                if let Some(edit) = self.edit_closure.as_mut() {
                    edit.mark_completed();
                } else if let Some(host) = self.host.as_mut() {
                    host.mark_completed();
                } else if let Some(ime) = self.ime.as_mut() {
                    ime.mark_completed();
                }
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.done
            || self.failed
            || (self.host.is_none() && self.ime.is_none() && self.edit_closure.is_none())
        {
            return;
        }
        let Some(window) = self.window.as_ref().map(Arc::clone) else {
            self.fail(event_loop, "host_input window missing");
            return;
        };
        let proxy = self.proxy.clone();
        if self.host.is_some() {
            let next = match self.host.as_mut() {
                Some(host) => host.tick(&window, proxy, Instant::now()),
                None => return,
            };
            match next {
                Ok(Tick::Wait(at)) => event_loop.set_control_flow(ControlFlow::WaitUntil(at)),
                Ok(Tick::Complete(line)) => {
                    println!("{line}");
                    let started = ime_stage::start(
                        &mut self.host,
                        &mut self.ime,
                        &mut self.renderer,
                        self.window.as_ref(),
                        event_loop,
                    );
                    if let Err(error) = started {
                        self.fail(event_loop, &format!("ime {error}"));
                    }
                }
                Err(error) => self.fail(event_loop, &format!("host_input {error}")),
            }
            return;
        }
        if self.ime.is_some() {
            let next = match self.ime.as_mut() {
                Some(ime) => ime.tick(&window, proxy, Instant::now()),
                None => return,
            };
            match next {
                Ok(Tick::Wait(at)) => event_loop.set_control_flow(ControlFlow::WaitUntil(at)),
                Ok(Tick::Complete(line)) => {
                    println!("{line}");
                    let started = edit_closure_stage::start(
                        &mut self.ime,
                        &mut self.edit_closure,
                        &mut self.renderer,
                        self.window.as_ref(),
                        event_loop,
                    );
                    if let Err(error) = started {
                        self.fail(event_loop, &format!("edit_closure {error}"));
                    }
                }
                Err(error) => self.fail(event_loop, &format!("ime {error}")),
            }
            return;
        }
        let next = match self.edit_closure.as_mut() {
            Some(stage) => stage.tick(&window, proxy, Instant::now()),
            None => return,
        };
        match next {
            Ok(Tick::Wait(at)) => event_loop.set_control_flow(ControlFlow::WaitUntil(at)),
            Ok(Tick::Complete(line)) => {
                println!("{line}");
                self.done = true;
                event_loop.exit();
            }
            Err(error) => self.fail(event_loop, &format!("edit_closure {error}")),
        }
    }
}

fn main() {
    let event_loop = match EventLoop::<HostSmokeEvent>::with_user_event().build() {
        Ok(event_loop) => event_loop,
        Err(error) => {
            eprintln!("WINDOW_SMOKE_ERROR event_loop={error}");
            std::process::exit(1);
        }
    };
    event_loop.set_control_flow(ControlFlow::Wait);
    let proxy = event_loop.create_proxy();
    let mut smoke = match Smoke::new(proxy) {
        Ok(smoke) => smoke,
        Err(error) => {
            eprintln!("WINDOW_SMOKE_ERROR state={error}");
            std::process::exit(1);
        }
    };
    if let Err(error) = event_loop.run_app(&mut smoke) {
        eprintln!("WINDOW_SMOKE_ERROR run_app={error}");
        std::process::exit(1);
    }
    if !smoke.done || smoke.failed {
        eprintln!(
            "WINDOW_SMOKE_ERROR incomplete frames={} failed={}",
            smoke.frames, smoke.failed
        );
        std::process::exit(1);
    }
}
