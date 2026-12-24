//! Minimal versioned C ABI v1 for mobile hosts (D39 card 3 + D40; Task 4.2).
//!
//! The exported functions validate raw pointers at the C boundary (null/shape checks)
//! and are called from C/JNI/Objective-C++ under the documented ownership contract.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use omnilet_channel::{
    Channel, EventKind, StructuredChannel, flush_frames, set_data,
};
use omnilet_jsengine::{JsEngineError, ScriptEngine, ScriptEngineFactory, StorageRequest};
use omnilet_worker::{WorkerCapability, WorkerHandle, create_worker};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

mod mobile_storage;
use mobile_storage::MobileStorage;

#[cfg(any(
    all(feature = "v8", feature = "lite"),
    all(feature = "v8", feature = "jsc"),
    all(feature = "lite", feature = "jsc")
))]
compile_error!("engine features are mutually exclusive; enable exactly one of `v8`, `lite`, `jsc`");

#[cfg(not(any(feature = "v8", feature = "lite", feature = "jsc")))]
compile_error!("one engine feature is required: `lite` (rquickjs), `v8`, or `jsc`");

#[cfg(all(feature = "v8", not(feature = "lite"), not(feature = "jsc")))]
const ENGINE_NAME: &str = "v8";
#[cfg(all(feature = "lite", not(feature = "v8"), not(feature = "jsc")))]
const ENGINE_NAME: &str = "rquickjs";
#[cfg(all(feature = "jsc", not(feature = "v8"), not(feature = "lite")))]
const ENGINE_NAME: &str = "jsc";

fn engine_factory() -> Arc<dyn ScriptEngineFactory> {
    #[cfg(all(feature = "v8", not(feature = "lite"), not(feature = "jsc")))]
    {
        Arc::new(omnilet_jsengine_v8::V8Factory::new())
    }
    #[cfg(all(feature = "lite", not(feature = "v8"), not(feature = "jsc")))]
    {
        Arc::new(omnilet_jsengine::RQuickJsFactory::new())
    }
    #[cfg(all(feature = "jsc", not(feature = "v8"), not(feature = "lite")))]
    {
        Arc::new(omnilet_jsengine_jsc::JscFactory::new())
    }
}

fn create_engine(storage_tx: Sender<StorageRequest>) -> Result<Box<dyn ScriptEngine>, JsEngineError> {
    engine_factory().create(storage_tx)
}

fn spawn_storage_worker(
    storage: Arc<MobileStorage>,
    rx: Receiver<StorageRequest>,
) -> Option<JoinHandle<()>> {
    thread::Builder::new()
        .name("omnilet-abi-storage".into())
        .spawn(move || {
            while let Ok(request) = rx.recv() {
                match request {
                    StorageRequest::Get { key, reply } => {
                        let value = storage.get(&key).ok().flatten();
                        let _ = reply.send(value);
                    }
                    StorageRequest::Set { key, value } => {
                        let _ = storage.set(&key, &value);
                    }
                }
            }
        })
        .ok()
}

const JS_BOOTSTRAP: &str = r#"
(function () {
  if (globalThis.omnilet) { return; }
  var pendingOps = [];
  var pendingWorkers = [];
  var pendingWorkerMessages = [];
  var nextWorkerId = 1;
  function checkPath(path) {
    if (typeof path !== 'string') { throw new Error('invalid path'); }
    if (path.indexOf('\0') >= 0) { throw new Error('invalid path'); }
    if (path !== '' && path.charAt(0) !== '/') { throw new Error('invalid path'); }
  }
  globalThis.omnilet = {
    setData: function (path, value) {
      checkPath(path);
      pendingOps.push({ path: path, value: value });
    },
    createWorker: function (code, capability) {
      var id = nextWorkerId++;
      pendingWorkers.push({ id: id, code: String(code), capability: String(capability) });
      return {
        id: id,
        postMessage: function (message) {
          pendingWorkerMessages.push({ id: id, message: message });
        }
      };
    }
  };
  globalThis.__omniletDrainOps = function () {
    return JSON.stringify(pendingOps.splice(0, pendingOps.length));
  };
  globalThis.__omniletDrainWorkers = function () {
    return JSON.stringify(pendingWorkers.splice(0, pendingWorkers.length));
  };
  globalThis.__omniletDeliverWorker = function (id, jsonText) {
    var fn = globalThis.omnilet.onWorkerMessage;
    if (typeof fn === 'function') { fn(id, JSON.parse(jsonText)); }
  };
  globalThis.__omniletDispatchEvent = function (viewSeq, kind, target) {
    var fn = globalThis.omnilet.onEvent;
    if (typeof fn === 'function') { fn({ viewSeq: viewSeq, kind: kind, target: target }); }
  };
})();
"#;

fn drain_ops(
    engine: &mut dyn ScriptEngine,
    channel: &mut Channel,
    callback: OmEventCallback,
    user_data: usize,
) -> Result<(), String> {
    let raw = engine
        .eval_to_string("globalThis.__omniletDrainOps ? globalThis.__omniletDrainOps() : '[]'")
        .map_err(|err| format!("setData drain failed: {err}"))?;
    let entries: Vec<serde_json::Value> =
        serde_json::from_str(&raw).map_err(|err| format!("invalid setData queue: {err}"))?;
    for entry in entries {
        let path = entry
            .get("path")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "setData path missing".to_string())?;
        let value = entry.get("value").cloned().unwrap_or(serde_json::Value::Null);
        set_data(channel, path, value).map_err(|err| format!("setData failed: {err}"))?;
    }
    for frame in flush_frames(channel) {
        let wire = StructuredChannel::encode_down(&frame)
            .map_err(|err| format!("frame encode failed: {err}"))?;
        emit_raw(callback, user_data, OM_EVENT_FRAME, &wire);
    }
    Ok(())
}

struct WorkerRequest {
    id: u64,
    code: String,
    capability: String,
}

fn take_worker_requests(engine: &mut dyn ScriptEngine) -> Result<Vec<WorkerRequest>, String> {
    let raw = engine
        .eval_to_string("globalThis.__omniletDrainWorkers ? globalThis.__omniletDrainWorkers() : '[]'")
        .map_err(|err| format!("worker drain failed: {err}"))?;
    let entries: Vec<serde_json::Value> =
        serde_json::from_str(&raw).map_err(|err| format!("invalid worker queue: {err}"))?;
    let mut out = Vec::new();
    for entry in entries {
        let id = entry
            .get("id")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "worker id missing".to_string())?;
        let code = entry
            .get("code")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "worker code missing".to_string())?
            .to_string();
        let capability = entry
            .get("capability")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "worker capability missing".to_string())?
            .to_string();
        out.push(WorkerRequest { id, code, capability });
    }
    Ok(out)
}

fn deliver_worker_result(
    engine: &mut dyn ScriptEngine,
    id: u64,
    result: &serde_json::Value,
) -> Result<(), String> {
    let text = serde_json::to_string(result).map_err(|err| format!("worker result: {err}"))?;
    let quoted = serde_json::to_string(&text).map_err(|err| format!("worker result quote: {err}"))?;
    let script = format!(
        "globalThis.__omniletDeliverWorker && globalThis.__omniletDeliverWorker({id}, {quoted})"
    );
    engine
        .eval_to_string(&script)
        .map(|_| ())
        .map_err(|err| format!("worker result dispatch failed: {err}"))
}

fn process_workers(
    engine: &mut dyn ScriptEngine,
    channel: &mut Channel,
    workers: &mut Vec<WorkerHandle>,
    callback: OmEventCallback,
    user_data: usize,
) -> Result<(), String> {
    for _ in 0..8 {
        let requests = take_worker_requests(engine)?;
        if requests.is_empty() {
            return Ok(());
        }
        for request in requests {
            let capability = match request.capability.as_str() {
                "L1" | "L1Compute" => WorkerCapability::L1Compute,
                "L2" | "L2VtreeDiff" => WorkerCapability::L2VtreeDiff,
                other => {
                    emit_raw(
                        callback,
                        user_data,
                        OM_EVENT_ERROR,
                        &format!("WORKER_CAPABILITY_DENIED: unknown capability {other}"),
                    );
                    continue;
                }
            };
            match create_worker(engine_factory(), &request.code, capability) {
                Ok(handle) => {
                    if capability == WorkerCapability::L1Compute {
                        match handle.recv_timeout(Duration::from_secs(5)) {
                            Ok(Some(value)) => deliver_worker_result(engine, request.id, &value)?,
                            Ok(None) => {}
                            Err(err) => {
                                emit_raw(
                                    callback,
                                    user_data,
                                    OM_EVENT_ERROR,
                                    &format!("WORKER_FAILED: {err}"),
                                );
                            }
                        }
                    }
                    workers.push(handle);
                }
                Err(err) => {
                    emit_raw(
                        callback,
                        user_data,
                        OM_EVENT_ERROR,
                        &format!("WORKER_SPAWN_FAILED: {err}"),
                    );
                }
            }
        }
        drain_ops(engine, channel, callback, user_data)?;
    }
    Ok(())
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
    data_dir: PathBuf,
    view: Option<usize>,
    callback: OmEventCallback,
    user_data: usize,
    package_open: bool,
    engine: Option<Box<dyn ScriptEngine>>,
    channel: Channel,
    workers: Vec<WorkerHandle>,
    storage: Option<Arc<MobileStorage>>,
    storage_worker: Option<JoinHandle<()>>,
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
    let data_dir_canonical = match std::fs::canonicalize(data_dir) {
        Ok(path) => path,
        Err(_) => return OM_ERR_IO,
    };
    let container = Box::new(OmContainer {
        state: Mutex::new(ContainerState {
            data_dir: data_dir_canonical,
            view: None,
            callback: None,
            user_data: 0,
            package_open: false,
            engine: None,
            channel: Channel::new(),
            workers: Vec::new(),
            storage: None,
            storage_worker: None,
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
    let (callback, user_data, storage_worker) = match boxed.state.lock() {
        Ok(mut state) => {
            for worker in &mut state.workers {
                let _ = worker.shutdown();
            }
            state.engine.take();
            state.storage.take();
            (state.callback, state.user_data, state.storage_worker.take())
        }
        Err(_) => (None, 0, None),
    };
    if let Some(worker) = storage_worker {
        let _ = worker.join();
    }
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
            let storage = match MobileStorage::new(
                &verified.app_id,
                verified.capabilities.clone(),
                &state.data_dir,
            ) {
                Ok(storage) => Arc::new(storage),
                Err(err) => {
                    state.emit(OM_EVENT_ERROR, &format!("STORAGE_INIT_FAILED: {err}"));
                    return OM_ERR_INTERNAL;
                }
            };
            let (storage_tx, storage_rx) = std::sync::mpsc::channel();
            let mut engine = match create_engine(storage_tx) {
                Ok(engine) => engine,
                Err(err) => {
                    state.emit(OM_EVENT_ERROR, &format!("ENGINE_BOOT_FAILED: {err}"));
                    return OM_ERR_INTERNAL;
                }
            };
            let storage_worker = spawn_storage_worker(Arc::clone(&storage), storage_rx);
            let engine_result = match app_script {
                Some(script) => {
                    if let Err(err) = engine.eval(JS_BOOTSTRAP) {
                        state.emit(OM_EVENT_ERROR, &format!("ENGINE_BOOT_FAILED: {err}"));
                        return OM_ERR_INTERNAL;
                    }
                    let result = match engine.eval_to_string(&script) {
                        Ok(result) => result,
                        Err(err) => {
                            state.emit(OM_EVENT_ERROR, &format!("ENGINE_EVAL_FAILED: {err}"));
                            return OM_ERR_INTERNAL;
                        }
                    };
                    let callback = state.callback;
                    let user_data = state.user_data;
                    if let Err(err) =
                        drain_ops(&mut *engine, &mut state.channel, callback, user_data)
                    {
                        state.emit(OM_EVENT_ERROR, &format!("CHANNEL_FAILED: {err}"));
                        return OM_ERR_INTERNAL;
                    }
                    let mut workers = Vec::new();
                    if let Err(err) = process_workers(
                        &mut *engine,
                        &mut state.channel,
                        &mut workers,
                        callback,
                        user_data,
                    ) {
                        state.emit(OM_EVENT_ERROR, &format!("WORKER_FAILED: {err}"));
                        return OM_ERR_INTERNAL;
                    }
                    state.workers.extend(workers);
                    Some(result)
                }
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
            state.storage = Some(storage);
            state.storage_worker = storage_worker;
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
    let event = match StructuredChannel::decode_up(event_str) {
        Ok(event) => event,
        Err(_) => return OM_ERR_INVALID_ARG,
    };
    let mut state = match lock_container(container) {
        Ok(state) => state,
        Err(code) => return code,
    };
    if !state.package_open {
        return OM_ERR_INVALID_STATE;
    }
    let kind = match event.kind {
        EventKind::Tap => "tap",
        EventKind::TouchMove => "touchMove",
        EventKind::Input => "input",
    };
    let kind_literal = serde_json::to_string(kind).map_err(|_| OM_ERR_INTERNAL).unwrap_or_default();
    let target_literal =
        serde_json::to_string(&event.target).map_err(|_| OM_ERR_INTERNAL).unwrap_or_default();
    let script = format!(
        "globalThis.__omniletDispatchEvent && globalThis.__omniletDispatchEvent({}, {}, {})",
        event.view_seq, kind_literal, target_literal
    );
    let ContainerState { engine, channel, callback, user_data, .. } = &mut *state;
    let Some(engine) = engine.as_deref_mut() else {
        return OM_ERR_INVALID_STATE;
    };
    if let Err(err) = engine.eval_to_string(&script) {
        emit_raw(*callback, *user_data, OM_EVENT_ERROR, &format!("EVENT_DISPATCH_FAILED: {err}"));
        return OM_ERR_INTERNAL;
    }
    if let Err(err) = drain_ops(engine, channel, *callback, *user_data) {
        emit_raw(*callback, *user_data, OM_EVENT_ERROR, &format!("CHANNEL_FAILED: {err}"));
        return OM_ERR_INTERNAL;
    }
    OM_OK
}

/// Rust-side storage bridge used by the thin Android JNI glue (not a C ABI export).
pub fn mobile_storage_get(container: *mut OmContainer, key: &str) -> Result<Option<String>, String> {
    if container.is_null() {
        return Err("invalid container".into());
    }
    let state = lock_container(container).map_err(|_| "invalid container".to_string())?;
    if !state.package_open {
        return Err("package not open".into());
    }
    let storage = state.storage.as_ref().ok_or_else(|| "storage unavailable".to_string())?;
    storage.get(key)
}

/// Rust-side storage bridge used by the thin Android JNI glue (not a C ABI export).
pub fn mobile_storage_set(
    container: *mut OmContainer,
    key: &str,
    value: &str,
) -> Result<(), String> {
    if container.is_null() {
        return Err("invalid container".into());
    }
    let state = lock_container(container).map_err(|_| "invalid container".to_string())?;
    if !state.package_open {
        return Err("package not open".into());
    }
    let storage = state.storage.as_ref().ok_or_else(|| "storage unavailable".to_string())?;
    storage.set(key, value)
}
