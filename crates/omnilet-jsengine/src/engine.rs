//! Engine abstraction shared by every JS backend (rquickjs lite, V8 standard, JSC iOS).
//! Selection is compile-time through `ScriptEngineFactory`; no runtime switching (D5).

use std::sync::Arc;
use std::sync::mpsc::Sender;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextMetrics {
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
}

pub trait TextMetricsProvider: Send + Sync {
    fn measure_text(&self, font: &str, text: &str, font_size: f32, letter_spacing: f32) -> Result<TextMetrics, String>;
}

#[derive(Debug, thiserror::Error)]
pub enum JsEngineError {
    #[error("runtime init failed: {0}")]
    Runtime(String),
    #[error("script eval failed: {0}")]
    Eval(String),
    #[error("engine unavailable: {0}")]
    Unavailable(String),
}

/// Storage bridge API surface (2 APIs this slice: get/set via channel to host).
#[derive(Debug)]
pub enum StorageRequest {
    /// Host replies on the attached channel (value or None on miss).
    Get {
        key: String,
        reply: Sender<Option<String>>,
    },
    Set { key: String, value: String },
}

pub trait ScriptEngine: Send {
    fn eval(&mut self, script: &str) -> Result<(), JsEngineError>;
    fn eval_to_string(&mut self, script: &str) -> Result<String, JsEngineError>;
    fn set_text_metrics_provider(&mut self, _provider: Arc<dyn TextMetricsProvider>) -> Result<(), JsEngineError> {
        Ok(())
    }
}

pub trait ScriptEngineFactory: Send + Sync {
    fn create(
        &self,
        storage_tx: Sender<StorageRequest>,
    ) -> Result<Box<dyn ScriptEngine>, JsEngineError>;
}
