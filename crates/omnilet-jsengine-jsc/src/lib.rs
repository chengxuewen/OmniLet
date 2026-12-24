//! JavaScriptCore backend for host engine-consistency checks (D49).
//!
//! Linux uses the system WebKitGTK JavaScriptCore library via its C API. This
//! proves JSC engine semantics for R1/F2/F3 only; iOS embedding and Objective-C
//! glue remain blocked under D44.

use omnilet_jsengine::{JsEngineError, ScriptEngine, ScriptEngineFactory, StorageRequest};
use std::collections::HashMap;
use std::ffi::{CString, c_char, c_void};
use std::ptr;
use std::sync::{Mutex, OnceLock};
use std::sync::mpsc::{self, Sender};

#[repr(C)]
struct OpaqueJsContext {
    _private: [u8; 0],
}

#[repr(C)]
struct OpaqueJsValue {
    _private: [u8; 0],
}

#[repr(C)]
struct OpaqueJsString {
    _private: [u8; 0],
}

type JsContextRef = *const OpaqueJsContext;
type JsGlobalContextRef = *mut OpaqueJsContext;
type JsObjectRef = *mut OpaqueJsValue;
type JsValueRef = *const OpaqueJsValue;
type JsStringRef = *const OpaqueJsString;
type JsObjectCallAsFunctionCallback = Option<
    unsafe extern "C" fn(
        JsContextRef,
        JsObjectRef,
        JsObjectRef,
        usize,
        *const JsValueRef,
        *mut JsValueRef,
    ) -> JsValueRef,
>;

#[cfg_attr(target_os = "linux", link(name = "javascriptcoregtk-4.0"))]
#[cfg_attr(target_vendor = "apple", link(name = "JavaScriptCore", kind = "framework"))]
unsafe extern "C" {
    fn JSGlobalContextCreate(global_object_class: *const c_void) -> JsGlobalContextRef;
    fn JSGlobalContextRelease(ctx: JsGlobalContextRef);
    fn JSContextGetGlobalObject(ctx: JsContextRef) -> JsObjectRef;
    fn JSStringCreateWithUTF8CString(string: *const c_char) -> JsStringRef;
    fn JSStringGetMaximumUTF8CStringSize(string: JsStringRef) -> usize;
    fn JSStringGetUTF8CString(string: JsStringRef, buffer: *mut c_char, buffer_size: usize) -> usize;
    fn JSStringRelease(string: JsStringRef);
    fn JSEvaluateScript(
        ctx: JsContextRef,
        script: JsStringRef,
        this_object: JsObjectRef,
        source_url: JsStringRef,
        starting_line_number: i32,
        exception: *mut JsValueRef,
    ) -> JsValueRef;
    fn JSValueToStringCopy(
        ctx: JsContextRef,
        value: JsValueRef,
        exception: *mut JsValueRef,
    ) -> JsStringRef;
    fn JSValueMakeNull(ctx: JsContextRef) -> JsValueRef;
    fn JSValueMakeUndefined(ctx: JsContextRef) -> JsValueRef;
    fn JSValueMakeString(ctx: JsContextRef, string: JsStringRef) -> JsValueRef;
    fn JSObjectSetProperty(
        ctx: JsContextRef,
        object: JsObjectRef,
        property_name: JsStringRef,
        value: JsValueRef,
        attributes: u32,
        exception: *mut JsValueRef,
    );
    fn JSObjectMakeFunctionWithCallback(
        ctx: JsContextRef,
        name: JsStringRef,
        call_as_function: JsObjectCallAsFunctionCallback,
    ) -> JsObjectRef;
}

struct StorageBridge {
    tx: Mutex<Sender<StorageRequest>>,
}

fn bridges() -> &'static Mutex<HashMap<usize, usize>> {
    static BRIDGES: OnceLock<Mutex<HashMap<usize, usize>>> = OnceLock::new();
    BRIDGES.get_or_init(|| Mutex::new(HashMap::new()))
}

impl StorageBridge {
    fn send(&self, request: StorageRequest) {
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(request);
        }
    }

    fn get(&self, key: String) -> Option<String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.send(StorageRequest::Get {
            key,
            reply: reply_tx,
        });
        reply_rx.recv().ok().flatten()
    }
}

pub struct JscEngine {
    context: JsGlobalContextRef,
    _bridge: Box<StorageBridge>,
}

// SAFETY: JSC contexts are not thread-safe; this handle is moved between threads
// only with exclusive ownership and used through &mut self on one thread at a time.
unsafe impl Send for JscEngine {}

impl Drop for JscEngine {
    fn drop(&mut self) {
        if !self.context.is_null() {
            if let Ok(mut map) = bridges().lock() {
                map.remove(&(self.context as usize));
            }
            // SAFETY: context is owned by this engine and released exactly once.
            unsafe { JSGlobalContextRelease(self.context) };
        }
    }
}

#[derive(Debug, Default)]
pub struct JscFactory;

impl JscFactory {
    pub fn new() -> Self {
        Self
    }
}

fn jsstring_to_string(string: JsStringRef) -> String {
    // SAFETY: string is a borrowed JSStringRef from a JSC API call.
    let max = unsafe { JSStringGetMaximumUTF8CStringSize(string) };
    if max == 0 {
        return String::new();
    }
    let mut buffer = vec![0u8; max];
    // SAFETY: buffer has max bytes and is valid for the call.
    let len = unsafe { JSStringGetUTF8CString(string, buffer.as_mut_ptr().cast::<c_char>(), max) };
    if len == 0 {
        return String::new();
    }
    String::from_utf8_lossy(&buffer[..len.saturating_sub(1)]).into_owned()
}

fn arg_to_string(ctx: JsContextRef, argv: *const JsValueRef, index: usize) -> String {
    if argv.is_null() {
        return String::new();
    }
    // SAFETY: caller guarantees index < argumentCount for argv entries.
    let value = unsafe { *argv.add(index) };
    if value.is_null() {
        return String::new();
    }
    let mut exception: JsValueRef = ptr::null();
    // SAFETY: context and value are valid for this callback.
    let string = unsafe { JSValueToStringCopy(ctx, value, &mut exception) };
    if string.is_null() || !exception.is_null() {
        return String::new();
    }
    let text = jsstring_to_string(string);
    // SAFETY: string was retained by JSValueToStringCopy.
    unsafe { JSStringRelease(string) };
    text
}

fn bridge_for_context(ctx: JsContextRef) -> Option<&'static StorageBridge> {
    let key = ctx as usize;
    let pointer = {
        let guard = bridges().lock().ok()?;
        *guard.get(&key)?
    };
    if pointer == 0 {
        None
    } else {
        // SAFETY: the map entry is inserted at engine creation and removed in Drop
        // before the context is released; the bridge outlives all callbacks.
        Some(unsafe { &*(pointer as *const StorageBridge) })
    }
}

unsafe extern "C" fn storage_set_callback(
    ctx: JsContextRef,
    _function: JsObjectRef,
    _this_object: JsObjectRef,
    argument_count: usize,
    arguments: *const JsValueRef,
    _exception: *mut JsValueRef,
) -> JsValueRef {
    let key = if argument_count > 0 {
        arg_to_string(ctx, arguments, 0)
    } else {
        String::new()
    };
    let value = if argument_count > 1 {
        arg_to_string(ctx, arguments, 1)
    } else {
        String::new()
    };
    if let Some(bridge) = bridge_for_context(ctx) {
        bridge.send(StorageRequest::Set { key, value });
    }
    // SAFETY: ctx is valid during this callback.
    unsafe { JSValueMakeUndefined(ctx) }
}

unsafe extern "C" fn storage_get_callback(
    ctx: JsContextRef,
    _function: JsObjectRef,
    _this_object: JsObjectRef,
    argument_count: usize,
    arguments: *const JsValueRef,
    _exception: *mut JsValueRef,
) -> JsValueRef {
    let key = if argument_count > 0 {
        arg_to_string(ctx, arguments, 0)
    } else {
        String::new()
    };
    if let Some(bridge) = bridge_for_context(ctx) {
        if let Some(value) = bridge.get(key) {
            if let Ok(c_value) = CString::new(value) {
                // SAFETY: c_value is NUL-terminated and ctx is valid.
                let string = unsafe { JSStringCreateWithUTF8CString(c_value.as_ptr()) };
                if !string.is_null() {
                    // SAFETY: string and ctx are valid.
                    let result = unsafe { JSValueMakeString(ctx, string) };
                    // SAFETY: string was created above.
                    unsafe { JSStringRelease(string) };
                    return result;
                }
            }
        }
    }
    // SAFETY: ctx is valid during this callback.
    unsafe { JSValueMakeNull(ctx) }
}

fn install_function(
    ctx: JsContextRef,
    global: JsObjectRef,
    name: &str,
    callback: JsObjectCallAsFunctionCallback,
) -> Result<(), JsEngineError> {
    let name_c = CString::new(name)
        .map_err(|_| JsEngineError::Runtime("jsc function name contains NUL".into()))?;
    // SAFETY: name_c is NUL-terminated and ctx is valid.
    let name_string = unsafe { JSStringCreateWithUTF8CString(name_c.as_ptr()) };
    if name_string.is_null() {
        return Err(JsEngineError::Runtime("jsc function name allocation failed".into()));
    }
    // SAFETY: callback and name are valid for this context.
    let function = unsafe { JSObjectMakeFunctionWithCallback(ctx, name_string, callback) };
    let installed = if !function.is_null() {
        let mut exception: JsValueRef = ptr::null();
        // SAFETY: global object, property name, function and exception out-pointer are valid.
        unsafe {
            JSObjectSetProperty(ctx, global, name_string, function, 0, &mut exception);
        }
        exception.is_null()
    } else {
        false
    };
    // SAFETY: name_string was created above.
    unsafe { JSStringRelease(name_string) };
    if installed {
        Ok(())
    } else {
        Err(JsEngineError::Runtime(format!("jsc install {name} failed")))
    }
}

impl JscEngine {
    pub fn new(storage_tx: Sender<StorageRequest>) -> Result<Self, JsEngineError> {
        // SAFETY: null global object class requests a default JSC global context.
        let context = unsafe { JSGlobalContextCreate(ptr::null()) };
        if context.is_null() {
            return Err(JsEngineError::Runtime("jsc context create failed".into()));
        }
        let bridge = Box::new(StorageBridge {
            tx: Mutex::new(storage_tx),
        });
        // SAFETY: context is fresh and owned here; global object is valid.
        let global = unsafe { JSContextGetGlobalObject(context) };
        let bridge_ptr = (&*bridge as *const StorageBridge as *mut StorageBridge).cast::<c_void>();
        if let Ok(mut map) = bridges().lock() {
            map.insert(context as usize, bridge_ptr as usize);
        } else {
            // SAFETY: context was created above and not owned elsewhere yet.
            unsafe { JSGlobalContextRelease(context) };
            return Err(JsEngineError::Runtime("jsc bridge registry poisoned".into()));
        }
        let installed = install_function(
            context,
            global,
            "storageSet",
            Some(storage_set_callback),
        )
        .and_then(|()| {
            install_function(context, global, "storageGet", Some(storage_get_callback))
        });
        if let Err(error) = installed {
            if let Ok(mut map) = bridges().lock() {
                map.remove(&(context as usize));
            }
            // SAFETY: context was created above and bridge is dropped after release.
            unsafe { JSGlobalContextRelease(context) };
            return Err(error);
        }
        Ok(Self {
            context,
            _bridge: bridge,
        })
    }

    fn eval_inner(&mut self, script: &str) -> Result<String, JsEngineError> {
        let script_c = CString::new(script)
            .map_err(|_| JsEngineError::Eval("jsc script contains NUL byte".into()))?;
        // SAFETY: script_c is NUL-terminated.
        let script_string = unsafe { JSStringCreateWithUTF8CString(script_c.as_ptr()) };
        if script_string.is_null() {
            return Err(JsEngineError::Eval("jsc source allocation failed".into()));
        }
        let mut exception: JsValueRef = ptr::null();
        // SAFETY: context is owned by self and script_string is valid.
        let value = unsafe {
            JSEvaluateScript(
                self.context,
                script_string,
                ptr::null_mut(),
                ptr::null(),
                1,
                &mut exception,
            )
        };
        let result = if value.is_null() || !exception.is_null() {
            let detail = if !exception.is_null() {
                let mut nested: JsValueRef = ptr::null();
                // SAFETY: exception is a valid JSC value for this context.
                let string = unsafe { JSValueToStringCopy(self.context, exception, &mut nested) };
                if string.is_null() {
                    "jsc evaluation failed".into()
                } else {
                    let text = jsstring_to_string(string);
                    // SAFETY: string was retained by JSValueToStringCopy.
                    unsafe { JSStringRelease(string) };
                    format!("jsc evaluation failed: {text}")
                }
            } else {
                "jsc evaluation failed".into()
            };
            Err(JsEngineError::Eval(detail))
        } else {
            let mut nested: JsValueRef = ptr::null();
            // SAFETY: value and context are valid.
            let string = unsafe { JSValueToStringCopy(self.context, value, &mut nested) };
            if string.is_null() || !nested.is_null() {
                Err(JsEngineError::Eval("jsc result conversion failed".into()))
            } else {
                let text = jsstring_to_string(string);
                // SAFETY: string was retained by JSValueToStringCopy.
                unsafe { JSStringRelease(string) };
                Ok(text)
            }
        };
        // SAFETY: script_string was created above.
        unsafe { JSStringRelease(script_string) };
        result
    }
}

impl ScriptEngine for JscEngine {
    fn eval(&mut self, script: &str) -> Result<(), JsEngineError> {
        self.eval_inner(script).map(|_| ())
    }

    fn eval_to_string(&mut self, script: &str) -> Result<String, JsEngineError> {
        self.eval_inner(script)
    }
}

impl ScriptEngineFactory for JscFactory {
    fn create(
        &self,
        storage_tx: Sender<StorageRequest>,
    ) -> Result<Box<dyn ScriptEngine>, JsEngineError> {
        Ok(Box::new(JscEngine::new(storage_tx)?))
    }
}
