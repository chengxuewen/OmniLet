//! D11 fixed-X11 XTEST sequence for word editing, keybinding and clipboard actions.
use std::os::raw::c_uint;
use std::ptr;
use std::thread;
use std::time::Duration;

use winit::event_loop::EventLoopProxy;
use x11_dl::xlib::{Display, Xlib};
use x11_dl::xtest::Xf86vmode as Xtest;

use crate::host_stage::HostSmokeEvent;
use crate::x11_inject::{check_xtest, flush, guard_before_event, resolve_key};

const EVENT_DELAY_MS: u64 = 40;
const CLICK_SETTLE_MS: u64 = 200;

struct FollowupKeymap {
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    v: u8,
    x: u8,
    space: u8,
    left: u8,
    right: u8,
    home: u8,
    end: u8,
    backspace: u8,
    delete: u8,
    control: u8,
    shift: u8,
}

fn validate_keymap(xlib: &Xlib, display: *mut Display) -> Result<FollowupKeymap, String> {
    let keys = FollowupKeymap {
        a: resolve_key(xlib, display, "a")?,
        b: resolve_key(xlib, display, "b")?,
        c: resolve_key(xlib, display, "c")?,
        d: resolve_key(xlib, display, "d")?,
        v: resolve_key(xlib, display, "v")?,
        x: resolve_key(xlib, display, "x")?,
        space: resolve_key(xlib, display, "space")?,
        left: resolve_key(xlib, display, "Left")?,
        right: resolve_key(xlib, display, "Right")?,
        home: resolve_key(xlib, display, "Home")?,
        end: resolve_key(xlib, display, "End")?,
        backspace: resolve_key(xlib, display, "BackSpace")?,
        delete: resolve_key(xlib, display, "Delete")?,
        control: resolve_key(xlib, display, "Control_L")?,
        shift: resolve_key(xlib, display, "Shift_L")?,
    };
    Ok(keys)
}

pub(crate) fn run(
    proxy: EventLoopProxy<HostSmokeEvent>,
    window_xid: u64,
    click_target: (i32, i32),
) {
    match inject_inner(window_xid, click_target) {
        Ok(()) => {
            let _ = proxy.send_event(HostSmokeEvent::Completed);
        }
        Err(error) => {
            let _ = proxy.send_event(HostSmokeEvent::Failed(error));
        }
    }
}

fn inject_inner(window_xid: u64, click_target: (i32, i32)) -> Result<(), String> {
    let xlib = Xlib::open().map_err(|error| format!("guard=xlib open failed: {error}"))?;
    let xtest = Xtest::open().map_err(|error| format!("guard=xtest open failed: {error}"))?;
    let display = unsafe { (xlib.XOpenDisplay)(ptr::null()) };
    if display.is_null() {
        return Err("guard=display unavailable".into());
    }
    let result = inject_with_display(&xlib, &xtest, display, window_xid, click_target);
    unsafe { (xlib.XCloseDisplay)(display) };
    result
}

fn inject_with_display(
    xlib: &Xlib,
    xtest: &Xtest,
    display: *mut Display,
    window_xid: u64,
    click_target: (i32, i32),
) -> Result<(), String> {
    check_xtest(xtest, display)?;
    let keys = validate_keymap(xlib, display)?;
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
        thread::sleep(Duration::from_millis(CLICK_SETTLE_MS));
        for key in [keys.a, keys.b, keys.space, keys.c, keys.d] {
            tap_key(key, click_target)?;
        }
        chord(keys.control, keys.left, click_target)?;
        chord(keys.control, keys.right, click_target)?;
        chord(keys.control, keys.backspace, click_target)?;
        tap_key(keys.home, click_target)?;
        chord(keys.control, keys.delete, click_target)?;
        chord(keys.control, keys.a, click_target)?;
        tap_key(keys.backspace, click_target)?;
        for key in [keys.a, keys.b, keys.space, keys.c, keys.d] {
            tap_key(key, click_target)?;
        }
        chord(keys.control, keys.a, click_target)?;
        send_key(keys.control, true, click_target)?;
        send_key(keys.shift, true, click_target)?;
        tap_key(keys.c, click_target)?;
        send_key(keys.shift, false, click_target)?;
        send_key(keys.control, false, click_target)?;
        tap_key(keys.end, click_target)?;
        chord(keys.control, keys.v, click_target)?;
        chord(keys.control, keys.a, click_target)?;
        chord(keys.control, keys.x, click_target)?;
        chord(keys.control, keys.v, click_target)?;
        for key in [
            keys.control,
            keys.shift,
            keys.a,
            keys.b,
            keys.c,
            keys.d,
            keys.v,
            keys.x,
            keys.space,
            keys.left,
            keys.right,
            keys.home,
            keys.end,
            keys.backspace,
            keys.delete,
        ] {
            send_key(key, false, click_target)?;
        }
        send_button(false, click_target)?;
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
            keys.d,
            keys.v,
            keys.x,
            keys.space,
            keys.left,
            keys.right,
            keys.home,
            keys.end,
            keys.backspace,
            keys.delete,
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
