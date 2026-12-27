//! Fixed-X11 XTEST injection helper for the D8 host-input smoke.
use crate::host_stage::HostSmokeEvent;
use std::ffi::CString;
use std::os::raw::{c_int, c_uint};
use std::ptr;
use std::thread;
use std::time::Duration;
use winit::event_loop::EventLoopProxy;
use x11_dl::xlib::{self, Display, Xlib};
use x11_dl::xtest::Xf86vmode as Xtest;

const EVENT_DELAY_MS: u64 = 40;
const IME_CLICK_SETTLE_MS: u64 = 250;
const IME_SPACE_DELAY_MS: u64 = 800;

pub(crate) fn run(
    proxy: EventLoopProxy<HostSmokeEvent>,
    window_xid: u64,
    first_target: (i32, i32),
) {
    match inject_inner(window_xid, first_target) {
        Ok(()) => {
            let _ = proxy.send_event(HostSmokeEvent::Completed);
        }
        Err(error) => {
            let _ = proxy.send_event(HostSmokeEvent::Failed(error));
        }
    }
}

pub(crate) fn run_ime_sequence(
    proxy: EventLoopProxy<HostSmokeEvent>,
    window_xid: u64,
    first_target: (i32, i32),
) {
    match inject_ime_inner(window_xid, first_target) {
        Ok(()) => {
            let _ = proxy.send_event(HostSmokeEvent::Completed);
        }
        Err(error) => {
            let _ = proxy.send_event(HostSmokeEvent::Failed(error));
        }
    }
}

fn inject_ime_inner(window_xid: u64, first_target: (i32, i32)) -> Result<(), String> {
    let xlib = Xlib::open().map_err(|e| format!("guard=xlib open failed: {e}"))?;
    let xtest = Xtest::open().map_err(|e| format!("guard=xtest open failed: {e}"))?;
    let display = unsafe { (xlib.XOpenDisplay)(ptr::null()) };
    if display.is_null() {
        return Err("guard=display unavailable".into());
    }
    let result = inject_ime_with_display(&xlib, &xtest, display, window_xid, first_target);
    unsafe { (xlib.XCloseDisplay)(display) };
    result
}

fn inject_inner(window_xid: u64, first_target: (i32, i32)) -> Result<(), String> {
    let xlib = Xlib::open().map_err(|e| format!("guard=xlib open failed: {e}"))?;
    let xtest = Xtest::open().map_err(|e| format!("guard=xtest open failed: {e}"))?;
    let display = unsafe { (xlib.XOpenDisplay)(ptr::null()) };
    if display.is_null() {
        return Err("guard=display unavailable".into());
    }
    let result = inject_with_display(&xlib, &xtest, display, window_xid, first_target);
    unsafe { (xlib.XCloseDisplay)(display) };
    result
}

pub(crate) fn resolve_key(xlib: &Xlib, display: *mut Display, name: &str) -> Result<u8, String> {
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

struct Keymap {
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    backspace: u8,
    tab: u8,
    enter: u8,
}

fn validate_keymap(xlib: &Xlib, display: *mut Display) -> Result<Keymap, String> {
    Ok(Keymap {
        a: resolve_key(xlib, display, "a")?,
        b: resolve_key(xlib, display, "b")?,
        c: resolve_key(xlib, display, "c")?,
        d: resolve_key(xlib, display, "d")?,
        backspace: resolve_key(xlib, display, "BackSpace")?,
        tab: resolve_key(xlib, display, "Tab")?,
        enter: resolve_key(xlib, display, "Return")?,
    })
}

pub(crate) fn check_xtest(xtest: &Xtest, display: *mut Display) -> Result<(), String> {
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
        Err("guard=xtest extension missing".into())
    } else {
        Ok(())
    }
}

fn check_focus(xlib: &Xlib, display: *mut Display, window_xid: u64) -> Result<(), String> {
    let mut focus: xlib::Window = 0;
    let mut revert_to: c_int = 0;
    let ok = unsafe { (xlib.XGetInputFocus)(display, &mut focus, &mut revert_to) };
    if ok == 0 {
        return Err("guard=focus query failed".into());
    }
    if focus as u64 != window_xid {
        return Err(format!(
            "guard=focus expected={window_xid} got={}",
            focus as u64
        ));
    }
    Ok(())
}

fn check_target_inside(
    xlib: &Xlib,
    display: *mut Display,
    window_xid: u64,
    target: (i32, i32),
) -> Result<(), String> {
    let mut attrs: xlib::XWindowAttributes = unsafe { std::mem::zeroed() };
    let attrs_ok =
        unsafe { (xlib.XGetWindowAttributes)(display, window_xid as xlib::Window, &mut attrs) };
    if attrs_ok == 0 {
        return Err(format!("guard=window missing xid={window_xid}"));
    }
    if attrs.map_state != xlib::IsViewable {
        return Err(format!(
            "guard=window not viewable state={} size={}x{}",
            attrs.map_state, attrs.width, attrs.height
        ));
    }
    let root = unsafe { (xlib.XDefaultRootWindow)(display) };
    let mut win_x: c_int = 0;
    let mut win_y: c_int = 0;
    let mut child: xlib::Window = 0;
    let ok = unsafe {
        (xlib.XTranslateCoordinates)(
            display,
            root,
            window_xid as xlib::Window,
            target.0,
            target.1,
            &mut win_x,
            &mut win_y,
            &mut child,
        )
    };
    if ok == 0 {
        return Err("guard=translate failed".into());
    }
    if win_x < 0 || win_y < 0 || win_x >= attrs.width || win_y >= attrs.height {
        return Err(format!(
            "guard=target outside client win={win_x},{win_y} size={}x{} target={},{}",
            attrs.width, attrs.height, target.0, target.1
        ));
    }
    Ok(())
}

fn is_self_or_ancestor(
    xlib: &Xlib,
    display: *mut Display,
    window_xid: u64,
    candidate: u64,
) -> bool {
    if window_xid == candidate {
        return true;
    }
    let mut current = window_xid as xlib::Window;
    for _ in 0..32 {
        let mut root: xlib::Window = 0;
        let mut parent: xlib::Window = 0;
        let mut children: *mut xlib::Window = ptr::null_mut();
        let mut nchildren: c_uint = 0;
        let ok = unsafe {
            (xlib.XQueryTree)(
                display,
                current,
                &mut root,
                &mut parent,
                &mut children,
                &mut nchildren,
            )
        };
        if !children.is_null() {
            unsafe { (xlib.XFree)(children.cast()) };
        }
        if ok == 0 || parent == 0 || parent == current {
            return false;
        }
        if parent as u64 == candidate {
            return true;
        }
        current = parent;
    }
    false
}

fn root_children(
    xlib: &Xlib,
    display: *mut Display,
    root: xlib::Window,
) -> Result<Vec<xlib::Window>, String> {
    let mut root_return: xlib::Window = 0;
    let mut parent: xlib::Window = 0;
    let mut children: *mut xlib::Window = ptr::null_mut();
    let mut nchildren: c_uint = 0;
    let ok = unsafe {
        (xlib.XQueryTree)(
            display,
            root,
            &mut root_return,
            &mut parent,
            &mut children,
            &mut nchildren,
        )
    };
    if ok == 0 {
        return Err("guard=root tree query failed".into());
    }
    let mut ids = Vec::with_capacity(nchildren as usize);
    if !children.is_null() {
        unsafe {
            for index in 0..nchildren as usize {
                ids.push(*children.add(index));
            }
            (xlib.XFree)(children.cast());
        }
    }
    Ok(ids)
}

fn root_child_for(
    xlib: &Xlib,
    display: *mut Display,
    window_xid: u64,
    root: xlib::Window,
) -> Result<xlib::Window, String> {
    let mut current = window_xid as xlib::Window;
    for _ in 0..32 {
        let mut root_return: xlib::Window = 0;
        let mut parent: xlib::Window = 0;
        let mut children: *mut xlib::Window = ptr::null_mut();
        let mut nchildren: c_uint = 0;
        let ok = unsafe {
            (xlib.XQueryTree)(
                display,
                current,
                &mut root_return,
                &mut parent,
                &mut children,
                &mut nchildren,
            )
        };
        if !children.is_null() {
            unsafe { (xlib.XFree)(children.cast()) };
        }
        if ok == 0 {
            return Err("guard=parent tree query failed".into());
        }
        if parent == root {
            return Ok(current);
        }
        if parent == 0 || parent == current {
            return Err(format!("guard=window not under root xid={window_xid}"));
        }
        current = parent;
    }
    Err("guard=window parent chain too deep".into())
}

fn check_topmost_normal(
    xlib: &Xlib,
    display: *mut Display,
    window_xid: u64,
    root: xlib::Window,
    children: &[xlib::Window],
    target: (i32, i32),
) -> Result<(), String> {
    let expected = root_child_for(xlib, display, window_xid, root)?;
    for &candidate in children.iter().rev() {
        let mut attrs: xlib::XWindowAttributes = unsafe { std::mem::zeroed() };
        let ok_attrs = unsafe { (xlib.XGetWindowAttributes)(display, candidate, &mut attrs) };
        if ok_attrs == 0 || attrs.map_state != xlib::IsViewable {
            continue;
        }
        if attrs.width <= 0 || attrs.height <= 0 {
            continue;
        }
        let mut win_x: c_int = 0;
        let mut win_y: c_int = 0;
        let mut child: xlib::Window = 0;
        let ok = unsafe {
            (xlib.XTranslateCoordinates)(
                display, root, candidate, target.0, target.1, &mut win_x, &mut win_y, &mut child,
            )
        };
        if ok == 0 {
            continue;
        }
        if win_x >= 0 && win_y >= 0 && win_x < attrs.width && win_y < attrs.height {
            if candidate == expected {
                return Ok(());
            }
            return Err(format!(
                "guard=topmost window={} expected={} target={},{}",
                candidate, expected, target.0, target.1
            ));
        }
    }
    Err(format!(
        "guard=topmost no normal window at {},{}",
        target.0, target.1
    ))
}

fn check_pointer_target(
    xlib: &Xlib,
    display: *mut Display,
    window_xid: u64,
    target: (i32, i32),
) -> Result<(), String> {
    let root = unsafe { (xlib.XDefaultRootWindow)(display) };
    let mut root_return: xlib::Window = 0;
    let mut child: xlib::Window = 0;
    let mut root_x: c_int = 0;
    let mut root_y: c_int = 0;
    let mut win_x: c_int = 0;
    let mut win_y: c_int = 0;
    let mut mask: c_uint = 0;
    let ok = unsafe {
        (xlib.XQueryPointer)(
            display,
            root,
            &mut root_return,
            &mut child,
            &mut root_x,
            &mut root_y,
            &mut win_x,
            &mut win_y,
            &mut mask,
        )
    };
    if ok == 0 {
        return Err("guard=pointer query failed".into());
    }
    if root_x != target.0 || root_y != target.1 {
        return Err(format!(
            "guard=pointer position expected={},{} got={root_x},{root_y}",
            target.0, target.1
        ));
    }
    if child != 0 && is_self_or_ancestor(xlib, display, window_xid, child as u64) {
        return Ok(());
    }
    let children = root_children(xlib, display, root)?;
    let child_tracked = children.contains(&child);
    if child == 0 || child_tracked {
        return Err(format!(
            "guard=topmost child={} root={} expected={window_xid} target={},{} got={root_x},{root_y}",
            child as u64, root_return as u64, target.0, target.1
        ));
    }
    // GNOME's composite overlay window is an override-redirect screen-sized
    // window omitted from XQueryTree but returned by XQueryPointer. Only skip
    // it when it has that exact shape, then verify the topmost normal window.
    let mut child_attrs: xlib::XWindowAttributes = unsafe { std::mem::zeroed() };
    let mut root_attrs: xlib::XWindowAttributes = unsafe { std::mem::zeroed() };
    let child_ok = unsafe { (xlib.XGetWindowAttributes)(display, child, &mut child_attrs) };
    let root_ok = unsafe { (xlib.XGetWindowAttributes)(display, root, &mut root_attrs) };
    let is_composite_overlay = child_ok != 0
        && root_ok != 0
        && child_attrs.map_state == xlib::IsViewable
        && child_attrs.override_redirect != 0
        && child_attrs.width >= root_attrs.width
        && child_attrs.height >= root_attrs.height;
    if !is_composite_overlay {
        return Err(format!(
            "guard=topmost untracked child={} expected={window_xid}",
            child as u64
        ));
    }
    check_topmost_normal(xlib, display, window_xid, root, &children, target)
}

pub(crate) fn guard_before_event(
    xlib: &Xlib,
    display: *mut Display,
    window_xid: u64,
    target: (i32, i32),
) -> Result<(), String> {
    check_focus(xlib, display, window_xid)?;
    check_target_inside(xlib, display, window_xid, target)?;
    check_pointer_target(xlib, display, window_xid, target)
}

enum Step {
    Motion,
    Button(bool),
    Key(u8, bool),
}

pub(crate) fn flush(xlib: &Xlib, display: *mut Display) -> Result<(), String> {
    let ok = unsafe { (xlib.XFlush)(display) };
    if ok == 0 {
        return Err("inject=flush failed".into());
    }
    Ok(())
}

fn inject_with_display(
    xlib: &Xlib,
    xtest: &Xtest,
    display: *mut Display,
    window_xid: u64,
    target: (i32, i32),
) -> Result<(), String> {
    check_xtest(xtest, display)?;
    let keys = validate_keymap(xlib, display)?;
    check_target_inside(xlib, display, window_xid, target)?;
    check_focus(xlib, display, window_xid)?;
    let root = unsafe { (xlib.XDefaultRootWindow)(display) };
    let warp_ok = unsafe { (xlib.XWarpPointer)(display, 0, root, 0, 0, 0, 0, target.0, target.1) };
    if warp_ok == 0 {
        return Err("guard=warp failed".into());
    }
    check_pointer_target(xlib, display, window_xid, target)?;
    let screen = unsafe { (xlib.XDefaultScreen)(display) };
    let mut steps = vec![Step::Motion, Step::Button(true), Step::Button(false)];
    let mut push_key = |keycode: u8| {
        steps.push(Step::Key(keycode, true));
        steps.push(Step::Key(keycode, false));
    };
    push_key(keys.a);
    push_key(keys.b);
    push_key(keys.backspace);
    push_key(keys.c);
    push_key(keys.tab);
    push_key(keys.d);
    push_key(keys.enter);
    for step in steps {
        guard_before_event(xlib, display, window_xid, target)?;
        match step {
            Step::Motion => {
                let ok =
                    unsafe { (xtest.XTestFakeMotionEvent)(display, screen, target.0, target.1, 0) };
                if ok == 0 {
                    return Err("inject=motion failed".into());
                }
            }
            Step::Button(press) => {
                let ok = unsafe { (xtest.XTestFakeButtonEvent)(display, 1, i32::from(press), 0) };
                if ok == 0 {
                    return Err("inject=button failed".into());
                }
            }
            Step::Key(keycode, press) => {
                let ok = unsafe {
                    (xtest.XTestFakeKeyEvent)(display, c_uint::from(keycode), i32::from(press), 0)
                };
                if ok == 0 {
                    return Err("inject=key failed".into());
                }
            }
        }
        flush(xlib, display)?;
        thread::sleep(Duration::from_millis(EVENT_DELAY_MS));
    }
    Ok(())
}

fn inject_ime_with_display(
    xlib: &Xlib,
    xtest: &Xtest,
    display: *mut Display,
    window_xid: u64,
    target: (i32, i32),
) -> Result<(), String> {
    check_xtest(xtest, display)?;
    let n = resolve_key(xlib, display, "n")?;
    let i = resolve_key(xlib, display, "i")?;
    let space = resolve_key(xlib, display, "space")?;
    check_target_inside(xlib, display, window_xid, target)?;
    check_focus(xlib, display, window_xid)?;
    let screen = unsafe { (xlib.XDefaultScreen)(display) };
    // D9 runs after D8 left the pointer on the same target; move off-target first
    // so winit reliably emits CursorMoved before the click.
    let away = if target.0 > 0 {
        (target.0 - 1, target.1)
    } else {
        (target.0 + 1, target.1)
    };
    if unsafe { (xtest.XTestFakeMotionEvent)(display, screen, away.0, away.1, 0) } == 0 {
        return Err("inject=motion away failed".into());
    }
    flush(xlib, display)?;
    thread::sleep(Duration::from_millis(EVENT_DELAY_MS));
    if unsafe { (xtest.XTestFakeMotionEvent)(display, screen, target.0, target.1, 0) } == 0 {
        return Err("inject=motion target failed".into());
    }
    flush(xlib, display)?;
    thread::sleep(Duration::from_millis(EVENT_DELAY_MS));
    check_pointer_target(xlib, display, window_xid, target)?;
    let send = |step: Step| -> Result<(), String> {
        guard_before_event(xlib, display, window_xid, target)?;
        match step {
            Step::Motion => {
                let ok =
                    unsafe { (xtest.XTestFakeMotionEvent)(display, screen, target.0, target.1, 0) };
                if ok == 0 {
                    return Err("inject=motion failed".into());
                }
            }
            Step::Button(press) => {
                let ok = unsafe { (xtest.XTestFakeButtonEvent)(display, 1, i32::from(press), 0) };
                if ok == 0 {
                    return Err("inject=button failed".into());
                }
            }
            Step::Key(keycode, press) => {
                let ok = unsafe {
                    (xtest.XTestFakeKeyEvent)(display, c_uint::from(keycode), i32::from(press), 0)
                };
                if ok == 0 {
                    return Err("inject=key failed".into());
                }
            }
        }
        flush(xlib, display)?;
        thread::sleep(Duration::from_millis(EVENT_DELAY_MS));
        Ok(())
    };
    send(Step::Button(true))?;
    send(Step::Button(false))?;
    thread::sleep(Duration::from_millis(IME_CLICK_SETTLE_MS));
    for keycode in [n, i] {
        send(Step::Key(keycode, true))?;
        send(Step::Key(keycode, false))?;
    }
    thread::sleep(Duration::from_millis(IME_SPACE_DELAY_MS));
    send(Step::Key(space, true))?;
    send(Step::Key(space, false))?;
    Ok(())
}

pub(crate) fn run_edit_closure_sequence(
    proxy: EventLoopProxy<HostSmokeEvent>,
    window_xid: u64,
    click_target: (i32, i32),
    drag_from: (i32, i32),
    drag_to: (i32, i32),
) {
    match inject_edit_closure_inner(window_xid, click_target, drag_from, drag_to) {
        Ok(()) => {
            let _ = proxy.send_event(HostSmokeEvent::Completed);
        }
        Err(error) => {
            let _ = proxy.send_event(HostSmokeEvent::Failed(error));
        }
    }
}

fn inject_edit_closure_inner(
    window_xid: u64,
    click_target: (i32, i32),
    drag_from: (i32, i32),
    drag_to: (i32, i32),
) -> Result<(), String> {
    let xlib = Xlib::open().map_err(|e| format!("guard=xlib open failed: {e}"))?;
    let xtest = Xtest::open().map_err(|e| format!("guard=xtest open failed: {e}"))?;
    let display = unsafe { (xlib.XOpenDisplay)(ptr::null()) };
    if display.is_null() {
        return Err("guard=display unavailable".into());
    }
    let result = inject_edit_closure_with_display(
        &xlib,
        &xtest,
        display,
        window_xid,
        click_target,
        drag_from,
        drag_to,
    );
    unsafe { (xlib.XCloseDisplay)(display) };
    result
}

struct EditKeymap {
    a: u8,
    b: u8,
    c: u8,
    y: u8,
    z: u8,
    left: u8,
    right: u8,
    control: u8,
    shift: u8,
}

fn validate_edit_keymap(xlib: &Xlib, display: *mut Display) -> Result<EditKeymap, String> {
    Ok(EditKeymap {
        a: resolve_key(xlib, display, "a")?,
        b: resolve_key(xlib, display, "b")?,
        c: resolve_key(xlib, display, "c")?,
        y: resolve_key(xlib, display, "y")?,
        z: resolve_key(xlib, display, "z")?,
        left: resolve_key(xlib, display, "Left")?,
        right: resolve_key(xlib, display, "Right")?,
        control: resolve_key(xlib, display, "Control_L")?,
        shift: resolve_key(xlib, display, "Shift_L")?,
    })
}

fn inject_edit_closure_with_display(
    xlib: &Xlib,
    xtest: &Xtest,
    display: *mut Display,
    window_xid: u64,
    click_target: (i32, i32),
    drag_from: (i32, i32),
    drag_to: (i32, i32),
) -> Result<(), String> {
    check_xtest(xtest, display)?;
    let keys = validate_edit_keymap(xlib, display)?;
    for target in [click_target, drag_from, drag_to] {
        check_target_inside(xlib, display, window_xid, target)?;
    }
    check_focus(xlib, display, window_xid)?;
    let screen = unsafe { (xlib.XDefaultScreen)(display) };
    let motion = |point: (i32, i32)| -> Result<(), String> {
        let ok = unsafe { (xtest.XTestFakeMotionEvent)(display, screen, point.0, point.1, 0) };
        if ok == 0 {
            return Err("inject=motion failed".into());
        }
        flush(xlib, display)?;
        thread::sleep(Duration::from_millis(EVENT_DELAY_MS));
        Ok(())
    };
    let send_button = |press: bool, guard_at: (i32, i32)| -> Result<(), String> {
        guard_before_event(xlib, display, window_xid, guard_at)?;
        let ok = unsafe { (xtest.XTestFakeButtonEvent)(display, 1, i32::from(press), 0) };
        if ok == 0 {
            return Err("inject=button failed".into());
        }
        flush(xlib, display)?;
        thread::sleep(Duration::from_millis(EVENT_DELAY_MS));
        Ok(())
    };
    let send_key = |keycode: u8, press: bool, guard_at: (i32, i32)| -> Result<(), String> {
        guard_before_event(xlib, display, window_xid, guard_at)?;
        let ok = unsafe {
            (xtest.XTestFakeKeyEvent)(display, c_uint::from(keycode), i32::from(press), 0)
        };
        if ok == 0 {
            return Err("inject=key failed".into());
        }
        flush(xlib, display)?;
        thread::sleep(Duration::from_millis(EVENT_DELAY_MS));
        Ok(())
    };
    let tap_key = |keycode: u8, guard_at: (i32, i32)| -> Result<(), String> {
        send_key(keycode, true, guard_at)?;
        send_key(keycode, false, guard_at)
    };
    let chord = |modifier: u8, key: u8, guard_at: (i32, i32)| -> Result<(), String> {
        send_key(modifier, true, guard_at)?;
        tap_key(key, guard_at)?;
        send_key(modifier, false, guard_at)
    };
    let sequence = || -> Result<(), String> {
        let away = if click_target.0 > 0 {
            (click_target.0 - 1, click_target.1)
        } else {
            (click_target.0 + 1, click_target.1)
        };
        motion(away)?;
        motion(click_target)?;
        send_button(true, click_target)?;
        send_button(false, click_target)?;
        thread::sleep(Duration::from_millis(IME_CLICK_SETTLE_MS));
        for key in [keys.a, keys.b, keys.c] {
            tap_key(key, click_target)?;
        }
        chord(keys.control, keys.z, click_target)?;
        chord(keys.control, keys.y, click_target)?;
        chord(keys.control, keys.a, click_target)?;
        tap_key(keys.left, click_target)?;
        send_key(keys.shift, true, click_target)?;
        tap_key(keys.right, click_target)?;
        tap_key(keys.right, click_target)?;
        send_key(keys.shift, false, click_target)?;
        let away_drag = if drag_from.0 > 0 {
            (drag_from.0 - 1, drag_from.1)
        } else {
            (drag_from.0 + 1, drag_from.1)
        };
        motion(away_drag)?;
        motion(drag_from)?;
        send_button(true, drag_from)?;
        let steps = 5;
        let mut previous = drag_from;
        for index in 1..=steps {
            let x = drag_from.0 + (drag_to.0 - drag_from.0) * index / steps;
            let y = drag_from.1 + (drag_to.1 - drag_from.1) * index / steps;
            guard_before_event(xlib, display, window_xid, previous)?;
            motion((x, y))?;
            previous = (x, y);
        }
        send_button(false, drag_to)?;
        for key in [
            keys.control,
            keys.shift,
            keys.a,
            keys.b,
            keys.c,
            keys.y,
            keys.z,
            keys.left,
            keys.right,
        ] {
            send_key(key, false, drag_to)?;
        }
        send_button(false, drag_to)?;
        Ok(())
    };
    let result = sequence();
    if result.is_err() {
        for key in [
            keys.control,
            keys.shift,
            keys.a,
            keys.b,
            keys.c,
            keys.y,
            keys.z,
            keys.left,
            keys.right,
        ] {
            unsafe {
                (xtest.XTestFakeKeyEvent)(display, c_uint::from(key), 0, 0);
            }
        }
        unsafe {
            (xtest.XTestFakeButtonEvent)(display, 1, 0, 0);
            let _ = (xlib.XFlush)(display);
        }
    }
    result
}

pub(crate) fn run_input_followup_sequence(
    proxy: EventLoopProxy<HostSmokeEvent>,
    window_xid: u64,
    click_target: (i32, i32),
) {
    crate::x11_followup::run(proxy, window_xid, click_target);
}
