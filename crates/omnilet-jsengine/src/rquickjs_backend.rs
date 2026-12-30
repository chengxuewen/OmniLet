//! rquickjs lite backend (also the host/test default). Wraps the minimal boot +
//! eval + sync storage bridge that existed before the engine abstraction.

use crate::engine::{JsEngineError, ScriptEngine, ScriptEngineFactory, StorageRequest, TextMetricsProvider};
use rquickjs::{Context, Runtime};
use std::sync::Arc;
use std::sync::mpsc::Sender;

pub struct RquickJsEngine {
    _rt: Runtime,
    ctx: Context,
}

/// `None` maps to JS `null` (not `undefined`) so storageGet matches the bridge contract.
struct NullableString(Option<String>);

impl<'js> rquickjs::IntoJs<'js> for NullableString {
    fn into_js(self, ctx: &rquickjs::Ctx<'js>) -> rquickjs::Result<rquickjs::Value<'js>> {
        match self.0 {
            Some(text) => rquickjs::String::from_str(ctx.clone(), &text).map(|s| s.into_value()),
            None => Ok(rquickjs::Value::new_null(ctx.clone())),
        }
    }
}

// SAFETY: rquickjs marks its raw context pointer !Send; this handle is only ever
// used through &mut self on one owning thread at a time (no Sync, no sharing).
unsafe impl Send for RquickJsEngine {}

#[derive(Debug, Default)]
pub struct RQuickJsFactory;

impl RQuickJsFactory {
    pub fn new() -> Self {
        Self
    }
}

impl RquickJsEngine {
    /// Boot a fresh engine with the OmniLet global surface (no DOM/BOM — pure ECMAScript + injected API).
    pub fn new(storage_tx: Sender<StorageRequest>) -> Result<Self, JsEngineError> {
        let rt = Runtime::new().map_err(|e| JsEngineError::Runtime(e.to_string()))?;
        rt.set_max_stack_size(1024 * 1024);
        let ctx = Context::full(&rt).map_err(|e| JsEngineError::Runtime(e.to_string()))?;

        ctx.with(|ctx| {
            let globals = ctx.globals();
            // storageGet(key) -> string | null  (sync via channel — demo slice form)
            let get_tx = storage_tx.clone();
            let storage_get = rquickjs::Function::new(
                ctx.clone(),
                move |key: String| -> rquickjs::Result<NullableString> {
                    let (reply_tx, reply_rx): (
                        Sender<Option<String>>,
                        std::sync::mpsc::Receiver<Option<String>>,
                    ) = std::sync::mpsc::channel();
                    let _ = get_tx.send(StorageRequest::Get { key, reply: reply_tx });
                    // Host replies with value/None; a dropped request receiver yields null.
                    Ok(NullableString(reply_rx.recv().ok().flatten()))
                },
            )
            .map_err(|e| JsEngineError::Runtime(e.to_string()))?;
            globals
                .set("storageGet", storage_get)
                .map_err(|e| JsEngineError::Runtime(e.to_string()))?;

            let set_tx = storage_tx.clone();
            let storage_set = rquickjs::Function::new(
                ctx.clone(),
                move |key: String, value: String| -> rquickjs::Result<()> {
                    let _ = set_tx.send(StorageRequest::Set { key, value });
                    Ok(())
                },
            )
            .map_err(|e| JsEngineError::Runtime(e.to_string()))?;
            globals
                .set("storageSet", storage_set)
                .map_err(|e| JsEngineError::Runtime(e.to_string()))?;
            Ok::<(), JsEngineError>(())
        })?;

        Ok(Self { _rt: rt, ctx })
    }
}

impl ScriptEngine for RquickJsEngine {
    fn eval(&mut self, script: &str) -> Result<(), JsEngineError> {
        self.ctx
            .with(|ctx| ctx.eval::<(), _>(script))
            .map_err(|e| JsEngineError::Eval(e.to_string()))
    }

    fn eval_to_string(&mut self, script: &str) -> Result<String, JsEngineError> {
        self.ctx
            .with(|ctx| ctx.eval::<rquickjs::Coerced<String>, _>(script))
            .map(|coerced| coerced.0)
            .map_err(|e| JsEngineError::Eval(e.to_string()))
    }

    fn set_text_metrics_provider(&mut self, provider: Arc<dyn TextMetricsProvider>) -> Result<(), JsEngineError> {
        self.ctx.with(|ctx| {
            let func = rquickjs::Function::new(
                ctx.clone(),
                move |font: String, text: String, font_size: f64, letter_spacing: f64| -> String {
                    match provider.measure_text(&font, &text, font_size as f32, letter_spacing as f32) {
                        Ok(m) => format!("{{\"width\":{},\"ascent\":{},\"descent\":{}}}", m.width, m.ascent, m.descent),
                        Err(_) => "null".to_owned(),
                    }
                },
            )
            .map_err(|e| JsEngineError::Runtime(e.to_string()))?;
            ctx.globals()
                .set("__omniletMeasureText", func)
                .map_err(|e| JsEngineError::Runtime(e.to_string()))
        })
    }
}

impl ScriptEngineFactory for RQuickJsFactory {
    fn create(
        &self,
        storage_tx: Sender<StorageRequest>,
    ) -> Result<Box<dyn ScriptEngine>, JsEngineError> {
        Ok(Box::new(RquickJsEngine::new(storage_tx)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn boot_and_eval_roundtrip() {
        let (tx, _rx) = mpsc::channel();
        let mut engine = RquickJsEngine::new(tx).expect("boot");
        engine.eval("globalThis.answer = 40 + 2").expect("eval");
        assert_eq!(engine.eval_to_string("globalThis.answer").expect("eval"), "42");
    }

    #[test]
    fn bridge_set_sends_request() {
        let (tx, rx) = mpsc::channel();
        let mut engine = RquickJsEngine::new(tx).expect("boot");
        engine
            .eval("storageSet('k', 'v')")
            .expect("eval with bridge call");
        match rx.recv() {
            Ok(StorageRequest::Set { key, value }) => {
                assert_eq!((key.as_str(), value.as_str()), ("k", "v"));
            }
            other => panic!("expected Set request, got {other:?}"),
        }
    }

    #[test]
    fn no_dom_in_logic_layer() {
        let (tx, _rx) = mpsc::channel();
        let mut engine = RquickJsEngine::new(tx).expect("boot");
        assert_eq!(
            engine.eval_to_string("typeof window").expect("eval"),
            "undefined"
        );
        assert!(engine.eval("window.document").is_err());
    }
}
