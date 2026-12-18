//! Mobile JS-engine storage bridge backed by the shared permission lane and
//! per-app storage root (Task 4.5). The same lane serves the Android WebView
//! `OmniLetBridge` storage methods through JNI, so capability declarations and
//! audit/grant files are not bypassed.

use omnilet_container::permission::{NonInteractiveHost, PermissionGate};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct MobileStorage {
    gate: Mutex<PermissionGate>,
    store_path: PathBuf,
}

impl MobileStorage {
    pub fn new(app_id: &str, capabilities: Vec<String>, state_root: &Path) -> Result<Self, String> {
        if !omnilet_container::verify::valid_app_id(app_id) {
            return Err("SANDBOX_STORAGE_DENIED: invalid appId".into());
        }
        let app_dir = omnilet_container::state::app_state_dir_in(state_root, app_id);
        let store_path = app_dir.join("storage").join("store.json");
        let gate = PermissionGate::new(
            app_id,
            capabilities,
            app_dir,
            Box::new(NonInteractiveHost { forced: None }),
        );
        Ok(Self { gate: Mutex::new(gate), store_path })
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, String> {
        validate_key(key)?;
        self.authorize("omnilet.storage.get")?;
        let map = load_map(&self.store_path);
        Ok(match map.get(key) {
            Some(Value::String(value)) => Some(value.clone()),
            _ => None,
        })
    }

    pub fn set(&self, key: &str, value: &str) -> Result<(), String> {
        validate_key(key)?;
        self.authorize("omnilet.storage.set")?;
        let mut map = load_map(&self.store_path);
        map.insert(key.to_string(), Value::String(value.to_string()));
        write_map(&self.store_path, &map)
    }

    fn authorize(&self, method: &str) -> Result<(), String> {
        let mut gate = self
            .gate
            .lock()
            .map_err(|_| "CAPABILITY_DENIED: permission state poisoned".to_string())?;
        gate.authorize(method)
    }
}

fn validate_key(key: &str) -> Result<(), String> {
    if key.is_empty() || key.contains('\0') {
        return Err("invalid storage key".into());
    }
    Ok(())
}

fn load_map(path: &Path) -> serde_json::Map<String, Value> {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default()
}

fn write_map(path: &Path, map: &serde_json::Map<String, Value>) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_string(map).map_err(|err| err.to_string())?;
    fs::write(&tmp, body).map_err(|err| err.to_string())?;
    fs::rename(&tmp, path).map_err(|err| err.to_string())
}
