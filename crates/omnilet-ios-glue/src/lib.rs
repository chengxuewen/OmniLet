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
