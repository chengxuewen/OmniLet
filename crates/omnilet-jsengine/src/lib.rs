//! omnilet-jsengine — compile-time script engine abstraction and rquickjs lite backend.
//! Full sandbox (permissions/3-layer) = later slice. The bridge is sync-channel based
//! (CTR-07: async bridging deferred).

pub mod engine;
#[cfg(feature = "rquickjs")]
pub mod rquickjs_backend;

pub use engine::{JsEngineError, ScriptEngine, ScriptEngineFactory, StorageRequest, TextMetrics, TextMetricsProvider};
#[cfg(feature = "rquickjs")]
pub use rquickjs_backend::{RQuickJsFactory, RquickJsEngine};

/// Backward-compatible alias for the original rquickjs engine type.
#[cfg(feature = "rquickjs")]
pub type JsEngine = RquickJsEngine;
