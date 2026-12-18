//! Minimal versioned C ABI v1 for mobile hosts (D39 card 3 + D40; Task 4.2).
//!
//! The exported functions validate raw pointers at the C boundary (null/shape checks)
//! and are called from C/JNI/Objective-C++ under the documented ownership contract.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use omnilet_channel::StructuredChannel;
use omnilet_jsengine::{JsEngineError, ScriptEngine, ScriptEngineFactory, StorageRequest};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::path::Path;
use std::sync::Mutex;
use std::sync::mpsc::Sender;

#[cfg(all(feature = "v8", feature = "lite"))]
compile_error!("features `v8` and `lite` are mutually exclusive; enable exactly one engine");

#[cfg(not(any(feature = "v8", feature = "lite")))]
compile_error!("one engine feature is required: `lite` (rquickjs) or `v8`");

#[cfg(all(feature = "v8", not(feature = "lite")))]
const ENGINE_NAME: &str = "v8";
#[cfg(all(feature = "lite", not(feature = "v8")))]
const ENGINE_NAME: &str = "rquickjs";

fn create_engine(storage_tx: Sender<StorageRequest>) -> Result<Box<dyn ScriptEngine>, JsEngineError> {
    #[cfg(all(feature = "v8", not(feature = "lite")))]
    {
        omnilet_jsengine_v8::V8Factory::new().create(storage_tx)
    }
    #[cfg(all(feature = "lite", not(feature = "v8")))]
    {
        omnilet_jsengine::RQuickJsFactory::new().create(storage_tx)
    }
}

pub const OMNILET_ABI_VERSION: u32 = 1;
pub const OM_OK: i32 = 0;
pub const OM_ERR_INVALID_ARG: i32 = 1;
pub const OM_ERR_INVALID_STATE: i32 = 2;
pub const OM_ERR_VERIFY: i32 = 3;
pub const OM_ERR_IO: i32 = 4;
pub const OM_ERR_UNSUPPORTED: i32 = 5;
pub const OM_ERR_INTERNAL: i32 = 6;

pub const OM_EVENT_READY: u32 = 1;
pub const OM_EVENT_FOREGROUND: u32 = 2;
pub const OM_EVENT_BACKGROUND: u32 = 3;
pub const OM_EVENT_DESTROYED: u32 = 4;
pub const OM_EVENT_ERROR: u32 = 5;
pub const OM_EVENT_FRAME: u32 = 6;

#[repr(C)]
pub struct OmAbiConfig {
    pub struct_size: u32,
    pub data_dir: *const c_char,
}

pub type OmEventCallback =
    Option<unsafe extern "C" fn(user_data: *mut c_void, kind: u32, message: *const c_char)>;

pub struct OmContainer {
    state: Mutex<ContainerState>,
}

struct ContainerState {
    view: Option<usize>,
    callback: OmEventCallback,
    user_data: usize,
    package_open: bool,
    engine: Option<Box<dyn ScriptEngine>>,
}

fn emit_raw(callback: OmEventCallback, user_data: usize, kind: u32, message: &str) {
    let Some(cb) = callback else { return };
    let Ok(text) = CString::new(message) else { return };
    // SAFETY: callback and user_data are host-owned values stored at create/set time.
    unsafe { cb(user_data as *mut c_void, kind, text.as_ptr()) };
}

impl ContainerState {
    fn emit(&self, kind: u32, message: &str) {
        emit_raw(self.callback, self.user_data, kind, message);
    }
}

fn lock_container(ptr: *mut OmContainer) -> Result<std::sync::MutexGuard<'static, ContainerState>, i32> {
    if ptr.is_null() {
        return Err(OM_ERR_INVALID_ARG);
    }
    // SAFETY: caller passes a live pointer returned by om_container_create until destroy.
    let container = unsafe { &*ptr };
    container.state.lock().map_err(|_| OM_ERR_INTERNAL)
}

fn c_str_arg(ptr: *const c_char) -> Result<&'static str, i32> {
    if ptr.is_null() {
        return Err(OM_ERR_INVALID_ARG);
    }
    // SAFETY: pointer is a valid NUL-terminated string for the duration of the call.
    unsafe { CStr::from_ptr(ptr) }.to_str().map_err(|_| OM_ERR_INVALID_ARG)
}

#[unsafe(no_mangle)]
pub extern "C" fn om_abi_version() -> u32 {
    OMNILET_ABI_VERSION
}

#[unsafe(no_mangle)]
pub extern "C" fn om_container_create(
    config: *const OmAbiConfig,
    out: *mut *mut OmContainer,
) -> i32 {
    if config.is_null() || out.is_null() {
        return OM_ERR_INVALID_ARG;
    }
    // SAFETY: config/out are non-null and valid for this call.
    let cfg = unsafe { &*config };
    if cfg.struct_size != std::mem::size_of::<OmAbiConfig>() as u32 {
        return OM_ERR_INVALID_ARG;
    }
    let data_dir_str = match c_str_arg(cfg.data_dir) {
        Ok(s) => s,
        Err(code) => return code,
    };
    if data_dir_str.is_empty() {
        return OM_ERR_INVALID_ARG;
    }
    let data_dir = Path::new(data_dir_str);
    let meta = match std::fs::symlink_metadata(data_dir) {
        Ok(meta) => meta,
        Err(_) => return OM_ERR_INVALID_ARG,
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return OM_ERR_INVALID_ARG;
    }
    if std::fs::canonicalize(data_dir).is_err() {
        return OM_ERR_IO;
    }
    let container = Box::new(OmContainer {
        state: Mutex::new(ContainerState {
            view: None,
            callback: None,
            user_data: 0,
            package_open: false,
            engine: None,
        }),
    });
    // SAFETY: out is valid for writes.
    unsafe { *out = Box::into_raw(container) };
    OM_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn om_container_destroy(container: *mut OmContainer) -> i32 {
    if container.is_null() {
        return OM_ERR_INVALID_ARG;
    }
    // SAFETY: pointer is a live OmContainer from create and is consumed exactly once.
    let boxed = unsafe { Box::from_raw(container) };
    let (callback, user_data) = match boxed.state.lock() {
        Ok(state) => (state.callback, state.user_data),
        Err(_) => (None, 0),
    };
    emit_raw(callback, user_data, OM_EVENT_DESTROYED, "destroyed");
    drop(boxed);
    OM_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn om_container_attach_view(
    container: *mut OmContainer,
    native_view: *mut c_void,
) -> i32 {
    if native_view.is_null() {
        return OM_ERR_INVALID_ARG;
    }
    let mut state = match lock_container(container) {
        Ok(state) => state,
        Err(code) => return code,
    };
    if state.view.is_some() {
        return OM_ERR_INVALID_STATE;
    }
    state.view = Some(native_view as usize);
    OM_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn om_container_detach_view(container: *mut OmContainer) -> i32 {
    let mut state = match lock_container(container) {
        Ok(state) => state,
        Err(code) => return code,
    };
    state.view = None;
    OM_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn om_container_open(
    container: *mut OmContainer,
    package_dir: *const c_char,
) -> i32 {
    let package_str = match c_str_arg(package_dir) {
        Ok(s) => s,
        Err(code) => return code,
    };
    if package_str.is_empty() {
        return OM_ERR_INVALID_ARG;
    }
    let mut state = match lock_container(container) {
        Ok(state) => state,
        Err(code) => return code,
    };
    if state.view.is_none() {
        return OM_ERR_INVALID_STATE;
    }
    let package_path = Path::new(package_str);
    let meta = match std::fs::symlink_metadata(package_path) {
        Ok(meta) => meta,
        Err(_) => {
            state.emit(OM_EVENT_ERROR, "PACKAGE_INVALID: package directory missing");
            return OM_ERR_VERIFY;
        }
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        state.emit(OM_EVENT_ERROR, "PACKAGE_INVALID: package directory invalid");
        return OM_ERR_VERIFY;
    }
    let package_root = match std::fs::canonicalize(package_path) {
        Ok(path) => path,
        Err(_) => {
            state.emit(OM_EVENT_ERROR, "PACKAGE_INVALID: package path unresolved");
            return OM_ERR_VERIFY;
        }
    };
    match omnilet_container::verify::verify_package(&package_root) {
        Ok(verified) => {
            let app_script = if verified.files.iter().any(|path| path == "app.js") {
                match std::fs::read_to_string(package_root.join("app.js")) {
                    Ok(script) => Some(script),
                    Err(err) => {
                        state.emit(OM_EVENT_ERROR, &format!("ENGINE_EVAL_FAILED: app.js unreadable: {err}"));
                        return OM_ERR_IO;
                    }
                }
            } else {
                None
            };
            let (storage_tx, storage_rx) = std::sync::mpsc::channel();
            // Task 4.3 opens a boot-only bridge; host storage wiring lands with the
            // channel/worker slice. Dropping the receiver makes storageGet return null.
            drop(storage_rx);
            let mut engine = match create_engine(storage_tx) {
                Ok(engine) => engine,
                Err(err) => {
                    state.emit(OM_EVENT_ERROR, &format!("ENGINE_BOOT_FAILED: {err}"));
                    return OM_ERR_INTERNAL;
                }
            };
            let engine_result = match app_script {
                Some(script) => match engine.eval_to_string(&script) {
                    Ok(result) => Some(result),
                    Err(err) => {
                        state.emit(OM_EVENT_ERROR, &format!("ENGINE_EVAL_FAILED: {err}"));
                        return OM_ERR_INTERNAL;
                    }
                },
                None => None,
            };
            let mut ready = serde_json::json!({
                "packageRoot": package_root.to_string_lossy(),
                "entry": "index.html",
                "appId": verified.app_id,
                "version": verified.version,
                "engine": ENGINE_NAME,
            });
            if let Some(result) = engine_result {
                ready["engineResult"] = serde_json::json!(result);
            }
            state.engine = Some(engine);
            state.package_open = true;
            state.emit(OM_EVENT_READY, &ready.to_string());
            OM_OK
        }
        Err(err) => {
            state.emit(OM_EVENT_ERROR, &err);
            OM_ERR_VERIFY
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn om_container_foreground(container: *mut OmContainer) -> i32 {
    let state = match lock_container(container) {
        Ok(state) => state,
        Err(code) => return code,
    };
    if !state.package_open {
        return OM_ERR_INVALID_STATE;
    }
    state.emit(OM_EVENT_FOREGROUND, "foreground");
    OM_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn om_container_background(container: *mut OmContainer) -> i32 {
    let state = match lock_container(container) {
        Ok(state) => state,
        Err(code) => return code,
    };
    if !state.package_open {
        return OM_ERR_INVALID_STATE;
    }
    state.emit(OM_EVENT_BACKGROUND, "background");
    OM_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn om_container_set_event_callback(
    container: *mut OmContainer,
    callback: OmEventCallback,
    user_data: *mut c_void,
) -> i32 {
    let mut state = match lock_container(container) {
        Ok(state) => state,
        Err(code) => return code,
    };
    state.callback = callback;
    state.user_data = user_data as usize;
    OM_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn om_container_post_event(
    container: *mut OmContainer,
    event_json: *const c_char,
) -> i32 {
    let event_str = match c_str_arg(event_json) {
        Ok(s) => s,
        Err(code) => return code,
    };
    if StructuredChannel::decode_up(event_str).is_err() {
        return OM_ERR_INVALID_ARG;
    }
    let state = match lock_container(container) {
        Ok(state) => state,
        Err(code) => return code,
    };
    if !state.package_open {
        return OM_ERR_INVALID_STATE;
    }
    OM_OK
}
