//! Thin iOS static-library glue over `omnilet-abi` (D52 card 2; D53 card 2).
//!
//! Mirrors `omnilet-android-jni`: no package verification, storage, or update
//! logic lives here; every call translates pointers/strings and forwards to
//! `omnilet-abi` (or its Rust-side mobile storage helpers).
#![allow(clippy::not_unsafe_ptr_arg_deref)]
use omnilet_abi::{
    OmAbiConfig, OmContainer, OmEventCallback, OM_ERR_INVALID_ARG, OM_ERR_INVALID_STATE, OM_OK,
    mobile_storage_get, mobile_storage_set, om_abi_version, om_container_attach_view,
    om_container_background, om_container_create, om_container_destroy, om_container_foreground,
    om_container_open, om_container_post_event, om_container_set_event_callback,
};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};

#[cfg(feature = "hmi")]
use omnilet_hmi_host::editor::EditKey;
#[cfg(feature = "hmi")]
use omnilet_hmi_host::session::{DynamicSession, InputOutcome};
#[cfg(feature = "hmi")]
use omnilet_hmi_render::dynamic::{DynamicNode, ViewportSize};

#[cfg(feature = "hmi")]
const HMI_WIDTH: u32 = 1024;
#[cfg(feature = "hmi")]
const HMI_HEIGHT: u32 = 712;
#[cfg(feature = "hmi")]
const HMI_SECTION_METHODS: [&str; 7] = [
    "selectLayout",
    "selectText",
    "selectButtons",
    "selectLists",
    "selectState",
    "selectInput",
    "selectUpdates",
];

#[cfg(feature = "hmi")]
struct HmiGlueHandle {
    session: DynamicSession,
}

#[cfg(feature = "hmi")]
fn with_hmi_handle(handle: *mut c_void, f: impl FnOnce(&mut HmiGlueHandle) -> i32) -> i32 {
    if handle.is_null() {
        return OM_ERR_INVALID_ARG;
    }
    // SAFETY: handle is an HmiGlueHandle pointer live until omnilet_ios_hmi_destroy.
    let handle_ref = unsafe { &mut *(handle as *mut HmiGlueHandle) };
    f(handle_ref)
}

#[cfg(feature = "hmi")]
fn find_tap_uid(node: &DynamicNode, method: &str) -> Option<String> {
    if node.tap.as_deref() == Some(method) {
        return Some(node.uid.clone());
    }
    node.children.iter().find_map(|child| find_tap_uid(child, method))
}

#[cfg(feature = "hmi")]
fn changed(outcome: InputOutcome) -> i32 {
    if outcome.target.is_some()
        || outcome.focused.is_some()
        || outcome.outcome.is_some()
        || outcome.value.is_some()
        || !outcome.damage_rects.is_empty()
    {
        1
    } else {
        0
    }
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_pointer_tap(handle: *mut c_void, x: f32, y: f32) -> i32 {
    with_hmi_handle(handle, |h| match h.session.pointer_tap(x, y) {
        Ok(outcome) if outcome.focused.is_some() => 1,
        _ => 0,
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_input_value(handle: *mut c_void) -> *mut c_char {
    if handle.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: handle is an HmiGlueHandle pointer live until destroy.
    let h = unsafe { &*(handle as *const HmiGlueHandle) };
    if h.session.editor().focused_uid().is_none() {
        return std::ptr::null_mut();
    }
    CString::new(h.session.editor().value())
        .map(CString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_input_caret(handle: *mut c_void) -> i32 {
    if handle.is_null() {
        return -1;
    }
    // SAFETY: handle is an HmiGlueHandle pointer live until destroy.
    let h = unsafe { &*(handle as *const HmiGlueHandle) };
    if h.session.editor().focused_uid().is_none() {
        -1
    } else {
        h.session.editor().cursor() as i32
    }
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_insert_text(handle: *mut c_void, text: *const c_char) -> i32 {
    let Some(text_c) = c_arg(text) else {
        return OM_ERR_INVALID_ARG;
    };
    let Ok(text) = text_c.to_str() else {
        return OM_ERR_INVALID_ARG;
    };
    with_hmi_handle(handle, |h| {
        h.session.insert_text(text).map(changed).unwrap_or(0)
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_backspace(handle: *mut c_void) -> i32 {
    with_hmi_handle(handle, |h| {
        h.session
            .handle_key(EditKey::Backspace)
            .map(changed)
            .unwrap_or(0)
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_confirm(handle: *mut c_void) -> i32 {
    with_hmi_handle(handle, |h| {
        h.session
            .handle_key(EditKey::Enter)
            .map(changed)
            .unwrap_or(0)
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_blur(handle: *mut c_void) -> i32 {
    with_hmi_handle(handle, |h| {
        h.session.blur_input().map(changed).unwrap_or(0)
    })
}

struct GlueHandle {
    container: *mut OmContainer,
    attached: bool,
}

fn with_handle(handle: *mut c_void, f: impl FnOnce(&mut GlueHandle) -> i32) -> i32 {
    if handle.is_null() {
        return OM_ERR_INVALID_ARG;
    }
    // SAFETY: handle is a GlueHandle pointer created by omnilet_ios_create and
    // consumed exactly once by omnilet_ios_destroy.
    let handle_ref = unsafe { &mut *(handle as *mut GlueHandle) };
    f(handle_ref)
}

fn c_arg(ptr: *const c_char) -> Option<CString> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: caller passes a NUL-terminated C string for the call duration.
    let text = unsafe { CStr::from_ptr(ptr) }.to_str().ok()?;
    CString::new(text).ok()
}

#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_abi_version() -> u32 {
    om_abi_version()
}

#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_create(
    data_dir: *const c_char,
    cb: OmEventCallback,
    user_data: *mut c_void,
) -> *mut c_void {
    let Some(dir_c) = c_arg(data_dir) else {
        return std::ptr::null_mut();
    };
    let cfg = OmAbiConfig {
        struct_size: std::mem::size_of::<OmAbiConfig>() as u32,
        data_dir: dir_c.as_ptr(),
    };
    let mut container: *mut OmContainer = std::ptr::null_mut();
    if om_container_create(&cfg, &mut container) != OM_OK || container.is_null() {
        return std::ptr::null_mut();
    }
    if om_container_set_event_callback(container, cb, user_data) != OM_OK {
        let _ = om_container_destroy(container);
        return std::ptr::null_mut();
    }
    let handle = Box::new(GlueHandle { container, attached: false });
    Box::into_raw(handle) as *mut c_void
}

#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_attach_view(handle: *mut c_void, native_view: *mut c_void) -> i32 {
    with_handle(handle, |h| {
        if h.attached {
            return omnilet_abi::OM_ERR_INVALID_STATE;
        }
        let code = om_container_attach_view(h.container, native_view);
        if code == OM_OK {
            h.attached = true;
        }
        code
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_open(handle: *mut c_void, package_dir: *const c_char) -> i32 {
    let Some(pkg_c) = c_arg(package_dir) else {
        return OM_ERR_INVALID_ARG;
    };
    with_handle(handle, |h| om_container_open(h.container, pkg_c.as_ptr()))
}

#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_foreground(handle: *mut c_void) -> i32 {
    with_handle(handle, |h| om_container_foreground(h.container))
}

#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_background(handle: *mut c_void) -> i32 {
    with_handle(handle, |h| om_container_background(h.container))
}

#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_post_event(handle: *mut c_void, event_json: *const c_char) -> i32 {
    let Some(event_c) = c_arg(event_json) else {
        return OM_ERR_INVALID_ARG;
    };
    with_handle(handle, |h| om_container_post_event(h.container, event_c.as_ptr()))
}

#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_storage_set(
    handle: *mut c_void,
    key: *const c_char,
    value: *const c_char,
) -> i32 {
    let (Some(key_c), Some(value_c)) = (c_arg(key), c_arg(value)) else {
        return OM_ERR_INVALID_ARG;
    };
    with_handle(handle, |h| {
        let Ok(key_text) = key_c.to_str() else {
            return OM_ERR_INVALID_ARG;
        };
        let Ok(value_text) = value_c.to_str() else {
            return OM_ERR_INVALID_ARG;
        };
        match mobile_storage_set(h.container, key_text, value_text) {
            Ok(()) => OM_OK,
            Err(_) => OM_ERR_INVALID_STATE,
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_storage_get(
    handle: *mut c_void,
    key: *const c_char,
) -> *mut c_char {
    let Some(key_c) = c_arg(key) else {
        return std::ptr::null_mut();
    };
    let mut out: *mut c_char = std::ptr::null_mut();
    with_handle(handle, |h| {
        let Ok(key_text) = key_c.to_str() else {
            return OM_ERR_INVALID_ARG;
        };
        match mobile_storage_get(h.container, key_text) {
            Ok(Some(value)) => {
                out = CString::new(value)
                    .map(CString::into_raw)
                    .unwrap_or(std::ptr::null_mut());
                OM_OK
            }
            Ok(None) => OM_OK,
            Err(_) => OM_ERR_INVALID_STATE,
        }
    });
    out
}

#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_free_string(value: *mut c_char) {
    if !value.is_null() {
        // SAFETY: pointer came from CString::into_raw inside omnilet_ios_storage_get.
        let _ = unsafe { CString::from_raw(value) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_destroy(handle: *mut c_void) -> i32 {
    if handle.is_null() {
        return OM_ERR_INVALID_ARG;
    }
    // SAFETY: handle is consumed exactly once here.
    let boxed = unsafe { Box::from_raw(handle as *mut GlueHandle) };
    om_container_destroy(boxed.container)
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_create(
    hmi_dir: *const c_char,
    width: u32,
    height: u32,
    scale: f32,
) -> *mut c_void {
    let Some(dir_c) = c_arg(hmi_dir) else {
        return std::ptr::null_mut();
    };
    let Ok(dir) = dir_c.to_str() else {
        return std::ptr::null_mut();
    };
    let script_path = std::path::Path::new(dir).join("pages/index/index.hmi.js");
    let Ok(script) = std::fs::read_to_string(&script_path) else {
        return std::ptr::null_mut();
    };
    let viewport = if width > 0 && height > 0 {
        ViewportSize { width, height }
    } else {
        ViewportSize { width: HMI_WIDTH, height: HMI_HEIGHT }
    };
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let Ok(session) = DynamicSession::load_with_scale(&script, viewport, scale) else {
        return std::ptr::null_mut();
    };
    Box::into_raw(Box::new(HmiGlueHandle { session })) as *mut c_void
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_destroy(handle: *mut c_void) -> i32 {
    if handle.is_null() {
        return OM_ERR_INVALID_ARG;
    }
    // SAFETY: handle is consumed exactly once here.
    let _ = unsafe { Box::from_raw(handle as *mut HmiGlueHandle) };
    OM_OK
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_resize(handle: *mut c_void, width: u32, height: u32) -> i32 {
    with_hmi_handle(handle, |h| {
        if width == 0 || height == 0 {
            return OM_ERR_INVALID_ARG;
        }
        match h.session.resize(ViewportSize { width, height }) {
            Ok(()) => OM_OK,
            Err(_) => OM_ERR_INVALID_STATE,
        }
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_width(handle: *mut c_void) -> u32 {
    if handle.is_null() {
        return 0;
    }
    // SAFETY: handle is an HmiGlueHandle pointer live until destroy.
    let h = unsafe { &*(handle as *const HmiGlueHandle) };
    h.session.pixel_width()
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_height(handle: *mut c_void) -> u32 {
    if handle.is_null() {
        return 0;
    }
    // SAFETY: handle is an HmiGlueHandle pointer live until destroy.
    let h = unsafe { &*(handle as *const HmiGlueHandle) };
    h.session.pixel_height()
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_render_into(
    handle: *mut c_void,
    out: *mut u8,
    capacity: u32,
    out_len: *mut u32,
) -> i32 {
    if handle.is_null() || out.is_null() || out_len.is_null() {
        return OM_ERR_INVALID_ARG;
    }
    // SAFETY: handle is an HmiGlueHandle pointer live until destroy.
    let h = unsafe { &*(handle as *const HmiGlueHandle) };
    let rgba = h.session.frame_rgba();
    if rgba.len() > capacity as usize {
        return OM_ERR_INVALID_ARG;
    }
    // SAFETY: caller provides a writable buffer of `capacity` bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(rgba.as_ptr(), out, rgba.len());
        *out_len = rgba.len() as u32;
    }
    OM_OK
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_tap(handle: *mut c_void, x: f32, y: f32) -> i32 {
    with_hmi_handle(handle, |h| match h.session.tap_at(x, y) {
        Ok(outcome) if outcome.target.is_some() || outcome.outcome.is_some() => 1,
        _ => 0,
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_tap_section(handle: *mut c_void, index: i32) -> i32 {
    with_hmi_handle(handle, |h| {
        let Some(method) = HMI_SECTION_METHODS.get(index as usize) else {
            return 0;
        };
        let Some(uid) = find_tap_uid(h.session.tree(), method) else {
            return 0;
        };
        match h.session.apply_event(&uid) {
            Ok(_) => 1,
            Err(_) => 0,
        }
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "C" fn omnilet_ios_hmi_selected_section(handle: *mut c_void) -> i32 {
    with_hmi_handle(handle, |h| {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(h.session.state_json()) else {
            return -1;
        };
        let Some(section) = value.get("activeSection").and_then(|v| v.as_str()) else {
            return -1;
        };
        const NAMES: [&str; 7] = [
            "layout",
            "text",
            "buttons",
            "lists",
            "state",
            "input",
            "updates",
        ];
        NAMES
            .iter()
            .position(|name| *name == section)
            .map(|index| index as i32)
            .unwrap_or(-1)
    })
}
