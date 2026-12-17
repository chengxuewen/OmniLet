// P3 permission lane (D29, D37 cards 1-3): the single bridge dispatch gate.
// Grants are sticky per (appId, capability word); declarations come only from
// the verified signed package; low-sensitivity words grant silently and audit;
// higher sensitivity asks the host callback (no built-in dialog).

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sensitivity {
    Low,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionRequest {
    pub app_id: String,
    pub capability: String,
    pub sensitivity: Sensitivity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionDecision {
    Allow,
    Deny,
}

impl PermissionDecision {
    fn as_str(self) -> &'static str {
        match self {
            PermissionDecision::Allow => "allow",
            PermissionDecision::Deny => "deny",
        }
    }
}

/// Host decision callback ABI (D37 card 3). The engine calls this once per app
/// per capability; the host decides how (if at all) to ask the user.
pub trait PermissionHost: Send {
    fn decide(&mut self, req: &PermissionRequest) -> PermissionDecision;
}

/// Default host: no UI; low-sensitivity words are granted silently, everything
/// else is denied unless a debug/test host override is supplied.
pub struct NonInteractiveHost {
    pub forced: Option<PermissionDecision>,
}

impl PermissionHost for NonInteractiveHost {
    fn decide(&mut self, req: &PermissionRequest) -> PermissionDecision {
        if let Some(d) = self.forced {
            return d;
        }
        match req.sensitivity {
            Sensitivity::Low => PermissionDecision::Allow,
            Sensitivity::High => PermissionDecision::Deny,
        }
    }
}

/// MVP sensitivity map: the only registered word (`storage`) is low; every
/// other word is high/unknown and must go through the host callback.
pub fn sensitivity_for(capability: &str) -> Sensitivity {
    if capability == "storage" {
        Sensitivity::Low
    } else {
        Sensitivity::High
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Grants(BTreeMap<String, String>);

pub struct PermissionGate {
    app_id: String,
    declared: HashSet<String>,
    state_dir: PathBuf,
    host: Box<dyn PermissionHost>,
}

impl PermissionGate {
    pub fn new(
        app_id: impl Into<String>,
        declared: Vec<String>,
        state_dir: PathBuf,
        host: Box<dyn PermissionHost>,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            declared: declared.into_iter().collect(),
            state_dir,
            host,
        }
    }

    pub fn authorize(&mut self, method: &str) -> Result<(), String> {
        let capability = method.split('.').nth(1).unwrap_or("");
        if capability.is_empty() {
            self.audit(capability, "deny", "malformed-method", method);
            return Err("CAPABILITY_DENIED: malformed bridge method".to_string());
        }
        if !self.declared.contains(capability) {
            self.audit(capability, "deny", "undeclared", method);
            return Err(format!(
                "CAPABILITY_DENIED: capability {capability} is not declared by the signed package"
            ));
        }
        let mut grants = self.load_grants();
        if let Some(existing) = grants.0.get(capability) {
            let allowed = existing == "allow";
            self.audit(capability, existing, "grant", method);
            return if allowed {
                Ok(())
            } else {
                Err(format!("CAPABILITY_DENIED: {capability} was denied or revoked"))
            };
        }
        let sensitivity = sensitivity_for(capability);
        let decision = if sensitivity == Sensitivity::Low {
            PermissionDecision::Allow
        } else {
            self.host.decide(&PermissionRequest {
                app_id: self.app_id.clone(),
                capability: capability.to_string(),
                sensitivity,
            })
        };
        let layer = if sensitivity == Sensitivity::Low {
            "silent-low"
        } else {
            "host-callback"
        };
        grants.0.insert(capability.to_string(), decision.as_str().to_string());
        self.save_grants(&grants)?;
        self.audit(capability, decision.as_str(), layer, method);
        match decision {
            PermissionDecision::Allow => Ok(()),
            PermissionDecision::Deny => Err(format!("CAPABILITY_DENIED: {capability} not granted")),
        }
    }

    /// Explicit user revocation: sticky deny until the user re-grants.
    #[cfg(test)]
    pub fn revoke(&mut self, capability: &str) -> Result<(), String> {
        let mut grants = self.load_grants();
        grants.0.insert(capability.to_string(), "deny".to_string());
        self.save_grants(&grants)?;
        self.audit(capability, "deny", "revoked", "-");
        Ok(())
    }

    fn grants_path(&self) -> PathBuf {
        self.state_dir.join("grants.json")
    }

    fn audit_path(&self) -> PathBuf {
        self.state_dir.join("audit.jsonl")
    }

    fn load_grants(&self) -> Grants {
        std::fs::read_to_string(self.grants_path())
            .ok()
            .and_then(|s| serde_json::from_str::<Grants>(&s).ok())
            .unwrap_or_default()
    }

    fn save_grants(&self, grants: &Grants) -> Result<(), String> {
        std::fs::create_dir_all(&self.state_dir).map_err(|e| e.to_string())?;
        let path = self.grants_path();
        let tmp = path.with_extension("json.tmp");
        let body = serde_json::to_string_pretty(grants).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, format!("{body}\n")).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }

    fn audit(&self, capability: &str, decision: &str, layer: &str, method: &str) {
        let _ = std::fs::create_dir_all(&self.state_dir);
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let line = serde_json::json!({
            "ts": ts,
            "app": self.app_id,
            "capability": capability,
            "decision": decision,
            "layer": layer,
            "method": method,
        });
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(self.audit_path()) {
            let _ = writeln!(f, "{line}");
        }
    }
}

/// Test helper: state directory inside a caller-owned temp tree.
#[cfg(test)]
pub fn state_dir_in(root: &std::path::Path, app_id: &str) -> PathBuf {
    crate::state::app_state_dir_in(root, app_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(tag: &str) -> Self {
            let p = std::env::temp_dir().join(format!(
                "omnilet-perm-{tag}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            std::fs::create_dir_all(&p).unwrap();
            TempDir(p)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    struct ScriptedHost {
        decision: PermissionDecision,
        calls: std::sync::Arc<std::sync::Mutex<Vec<PermissionRequest>>>,
    }
    impl PermissionHost for ScriptedHost {
        fn decide(&mut self, req: &PermissionRequest) -> PermissionDecision {
            self.calls.lock().unwrap().push(req.clone());
            self.decision
        }
    }

    fn gate(tmp: &TempDir, app_id: &str, declared: &[&str], host: Box<dyn PermissionHost>) -> PermissionGate {
        PermissionGate::new(
            app_id,
            declared.iter().map(|s| s.to_string()).collect(),
            state_dir_in(tmp.path(), app_id),
            host,
        )
    }

    #[test]
    fn declared_low_sensitivity_grants_silently_and_audits() {
        let tmp = TempDir::new("silent");
        let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut g = gate(&tmp, "dev.omnilet.a", &["storage"], Box::new(ScriptedHost { decision: PermissionDecision::Deny, calls: calls.clone() }));
        assert!(g.authorize("omnilet.storage.set").is_ok());
        assert!(calls.lock().unwrap().is_empty(), "low sensitivity must not call host");
        let grants = std::fs::read_to_string(state_dir_in(tmp.path(), "dev.omnilet.a").join("grants.json")).unwrap();
        assert!(grants.contains("\"storage\": \"allow\""), "{grants}");
        let audit = std::fs::read_to_string(state_dir_in(tmp.path(), "dev.omnilet.a").join("audit.jsonl")).unwrap();
        let v: serde_json::Value = serde_json::from_str(audit.lines().next().unwrap()).unwrap();
        assert_eq!(v["app"], "dev.omnilet.a");
        assert_eq!(v["capability"], "storage");
        assert_eq!(v["decision"], "allow");
        assert_eq!(v["layer"], "silent-low");
        assert_eq!(v["method"], "omnilet.storage.set");
    }

    #[test]
    fn undeclared_capability_is_denied_fail_closed() {
        let tmp = TempDir::new("undeclared");
        let mut g = gate(&tmp, "dev.omnilet.a", &[], Box::new(NonInteractiveHost { forced: Some(PermissionDecision::Allow) }));
        let err = g.authorize("omnilet.storage.set").unwrap_err();
        assert!(err.contains("CAPABILITY_DENIED"), "{err}");
        let audit = std::fs::read_to_string(state_dir_in(tmp.path(), "dev.omnilet.a").join("audit.jsonl")).unwrap();
        assert!(audit.contains("\"layer\":\"undeclared\""), "{audit}");
    }

    #[test]
    fn high_sensitivity_calls_host_callback_and_persists_decision() {
        let tmp = TempDir::new("high");
        let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut g = gate(&tmp, "dev.omnilet.a", &["camera"], Box::new(ScriptedHost { decision: PermissionDecision::Deny, calls: calls.clone() }));
        assert!(g.authorize("omnilet.camera.open").is_err());
        let recorded = calls.lock().unwrap().clone();
        assert_eq!(recorded.len(), 1);
        assert_eq!(recorded[0].capability, "camera");
        assert_eq!(recorded[0].sensitivity, Sensitivity::High);
        // host is not called again on the sticky deny; decision persists across gate instances
        let mut g2 = gate(&tmp, "dev.omnilet.a", &["camera"], Box::new(ScriptedHost { decision: PermissionDecision::Allow, calls: calls.clone() }));
        assert!(g2.authorize("omnilet.camera.open").is_err());
        assert_eq!(calls.lock().unwrap().len(), 1);
    }

    #[test]
    fn default_non_interactive_host_denies_high_and_allows_low() {
        let tmp = TempDir::new("default");
        let mut g = gate(&tmp, "dev.omnilet.a", &["camera", "storage"], Box::new(NonInteractiveHost { forced: None }));
        assert!(g.authorize("omnilet.storage.get").is_ok());
        assert!(g.authorize("omnilet.camera.open").is_err());
    }

    #[test]
    fn grants_are_sticky_across_versions_and_revocation_persists() {
        let tmp = TempDir::new("sticky");
        let mut g = gate(&tmp, "dev.omnilet.a", &["storage"], Box::new(NonInteractiveHost { forced: None }));
        assert!(g.authorize("omnilet.storage.set").is_ok());
        // revoke writes a sticky deny; a new gate instance keeps it
        g.revoke("storage").unwrap();
        let mut g2 = gate(&tmp, "dev.omnilet.a", &["storage"], Box::new(NonInteractiveHost { forced: Some(PermissionDecision::Allow) }));
        assert!(g2.authorize("omnilet.storage.set").is_err());
        let audit = std::fs::read_to_string(state_dir_in(tmp.path(), "dev.omnilet.a").join("audit.jsonl")).unwrap();
        assert!(audit.contains("\"layer\":\"revoked\""), "{audit}");
    }

    #[test]
    fn different_app_ids_do_not_share_grants() {
        let tmp = TempDir::new("isolation");
        let mut a = gate(&tmp, "dev.omnilet.a", &["camera"], Box::new(NonInteractiveHost { forced: Some(PermissionDecision::Allow) }));
        assert!(a.authorize("omnilet.camera.open").is_ok());
        let mut b = gate(&tmp, "dev.omnilet.b", &["camera"], Box::new(NonInteractiveHost { forced: Some(PermissionDecision::Deny) }));
        assert!(b.authorize("omnilet.camera.open").is_err());
    }
}
