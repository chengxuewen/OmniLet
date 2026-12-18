// P2 update slice (D8-5, D37 cards 4-5): directory-level diff apply, atomic
// switch, sticky state file, JSON status, JSONL events, dry-run, version-disable list.

use omnilet_container::{state, verify};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppState {
    #[serde(rename = "schemaVersion")]
    pub schema_version: u32,
    pub current: String,
    pub previous: Option<String>,
    #[serde(default)]
    pub attempts: u32,
    #[serde(rename = "lastFailure", default)]
    pub last_failure: Option<String>,
}

impl AppState {
    pub fn fresh(current: String, previous: Option<String>) -> Self {
        Self { schema_version: 1, current, previous, attempts: 0, last_failure: None }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct ManifestDoc {
    #[serde(rename = "appId")]
    app_id: String,
    #[serde(rename = "packageVersion")]
    package_version: String,
    files: Vec<FileEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct FileEntry {
    path: String,
    hash: String,
    #[allow(dead_code)]
    size: u64,
}

fn fail(code: &str, detail: impl std::fmt::Display) -> String {
    format!("{code}: {detail}")
}

fn valid_version(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

pub(crate) fn safe_rel_path(path: &str) -> bool {
    !path.is_empty() && !path.starts_with('/') && !path.split('/').any(|s| s == ".." || s.is_empty())
}

fn read_manifest(dir: &Path) -> Result<ManifestDoc, String> {
    let bytes = std::fs::read(dir.join("manifest.json"))
        .map_err(|_| fail("UPDATE_INVALID_MANIFEST", "manifest.json missing"))?;
    let doc: ManifestDoc = serde_json::from_slice(&bytes)
        .map_err(|e| fail("UPDATE_INVALID_MANIFEST", format!("manifest.json invalid: {e}")))?;
    if !valid_version(&doc.package_version) {
        return Err(fail("UPDATE_INVALID_VERSION", format!("bad packageVersion {}", doc.package_version)));
    }
    for f in &doc.files {
        if !safe_rel_path(&f.path) {
            return Err(fail("UPDATE_INVALID_MANIFEST", format!("unsafe path {}", f.path)));
        }
    }
    Ok(doc)
}

fn map_verify_err(e: String) -> String {
    if e.contains("listed file missing") {
        fail("UPDATE_TRUNCATED", e)
    } else if e.contains("hash mismatch") || e.contains("size mismatch") {
        fail("UPDATE_BAD_HASH", e)
    } else {
        fail("UPDATE_BAD_SIGNATURE", e)
    }
}

pub fn state_path(app_id: &str) -> PathBuf {
    state::app_state_dir(app_id).join("state.json")
}

pub fn versions_dir(app_id: &str) -> PathBuf {
    state::app_state_dir(app_id).join("versions")
}

pub fn events_path(app_id: &str) -> PathBuf {
    state::app_state_dir(app_id).join("events.jsonl")
}

pub fn load_state(app_id: &str) -> Option<AppState> {
    let raw = std::fs::read_to_string(state_path(app_id)).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_state(app_id: &str, st: &AppState) -> Result<(), String> {
    let path = state_path(app_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| fail("UPDATE_STATE_WRITE", e))?;
    }
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_string_pretty(st).map_err(|e| fail("UPDATE_STATE_WRITE", e))?;
    std::fs::write(&tmp, format!("{body}\n")).map_err(|e| fail("UPDATE_STATE_WRITE", e))?;
    std::fs::rename(&tmp, &path).map_err(|e| fail("UPDATE_STATE_WRITE", e))
}

pub fn append_event(app_id: &str, event: &str, detail: serde_json::Value) {
    let path = events_path(app_id);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let line = serde_json::json!({"ts": ts, "app": app_id, "event": event, "detail": detail});
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

pub fn read_app_id(dir: &Path) -> Result<String, String> {
    let doc = read_manifest(dir)?;
    Ok(doc.app_id)
}

/// Server-signed version-disable list (D8-5): `<file>.sig` detached over exact bytes.
pub fn check_disabled(app_id: &str, version: &str, list_path: &Path) -> Result<(), String> {
    #[derive(Deserialize)]
    struct Entry {
        #[serde(rename = "appId")]
        app_id: String,
        version: String,
    }
    #[derive(Deserialize)]
    struct List {
        #[serde(rename = "schemaVersion")]
        schema_version: u32,
        #[serde(default)]
        disabled: Vec<Entry>,
    }
    let bytes = std::fs::read(list_path)
        .map_err(|e| fail("UPDATE_BAD_SIGNATURE", format!("disable list unreadable: {e}")))?;
    let sig_path = PathBuf::from(format!("{}.sig", list_path.display()));
    verify::verify_detached(&bytes, &sig_path)
        .map_err(|e| fail("UPDATE_BAD_SIGNATURE", format!("disable list signature: {e}")))?;
    let list: List = serde_json::from_slice(&bytes)
        .map_err(|e| fail("UPDATE_INVALID_MANIFEST", format!("disable list invalid: {e}")))?;
    if list.schema_version != 1 {
        return Err(fail("UPDATE_INVALID_MANIFEST", "disable list schemaVersion must be 1"));
    }
    if list.disabled.iter().any(|e| e.app_id == app_id && e.version == version) {
        return Err(fail("VERSION_DISABLED", format!("{app_id} {version} is disabled by the signed list")));
    }
    Ok(())
}

fn atomic_symlink(slot: &Path, target: &Path) -> Result<(), String> {
    if let Some(parent) = slot.parent() {
        std::fs::create_dir_all(parent).map_err(|e| fail("UPDATE_SWITCH_FAILED", e))?;
    }
    let tmp = slot.with_file_name(format!(
        ".{}.tmp-{}",
        slot.file_name().and_then(|n| n.to_str()).unwrap_or("slot"),
        std::process::id()
    ));
    let _ = std::fs::remove_file(&tmp);
    std::os::unix::fs::symlink(target, &tmp)
        .map_err(|e| fail("UPDATE_SWITCH_FAILED", format!("symlink staging: {e}")))?;
    std::fs::rename(&tmp, slot).map_err(|e| fail("UPDATE_SWITCH_FAILED", format!("atomic switch: {e}")))
}

fn resolve_slot_dir(slot: &Path) -> PathBuf {
    match std::fs::read_link(slot) {
        Ok(target) if target.is_relative() => slot.parent().unwrap_or(slot).join(target),
        Ok(target) => target,
        Err(_) => slot.to_path_buf(),
    }
}

fn file_map(doc: &ManifestDoc) -> BTreeMap<&str, &str> {
    doc.files.iter().map(|f| (f.path.as_str(), f.hash.as_str())).collect()
}

/// Dry-run / apply one update. Returns a JSON report on success, or a named error.
pub fn run_update(
    slot: &Path,
    candidate: &Path,
    dry_run: bool,
    disable_list: Option<&Path>,
    fail_injection: Option<&str>,
) -> Result<String, String> {
    let cand_meta = verify::verify_package(candidate).map_err(map_verify_err)?;
    if !valid_version(&cand_meta.version) {
        return Err(fail("UPDATE_INVALID_VERSION", &cand_meta.version));
    }
    let cand_doc = read_manifest(candidate)?;
    let app_id = cand_meta.app_id.clone();

    let slot_has_manifest = slot.join("manifest.json").exists();
    let old_meta = if slot_has_manifest {
        let meta = verify::verify_package(slot).map_err(map_verify_err)?;
        if meta.app_id != app_id {
            return Err(fail(
                "UPDATE_APP_ID_MISMATCH",
                format!("slot appId {} != candidate appId {app_id}", meta.app_id),
            ));
        }
        Some(meta)
    } else {
        None
    };
    if let Some(old) = &old_meta
        && old.version == cand_meta.version
    {
        return Err(fail("UPDATE_SAME_VERSION", format!("version {} already installed", cand_meta.version)));
    }
    if let Some(list) = disable_list {
        check_disabled(&app_id, &cand_meta.version, list)?;
        if let Some(old) = &old_meta {
            check_disabled(&app_id, &old.version, list)?;
        }
    }

    let old_doc = if slot_has_manifest { Some(read_manifest(slot)?) } else { None };
    let old_map = old_doc.as_ref().map(file_map).unwrap_or_default();
    let cand_map = file_map(&cand_doc);
    let mut added = Vec::new();
    let mut changed = Vec::new();
    let mut unchanged = Vec::new();
    for (path, hash) in &cand_map {
        match old_map.get(path) {
            None => added.push((*path).to_string()),
            Some(old_hash) if old_hash != hash => changed.push((*path).to_string()),
            Some(_) => unchanged.push((*path).to_string()),
        }
    }
    let removed: Vec<String> = old_map.keys().filter(|p| !cand_map.contains_key(*p)).map(|p| (*p).to_string()).collect();
    let from_version = old_meta.as_ref().map(|m| m.version.clone());

    if dry_run {
        let report = serde_json::json!({
            "status": "dry-run",
            "code": "DRY_RUN_PLANNED",
            "action": "apply",
            "appId": app_id,
            "from": from_version,
            "to": cand_meta.version,
            "added": added,
            "changed": changed,
            "removed": removed,
            "unchanged": unchanged.len(),
        });
        return Ok(serde_json::to_string_pretty(&report).unwrap_or_default());
    }
    if fail_injection == Some("storage-full") {
        return Err(fail("UPDATE_STORAGE_FULL", "injected storage-full failure; current version untouched"));
    }

    let app_dir = state::app_state_dir(&app_id);
    std::fs::create_dir_all(versions_dir(&app_id)).map_err(|e| fail("UPDATE_STORAGE_FULL", e))?;

    // Migrate a real directory slot into the managed versions tree first.
    let old_dir: Option<PathBuf> = if let Some(old) = &old_meta {
        if std::fs::symlink_metadata(slot).map(|m| m.is_dir()).unwrap_or(false) {
            let dest = versions_dir(&app_id).join(&old.version);
            if dest.exists() {
                return Err(fail("UPDATE_VERSION_EXISTS", dest.display()));
            }
            std::fs::rename(slot, &dest).map_err(|e| fail("UPDATE_SWITCH_FAILED", e))?;
            atomic_symlink(slot, &dest)?;
            Some(dest)
        } else {
            Some(resolve_slot_dir(slot))
        }
    } else {
        None
    };

    let staging = app_dir.join(format!("staging-{}-{}", std::process::id(), unix_nanos()));
    std::fs::create_dir_all(&staging).map_err(|e| fail("UPDATE_STORAGE_FULL", e))?;
    let apply_result: Result<(), String> = (|| {
        for f in &cand_doc.files {
            let dest_path = staging.join(&f.path);
            if let Some(parent) = dest_path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| fail("UPDATE_STORAGE_FULL", e))?;
            }
            let reuse = old_map.get(f.path.as_str()).is_some_and(|h| *h == f.hash);
            let src = if reuse {
                old_dir.as_ref().map(|d| d.join(&f.path)).filter(|p| p.is_file())
            } else {
                None
            }
            .unwrap_or_else(|| candidate.join(&f.path));
            std::fs::copy(&src, &dest_path)
                .map_err(|e| fail("UPDATE_TRUNCATED", format!("copy {}: {e}", f.path)))?;
        }
        for meta in ["manifest.json", "manifest.sig"] {
            std::fs::copy(candidate.join(meta), staging.join(meta))
                .map_err(|e| fail("UPDATE_TRUNCATED", format!("copy {meta}: {e}")))?;
        }
        // Staging must verify as a complete package before it can become current.
        verify::verify_package(&staging)
            .map_err(|e| fail("UPDATE_BAD_HASH", format!("staging verification: {e}")))?;
        Ok(())
    })();
    if let Err(e) = apply_result {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(e);
    }

    let dest = versions_dir(&app_id).join(&cand_meta.version);
    if dest.exists() {
        // Server rollback / re-release to a retained version (D38 card 5): reuse the
        // verified directory only when its manifest bytes match the verified candidate.
        let existing_meta = match verify::verify_package(&dest).map_err(map_verify_err) {
            Ok(meta) => meta,
            Err(e) => {
                let _ = std::fs::remove_dir_all(&staging);
                return Err(e);
            }
        };
        let same_manifest = existing_meta.app_id == app_id
            && existing_meta.version == cand_meta.version
            && std::fs::read(dest.join("manifest.json")).ok()
                == std::fs::read(candidate.join("manifest.json")).ok();
        let _ = std::fs::remove_dir_all(&staging);
        if !same_manifest {
            return Err(fail("UPDATE_VERSION_EXISTS", dest.display()));
        }
        let st = AppState::fresh(cand_meta.version.clone(), from_version.clone());
        atomic_symlink(slot, &dest)?;
        save_state(&app_id, &st)?;
        append_event(
            &app_id,
            "applied",
            serde_json::json!({"from": from_version, "to": cand_meta.version, "added": added, "changed": changed, "removed": removed, "reused": true}),
        );
        let report = serde_json::json!({
            "status": "applied",
            "appId": app_id,
            "from": from_version,
            "to": cand_meta.version,
            "added": added,
            "changed": changed,
            "removed": removed,
            "slot": slot.display().to_string(),
            "reused": true,
        });
        return Ok(serde_json::to_string_pretty(&report).unwrap_or_default());
    }
    std::fs::rename(&staging, &dest).map_err(|e| fail("UPDATE_SWITCH_FAILED", e))?;

    if fail_injection == Some("switch") {
        let _ = std::fs::remove_dir_all(&dest);
        return Err(fail("UPDATE_SWITCH_FAILED", "injected switch interruption; current version untouched"));
    }

    let st = AppState::fresh(cand_meta.version.clone(), from_version.clone());
    atomic_symlink(slot, &dest)?;
    save_state(&app_id, &st)?;

    // N=1 retention: keep current + previous only.
    if let Ok(versions) = versions_dir(&app_id).read_dir() {
        for entry in versions.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let keep_current = name == cand_meta.version;
            let keep_previous = from_version.as_deref() == Some(name.as_str());
            if !keep_current && !keep_previous {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }
    append_event(
        &app_id,
        "applied",
        serde_json::json!({"from": from_version, "to": cand_meta.version, "added": added, "changed": changed, "removed": removed}),
    );
    let report = serde_json::json!({
        "status": "applied",
        "appId": app_id,
        "from": from_version,
        "to": cand_meta.version,
        "added": added,
        "changed": changed,
        "removed": removed,
        "slot": slot.display().to_string(),
    });
    Ok(serde_json::to_string_pretty(&report).unwrap_or_default())
}

fn unix_nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

/// Status query (D37 card 5): JSON from the per-app state file.
pub fn status_json(slot: &Path) -> Result<String, String> {
    let app_id = read_app_id(slot)?;
    let st = load_state(&app_id);
    let report = match st {
        Some(st) => serde_json::json!({
            "appId": app_id,
            "schemaVersion": st.schema_version,
            "current": st.current,
            "previous": st.previous,
            "attempts": st.attempts,
            "lastFailure": st.last_failure,
        }),
        None => serde_json::json!({
            "appId": app_id,
            "schemaVersion": 1,
            "current": null,
            "previous": null,
            "attempts": 0,
            "lastFailure": null,
        }),
    };
    Ok(serde_json::to_string_pretty(&report).unwrap_or_default())
}

/// Roll back the slot symlink to a previous version (supervisor 3-strike path).
pub fn rollback_to_previous(slot: &Path, app_id: &str, failed_version: &str) -> Result<String, String> {
    let Some(mut st) = load_state(app_id) else {
        return Err(fail("UPDATE_ROLLED_BACK", "no state to roll back"));
    };
    let Some(prev) = st.previous.clone() else {
        return Err(fail("UPDATE_ROLLED_BACK", "no previous version to roll back to"));
    };
    let target = versions_dir(app_id).join(&prev);
    if !target.is_dir() {
        return Err(fail("UPDATE_ROLLED_BACK", format!("previous version dir missing: {prev}")));
    }
    atomic_symlink(slot, &target)?;
    st.current = prev.clone();
    st.previous = None;
    st.attempts = 0;
    st.last_failure = Some(format!("rolled back from {failed_version} after 3 pre-ready failures"));
    save_state(app_id, &st)?;
    append_event(app_id, "rolled-back", serde_json::json!({"from": failed_version, "to": prev}));
    Ok(prev)
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::*;
    use base64::Engine as _;
    use ring::signature::{self, KeyPair as _};

    pub struct TempDir(pub PathBuf);
    impl TempDir {
        pub fn new(tag: &str) -> Self {
            let p = std::env::temp_dir().join(format!(
                "omnilet-update-{tag}-{}-{}",
                std::process::id(),
                unix_nanos()
            ));
            std::fs::create_dir_all(&p).unwrap();
            TempDir(p)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    pub fn hex(bytes: &[u8]) -> String {
        let mut s = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }

    pub fn dev_pair() -> signature::Ed25519KeyPair {
        const PEM: &str = include_str!("../../../packages/keys/dev-1.private.pem");
        const PUB_B64: &str = include_str!("../../../packages/keys/dev-1.public.b64");
        let b64: String = PEM.lines().filter(|l| !l.starts_with("-----")).collect();
        let v1 = base64::engine::general_purpose::STANDARD.decode(b64.as_bytes()).unwrap();
        // ring requires PKCS#8 v2 (with the public key); upgrade the v1 PEM in memory.
        let pubkey = base64::engine::general_purpose::STANDARD.decode(PUB_B64.trim().as_bytes()).unwrap();
        let mut der = Vec::with_capacity(83);
        der.extend_from_slice(&[0x30, 0x51, 0x02, 0x01, 0x01]);
        der.extend_from_slice(&v1[5..]);
        der.extend_from_slice(&[0x81, 0x21, 0x00]);
        der.extend_from_slice(&pubkey[..32]);
        signature::Ed25519KeyPair::from_pkcs8(&der).unwrap()
    }

    pub fn sign_detached(bytes: &[u8], sig_path: &Path) {
        let pair = dev_pair();
        let sig = pair.sign(bytes);
        let json = format!(
            "{{\"algorithm\":\"ed25519\",\"keyId\":\"dev-1\",\"value\":\"{}\"}}\n",
            base64::engine::general_purpose::STANDARD.encode(sig.as_ref())
        );
        std::fs::write(sig_path, json).unwrap();
    }

    /// Sign a package dir with the repo TEST-ONLY dev key so container verification accepts it.
    pub fn sign_package(dir: &Path, files: &[(&str, &[u8])], app_id: &str, version: &str) -> [u8; 32] {
        let pair = dev_pair();
        let mut public = [0u8; 32];
        public.copy_from_slice(pair.public_key().as_ref());
        let entries: Vec<String> = files
            .iter()
            .map(|(path, bytes)| {
                let abs = dir.join(path);
                if let Some(parent) = abs.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(&abs, bytes).unwrap();
                let h = hex(ring::digest::digest(&ring::digest::SHA256, bytes).as_ref());
                format!("{{\"path\":\"{path}\",\"hash\":\"sha256:{h}\",\"size\":{}}}", bytes.len())
            })
            .collect();
        let manifest = format!(
            "{{\"schemaVersion\":1,\"appId\":\"{app_id}\",\"minEngineVersion\":\"0.1.0\",\"packageVersion\":\"{version}\",\"files\":[{}]}}\n",
            entries.join(",")
        );
        std::fs::write(dir.join("manifest.json"), &manifest).unwrap();
        let sig = pair.sign(manifest.as_bytes());
        let sig_json = format!(
            "{{\"algorithm\":\"ed25519\",\"keyId\":\"dev-1\",\"value\":\"{}\"}}\n",
            base64::engine::general_purpose::STANDARD.encode(sig.as_ref())
        );
        std::fs::write(dir.join("manifest.sig"), sig_json).unwrap();
        public
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::*;
    use super::*;

    fn with_state_dir(root: &Path, f: impl FnOnce()) {
        let _guard = omnilet_container::state::ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let old = std::env::var_os("OMNILET_STATE_DIR");
        unsafe { std::env::set_var("OMNILET_STATE_DIR", root) };
        f();
        match old {
            Some(v) => unsafe { std::env::set_var("OMNILET_STATE_DIR", v) },
            None => unsafe { std::env::remove_var("OMNILET_STATE_DIR") },
        }
    }

    #[test]
    fn dry_run_reports_plan_and_mutates_nothing() {
        let tmp = TempDir::new("dry");
        let state_root = tmp.0.join("state");
        let v1 = tmp.0.join("v1");
        let v2 = tmp.0.join("v2");
        std::fs::create_dir_all(&v1).unwrap();
        std::fs::create_dir_all(&v2).unwrap();
        let _k1 = sign_package(&v1, &[("index.html", b"<b>v1</b>"), ("old.txt", b"old")], "dev.app", "0.1.0");
        let _k2 = sign_package(&v2, &[("index.html", b"<b>v2</b>"), ("new.txt", b"new")], "dev.app", "0.1.1");
        with_state_dir(&state_root, || {
            // install v1 into a real slot (managed via --update), then dry-run v2
            let slot = tmp.0.join("slot");
            let out = run_update(&slot, &v1, false, None, None).unwrap();
            assert!(out.contains("\"status\": \"applied\""), "{out}");
            let before_state = std::fs::read_to_string(state_path("dev.app")).unwrap();
            let plan = run_update(&slot, &v2, true, None, None).unwrap();
            assert!(plan.contains("\"code\": \"DRY_RUN_PLANNED\""), "{plan}");
            assert!(plan.contains("index.html"));
            assert!(plan.contains("new.txt"));
            assert!(plan.contains("old.txt"));
            let after_state = std::fs::read_to_string(state_path("dev.app")).unwrap();
            assert_eq!(before_state, after_state, "dry-run must not mutate state");
            assert!(!versions_dir("dev.app").join("0.1.1").exists());
        });
    }

    #[test]
    fn rollback_to_retained_version_reuses_verified_dir() {
        let tmp = TempDir::new("reuse");
        let state_root = tmp.0.join("state");
        let v1 = tmp.0.join("v1");
        let v2 = tmp.0.join("v2");
        std::fs::create_dir_all(&v1).unwrap();
        std::fs::create_dir_all(&v2).unwrap();
        sign_package(&v1, &[("index.html", b"<b>v1</b>")], "dev.reuse.app", "0.1.0");
        sign_package(&v2, &[("index.html", b"<b>v2</b>")], "dev.reuse.app", "0.1.1");
        with_state_dir(&state_root, || {
            let slot = tmp.0.join("slot");
            run_update(&slot, &v1, false, None, None).unwrap();
            run_update(&slot, &v2, false, None, None).unwrap();
            let back = run_update(&slot, &v1, false, None, None).unwrap();
            assert!(back.contains("\"reused\": true"), "{back}");
            let st = load_state("dev.reuse.app").unwrap();
            assert_eq!(st.current, "0.1.0");
            assert_eq!(st.previous.as_deref(), Some("0.1.1"));
            assert_eq!(std::fs::read_to_string(slot.join("index.html")).unwrap(), "<b>v1</b>");
        });
    }

    #[test]
    fn app_id_mismatch_is_refused() {
        let tmp = TempDir::new("mismatch");
        let state_root = tmp.0.join("state");
        let v1 = tmp.0.join("v1");
        let v2 = tmp.0.join("v2");
        std::fs::create_dir_all(&v1).unwrap();
        std::fs::create_dir_all(&v2).unwrap();
        sign_package(&v1, &[("index.html", b"v1")], "dev.app.a", "0.1.0");
        sign_package(&v2, &[("index.html", b"v2")], "dev.app.b", "0.1.1");
        with_state_dir(&state_root, || {
            let slot = tmp.0.join("slot");
            run_update(&slot, &v1, false, None, None).unwrap();
            let err = run_update(&slot, &v2, false, None, None).unwrap_err();
            assert!(err.contains("UPDATE_APP_ID_MISMATCH"), "{err}");
            let st = load_state("dev.app.a").unwrap();
            assert_eq!(st.current, "0.1.0");
        });
    }

    #[test]
    fn storage_full_and_switch_failures_leave_current_version_untouched() {
        let tmp = TempDir::new("faults");
        let state_root = tmp.0.join("state");
        let v1 = tmp.0.join("v1");
        let v2 = tmp.0.join("v2");
        std::fs::create_dir_all(&v1).unwrap();
        std::fs::create_dir_all(&v2).unwrap();
        sign_package(&v1, &[("index.html", b"v1")], "dev.app", "0.1.0");
        sign_package(&v2, &[("index.html", b"v2")], "dev.app", "0.1.1");
        with_state_dir(&state_root, || {
            let slot = tmp.0.join("slot");
            run_update(&slot, &v1, false, None, None).unwrap();
            for (inj, code) in [("storage-full", "UPDATE_STORAGE_FULL"), ("switch", "UPDATE_SWITCH_FAILED")] {
                let err = run_update(&slot, &v2, false, None, Some(inj)).unwrap_err();
                assert!(err.contains(code), "{err}");
                let st = load_state("dev.app").unwrap();
                assert_eq!(st.current, "0.1.0");
                let live = verify::verify_package(&slot).unwrap();
                assert_eq!(live.version, "0.1.0");
            }
        });
    }

    #[test]
    fn atomic_update_switches_current_and_keeps_previous_for_rollback() {
        let tmp = TempDir::new("switch");
        let state_root = tmp.0.join("state");
        let v1 = tmp.0.join("v1");
        let v2 = tmp.0.join("v2");
        std::fs::create_dir_all(&v1).unwrap();
        std::fs::create_dir_all(&v2).unwrap();
        sign_package(&v1, &[("index.html", b"v1")], "dev.app", "0.1.0");
        sign_package(&v2, &[("index.html", b"v2")], "dev.app", "0.1.1");
        with_state_dir(&state_root, || {
            let slot = tmp.0.join("slot");
            run_update(&slot, &v1, false, None, None).unwrap();
            run_update(&slot, &v2, false, None, None).unwrap();
            let st = load_state("dev.app").unwrap();
            assert_eq!(st.current, "0.1.1");
            assert_eq!(st.previous.as_deref(), Some("0.1.0"));
            assert_eq!(verify::verify_package(&slot).unwrap().version, "0.1.1");
            let status = status_json(&slot).unwrap();
            assert!(status.contains("\"current\": \"0.1.1\""), "{status}");
            let events = std::fs::read_to_string(events_path("dev.app")).unwrap();
            assert!(events.contains("\"event\":\"applied\""), "{events}");
            // rollback path returns the previous version
            let back = rollback_to_previous(&slot, "dev.app", "0.1.1").unwrap();
            assert_eq!(back, "0.1.0");
            assert_eq!(verify::verify_package(&slot).unwrap().version, "0.1.0");
        });
    }

    #[test]
    fn signed_disable_list_refuses_only_listed_versions() {
        let tmp = TempDir::new("disable");
        let list = tmp.0.join("disable-list.json");
        let body = r#"{"schemaVersion":1,"disabled":[{"appId":"dev.app","version":"1.0.1"}]}"#;
        std::fs::write(&list, body).unwrap();
        let sig_path = PathBuf::from(format!("{}.sig", list.display()));
        sign_detached(body.as_bytes(), &sig_path);
        assert!(check_disabled("dev.app", "1.0.0", &list).is_ok());
        let err = check_disabled("dev.app", "1.0.1", &list).unwrap_err();
        assert!(err.contains("VERSION_DISABLED"), "{err}");
        // a tampered list fails the detached signature check
        std::fs::write(&list, body.replace("1.0.1", "1.0.0")).unwrap();
        let err = check_disabled("dev.app", "1.0.0", &list).unwrap_err();
        assert!(err.contains("UPDATE_BAD_SIGNATURE"), "{err}");
    }

    #[test]
    fn state_roundtrip_and_events_are_stable() {
        let tmp = TempDir::new("state");
        let state_root = tmp.0.join("state");
        with_state_dir(&state_root, || {
            let st = AppState { schema_version: 1, current: "1.0.0".into(), previous: None, attempts: 2, last_failure: Some("x".into()) };
            save_state("dev.app", &st).unwrap();
            assert_eq!(load_state("dev.app").unwrap(), st);
            append_event("dev.app", "test", serde_json::json!({"k": 1}));
            let line = std::fs::read_to_string(events_path("dev.app")).unwrap();
            let v: serde_json::Value = serde_json::from_str(line.trim()).unwrap();
            assert_eq!(v["event"], "test");
        });
    }
}
