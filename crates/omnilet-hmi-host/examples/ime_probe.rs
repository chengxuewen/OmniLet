//! Fixed-X11 winit XIM + ibus/libpinyin feasibility and lifecycle probe (D9 Task 1).
use std::ffi::CString;
use std::fs;
use std::os::raw::{c_int, c_uint};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{Ime, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Window, WindowId};
use x11_dl::xlib::{self, Display, Xlib};
use x11_dl::xtest::Xf86vmode as Xtest;

const WIDTH: u32 = 360;
const HEIGHT: u32 = 240;
const EVENTS_AFTER_RESTART: Duration = Duration::from_secs(4);
const RECOVERY_WAIT: Duration = Duration::from_secs(3);
const RESTART_TIMEOUT: Duration = Duration::from_secs(5);
const BASELINE_TIMEOUT: Duration = Duration::from_secs(8);
const RESTART_STARTUP_TIMEOUT: Duration = Duration::from_secs(4);
const FOCUS_POLL: Duration = Duration::from_millis(25);
const EVENT_DELAY: Duration = Duration::from_millis(40);
const PREEDIT_TO_SPACE: Duration = Duration::from_millis(800);
const INITIAL_DELAY: Duration = Duration::from_millis(150);
const SETTLE_DELAY: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Baseline,
    Restart,
}

#[derive(Clone, Copy)]
enum InjectSequence {
    Baseline,
    First,
    Recovery,
}

enum ProbeEvent {
    InjectorDone(InjectSequence),
    InjectorFailed(String),
    Wake,
}

#[derive(Clone, Copy)]
enum Phase {
    WaitFocus {
        deadline: Instant,
        next_poll: Instant,
    },
    Baseline {
        deadline: Instant,
        injector_done: bool,
    },
    RestartWait {
        deadline: Instant,
        first_injected: bool,
        initial_preedit: bool,
    },
    Observing {
        until: Instant,
        events_after: u32,
    },
    Recovery {
        deadline: Instant,
        injector_done: bool,
        preedit: bool,
        commit: bool,
        events_after: u32,
    },
}

struct Probe {
    mode: Mode,
    window: Option<Arc<Window>>,
    proxy: EventLoopProxy<ProbeEvent>,
    phase: Phase,
    started_at: Instant,
    before: Option<PathBuf>,
    during: Option<PathBuf>,
    before_origin: Option<PhysicalPosition<i32>>,
    preedit_seen: bool,
    commit_seen: bool,
    candidate_seen: bool,
    paths_printed: bool,
    stop_wake: Arc<AtomicBool>,
    restart_rc: i32,
    restart_ms: u64,
    done: bool,
    failed: bool,
}

impl Probe {
    fn new(mode: Mode, proxy: EventLoopProxy<ProbeEvent>) -> Self {
        let started_at = Instant::now();
        let stop_wake = Arc::new(AtomicBool::new(false));
        let stop_thread = Arc::clone(&stop_wake);
        let wake_proxy = proxy.clone();
        thread::spawn(move || {
            while !stop_thread.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(250));
                if wake_proxy.send_event(ProbeEvent::Wake).is_err() {
                    break;
                }
            }
        });
        Self {
            mode,
            window: None,
            proxy,
            phase: Phase::WaitFocus {
                deadline: started_at + Duration::from_secs(3),
                next_poll: started_at,
            },
            started_at,
            before: None,
            during: None,
            before_origin: None,
            preedit_seen: false,
            commit_seen: false,
            candidate_seen: false,
            paths_printed: false,
            stop_wake,
            restart_rc: -1,
            restart_ms: 0,
            done: false,
            failed: false,
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, message: &str) {
        eprintln!("IME_PROBE_ERROR {message}");
        if let Some(path) = self.before.as_ref() {
            eprintln!("IME_PROBE_KEEP before={}", path.display());
        }
        if let Some(path) = self.during.as_ref() {
            eprintln!("IME_PROBE_KEEP during={}", path.display());
        }
        self.stop_wake.store(true, Ordering::Relaxed);
        self.failed = true;
        event_loop.exit();
    }

    fn complete(&mut self, event_loop: &ActiveEventLoop) {
        if let (Some(before), Some(during)) = (self.before.as_ref(), self.during.as_ref()) {
            let _ = fs::remove_file(before);
            let _ = fs::remove_file(during);
        }
        self.stop_wake.store(true, Ordering::Relaxed);
        self.done = true;
        event_loop.exit();
    }

    fn configure_ime(&self, window: &Window) {
        window.set_ime_allowed(true);
        window.set_ime_cursor_area(PhysicalPosition::new(100, 30), PhysicalSize::new(1, 20));
    }

    fn start_after_focus(&mut self, window: &Window, event_loop: &ActiveEventLoop) {
        let scale = window.scale_factor();
        if scale != 1.0 {
            self.fail(event_loop, &format!("scale={scale}"));
            return;
        }
        self.configure_ime(window);
        let xid = match window_xid(window) {
            Ok(xid) => xid,
            Err(error) => {
                self.fail(event_loop, &error);
                return;
            }
        };
        let proxy = self.proxy.clone();
        match self.mode {
            Mode::Baseline => {
                thread::sleep(SETTLE_DELAY);
                let pid = std::process::id();
                let tmp = std::env::temp_dir();
                let before = tmp.join(format!("omnilet-d9-ime-{pid}-before.png"));
                let during = tmp.join(format!("omnilet-d9-ime-{pid}-during.png"));
                if let Err(error) = capture_screenshot(&before) {
                    self.fail(event_loop, &error);
                    return;
                }
                let origin = match window.inner_position() {
                    Ok(origin) => origin,
                    Err(error) => {
                        self.fail(event_loop, &format!("inner_position={error:?}"));
                        return;
                    }
                };
                self.before = Some(before);
                self.during = Some(during);
                self.before_origin = Some(origin);
                thread::spawn(move || run_injector(proxy, xid, InjectSequence::Baseline));
                self.phase = Phase::Baseline {
                    deadline: self.started_at + BASELINE_TIMEOUT,
                    injector_done: false,
                };
            }
            Mode::Restart => {
                thread::spawn(move || run_injector(proxy, xid, InjectSequence::First));
                self.phase = Phase::RestartWait {
                    deadline: self.started_at + RESTART_STARTUP_TIMEOUT,
                    first_injected: false,
                    initial_preedit: false,
                };
            }
        }
    }

    fn capture_during(&mut self, window: &Window, event_loop: &ActiveEventLoop) {
        let (Some(before), Some(during)) = (self.before.clone(), self.during.clone()) else {
            self.fail(event_loop, "during capture without paths");
            return;
        };
        let origin = match window.inner_position() {
            Ok(origin) => origin,
            Err(error) => {
                self.fail(event_loop, &format!("inner_position={error:?}"));
                return;
            }
        };
        if self.before_origin != Some(origin) {
            self.fail(
                event_loop,
                &format!(
                    "window origin changed before={:?} during={origin:?}",
                    self.before_origin
                ),
            );
            return;
        }
        if let Err(error) = capture_screenshot(&during) {
            self.fail(event_loop, &error);
            return;
        }
        let size = window.inner_size();
        println!(
            "IME_PROBE before={} during={} window_rect={},{},{},{}",
            before.display(),
            during.display(),
            origin.x,
            origin.y,
            size.width,
            size.height
        );
        self.paths_printed = true;
        match screenshot_diff(&before, &during) {
            Ok((json, outside_pixels)) => {
                println!("IME_PROBE candidate={json}");
                if outside_pixels > 0 {
                    self.candidate_seen = true;
                } else {
                    self.fail(event_loop, "candidate diff has no changed pixels");
                }
            }
            Err(error) => self.fail(event_loop, &error),
        }
    }

    fn handle_ime(&mut self, window: &Window, event_loop: &ActiveEventLoop, ime: &Ime) {
        let elapsed = self.started_at.elapsed().as_millis() as u64;
        println!("IME_PROBE event={} t_ms={elapsed}", describe_ime(ime));
        if self.mode == Mode::Baseline {
            match ime {
                Ime::Preedit(text, _) if !text.is_empty() => {
                    self.preedit_seen = true;
                    if !self.paths_printed {
                        self.capture_during(window, event_loop);
                    }
                }
                Ime::Commit(text) if !text.is_empty() && !text.is_ascii() => {
                    self.commit_seen = true;
                }
                _ => {}
            }
            return;
        }
        match &mut self.phase {
            Phase::RestartWait {
                initial_preedit, ..
            } => {
                if let Ime::Preedit(text, _) = ime
                    && !text.is_empty()
                {
                    *initial_preedit = true;
                }
            }
            Phase::Observing { events_after, .. } => *events_after += 1,
            Phase::Recovery {
                preedit, commit, ..
            } => match ime {
                Ime::Preedit(text, _) if !text.is_empty() => *preedit = true,
                Ime::Commit(text) if !text.is_empty() && !text.is_ascii() => {
                    *commit = true;
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn handle_event(&mut self, event_loop: &ActiveEventLoop, event: ProbeEvent) {
        if self.done || self.failed {
            return;
        }
        match event {
            ProbeEvent::InjectorFailed(message) => self.fail(event_loop, &message),
            ProbeEvent::Wake => {}
            ProbeEvent::InjectorDone(sequence) => match &mut self.phase {
                Phase::Baseline { injector_done, .. }
                    if matches!(sequence, InjectSequence::Baseline) =>
                {
                    *injector_done = true;
                }
                Phase::RestartWait { first_injected, .. }
                    if matches!(sequence, InjectSequence::First) =>
                {
                    *first_injected = true;
                }
                Phase::Recovery { injector_done, .. }
                    if matches!(sequence, InjectSequence::Recovery) =>
                {
                    *injector_done = true;
                }
                _ => {}
            },
        }
    }

    fn tick(&mut self, event_loop: &ActiveEventLoop) {
        if self.done || self.failed {
            return;
        }
        let Some(window) = self.window.as_ref().map(Arc::clone) else {
            self.fail(event_loop, "window missing");
            return;
        };
        let now = Instant::now();
        match self.phase {
            Phase::WaitFocus {
                deadline,
                next_poll,
            } => {
                if now >= deadline {
                    self.fail(event_loop, "timeout waiting for focus");
                } else if now >= next_poll {
                    if window.has_focus() {
                        self.start_after_focus(&window, event_loop);
                    } else {
                        self.phase = Phase::WaitFocus {
                            deadline,
                            next_poll: now + FOCUS_POLL,
                        };
                    }
                }
            }
            Phase::Baseline {
                deadline,
                injector_done,
            } => {
                if now >= deadline {
                    self.fail(event_loop, "timeout waiting for preedit/commit");
                } else if injector_done
                    && self.preedit_seen
                    && self.commit_seen
                    && self.candidate_seen
                {
                    println!("IME_PROBE result=baseline_pass");
                    self.complete(event_loop);
                }
            }
            Phase::RestartWait {
                deadline,
                first_injected,
                initial_preedit,
            } => {
                if now >= deadline {
                    self.fail(event_loop, "timeout waiting for initial preedit");
                } else if first_injected && initial_preedit {
                    match run_ibus_restart() {
                        Ok((rc, elapsed_ms)) => {
                            self.restart_rc = rc;
                            self.restart_ms = elapsed_ms;
                            println!("IME_PROBE restart rc={rc} elapsed_ms={elapsed_ms}");
                            self.phase = Phase::Observing {
                                until: Instant::now() + EVENTS_AFTER_RESTART,
                                events_after: 0,
                            };
                        }
                        Err(error) => self.fail(event_loop, &error),
                    }
                }
            }
            Phase::Observing {
                until,
                events_after,
            } => {
                if now >= until {
                    let xid = match window_xid(&window) {
                        Ok(xid) => xid,
                        Err(error) => {
                            self.fail(event_loop, &error);
                            return;
                        }
                    };
                    let proxy = self.proxy.clone();
                    thread::spawn(move || run_injector(proxy, xid, InjectSequence::Recovery));
                    self.phase = Phase::Recovery {
                        deadline: now + RECOVERY_WAIT,
                        injector_done: false,
                        preedit: false,
                        commit: false,
                        events_after,
                    };
                    println!("IME_PROBE events_after_restart={events_after}");
                }
            }
            Phase::Recovery {
                deadline,
                injector_done,
                preedit,
                commit,
                events_after,
            } => {
                if now >= deadline || (injector_done && preedit && commit) {
                    let preedit_yes = if preedit { "yes" } else { "no" };
                    let commit_yes = if commit { "yes" } else { "no" };
                    println!(
                        "IME_PROBE restart_rc={} restart_ms={} events_after={events_after} recovery_preedit={preedit_yes} recovery_commit={commit_yes} result=lifecycle_measured",
                        self.restart_rc, self.restart_ms
                    );
                    self.complete(event_loop);
                }
            }
        }
        if !self.done && !self.failed {
            let at = match self.phase {
                Phase::WaitFocus {
                    deadline,
                    next_poll,
                } => deadline.min(next_poll),
                Phase::Baseline { deadline, .. }
                | Phase::RestartWait { deadline, .. }
                | Phase::Recovery { deadline, .. } => deadline,
                Phase::Observing { until, .. } => until,
            };
            event_loop.set_control_flow(ControlFlow::WaitUntil(at));
        }
    }
}

fn describe_ime(ime: &Ime) -> String {
    match ime {
        Ime::Enabled => "Enabled".into(),
        Ime::Disabled => "Disabled".into(),
        Ime::Preedit(text, cursor) => {
            let cursor = cursor
                .map(|(start, end)| format!("{start},{end}"))
                .unwrap_or_else(|| "none".into());
            format!(
                "Preedit len={} codepoints={} cursor={cursor}",
                text.chars().count(),
                codepoints(text)
            )
        }
        Ime::Commit(text) => format!(
            "Commit len={} non_ascii={} codepoints={}",
            text.chars().count(),
            !text.is_ascii(),
            codepoints(text)
        ),
    }
}

fn codepoints(text: &str) -> String {
    text.chars()
        .map(|c| format!("{:04x}", c as u32))
        .collect::<Vec<_>>()
        .join(",")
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

fn screenshot_diff(before: &Path, during: &Path) -> Result<(String, u64), String> {
    let script =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/ime_screenshot_diff.py");
    let python = std::env::var("OMNILET_IME_PYTHON").unwrap_or_else(|_| "python3".into());
    let output = Command::new(python)
        .arg(&script)
        .arg("--before")
        .arg(before)
        .arg("--during")
        .arg(during)
        .arg("--input-rect")
        .arg("0,0,0,0")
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
    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .map_err(|error| format!("diff json={error} line={stdout}"))?;
    let outside = parsed["outside_pixels"].as_u64().unwrap_or(0);
    Ok((stdout, outside))
}

fn run_ibus_restart() -> Result<(i32, u64), String> {
    let started = Instant::now();
    let mut child = Command::new("ibus")
        .args(["restart", "--type=direct"])
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|error| format!("ibus restart spawn={error}"))?;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return Ok((
                    status.code().unwrap_or(-1),
                    started.elapsed().as_millis() as u64,
                ));
            }
            Ok(None) => {
                if started.elapsed() >= RESTART_TIMEOUT {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("ibus restart timeout".into());
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(error) => return Err(format!("ibus restart wait={error}")),
        }
    }
}

fn window_xid(window: &Window) -> Result<u64, String> {
    let handle = window
        .window_handle()
        .map_err(|error| format!("xid={error:?}"))?;
    match handle.as_raw() {
        RawWindowHandle::Xlib(handle) => Ok(handle.window),
        RawWindowHandle::Xcb(handle) => Ok(u64::from(handle.window.get())),
        _ => Err("xid unsupported window handle".into()),
    }
}

fn run_injector(proxy: EventLoopProxy<ProbeEvent>, xid: u64, sequence: InjectSequence) {
    let result = (|| -> Result<(), String> {
        thread::sleep(INITIAL_DELAY);
        let xlib = Xlib::open().map_err(|e| format!("guard=xlib open failed: {e}"))?;
        let xtest = Xtest::open().map_err(|e| format!("guard=xtest open failed: {e}"))?;
        let display = unsafe { (xlib.XOpenDisplay)(ptr::null()) };
        if display.is_null() {
            return Err("guard=display unavailable".into());
        }
        let result = inject_with_display(&xlib, &xtest, display, xid, sequence);
        unsafe { (xlib.XCloseDisplay)(display) };
        result
    })();
    let event = match result {
        Ok(()) => ProbeEvent::InjectorDone(sequence),
        Err(error) => ProbeEvent::InjectorFailed(error),
    };
    let _ = proxy.send_event(event);
}

fn resolve_key(xlib: &Xlib, display: *mut Display, name: &str) -> Result<u8, String> {
    let c_name = CString::new(name).map_err(|_| format!("keymap={name} name has NUL"))?;
    let keysym = unsafe { (xlib.XStringToKeysym)(c_name.as_ptr()) };
    if keysym == 0 {
        return Err(format!("keymap={name} keysym missing"));
    }
    let keycode = unsafe { (xlib.XKeysymToKeycode)(display, keysym) };
    if keycode == 0 {
        return Err(format!("keymap={name} keycode missing"));
    }
    let reverse = unsafe { (xlib.XkbKeycodeToKeysym)(display, keycode, 0, 0) };
    if reverse != keysym {
        return Err(format!(
            "keymap={name} reverse mismatch keysym={keysym} reverse={reverse}"
        ));
    }
    Ok(keycode)
}

fn guard(xlib: &Xlib, display: *mut Display, xid: u64) -> Result<(), String> {
    let mut attrs: xlib::XWindowAttributes = unsafe { std::mem::zeroed() };
    let attrs_ok = unsafe { (xlib.XGetWindowAttributes)(display, xid as xlib::Window, &mut attrs) };
    if attrs_ok == 0 || attrs.map_state != xlib::IsViewable {
        return Err(format!("guard=window not viewable xid={xid}"));
    }
    let mut focus: xlib::Window = 0;
    let mut revert_to: c_int = 0;
    let ok = unsafe { (xlib.XGetInputFocus)(display, &mut focus, &mut revert_to) };
    if ok == 0 {
        return Err("guard=focus query failed".into());
    }
    if focus as u64 != xid {
        return Err(format!("guard=focus expected={xid} got={}", focus as u64));
    }
    Ok(())
}

fn send_key(
    xlib: &Xlib,
    xtest: &Xtest,
    display: *mut Display,
    xid: u64,
    keycode: u8,
) -> Result<(), String> {
    for press in [1, 0] {
        guard(xlib, display, xid)?;
        let ok = unsafe { (xtest.XTestFakeKeyEvent)(display, c_uint::from(keycode), press, 0) };
        if ok == 0 {
            return Err("inject=key failed".into());
        }
        if unsafe { (xlib.XFlush)(display) } == 0 {
            return Err("inject=flush failed".into());
        }
        thread::sleep(EVENT_DELAY);
    }
    Ok(())
}

fn inject_with_display(
    xlib: &Xlib,
    xtest: &Xtest,
    display: *mut Display,
    xid: u64,
    sequence: InjectSequence,
) -> Result<(), String> {
    let mut event_base: c_int = 0;
    let mut error_base: c_int = 0;
    let mut major: c_int = 0;
    let mut minor: c_int = 0;
    let present = unsafe {
        (xtest.XTestQueryExtension)(
            display,
            &mut event_base,
            &mut error_base,
            &mut major,
            &mut minor,
        )
    };
    if present == 0 {
        return Err("guard=xtest extension missing".into());
    }
    let keys = [
        resolve_key(xlib, display, "n")?,
        resolve_key(xlib, display, "i")?,
        resolve_key(xlib, display, "space")?,
    ];
    guard(xlib, display, xid)?;
    send_key(xlib, xtest, display, xid, keys[0])?;
    send_key(xlib, xtest, display, xid, keys[1])?;
    if !matches!(sequence, InjectSequence::First) {
        thread::sleep(PREEDIT_TO_SPACE);
        send_key(xlib, xtest, display, xid, keys[2])?;
    }
    Ok(())
}

impl ApplicationHandler<ProbeEvent> for Probe {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("OmniLet D9 IME probe")
            .with_inner_size(PhysicalSize::new(WIDTH, HEIGHT));
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                self.fail(event_loop, &format!("create_window={error}"));
                return;
            }
        };
        self.configure_ime(&window);
        window.focus_window();
        self.window = Some(window);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if self.done || self.failed {
            return;
        }
        if let WindowEvent::Ime(ime) = event
            && let Some(window) = self.window.as_ref().map(Arc::clone)
        {
            self.handle_ime(&window, event_loop, &ime);
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: ProbeEvent) {
        self.handle_event(event_loop, event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.tick(event_loop);
    }
}

fn main() {
    let mut mode = Mode::Baseline;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--restart-service" => mode = Mode::Restart,
            other => {
                eprintln!("IME_PROBE_ERROR unknown argument: {other}");
                std::process::exit(2);
            }
        }
    }
    let event_loop = match EventLoop::<ProbeEvent>::with_user_event().build() {
        Ok(event_loop) => event_loop,
        Err(error) => {
            eprintln!("IME_PROBE_ERROR event_loop={error}");
            std::process::exit(1);
        }
    };
    event_loop.set_control_flow(ControlFlow::Wait);
    let proxy = event_loop.create_proxy();
    let mut probe = Probe::new(mode, proxy);
    if let Err(error) = event_loop.run_app(&mut probe) {
        eprintln!("IME_PROBE_ERROR run_app={error}");
        std::process::exit(1);
    }
    if !probe.done || probe.failed {
        eprintln!("IME_PROBE_ERROR incomplete failed={}", probe.failed);
        std::process::exit(1);
    }
}
