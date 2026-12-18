//! V8 standard engine backend (Android standard flavor; host tests on Linux).
//! Pinned to `v8 = "=158.1.0"`; prebuilt absence returns an explicit Eval/Runtime
//! error and the caller reports `V8_PREBUILT_UNAVAILABLE` instead of falling back.

use omnilet_jsengine::{JsEngineError, ScriptEngine, ScriptEngineFactory, StorageRequest};
use std::ffi::c_void;
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, Once};

fn initialize_v8() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let platform = v8::new_default_platform(0, false).make_shared();
        v8::V8::initialize_platform(platform);
        v8::V8::initialize();
    });
}

struct StorageBridge {
    tx: Mutex<Sender<StorageRequest>>,
}

impl StorageBridge {
    fn send(&self, request: StorageRequest) {
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(request);
        }
    }

    fn get(&self, key: String) -> Option<String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.send(StorageRequest::Get { key, reply: reply_tx });
        reply_rx.recv().ok().flatten()
    }
}

pub struct V8Engine {
    isolate: v8::OwnedIsolate,
    context: v8::Global<v8::Context>,
    _bridge: Box<StorageBridge>,
}

// SAFETY: V8 isolate pointers are !Send; this handle is moved between threads
// only with exclusive ownership and used through &mut self on one thread at a
// time (no Sync, no concurrent access).
unsafe impl Send for V8Engine {}

#[derive(Debug, Default)]
pub struct V8Factory;

impl V8Factory {
    pub fn new() -> Self {
        Self
    }
}

fn external_bridge<'s>(
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<&'s StorageBridge> {
    let data = args.data();
    let external = v8::Local::<v8::External>::try_from(data).ok()?;
    let ptr = external.value() as *const StorageBridge;
    if ptr.is_null() {
        None
    } else {
        // SAFETY: V8Engine owns the Box<StorageBridge> for the context lifetime.
        Some(unsafe { &*ptr })
    }
}

fn string_arg<'s>(
    scope: &v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
) -> String {
    args.get(index)
        .to_string(scope)
        .map(|s| s.to_rust_string_lossy(scope))
        .unwrap_or_default()
}

fn storage_set_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let key = string_arg(scope, &args, 0);
    let value = string_arg(scope, &args, 1);
    if let Some(bridge) = external_bridge(&args) {
        bridge.send(StorageRequest::Set { key, value });
    }
}

fn storage_get_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let key = string_arg(scope, &args, 0);
    let value = external_bridge(&args).and_then(|bridge| bridge.get(key));
    let result: v8::Local<'s, v8::Value> = match value {
        Some(text) => match v8::String::new(scope, &text) {
            Some(s) => s.into(),
            None => v8::null(scope).into(),
        },
        None => v8::null(scope).into(),
    };
    rv.set(result);
}

impl V8Engine {
    pub fn new(storage_tx: Sender<StorageRequest>) -> Result<Self, JsEngineError> {
        initialize_v8();
        let mut isolate = v8::Isolate::new(Default::default());
        let bridge = Box::new(StorageBridge { tx: Mutex::new(storage_tx) });
        let bridge_ptr = (&*bridge as *const StorageBridge as *mut StorageBridge).cast::<c_void>();
        let context_global = {
            let scope = std::pin::pin!(v8::HandleScope::new(&mut isolate));
            let scope = &mut scope.init();
            let context = v8::Context::new(scope, Default::default());
            let scope = &mut v8::ContextScope::new(scope, context);
            let global = context.global(scope);
            let external = v8::External::new(scope, bridge_ptr);
            let set_fn = v8::Function::builder(storage_set_callback)
                .data(external.into())
                .build(scope)
                .ok_or_else(|| JsEngineError::Runtime("v8 storageSet init failed".into()))?;
            let get_fn = v8::Function::builder(storage_get_callback)
                .data(external.into())
                .build(scope)
                .ok_or_else(|| JsEngineError::Runtime("v8 storageGet init failed".into()))?;
            let set_key = v8::String::new(scope, "storageSet")
                .ok_or_else(|| JsEngineError::Runtime("v8 storageSet key failed".into()))?;
            let get_key = v8::String::new(scope, "storageGet")
                .ok_or_else(|| JsEngineError::Runtime("v8 storageGet key failed".into()))?;
            global
                .set(scope, set_key.into(), set_fn.into())
                .ok_or_else(|| JsEngineError::Runtime("v8 storageSet bind failed".into()))?;
            global
                .set(scope, get_key.into(), get_fn.into())
                .ok_or_else(|| JsEngineError::Runtime("v8 storageGet bind failed".into()))?;
            v8::Global::new(scope.as_ref(), context)
        };
        Ok(Self { isolate, context: context_global, _bridge: bridge })
    }

    fn eval_inner(&mut self, script: &str) -> Result<String, JsEngineError> {
        let V8Engine { isolate, context, .. } = self;
        let scope = std::pin::pin!(v8::HandleScope::new(&mut *isolate));
        let scope = &mut scope.init();
        let context_local = v8::Local::new(scope, &*context);
        let scope = &mut v8::ContextScope::new(scope, context_local);
        let source = v8::String::new(scope, script)
            .ok_or_else(|| JsEngineError::Eval("v8 source allocation failed".into()))?;
        let compiled = v8::Script::compile(scope, source, None)
            .ok_or_else(|| JsEngineError::Eval("v8 compile failed".into()))?;
        let value = compiled
            .run(scope)
            .ok_or_else(|| JsEngineError::Eval("v8 execution failed".into()))?;
        let text = value
            .to_string(scope)
            .ok_or_else(|| JsEngineError::Eval("v8 result conversion failed".into()))?;
        Ok(text.to_rust_string_lossy(scope))
    }
}

impl ScriptEngine for V8Engine {
    fn eval(&mut self, script: &str) -> Result<(), JsEngineError> {
        self.eval_inner(script).map(|_| ())
    }

    fn eval_to_string(&mut self, script: &str) -> Result<String, JsEngineError> {
        self.eval_inner(script)
    }
}

impl ScriptEngineFactory for V8Factory {
    fn create(
        &self,
        storage_tx: Sender<StorageRequest>,
    ) -> Result<Box<dyn ScriptEngine>, JsEngineError> {
        Ok(Box::new(V8Engine::new(storage_tx)?))
    }
}
