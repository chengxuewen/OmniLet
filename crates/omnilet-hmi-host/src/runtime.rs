//! Track H D5: rquickjs HMI runtime bridge and patch construction.
//! `DynamicRuntime` evaluates the page script behind the embedded HMI facade and
//! returns validated `omnilet-patch` values; it never owns a channel or seq.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::sync::mpsc;

use omnilet_jsengine::{RQuickJsFactory, ScriptEngine, ScriptEngineFactory};
use omnilet_patch::{Op, Patch, apply_patch};
use serde_json::Value;

const FACADE_JS: &str = include_str!("runtime_facade.js");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DynamicError {
    Engine(String),
    Script(String),
    Handler(String),
    State(String),
    Render(String),
    Tree(String),
    Layout(String),
    Dirty(String),
    InvalidState(String),
    InvalidPath(String),
    InvalidPatch(String),
    UnknownMethod(String),
    InvalidTarget(String),
    Input(String),
    StaleViewSeq { expected: u64, got: u64 },
    NotLoaded,
}

impl fmt::Display for DynamicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Engine(msg) => write!(f, "dynamic engine error: {msg}"),
            Self::Script(msg) => write!(f, "dynamic script error: {msg}"),
            Self::Handler(msg) => write!(f, "dynamic handler error: {msg}"),
            Self::State(msg) => write!(f, "dynamic state error: {msg}"),
            Self::Render(msg) => write!(f, "dynamic render error: {msg}"),
            Self::Tree(msg) => write!(f, "dynamic tree error: {msg}"),
            Self::Layout(msg) => write!(f, "dynamic layout error: {msg}"),
            Self::Dirty(msg) => write!(f, "dynamic dirty paths error: {msg}"),
            Self::InvalidState(msg) => write!(f, "invalid state JSON: {msg}"),
            Self::InvalidPath(p) => write!(f, "invalid patch path: {p}"),
            Self::InvalidPatch(msg) => write!(f, "invalid patch: {msg}"),
            Self::UnknownMethod(m) => write!(f, "unknown method: {m}"),
            Self::InvalidTarget(t) => write!(f, "invalid event target: {t}"),
            Self::Input(msg) => write!(f, "input error: {msg}"),
            Self::StaleViewSeq { expected, got } => {
                write!(f, "stale view_seq {got} (expected {expected})")
            }
            Self::NotLoaded => write!(f, "dynamic runtime is not loaded"),
        }
    }
}

impl std::error::Error for DynamicError {}

pub struct DynamicRuntime {
    engine: RefCell<Box<dyn ScriptEngine>>,
    script: String,
    loaded: bool,
    last_applied_seq: u64,
}

impl DynamicRuntime {
    pub fn new(script: &str) -> Result<Self, DynamicError> {
        let (tx, _rx) = mpsc::channel();
        let engine = RQuickJsFactory::new()
            .create(tx)
            .map_err(|e| DynamicError::Engine(e.to_string()))?;
        Ok(Self {
            engine: RefCell::new(engine),
            script: script.to_string(),
            loaded: false,
            last_applied_seq: 0,
        })
    }

    pub fn load(&mut self) -> Result<(), DynamicError> {
        if self.loaded {
            return Ok(());
        }
        {
            let mut engine = self.engine.borrow_mut();
            engine
                .eval(FACADE_JS)
                .map_err(|e| DynamicError::Script(format!("facade eval failed: {e}")))?;
            engine
                .eval(&self.script)
                .map_err(|e| DynamicError::Script(format!("page script eval failed: {e}")))?;
            engine
                .eval("globalThis.__omniletLoad()")
                .map_err(|e| DynamicError::Script(format!("page onLoad failed: {e}")))?;
            engine
                .eval_to_string("globalThis.__omniletTakeDirtyJson()")
                .map_err(|e| DynamicError::State(format!("initial dirty clear failed: {e}")))?;
        }
        let _ = self.state_json()?;
        self.loaded = true;
        Ok(())
    }

    pub fn set_applied_seq(&mut self, seq: u64) {
        self.last_applied_seq = seq;
    }

    pub fn applied_seq(&self) -> u64 {
        self.last_applied_seq
    }

    fn eval_string(&self, script: &str, kind: fn(String) -> DynamicError) -> Result<String, DynamicError> {
        let mut engine = self.engine.borrow_mut();
        engine.eval_to_string(script).map_err(|e| kind(e.to_string()))
    }

    pub fn state_json(&self) -> Result<String, DynamicError> {
        let raw = self.eval_string("globalThis.__omniletStateJson()", DynamicError::State)?;
        let parsed: Value = serde_json::from_str(&raw)
            .map_err(|e| DynamicError::InvalidState(format!("{e}: {raw}")))?;
        if !parsed.is_object() && !parsed.is_array() {
            return Err(DynamicError::InvalidState("state must be an object or array".into()));
        }
        Ok(raw)
    }

    pub fn render_tree_json(&self, state_json: &str) -> Result<String, DynamicError> {
        let parsed: Value = serde_json::from_str(state_json)
            .map_err(|e| DynamicError::InvalidState(format!("{e}: {state_json}")))?;
        if !parsed.is_object() && !parsed.is_array() {
            return Err(DynamicError::InvalidState("render state must be an object or array".into()));
        }
        let arg = serde_json::to_string(state_json)
            .map_err(|e| DynamicError::Render(format!("cannot encode state argument: {e}")))?;
        let raw = self.eval_string(
            &format!("globalThis.__omniletRender({arg})"),
            DynamicError::Render,
        )?;
        let tree: Value = serde_json::from_str(&raw)
            .map_err(|e| DynamicError::Render(format!("rendered tree is not valid JSON: {e}")))?;
        if !tree.is_object() {
            return Err(DynamicError::Render("rendered tree must be a JSON object".into()));
        }
        Ok(raw)
    }

    pub fn take_patch(&mut self) -> Result<Option<Patch>, DynamicError> {
        if !self.loaded {
            return Err(DynamicError::NotLoaded);
        }
        let dirty_raw = self.eval_string("globalThis.__omniletTakeDirtyJson()", DynamicError::Dirty)?;
        let dirty: Vec<String> = serde_json::from_str(&dirty_raw)
            .map_err(|e| DynamicError::Dirty(format!("{e}: {dirty_raw}")))?;
        if dirty.is_empty() {
            return Ok(None);
        }
        let state_raw = self.state_json()?;
        let new_state: Value = serde_json::from_str(&state_raw)
            .map_err(|e| DynamicError::InvalidState(format!("{e}: {state_raw}")))?;
        let ops = build_ops(&new_state, &dirty)?;
        if ops.is_empty() {
            return Ok(None);
        }
        let patch = Patch::new(ops);
        patch.validate().map_err(|e| DynamicError::InvalidPatch(e.to_string()))?;
        Ok(Some(patch))
    }

    pub fn restore_state_json(&mut self, state_json: &str) -> Result<(), DynamicError> {
        let parsed: Value = serde_json::from_str(state_json)
            .map_err(|e| DynamicError::InvalidState(format!("{e}: {state_json}")))?;
        if !parsed.is_object() && !parsed.is_array() {
            return Err(DynamicError::InvalidState("restore state must be an object or array".into()));
        }
        let arg = serde_json::to_string(state_json)
            .map_err(|e| DynamicError::State(format!("cannot encode restore argument: {e}")))?;
        let mut engine = self.engine.borrow_mut();
        engine
            .eval(&format!("globalThis.__omniletRestoreState({arg})"))
            .map_err(|e| DynamicError::State(e.to_string()))
    }

    fn prepare_invoke(
        &self,
        target: &str,
        name: &str,
        view_seq: u64,
    ) -> Result<(), DynamicError> {
        if !self.loaded {
            return Err(DynamicError::NotLoaded);
        }
        if target.is_empty() || target.trim().is_empty() || target.contains('\0') {
            return Err(DynamicError::InvalidTarget(target.to_string()));
        }
        if view_seq != self.last_applied_seq {
            return Err(DynamicError::StaleViewSeq {
                expected: self.last_applied_seq,
                got: view_seq,
            });
        }
        if !is_bare_method(name) {
            return Err(DynamicError::UnknownMethod(name.to_string()));
        }
        let name_arg = serde_json::to_string(name)
            .map_err(|e| DynamicError::Handler(format!("cannot encode method name: {e}")))?;
        let exists = self.eval_string(
            &format!("globalThis.__omniletHasMethod({name_arg})"),
            DynamicError::Handler,
        )?;
        if exists != "true" {
            return Err(DynamicError::UnknownMethod(name.to_string()));
        }
        Ok(())
    }
    fn finish_invoke(&self, expression: &str) -> Result<(), DynamicError> {
        let text = self.eval_string(expression, DynamicError::Handler)?;
        serde_json::from_str::<Value>(&text)
            .map_err(|e| DynamicError::Handler(format!("handler returned invalid JSON: {e}")))?;
        Ok(())
    }
    pub fn invoke(&mut self, target: &str, name: &str, view_seq: u64) -> Result<(), DynamicError> {
        self.prepare_invoke(target, name, view_seq)?;
        let name_arg = serde_json::to_string(name)
            .map_err(|e| DynamicError::Handler(format!("cannot encode method name: {e}")))?;
        self.finish_invoke(&format!("globalThis.__omniletInvoke({name_arg})"))
    }
    pub fn invoke_with_event(
        &mut self,
        target: &str,
        name: &str,
        view_seq: u64,
        event_json: &str,
    ) -> Result<(), DynamicError> {
        self.prepare_invoke(target, name, view_seq)?;
        let name_arg = serde_json::to_string(name)
            .map_err(|e| DynamicError::Handler(format!("cannot encode method name: {e}")))?;
        let event_arg = serde_json::to_string(event_json)
            .map_err(|e| DynamicError::Handler(format!("cannot encode event payload: {e}")))?;
        self.finish_invoke(&format!(
            "globalThis.__omniletInvoke({name_arg}, {event_arg})"
        ))
    }
}

/// Validate and apply a patch to a state document (candidate staging helper).
pub fn apply_patch_checked(state: &Value, patch: &Patch) -> Result<Value, DynamicError> {
    patch.validate().map_err(|e| DynamicError::InvalidPatch(e.to_string()))?;
    apply_patch(state, patch).map_err(|e| DynamicError::InvalidPatch(e.to_string()))
}

fn is_bare_method(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c == '_' || c == '$' || c.is_ascii_alphabetic() => {}
        _ => return false,
    }
    chars.all(|c| c == '_' || c == '$' || c.is_ascii_alphanumeric())
}

fn decode_token(token: &str) -> Result<String, DynamicError> {
    let mut out = String::with_capacity(token.len());
    let mut chars = token.chars();
    while let Some(c) = chars.next() {
        if c == '~' {
            match chars.next() {
                Some('0') => out.push('~'),
                Some('1') => out.push('/'),
                _ => return Err(DynamicError::InvalidPath(token.to_string())),
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

fn encode_token(token: &str) -> String {
    token.replace('~', "~0").replace('/', "~1")
}

fn parse_pointer(path: &str) -> Result<Vec<String>, DynamicError> {
    if path.is_empty() {
        return Ok(Vec::new());
    }
    if !path.starts_with('/') || path.contains('\0') {
        return Err(DynamicError::InvalidPath(path.to_string()));
    }
    path[1..].split('/').map(decode_token).collect()
}

fn pointer_from_tokens(tokens: &[String]) -> String {
    if tokens.is_empty() {
        return String::new();
    }
    let joined = tokens
        .iter()
        .map(|t| encode_token(t))
        .collect::<Vec<_>>()
        .join("/");
    format!("/{joined}")
}

fn get_at<'a>(root: &'a Value, tokens: &[String]) -> Option<&'a Value> {
    let mut cur = root;
    for token in tokens {
        cur = match cur {
            Value::Object(map) => map.get(token)?,
            Value::Array(items) => {
                let idx: usize = token.parse().ok()?;
                if idx.to_string() != *token {
                    return None;
                }
                items.get(idx)?
            }
            _ => return None,
        };
    }
    Some(cur)
}

fn deepest_array_prefix(state: &Value, tokens: &[String]) -> Option<usize> {
    let mut deepest = if state.is_array() { Some(0) } else { None };
    for depth in 1..=tokens.len() {
        if matches!(get_at(state, &tokens[..depth]), Some(Value::Array(_))) {
            deepest = Some(depth);
        }
    }
    deepest
}

fn build_ops(new_state: &Value, dirty: &[String]) -> Result<Vec<Op>, DynamicError> {
    let mut order: Vec<String> = Vec::new();
    let mut ops: HashMap<String, Op> = HashMap::new();
    for dirty_path in dirty {
        let tokens = parse_pointer(dirty_path)?;
        let op = if let Some(depth) = deepest_array_prefix(new_state, &tokens) {
            let path = pointer_from_tokens(&tokens[..depth]);
            let value = get_at(new_state, &tokens[..depth])
                .cloned()
                .ok_or_else(|| DynamicError::InvalidPath(dirty_path.clone()))?;
            Op::Set { path, value }
        } else {
            let path = pointer_from_tokens(&tokens);
            match get_at(new_state, &tokens) {
                Some(value) => Op::Set { path, value: value.clone() },
                None => Op::Delete { path },
            }
        };
        let path = match &op {
            Op::Set { path, .. } | Op::Delete { path } => path.clone(),
        };
        if let Some(pos) = order.iter().position(|p| p == &path) {
            order.remove(pos);
        }
        order.push(path.clone());
        ops.insert(path, op);
    }
    let ordered = order
        .into_iter()
        .filter_map(|path| ops.remove(&path))
        .collect();
    Ok(ordered)
}
