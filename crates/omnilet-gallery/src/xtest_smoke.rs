//! Fixed-X11 XTEST click helper with focus/topmost/coordinate guards and cleanup.

use std::ffi::CString;
use std::os::raw::{c_int, c_uint};
use std::ptr;
use std::thread;
use std::time::Duration;

use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;
use x11_dl::xinput::{XDevice, XInput};
use x11_dl::xlib::{self, Display, Xlib};
use x11_dl::xtest::Xf86vmode as Xtest;

const EVENT_DELAY_MS: u64 = 8;
const XTEST_POINTER_NAME: &str = "Virtual core XTEST pointer";

type XtestSetup = (u64, (u32, u32), i32);

/// Convert client coordinates to absolute root coordinates, failing outside bounds.
pub fn client_to_root(
    origin: (i32, i32),
    client: (i32, i32),
    size: (u32, u32),
) -> Result<(i32, i32), String> {
    if client.0 < 0
        || client.1 < 0
        || client.0 >= size.0 as i32
        || client.1 >= size.1 as i32
    {
        return Err(format!(
            "guard=target outside client client={},{} size={}x{}",
            client.0, client.1, size.0, size.1
        ));
    }
    let x = origin
        .0
        .checked_add(client.0)
        .ok_or_else(|| "guard=root x overflow".to_string())?;
    let y = origin
        .1
        .checked_add(client.1)
        .ok_or_else(|| "guard=root y overflow".to_string())?;
    Ok((x, y))
}

/// Track pressed XTEST inputs so Drop can always release them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InputCleanup {
    button_down: bool,
    keys_down: Vec<u8>,
}

impl InputCleanup {
    pub fn mark_button_down(&mut self) {
        self.button_down = true;
    }

    pub fn mark_button_up(&mut self) {
        self.button_down = false;
    }

    pub fn mark_key_down(&mut self, keycode: u8) {
        if !self.keys_down.contains(&keycode) {
            self.keys_down.push(keycode);
        }
    }

    pub fn mark_key_up(&mut self, keycode: u8) {
        self.keys_down.retain(|key| *key != keycode);
    }

    pub fn pending_releases(&self) -> (bool, Vec<u8>) {
        (self.button_down, self.keys_down.clone())
    }

    pub fn clear(&mut self) {
        self.button_down = false;
        self.keys_down.clear();
    }
}

pub struct XtestSmoke {
    xlib: Xlib,
    xtest: Xtest,
    xinput: XInput,
    pointer_device: *mut XDevice,
    display: *mut Display,
    window_xid: u64,
    size: (u32, u32),
    screen: i32,
    cleanup: InputCleanup,
}

impl XtestSmoke {
    pub fn new(window: &Window) -> Result<Self, String> {
        let scale = window.scale_factor();
        if scale != 1.0 {
            return Err(format!("guard=scale expected=1 got={scale}"));
        }
        let xlib = Xlib::open().map_err(|e| format!("guard=xlib open failed: {e}"))?;
        let xtest = Xtest::open().map_err(|e| format!("guard=xtest open failed: {e}"))?;
        let xinput = XInput::open().map_err(|e| format!("guard=xinput open failed: {e}"))?;
        let display = unsafe { (xlib.XOpenDisplay)(ptr::null()) };
        if display.is_null() {
            return Err("guard=display unavailable".into());
        }
        let pointer_id = match find_xtest_pointer(&xinput, display) {
            Ok(id) => id,
            Err(error) => {
                unsafe { (xlib.XCloseDisplay)(display) };
                return Err(error);
            }
        };
        let pointer_device = unsafe { (xinput.XOpenDevice)(display, pointer_id) };
        if pointer_device.is_null() {
            unsafe { (xlib.XCloseDisplay)(display) };
            return Err("guard=XTEST pointer device open failed".into());
        }
        let setup = (|| -> Result<XtestSetup, String> {
            let handle = window
                .window_handle()
                .map_err(|error| format!("guard=window handle: {error:?}"))?;
            let window_xid = match handle.as_raw() {
                RawWindowHandle::Xlib(handle) => handle.window,
                RawWindowHandle::Xcb(handle) => u64::from(handle.window.get()),
                _ => return Err("guard=unsupported window handle".into()),
            };
            let size = window.inner_size();
            let screen = unsafe { (xlib.XDefaultScreen)(display) };
            Ok((window_xid, (size.width, size.height), screen))
        })();
        match setup {
            Ok((window_xid, size, screen)) => Ok(Self {
                xlib,
                xtest,
                xinput,
                pointer_device,
                display,
                window_xid,
                size,
                screen,
                cleanup: InputCleanup::default(),
            }),
            Err(error) => {
                unsafe {
                    (xinput.XCloseDevice)(display, pointer_device);
                    (xlib.XCloseDisplay)(display);
                }
                Err(error)
            }
        }
    }

    pub fn click_client(&mut self, client_x: i32, client_y: i32) -> Result<(), String> {
        let root = unsafe { (self.xlib.XDefaultRootWindow)(self.display) };
        let (mut ox, mut oy): (c_int, c_int) = (0, 0);
        let mut root_child: xlib::Window = 0;
        let translate = unsafe {
            (self.xlib.XTranslateCoordinates)(
                self.display,
                self.window_xid as xlib::Window,
                root,
                0,
                0,
                &mut ox,
                &mut oy,
                &mut root_child,
            )
        };
        if translate == 0 {
            return Err("guard=client origin translate failed".into());
        }
        let target = client_to_root((ox, oy), (client_x, client_y), self.size)?;
        self.check_focus()?;
        self.check_window()?;
        self.check_target_inside(target)?;
        let warp_ok = unsafe {
            (self.xlib.XWarpPointer)(
                self.display,
                0,
                root,
                0,
                0,
                0,
                0,
                target.0,
                target.1,
            )
        };
        if warp_ok == 0 {
            return Err("guard=warp failed".into());
        }
        self.flush()?;
        thread::sleep(Duration::from_millis(EVENT_DELAY_MS));
        self.check_pointer_target(target)?;
        if unsafe {
            (self.xtest.XTestFakeMotionEvent)(
                self.display,
                self.screen,
                target.0,
                target.1,
                0,
            )
        } == 0
        {
            return Err("inject=motion failed".into());
        }
        self.flush()?;
        thread::sleep(Duration::from_millis(EVENT_DELAY_MS));
        self.check_focus()?;
        self.check_pointer_target(target)?;
        self.cleanup.mark_button_down();
        let press = unsafe {
            (self.xtest.XTestFakeDeviceButtonEvent)(
                self.display,
                self.pointer_device,
                1,
                1,
                ptr::null_mut(),
                0,
                0,
            )
        };
        self.flush()?;
        thread::sleep(Duration::from_millis(20));
        let release = unsafe {
            (self.xtest.XTestFakeDeviceButtonEvent)(
                self.display,
                self.pointer_device,
                1,
                0,
                ptr::null_mut(),
                0,
                0,
            )
        };
        self.flush()?;
        self.cleanup.mark_button_up();
        if press == 0 || release == 0 {
            return Err("inject=button failed".into());
        }
        thread::sleep(Duration::from_millis(20));
        Ok(())
    }

    pub fn key_tap(&mut self, keysym_name: &str) -> Result<(), String> {
        let c_name =
            CString::new(keysym_name).map_err(|_| format!("keymap={keysym_name} name has NUL"))?;
        let keysym = unsafe { (self.xlib.XStringToKeysym)(c_name.as_ptr()) };
        if keysym == 0 {
            return Err(format!("keymap={keysym_name} keysym missing"));
        }
        let keycode = unsafe { (self.xlib.XKeysymToKeycode)(self.display, keysym) };
        if keycode == 0 {
            return Err(format!("keymap={keysym_name} keycode missing"));
        }
        self.cleanup.mark_key_down(keycode);
        let press = unsafe {
            (self.xtest.XTestFakeKeyEvent)(self.display, c_uint::from(keycode), 1, 0)
        };
        self.flush()?;
        let release = unsafe {
            (self.xtest.XTestFakeKeyEvent)(self.display, c_uint::from(keycode), 0, 0)
        };
        self.flush()?;
        self.cleanup.mark_key_up(keycode);
        if press == 0 || release == 0 {
            return Err("inject=key failed".into());
        }
        Ok(())
    }

    fn flush(&self) -> Result<(), String> {
        if unsafe { (self.xlib.XFlush)(self.display) } == 0 {
            return Err("inject=flush failed".into());
        }
        Ok(())
    }

    fn check_focus(&self) -> Result<(), String> {
        let mut focus: xlib::Window = 0;
        let mut revert_to: c_int = 0;
        let ok = unsafe { (self.xlib.XGetInputFocus)(self.display, &mut focus, &mut revert_to) };
        if ok == 0 {
            return Err("guard=focus query failed".into());
        }
        if focus as u64 != self.window_xid {
            return Err(format!(
                "guard=focus expected={} got={}",
                self.window_xid, focus as u64
            ));
        }
        Ok(())
    }

    fn check_window(&self) -> Result<(), String> {
        let mut attrs: xlib::XWindowAttributes = unsafe { std::mem::zeroed() };
        let ok = unsafe {
            (self.xlib.XGetWindowAttributes)(
                self.display,
                self.window_xid as xlib::Window,
                &mut attrs,
            )
        };
        if ok == 0 {
            return Err(format!("guard=window missing xid={}", self.window_xid));
        }
        if attrs.map_state != xlib::IsViewable {
            return Err(format!(
                "guard=window not viewable state={} size={}x{}",
                attrs.map_state, attrs.width, attrs.height
            ));
        }
        if attrs.width < self.size.0 as i32 || attrs.height < self.size.1 as i32 {
            return Err(format!(
                "guard=window size got={}x{} expected={}x{}",
                attrs.width, attrs.height, self.size.0, self.size.1
            ));
        }
        Ok(())
    }

    fn check_target_inside(&self, target: (i32, i32)) -> Result<(), String> {
        let root = unsafe { (self.xlib.XDefaultRootWindow)(self.display) };
        let mut win_x: c_int = 0;
        let mut win_y: c_int = 0;
        let mut child: xlib::Window = 0;
        let ok = unsafe {
            (self.xlib.XTranslateCoordinates)(
                self.display,
                root,
                self.window_xid as xlib::Window,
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
        if win_x < 0
            || win_y < 0
            || win_x >= self.size.0 as i32
            || win_y >= self.size.1 as i32
        {
            return Err(format!(
                "guard=target outside client win={win_x},{win_y} size={}x{} target={},{}",
                self.size.0, self.size.1, target.0, target.1
            ));
        }
        Ok(())
    }

    fn is_self_or_ancestor(&self, candidate: u64) -> bool {
        if self.window_xid == candidate {
            return true;
        }
        let mut current = self.window_xid as xlib::Window;
        for _ in 0..32 {
            let mut root: xlib::Window = 0;
            let mut parent: xlib::Window = 0;
            let mut children: *mut xlib::Window = ptr::null_mut();
            let mut nchildren: c_uint = 0;
            let ok = unsafe {
                (self.xlib.XQueryTree)(
                    self.display,
                    current,
                    &mut root,
                    &mut parent,
                    &mut children,
                    &mut nchildren,
                )
            };
            if !children.is_null() {
                unsafe { (self.xlib.XFree)(children.cast()) };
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

    fn root_children(&self, root: xlib::Window) -> Result<Vec<xlib::Window>, String> {
        let mut root_return: xlib::Window = 0;
        let mut parent: xlib::Window = 0;
        let mut children: *mut xlib::Window = ptr::null_mut();
        let mut nchildren: c_uint = 0;
        let ok = unsafe {
            (self.xlib.XQueryTree)(
                self.display,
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
                (self.xlib.XFree)(children.cast());
            }
        }
        Ok(ids)
    }

    fn root_child_for(&self, root: xlib::Window) -> Result<xlib::Window, String> {
        let mut current = self.window_xid as xlib::Window;
        for _ in 0..32 {
            let mut root_return: xlib::Window = 0;
            let mut parent: xlib::Window = 0;
            let mut children: *mut xlib::Window = ptr::null_mut();
            let mut nchildren: c_uint = 0;
            let ok = unsafe {
                (self.xlib.XQueryTree)(
                    self.display,
                    current,
                    &mut root_return,
                    &mut parent,
                    &mut children,
                    &mut nchildren,
                )
            };
            if !children.is_null() {
                unsafe { (self.xlib.XFree)(children.cast()) };
            }
            if ok == 0 {
                return Err("guard=parent tree query failed".into());
            }
            if parent == root {
                return Ok(current);
            }
            if parent == 0 || parent == current {
                return Err(format!("guard=window not under root xid={}", self.window_xid));
            }
            current = parent;
        }
        Err("guard=window parent chain too deep".into())
    }

    fn check_topmost_normal(
        &self,
        root: xlib::Window,
        children: &[xlib::Window],
        target: (i32, i32),
    ) -> Result<(), String> {
        let expected = self.root_child_for(root)?;
        for &candidate in children.iter().rev() {
            let mut attrs: xlib::XWindowAttributes = unsafe { std::mem::zeroed() };
            let ok_attrs =
                unsafe { (self.xlib.XGetWindowAttributes)(self.display, candidate, &mut attrs) };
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
                (self.xlib.XTranslateCoordinates)(
                    self.display,
                    root,
                    candidate,
                    target.0,
                    target.1,
                    &mut win_x,
                    &mut win_y,
                    &mut child,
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

    fn check_pointer_target(&self, target: (i32, i32)) -> Result<(), String> {
        let root = unsafe { (self.xlib.XDefaultRootWindow)(self.display) };
        let mut root_return: xlib::Window = 0;
        let mut child: xlib::Window = 0;
        let mut root_x: c_int = 0;
        let mut root_y: c_int = 0;
        let mut win_x: c_int = 0;
        let mut win_y: c_int = 0;
        let mut mask: c_uint = 0;
        let ok = unsafe {
            (self.xlib.XQueryPointer)(
                self.display,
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
        if child != 0 && self.is_self_or_ancestor(child as u64) {
            return Ok(());
        }
        let children = self.root_children(root)?;
        let child_tracked = children.contains(&child);
        if child == 0 || child_tracked {
            return Err(format!(
                "guard=topmost child={} expected={} target={},{} got={root_x},{root_y}",
                child as u64, self.window_xid, target.0, target.1
            ));
        }
        let mut child_attrs: xlib::XWindowAttributes = unsafe { std::mem::zeroed() };
        let mut root_attrs: xlib::XWindowAttributes = unsafe { std::mem::zeroed() };
        let child_ok =
            unsafe { (self.xlib.XGetWindowAttributes)(self.display, child, &mut child_attrs) };
        let root_ok =
            unsafe { (self.xlib.XGetWindowAttributes)(self.display, root, &mut root_attrs) };
        let is_composite_overlay = child_ok != 0
            && root_ok != 0
            && child_attrs.map_state == xlib::IsViewable
            && child_attrs.override_redirect != 0
            && child_attrs.width >= root_attrs.width
            && child_attrs.height >= root_attrs.height;
        if !is_composite_overlay {
            return Err(format!(
                "guard=topmost untracked child={} expected={}",
                child as u64, self.window_xid
            ));
        }
        self.check_topmost_normal(root, &children, target)
    }
}

fn find_xtest_pointer(xinput: &XInput, display: *mut Display) -> Result<u64, String> {
    let mut count: c_int = 0;
    let infos = unsafe { (xinput.XListInputDevices)(display, &mut count) };
    if infos.is_null() {
        return Err("guard=XListInputDevices failed".into());
    }
    let mut found = None;
    for index in 0..count.max(0) as usize {
        let info = unsafe { &*infos.add(index) };
        if info.name.is_null() {
            continue;
        }
        let name = unsafe { std::ffi::CStr::from_ptr(info.name) }
            .to_string_lossy()
            .into_owned();
        if name == XTEST_POINTER_NAME {
            found = Some(info.id as u64);
            break;
        }
    }
    unsafe { (xinput.XFreeDeviceList)(infos) };
    found.ok_or_else(|| format!("guard=XTEST pointer device missing ({XTEST_POINTER_NAME})"))
}

impl Drop for XtestSmoke {
    fn drop(&mut self) {
        let (button_down, keys) = self.cleanup.pending_releases();
        if button_down {
            unsafe {
                (self.xtest.XTestFakeDeviceButtonEvent)(
                    self.display,
                    self.pointer_device,
                    1,
                    0,
                    ptr::null_mut(),
                    0,
                    0,
                );
            }
        }
        for keycode in keys {
            unsafe {
                (self.xtest.XTestFakeKeyEvent)(self.display, c_uint::from(keycode), 0, 0);
            }
        }
        if button_down || self.cleanup != InputCleanup::default() {
            let _ = self.flush();
        }
        self.cleanup.clear();
        unsafe {
            (self.xinput.XCloseDevice)(self.display, self.pointer_device);
            (self.xlib.XCloseDisplay)(self.display);
        }
    }
}
