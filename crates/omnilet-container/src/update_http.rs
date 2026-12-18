// D38 card 6: minimal HTTP update download into staging, then reuse the
// existing verify -> diff -> atomic switch pipeline unchanged.

use crate::update;
use serde::Deserialize;
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
const MAX_SIG_BYTES: u64 = 64 * 1024;
const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 64 * 1024 * 1024;
const DOWNLOAD_TIMEOUT_SECONDS: u64 = 15;

#[derive(Deserialize)]
struct ManifestDoc {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    #[serde(rename = "appId")]
    app_id: String,
    #[serde(rename = "packageVersion")]
    package_version: String,
    files: Vec<FileEntry>,
}

#[derive(Deserialize)]
struct FileEntry {
    path: String,
    hash: String,
    #[allow(dead_code)]
    size: u64,
}

fn fail(code: &str, detail: impl std::fmt::Display) -> String {
    format!("{code}: {detail}")
}

fn validate_base_url(base_url: &str) -> Result<String, String> {
    let trimmed = base_url.trim_end_matches('/');
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err(fail("UPDATE_DOWNLOAD_FAILED", "unsupported update URL scheme"));
    }
    if trimmed.contains('?') || trimmed.contains('#') || trimmed.contains(' ') {
        return Err(fail("UPDATE_DOWNLOAD_FAILED", "update URL must be a plain base URL"));
    }
    Ok(trimmed.to_string())
}

fn encode_segment(segment: &str) -> String {
    let mut out = String::new();
    for byte in segment.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn file_url(base: &str, path: &str) -> String {
    let encoded = path.split('/').map(encode_segment).collect::<Vec<_>>().join("/");
    format!("{base}/{encoded}")
}

fn build_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(DOWNLOAD_TIMEOUT_SECONDS)))
        .max_redirects(0)
        .build()
        .into()
}

fn fetch(agent: &ureq::Agent, url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let response = agent.get(url).call().map_err(|error| match error {
        ureq::Error::StatusCode(code) => {
            fail("UPDATE_DOWNLOAD_STATUS", format!("GET {url} returned HTTP {code}"))
        }
        ureq::Error::BodyExceedsLimit(limit) => {
            fail("UPDATE_DOWNLOAD_TOO_LARGE", format!("GET {url} exceeded {limit} bytes"))
        }
        other => fail("UPDATE_DOWNLOAD_FAILED", format!("GET {url}: {other}")),
    })?;
    let mut response = response;
    response
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()
        .map_err(|error| match error {
            ureq::Error::BodyExceedsLimit(limit) => {
                fail("UPDATE_DOWNLOAD_TOO_LARGE", format!("GET {url} exceeded {limit} bytes"))
            }
            other => fail("UPDATE_DOWNLOAD_FAILED", format!("GET {url}: {other}")),
        })
}

fn staging_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("omnilet-update-http-{}-{nanos}", std::process::id()))
}

fn write_file(root: &Path, rel: &str, bytes: &[u8]) -> Result<(), String> {
    let target = root.join(rel);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| fail("UPDATE_DOWNLOAD_FAILED", format!("create dir {rel}: {e}")))?;
    }
    let mut file =
        std::fs::File::create(&target).map_err(|e| fail("UPDATE_DOWNLOAD_FAILED", format!("create {rel}: {e}")))?;
    file.write_all(bytes)
        .map_err(|e| fail("UPDATE_DOWNLOAD_FAILED", format!("write {rel}: {e}")))
}

fn fetch_package(agent: &ureq::Agent, base: &str, staging: &Path) -> Result<(), String> {
    let manifest_bytes = fetch(agent, &format!("{base}/manifest.json"), MAX_MANIFEST_BYTES)?;
    let sig_bytes = fetch(agent, &format!("{base}/manifest.sig"), MAX_SIG_BYTES)?;
    let doc: ManifestDoc = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| fail("UPDATE_INVALID_MANIFEST", format!("manifest invalid: {e}")))?;
    if doc.schema_version != 1 {
        return Err(fail("UPDATE_INVALID_MANIFEST", "manifest schemaVersion must be 1"));
    }
    if doc.app_id.is_empty() || doc.package_version.is_empty() || doc.files.is_empty() {
        return Err(fail("UPDATE_INVALID_MANIFEST", "manifest is incomplete"));
    }
    let mut seen = HashSet::new();
    let mut total = 0u64;
    for entry in &doc.files {
        if !update::safe_rel_path(&entry.path) || entry.hash.is_empty() {
            return Err(fail("UPDATE_INVALID_MANIFEST", format!("unsafe or invalid path {}", entry.path)));
        }
        if entry.path == "manifest.json" || entry.path == "manifest.sig" {
            return Err(fail("UPDATE_INVALID_MANIFEST", format!("reserved path {}", entry.path)));
        }
        if !seen.insert(entry.path.as_str()) {
            return Err(fail("UPDATE_INVALID_MANIFEST", format!("duplicate path {}", entry.path)));
        }
        total = total.saturating_add(entry.size);
        if total > MAX_TOTAL_BYTES {
            return Err(fail("UPDATE_DOWNLOAD_TOO_LARGE", "package exceeds total download limit"));
        }
    }
    std::fs::create_dir_all(staging).map_err(|e| fail("UPDATE_DOWNLOAD_FAILED", e))?;
    write_file(staging, "manifest.json", &manifest_bytes)?;
    write_file(staging, "manifest.sig", &sig_bytes)?;
    for entry in &doc.files {
        let url = file_url(base, &entry.path);
        let bytes = fetch(agent, &url, MAX_FILE_BYTES.min(entry.size.saturating_add(1)))?;
        if bytes.len() as u64 != entry.size {
            return Err(fail(
                "UPDATE_TRUNCATED",
                format!("{} expected {} bytes, got {}", entry.path, entry.size, bytes.len()),
            ));
        }
        write_file(staging, &entry.path, &bytes)?;
    }
    Ok(())
}

/// Download a signed package over HTTP into private staging and apply it.
pub fn run_update_url(
    slot: &Path,
    base_url: &str,
    dry_run: bool,
    disable_list: Option<&Path>,
    fail_injection: Option<&str>,
) -> Result<String, String> {
    let base = validate_base_url(base_url)?;
    let agent = build_agent();
    let staging = staging_dir();
    let _ = std::fs::remove_dir_all(&staging);
    let result = fetch_package(&agent, &base, &staging)
        .and_then(|()| update::run_update(slot, &staging, dry_run, disable_list, fail_injection));
    let _ = std::fs::remove_dir_all(&staging);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use omnilet_container::state::ENV_LOCK;
    use crate::update::run_update;
    use crate::update::test_support::{TempDir, sign_package};
    use std::collections::HashMap;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    struct TinyServer {
        base: String,
        routes: Arc<Mutex<HashMap<String, Vec<u8>>>>,
        stop: Arc<AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl TinyServer {
        fn new(routes: HashMap<String, Vec<u8>>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            listener.set_nonblocking(true).unwrap();
            let routes = Arc::new(Mutex::new(routes));
            let stop = Arc::new(AtomicBool::new(false));
            let thread_routes = routes.clone();
            let thread_stop = stop.clone();
            let handle = std::thread::spawn(move || {
                while !thread_stop.load(Ordering::SeqCst) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let _ = serve(stream, &thread_routes);
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(5));
                        }
                        Err(_) => break,
                    }
                }
            });
            Self { base: format!("http://{addr}"), routes, stop, handle: Some(handle) }
        }
    }

    impl Drop for TinyServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            let _ = TcpStream::connect(self.base.trim_start_matches("http://"));
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    fn serve(mut stream: TcpStream, routes: &Arc<Mutex<HashMap<String, Vec<u8>>>>) -> std::io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        let mut buffer = [0u8; 4096];
        let mut request = Vec::new();
        loop {
            let n = stream.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..n]);
            if request.windows(4).any(|w| w == b"\r\n\r\n") {
                break;
            }
        }
        let text = String::from_utf8_lossy(&request);
        let path = text
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .unwrap_or("/");
        let map = routes.lock().unwrap();
        if let Some(body) = map.get(path) {
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(head.as_bytes())?;
            stream.write_all(body)?;
        } else {
            stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")?;
        }
        stream.flush()
    }

    fn serve_package_inner(server: &TinyServer, base_path: &str, dir: &Path, rel: &str) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().to_string();
            let rel_path = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
            if entry.path().is_dir() {
                serve_package_inner(server, base_path, &entry.path(), &rel_path);
                continue;
            }
            if name == "manifest.json" || name == "manifest.sig" {
                continue;
            }
            let mut routes = server.routes.lock().unwrap();
            routes.insert(format!("{base_path}/{rel_path}"), std::fs::read(entry.path()).unwrap());
        }
    }

    fn serve_package(server: &TinyServer, base_path: &str, dir: &Path) {
        {
            let mut routes = server.routes.lock().unwrap();
            for name in ["manifest.json", "manifest.sig"] {
                routes.insert(format!("{base_path}/{name}"), std::fs::read(dir.join(name)).unwrap());
            }
        }
        serve_package_inner(server, base_path, dir, "");
    }

    fn with_state_dir(root: &Path, f: impl FnOnce()) {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let old = std::env::var_os("OMNILET_STATE_DIR");
        unsafe { std::env::set_var("OMNILET_STATE_DIR", root) };
        f();
        match old {
            Some(v) => unsafe { std::env::set_var("OMNILET_STATE_DIR", v) },
            None => unsafe { std::env::remove_var("OMNILET_STATE_DIR") },
        }
    }

    #[test]
    fn downloads_and_applies_package_over_http() {
        let tmp = TempDir::new("http-ok");
        let state_root = tmp.0.join("state");
        let v1 = tmp.0.join("v1");
        let v2 = tmp.0.join("v2");
        std::fs::create_dir_all(&v1).unwrap();
        std::fs::create_dir_all(&v2).unwrap();
        sign_package(&v1, &[("index.html", b"<b>v1</b>")], "dev.http.app", "0.1.0");
        sign_package(&v2, &[("index.html", b"<b>v2</b>"), ("pages/a.js", b"a")], "dev.http.app", "0.1.1");
        let server = TinyServer::new(HashMap::new());
        serve_package(&server, "/pkg/0.1.0", &v1);
        serve_package(&server, "/pkg/0.1.1", &v2);
        with_state_dir(&state_root, || {
            let slot = tmp.0.join("slot");
            let out = run_update_url(&slot, &format!("{}/pkg/0.1.0/", server.base), false, None, None).unwrap();
            assert!(out.contains("\"status\": \"applied\""), "{out}");
            let dry = run_update_url(&slot, &format!("{}/pkg/0.1.1", server.base), true, None, None).unwrap();
            assert!(dry.contains("DRY_RUN_PLANNED"), "{dry}");
            assert_eq!(crate::update::load_state("dev.http.app").unwrap().current, "0.1.0");
            let out2 = run_update_url(&slot, &format!("{}/pkg/0.1.1", server.base), false, None, None).unwrap();
            assert!(out2.contains("\"to\": \"0.1.1\""), "{out2}");
            assert_eq!(crate::update::load_state("dev.http.app").unwrap().current, "0.1.1");
            assert_eq!(std::fs::read_to_string(slot.join("pages/a.js")).unwrap(), "a");
        });
    }

    #[test]
    fn missing_or_truncated_or_tampered_download_fails_closed() {
        let tmp = TempDir::new("http-fail");
        let state_root = tmp.0.join("state");
        let v1 = tmp.0.join("v1");
        let v2 = tmp.0.join("v2");
        std::fs::create_dir_all(&v1).unwrap();
        std::fs::create_dir_all(&v2).unwrap();
        sign_package(&v1, &[("index.html", b"v1")], "dev.http.fail", "0.1.0");
        sign_package(&v2, &[("index.html", b"v2-body")], "dev.http.fail", "0.1.1");
        let server = TinyServer::new(HashMap::new());
        serve_package(&server, "/pkg/0.1.0", &v1);
        // truncated route: keep manifest/sig, shorten index.html
        {
            let mut routes = server.routes.lock().unwrap();
            routes.insert("/pkg/trunc/manifest.json".into(), std::fs::read(v2.join("manifest.json")).unwrap());
            routes.insert("/pkg/trunc/manifest.sig".into(), std::fs::read(v2.join("manifest.sig")).unwrap());
            routes.insert("/pkg/trunc/index.html".into(), b"v2".to_vec());
            routes.insert("/pkg/tamper/manifest.json".into(), std::fs::read(v2.join("manifest.json")).unwrap());
            routes.insert("/pkg/tamper/manifest.sig".into(), std::fs::read(v2.join("manifest.sig")).unwrap());
            routes.insert("/pkg/tamper/index.html".into(), b"v2-BODY".to_vec());
            let mut bad_manifest = std::fs::read_to_string(v2.join("manifest.json")).unwrap();
            bad_manifest = bad_manifest.replace("index.html", "../escape");
            routes.insert("/pkg/traversal/manifest.json".into(), bad_manifest.into_bytes());
            routes.insert("/pkg/traversal/manifest.sig".into(), std::fs::read(v2.join("manifest.sig")).unwrap());
            routes.insert("/pkg/huge/manifest.json".into(), vec![b'x'; (MAX_MANIFEST_BYTES + 1) as usize]);
        }
        with_state_dir(&state_root, || {
            let slot = tmp.0.join("slot");
            run_update_url(&slot, &format!("{}/pkg/0.1.0", server.base), false, None, None).unwrap();
            let missing = run_update_url(&slot, &format!("{}/nope", server.base), false, None, None).unwrap_err();
            assert!(missing.contains("UPDATE_DOWNLOAD_STATUS"), "{missing}");
            let truncated = run_update_url(&slot, &format!("{}/pkg/trunc", server.base), false, None, None).unwrap_err();
            assert!(truncated.contains("UPDATE_TRUNCATED"), "{truncated}");
            let tampered = run_update_url(&slot, &format!("{}/pkg/tamper", server.base), false, None, None).unwrap_err();
            assert!(tampered.contains("UPDATE_BAD_HASH") || tampered.contains("UPDATE_BAD_SIGNATURE"), "{tampered}");
            let traversal = run_update_url(&slot, &format!("{}/pkg/traversal", server.base), false, None, None).unwrap_err();
            assert!(traversal.contains("UPDATE_INVALID_MANIFEST"), "{traversal}");
            let huge = run_update_url(&slot, &format!("{}/pkg/huge", server.base), false, None, None).unwrap_err();
            assert!(huge.contains("UPDATE_DOWNLOAD_TOO_LARGE"), "{huge}");
            let scheme = run_update_url(&slot, "ftp://127.0.0.1/x", false, None, None).unwrap_err();
            assert!(scheme.contains("UPDATE_DOWNLOAD_FAILED"), "{scheme}");
            assert_eq!(crate::update::load_state("dev.http.fail").unwrap().current, "0.1.0");
        });
    }

    #[test]
    fn local_directory_update_still_works_unchanged() {
        let tmp = TempDir::new("local-still");
        let v1 = tmp.0.join("v1");
        std::fs::create_dir_all(&v1).unwrap();
        sign_package(&v1, &[("index.html", b"v1")], "dev.local.app", "0.1.0");
        with_state_dir(&tmp.0.join("state"), || {
            let out = run_update(&tmp.0.join("slot"), &v1, false, None, None).unwrap();
            assert!(out.contains("\"status\": \"applied\""), "{out}");
        });
    }
}
