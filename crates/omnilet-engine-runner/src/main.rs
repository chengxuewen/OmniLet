//! Engine consistency runner (Phase 4 Task 4.7): evaluates one script in one
//! compile-time engine and prints canonical JSON. Missing engines return a
//! blocked JSON envelope with a named reason and exit 3 (never fall back).

use omnilet_jsengine::{ScriptEngine, ScriptEngineFactory, StorageRequest};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::process::ExitCode;
use std::sync::mpsc::{self, Sender};
use std::thread;

const USAGE: &str = "Usage: omnilet-engine-runner --engine <rquickjs|v8|jsc> --script <path>";

enum ParsedArgs {
    Help,
    Run { engine: String, script: String },
    Error(String),
}

fn parse_args(args: &[String]) -> ParsedArgs {
    let mut engine = None;
    let mut script = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--engine" => match args.get(i + 1) {
                Some(value) => {
                    engine = Some(value.clone());
                    i += 2;
                }
                None => return ParsedArgs::Error("missing value for --engine".into()),
            },
            "--script" => match args.get(i + 1) {
                Some(value) => {
                    script = Some(value.clone());
                    i += 2;
                }
                None => return ParsedArgs::Error("missing value for --script".into()),
            },
            "-h" | "--help" => return ParsedArgs::Help,
            other => return ParsedArgs::Error(format!("unknown argument: {other}")),
        }
    }
    match (engine, script) {
        (Some(engine), Some(script)) => ParsedArgs::Run { engine, script },
        (None, _) => ParsedArgs::Error("missing --engine".into()),
        (_, None) => ParsedArgs::Error("missing --script".into()),
    }
}

fn emit(payload: &Value) {
    if let Ok(text) = serde_json::to_string(payload) {
        println!("{text}");
    }
}

fn spawn_storage_host() -> Sender<StorageRequest> {
    let (tx, rx) = mpsc::channel::<StorageRequest>();
    thread::spawn(move || {
        let mut store = HashMap::<String, String>::new();
        while let Ok(request) = rx.recv() {
            match request {
                StorageRequest::Set { key, value } => {
                    store.insert(key, value);
                }
                StorageRequest::Get { key, reply } => {
                    let _ = reply.send(store.get(&key).cloned());
                }
            }
        }
    });
    tx
}

fn create_engine(
    engine: &str,
    storage_tx: Sender<StorageRequest>,
) -> Result<Box<dyn ScriptEngine>, &'static str> {
    match engine {
        "rquickjs" => {
            #[cfg(feature = "rquickjs")]
            {
                omnilet_jsengine::RQuickJsFactory::new()
                    .create(storage_tx)
                    .map_err(|_| "ENGINE_UNAVAILABLE")
            }
            #[cfg(not(feature = "rquickjs"))]
            {
                let _ = storage_tx;
                Err("ENGINE_UNAVAILABLE")
            }
        }
        "v8" => {
            #[cfg(feature = "v8")]
            {
                omnilet_jsengine_v8::V8Factory::new()
                    .create(storage_tx)
                    .map_err(|_| "ENGINE_UNAVAILABLE")
            }
            #[cfg(not(feature = "v8"))]
            {
                let _ = storage_tx;
                Err("ENGINE_UNAVAILABLE")
            }
        }
        "jsc" => {
            #[cfg(all(feature = "jsc", any(target_os = "linux", target_os = "macos")))]
            {
                omnilet_jsengine_jsc::JscFactory::new()
                    .create(storage_tx)
                    .map_err(|_| "ENGINE_UNAVAILABLE")
            }
            #[cfg(not(all(feature = "jsc", any(target_os = "linux", target_os = "macos"))))]
            {
                let _ = storage_tx;
                Err("JSC_REQUIRES_MACOS")
            }
        }
        _ => {
            let _ = storage_tx;
            Err("ENGINE_UNAVAILABLE")
        }
    }
}

fn run(engine: &str, script_path: &str) -> ExitCode {
    let mut engine_handle = match create_engine(engine, spawn_storage_host()) {
        Ok(handle) => handle,
        Err(reason) => {
            emit(&json!({"status": "blocked", "engine": engine, "reason": reason}));
            return ExitCode::from(3);
        }
    };
    let script = match fs::read_to_string(script_path) {
        Ok(text) => text,
        Err(err) => {
            emit(&json!({
                "status": "error",
                "engine": engine,
                "reason": "ENGINE_SCRIPT_READ_FAILED",
                "detail": err.to_string()
            }));
            return ExitCode::from(1);
        }
    };
    let raw = match engine_handle.eval_to_string(&script) {
        Ok(raw) => raw,
        Err(err) => {
            emit(&json!({
                "status": "error",
                "engine": engine,
                "reason": "ENGINE_EVAL_FAILED",
                "detail": err.to_string()
            }));
            return ExitCode::from(1);
        }
    };
    let value: Value = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(err) => {
            emit(&json!({
                "status": "error",
                "engine": engine,
                "reason": "ENGINE_OUTPUT_INVALID",
                "detail": err.to_string()
            }));
            return ExitCode::from(1);
        }
    };
    match serde_json::to_string(&value) {
        Ok(canonical) => {
            println!("{canonical}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            emit(&json!({
                "status": "error",
                "engine": engine,
                "reason": "ENGINE_OUTPUT_INVALID",
                "detail": err.to_string()
            }));
            ExitCode::from(1)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        ParsedArgs::Help => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        ParsedArgs::Error(message) => {
            eprintln!("{message}\n{USAGE}");
            ExitCode::from(2)
        }
        ParsedArgs::Run { engine, script } => run(&engine, &script),
    }
}
