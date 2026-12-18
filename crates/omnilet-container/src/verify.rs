// D30: package authentication at the container entry.
//
// F1 — the signature is DETACHED: `manifest.sig` carries an Ed25519 signature over the
// EXACT bytes of `manifest.json`. Neither side re-serializes anything, so there is no
// canonicalization for two languages to disagree about.
// F2 — `ring` supplies both Ed25519 verification and SHA-256; it was already in the lock.
// F3 — the pinned key below is the repository's TEST-ONLY dev key. A release build must be
// given a production key from outside the repo (machine check: plan slice S5).
//
// Fail-closed throughout: a missing file, an unknown keyId, a bad signature, a hash or a
// size mismatch all refuse the package. Nothing here is best-effort.

use base64::Engine as _;
use ring::{digest, signature};
use serde::Deserialize;
use std::path::Path;

/// TEST-ONLY, and compiled into DEBUG builds only (D30 F3). See `packages/keys/README.md`.
/// A release build does not contain these bytes at all: it must be given a production key
/// file at build time, and the build FAILS without it — a machine gate, not a comment.
#[cfg(debug_assertions)]
const DEV_KEY_ID: &str = "dev-1";
#[cfg(debug_assertions)]
const DEV_PUBLIC_KEY: [u8; 32] = [
    169, 198, 81, 162, 211, 220, 172, 75, 192, 230, 184, 254, 201, 53, 3, 43, 161, 141, 64, 215,
    112, 218, 204, 164, 64, 170, 227, 53, 68, 254, 248, 40,
];

#[derive(Deserialize)]
struct ManifestSig {
    algorithm: String,
    #[serde(rename = "keyId")]
    key_id: String,
    value: String,
}

#[derive(Deserialize)]
struct Manifest {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    #[serde(rename = "appId", default)]
    app_id: Option<String>,
    #[serde(rename = "packageVersion")]
    package_version: String,
    files: Vec<FileEntry>,
}

#[derive(Deserialize)]
struct CapabilitySidecar {
    #[serde(default)]
    capabilities: Vec<String>,
}

/// Verified package identity and capability declaration (D37 card 1 + D29).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedPackage {
    pub app_id: String,
    pub version: String,
    pub capabilities: Vec<String>,
    /// Manifest file paths that passed signature/hash/size verification.
    pub files: Vec<String>,
}

pub fn valid_app_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    (1..=128).contains(&bytes.len())
        && bytes[0].is_ascii_alphanumeric()
        && bytes.iter().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

#[derive(Deserialize)]
struct FileEntry {
    path: String,
    hash: String,
    size: u64,
}

/// Which pinned public key verifies a keyId. D8-2's second (standby) slot is deliberately
/// unimplemented: an unknown id is a refusal, never a fallback to the dev key.
fn pinned_key(key_id: &str) -> Option<&'static [u8; 32]> {
    #[cfg(debug_assertions)]
    {
        if key_id == DEV_KEY_ID {
            return Some(&DEV_PUBLIC_KEY);
        }
    }
    #[cfg(not(debug_assertions))]
    {
        // Release: the key comes from outside the repo. `env!` is a compile-time gate —
        // an unset variable fails the build, so a release binary can never silently ship
        // with the dev key (or with no key at all). The file holds 32 raw bytes.
        const PROD_KEY_ID: &str = env!("OMNILET_RELEASE_KEY_ID");
        const PROD_PUBLIC_KEY: &[u8; 32] = include_bytes!(env!("OMNILET_RELEASE_PUBLIC_KEY_FILE"));
        if key_id == PROD_KEY_ID {
            return Some(PROD_PUBLIC_KEY);
        }
    }
    let _ = key_id;
    None
}

/// Stable named error class for package verification failures (Task 1.1).
pub fn classify_error(msg: &str) -> &'static str {
    if msg.contains("no manifest.json") {
        "PACKAGE_MISSING_MANIFEST"
    } else if msg.contains("no manifest.sig") {
        "PACKAGE_MISSING_SIGNATURE"
    } else if msg.contains("hash mismatch") || msg.contains("size mismatch") {
        "PACKAGE_TAMPERED"
    } else if msg.contains("signature")
        || msg.contains("keyId")
        || msg.contains("base64")
        || msg.contains("64 bytes")
        || msg.contains("algorithm")
        || msg.contains("manifest.sig")
    {
        "PACKAGE_BAD_SIGNATURE"
    } else if msg.contains("appId") {
        "PACKAGE_MISSING_APP_ID"
    } else if msg.contains("manifest.json") || msg.contains("schemaVersion") {
        "PACKAGE_INVALID_MANIFEST"
    } else {
        "PACKAGE_INVALID"
    }
}


/// Reject manifest paths that escape the package or traverse a symlink.
fn safe_package_path(dir: &Path, rel: &str) -> Result<std::path::PathBuf, String> {
    if rel.is_empty() || rel.starts_with('/') || rel.contains('\\') || rel.contains('\0') {
        return Err(format!("PACKAGE_UNSAFE_PATH: invalid package path {rel:?}"));
    }
    let mut current = dir.to_path_buf();
    for segment in rel.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(format!("PACKAGE_UNSAFE_PATH: invalid package path segment in {rel:?}"));
        }
        current.push(segment);
        let meta = std::fs::symlink_metadata(&current)
            .map_err(|_| format!("listed file missing: {rel}"))?;
        if meta.file_type().is_symlink() {
            return Err(format!("PACKAGE_UNSAFE_PATH: symlink component in {rel:?}"));
        }
    }
    Ok(current)
}

/// Verify a package with the pinned key selected by its own `manifest.sig`.
/// Errors carry the stable named class prefix (`PACKAGE_*`).
pub fn verify_package(dir: &Path) -> Result<VerifiedPackage, String> {
    let raw = || -> Result<VerifiedPackage, String> {
        let sig_bytes = std::fs::read(dir.join("manifest.sig"))
            .map_err(|_| "no manifest.sig (offline package must carry a detached signature; D30)".to_string())?;
        let sig: ManifestSig = serde_json::from_slice(&sig_bytes)
            .map_err(|e| format!("manifest.sig is not valid JSON: {e}"))?;
        if sig.algorithm != "ed25519" {
            return Err(format!("unsupported signature algorithm: {}", sig.algorithm));
        }
        let key = pinned_key(&sig.key_id)
            .ok_or_else(|| format!("unknown keyId: {} (no pinned public key)", sig.key_id))?;
        verify_with_key(dir, key)
    };
    raw().map_err(|msg| format!("{}: {msg}", classify_error(&msg)))
}

/// The verification itself, with the key supplied — so tests can sign with a throwaway
/// keypair and prove both the accept path and the wrong-key refusal.
pub fn verify_with_key(dir: &Path, public_key: &[u8; 32]) -> Result<VerifiedPackage, String> {
    let manifest_bytes = std::fs::read(dir.join("manifest.json"))
        .map_err(|_| "no manifest.json (offline package must carry one; fail-closed D8-1)".to_string())?;
    let sig: ManifestSig = serde_json::from_slice(
        &std::fs::read(dir.join("manifest.sig")).map_err(|_| "no manifest.sig".to_string())?,
    )
    .map_err(|e| format!("manifest.sig is not valid JSON: {e}"))?;

    let value = base64::engine::general_purpose::STANDARD
        .decode(sig.value.as_bytes())
        .map_err(|_| "manifest.sig value is not base64".to_string())?;
    if value.len() != 64 {
        return Err(format!("signature must be 64 bytes, got {}", value.len()));
    }
    signature::UnparsedPublicKey::new(&signature::ED25519, public_key)
        .verify(&manifest_bytes, &value)
        .map_err(|_| "signature does not verify against the pinned key (package refused)".to_string())?;

    let manifest: Manifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| format!("manifest.json is not a valid manifest: {e}"))?;
    if manifest.schema_version != 1 {
        return Err(format!("unsupported schemaVersion: {} (D8-1)", manifest.schema_version));
    }
    let app_id = manifest.app_id.as_deref().map(str::trim).unwrap_or("");
    if app_id.is_empty() || !valid_app_id(app_id) {
        return Err("appId is missing or invalid (manifest v1 requires a signed appId; D37 card 1)".to_string());
    }
    for f in &manifest.files {
        let file_path = safe_package_path(dir, &f.path)?;
        let bytes = std::fs::read(&file_path)
            .map_err(|_| format!("listed file missing: {}", f.path))?;
        if bytes.len() as u64 != f.size {
            return Err(format!("size mismatch for {} (tampered package)", f.path));
        }
        let actual = digest::digest(&digest::SHA256, &bytes);
        let expected = format!("sha256:{}", hex(actual.as_ref()));
        if expected != f.hash {
            return Err(format!("hash mismatch for {} (tampered package)", f.path));
        }
    }
    let capabilities = match std::fs::read(dir.join("omnilet.manifest.json")) {
        Ok(bytes) => {
            let side: CapabilitySidecar = serde_json::from_slice(&bytes)
                .map_err(|e| format!("omnilet.manifest.json is not a valid sidecar: {e}"))?;
            side.capabilities
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(format!("omnilet.manifest.json unreadable: {e}")),
    };
    let files = manifest.files.iter().map(|f| f.path.clone()).collect();
    Ok(VerifiedPackage { app_id: app_id.to_string(), version: manifest.package_version, capabilities, files })
}

/// Verify a detached signature file (<path>.sig) over exact bytes (D30 F1 shape).
pub fn verify_detached(bytes: &[u8], sig_path: &Path) -> Result<(), String> {
    let sig_bytes = std::fs::read(sig_path)
        .map_err(|_| format!("missing signature file: {}", sig_path.display()))?;
    let sig: ManifestSig = serde_json::from_slice(&sig_bytes)
        .map_err(|e| format!("signature file is not valid JSON: {e}"))?;
    if sig.algorithm != "ed25519" {
        return Err(format!("unsupported signature algorithm: {}", sig.algorithm));
    }
    let key = pinned_key(&sig.key_id)
        .ok_or_else(|| format!("unknown keyId: {} (no pinned public key)", sig.key_id))?;
    verify_detached_with_key(bytes, &sig, key)
}

fn verify_detached_with_key(bytes: &[u8], sig: &ManifestSig, public_key: &[u8; 32]) -> Result<(), String> {
    let value = base64::engine::general_purpose::STANDARD
        .decode(sig.value.as_bytes())
        .map_err(|_| "signature value is not base64".to_string())?;
    if value.len() != 64 {
        return Err(format!("signature must be 64 bytes, got {}", value.len()));
    }
    signature::UnparsedPublicKey::new(&signature::ED25519, public_key)
        .verify(bytes, &value)
        .map_err(|_| "signature does not verify against the pinned key (package refused)".to_string())
}

/// Read declared capability words from an unpacked dev directory (dev-only path).
pub fn read_capabilities(dir: &Path) -> Vec<String> {
    std::fs::read(dir.join("omnilet.manifest.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<CapabilitySidecar>(&bytes).ok())
        .map(|side| side.capabilities)
        .unwrap_or_default()
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::rand::SystemRandom;
    use signature::KeyPair as _;

    /// A package signed with a throwaway keypair: no key material is read from the repo,
    /// and the same helper proves the wrong-key refusal.
    fn signed_package(files: &[(&str, &[u8])]) -> (tempdir::TempDir, [u8; 32], Vec<u8>) {
        signed_package_with_identity(files, Some("dev.omnilet.test"))
    }

    fn signed_package_with_identity(
        files: &[(&str, &[u8])],
        app_id: Option<&str>,
    ) -> (tempdir::TempDir, [u8; 32], Vec<u8>) {
        let dir = tempdir::TempDir::new();
        let rng = SystemRandom::new();
        let pkcs8 = signature::Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
        let pair = signature::Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
        let mut public = [0u8; 32];
        public.copy_from_slice(pair.public_key().as_ref());

        let entries: Vec<String> = files
            .iter()
            .map(|(path, bytes)| {
                std::fs::write(dir.path().join(path), bytes).unwrap();
                let h = hex(digest::digest(&digest::SHA256, bytes).as_ref());
                format!("{{\"path\":\"{path}\",\"hash\":\"sha256:{h}\",\"size\":{}}}", bytes.len())
            })
            .collect();
        let id_field = app_id
            .map(|id| format!("\"appId\":\"{id}\","))
            .unwrap_or_default();
        let manifest = format!(
            "{{\"schemaVersion\":1,{id_field}\"minEngineVersion\":\"0.1.0\",\"packageVersion\":\"0.1.0\",\"files\":[{}]}}\n",
            entries.join(",")
        );
        std::fs::write(dir.path().join("manifest.json"), &manifest).unwrap();
        let sig = pair.sign(manifest.as_bytes());
        let sig_json = format!(
            "{{\"algorithm\":\"ed25519\",\"keyId\":\"test\",\"value\":\"{}\"}}\n",
            base64::engine::general_purpose::STANDARD.encode(sig.as_ref())
        );
        std::fs::write(dir.path().join("manifest.sig"), sig_json).unwrap();
        (dir, public, manifest.into_bytes())
    }

    /// Minimal temp dir so the tests need no new dependency.
    mod tempdir {
        use std::path::{Path, PathBuf};
        pub struct TempDir(PathBuf);
        impl TempDir {
            pub fn new() -> Self {
                let base = std::env::temp_dir();
                let n = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos();
                let p = base.join(format!("omnilet-verify-{n}"));
                std::fs::create_dir_all(&p).unwrap();
                TempDir(p)
            }
            pub fn path(&self) -> &Path {
                &self.0
            }
        }
        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    #[test]
    fn a_well_signed_package_verifies() {
        let (dir, key, _) = signed_package(&[("index.html", b"<b>hi</b>")]);
        assert!(verify_with_key(dir.path(), &key).is_ok());
    }

    #[test]
    fn a_tampered_file_is_refused() {
        let (dir, key, _) = signed_package(&[("index.html", b"<b>hi</b>")]);
        std::fs::write(dir.path().join("index.html"), b"<b>EVIL</b>").unwrap();
        let err = verify_with_key(dir.path(), &key).unwrap_err();
        assert!(err.contains("hash mismatch") || err.contains("size mismatch"), "{err}");
    }

    #[test]
    fn a_tampered_manifest_is_refused() {
        let (dir, key, manifest) = signed_package(&[("index.html", b"<b>hi</b>")]);
        let mut edited = manifest.clone();
        edited.push(b' ');
        std::fs::write(dir.path().join("manifest.json"), edited).unwrap();
        assert!(verify_with_key(dir.path(), &key).unwrap_err().contains("signature"));
    }

    #[test]
    fn the_wrong_key_is_refused() {
        let (dir, _key, _) = signed_package(&[("index.html", b"<b>hi</b>")]);
        let other = [7u8; 32];
        assert!(verify_with_key(dir.path(), &other).unwrap_err().contains("signature"));
    }

    #[test]
    fn a_missing_signature_is_refused() {
        let (dir, key, _) = signed_package(&[("index.html", b"<b>hi</b>")]);
        std::fs::remove_file(dir.path().join("manifest.sig")).unwrap();
        assert!(verify_with_key(dir.path(), &key).unwrap_err().contains("manifest.sig"));
    }

    #[test]
    fn an_unknown_key_id_is_refused_not_downgraded_to_the_dev_key() {
        let (dir, _key, _) = signed_package(&[("index.html", b"<b>hi</b>")]);
        let err = verify_package(dir.path()).unwrap_err();
        assert!(err.contains("unknown keyId"), "{err}");
    }

    #[test]
    fn named_error_classes_map_expected_reasons() {
        assert_eq!(classify_error("no manifest.json (offline package must carry one; fail-closed D8-1)"), "PACKAGE_MISSING_MANIFEST");
        assert_eq!(classify_error("no manifest.sig (offline package must carry a detached signature; D30)"), "PACKAGE_MISSING_SIGNATURE");
        assert_eq!(classify_error("hash mismatch for index.html (tampered package)"), "PACKAGE_TAMPERED");
        assert_eq!(classify_error("signature does not verify against the pinned key (package refused)"), "PACKAGE_BAD_SIGNATURE");
        assert_eq!(classify_error("appId is missing or invalid (manifest v1 requires a signed appId; D37 card 1)"), "PACKAGE_MISSING_APP_ID");
    }

    #[test]
    fn missing_or_invalid_app_id_is_refused() {
        for bad in [None, Some(""), Some("../evil"), Some("-bad")] {
            let (dir, key, _) = signed_package_with_identity(&[("index.html", b"<b>hi</b>")], bad);
            let err = verify_with_key(dir.path(), &key).unwrap_err();
            assert!(err.contains("appId"), "{err}");
        }
    }

    #[test]
    fn verified_package_carries_app_id_and_signed_declared_capabilities() {
        let sidecar = br#"{"omniletManifestVersion":1,"capabilities":["storage"],"builtBy":"test"}"#;
        let (dir, key, _) = signed_package(&[("index.html", b"<b>hi</b>"), ("omnilet.manifest.json", sidecar)]);
        let pkg = verify_with_key(dir.path(), &key).unwrap();
        assert_eq!(pkg.app_id, "dev.omnilet.test");
        assert_eq!(pkg.version, "0.1.0");
        assert_eq!(pkg.capabilities, vec!["storage".to_string()]);
    }

    #[test]
    fn the_four_byte_demo_placeholder_is_refused() {
        let (dir, key, _) = signed_package(&[("index.html", b"<b>hi</b>")]);
        std::fs::write(
            dir.path().join("manifest.sig"),
            "{\"algorithm\":\"ed25519\",\"keyId\":\"test\",\"value\":\"ZGVtbw==\"}",
        )
        .unwrap();
        assert!(verify_with_key(dir.path(), &key).unwrap_err().contains("64 bytes"));
    }
}
