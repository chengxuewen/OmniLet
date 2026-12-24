use base64::Engine as _;
use omnilet_ios_glue::{
    omnilet_ios_attach_view, omnilet_ios_background, omnilet_ios_create, omnilet_ios_destroy,
    omnilet_ios_foreground, omnilet_ios_free_string, omnilet_ios_open, omnilet_ios_storage_get,
    omnilet_ios_storage_set,
};
use ring::signature::Ed25519KeyPair;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!("omnilet-ios-glue-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn dev_pair() -> Ed25519KeyPair {
    const PEM: &str = include_str!("../../../packages/keys/dev-1.private.pem");
    const PUB_B64: &str = include_str!("../../../packages/keys/dev-1.public.b64");
    let b64: String = PEM.lines().filter(|l| !l.starts_with("-----")).collect();
    let v1 = base64::engine::general_purpose::STANDARD.decode(b64.as_bytes()).unwrap();
    let pubkey = base64::engine::general_purpose::STANDARD
        .decode(PUB_B64.trim().as_bytes())
        .unwrap();
    let mut der = Vec::with_capacity(83);
    der.extend_from_slice(&[0x30, 0x51, 0x02, 0x01, 0x01]);
    der.extend_from_slice(&v1[5..]);
    der.extend_from_slice(&[0x81, 0x21, 0x00]);
    der.extend_from_slice(&pubkey[..32]);
    Ed25519KeyPair::from_pkcs8(&der).unwrap()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn write_package(dir: &Path, app_id: &str, app_js: &str, declare_storage: bool) {
    let html = b"<html><body>ok</body></html>";
    let app = app_js.as_bytes();
    let sidecar = if declare_storage {
        br#"{"omniletManifestVersion":1,"capabilities":["storage"],"builtBy":"test"}"#.as_slice()
    } else {
        br#"{"omniletManifestVersion":1,"capabilities":[],"builtBy":"test"}"#.as_slice()
    };
    std::fs::write(dir.join("index.html"), html).unwrap();
    std::fs::write(dir.join("app.js"), app).unwrap();
    std::fs::write(dir.join("omnilet.manifest.json"), sidecar).unwrap();
    let entries = format!(
        "{{\"path\":\"app.js\",\"hash\":\"sha256:{}\",\"size\":{}}},{{\"path\":\"index.html\",\"hash\":\"sha256:{}\",\"size\":{}}},{{\"path\":\"omnilet.manifest.json\",\"hash\":\"sha256:{}\",\"size\":{}}}",
        hex(ring::digest::digest(&ring::digest::SHA256, app).as_ref()),
        app.len(),
        hex(ring::digest::digest(&ring::digest::SHA256, html).as_ref()),
        html.len(),
        hex(ring::digest::digest(&ring::digest::SHA256, sidecar).as_ref()),
        sidecar.len()
    );
    let manifest = format!(
        "{{\"schemaVersion\":1,\"appId\":\"{app_id}\",\"minEngineVersion\":\"0.1.0\",\"packageVersion\":\"0.1.0\",\"files\":[{entries}]}}\n"
    );
    let pair = dev_pair();
    std::fs::write(dir.join("manifest.json"), &manifest).unwrap();
    let sig = pair.sign(manifest.as_bytes());
    let sig_json = format!(
        "{{\"algorithm\":\"ed25519\",\"keyId\":\"dev-1\",\"value\":\"{}\"}}\n",
        base64::engine::general_purpose::STANDARD.encode(sig.as_ref())
    );
    std::fs::write(dir.join("manifest.sig"), sig_json).unwrap();
}

#[derive(Default)]
struct Collected {
    events: Vec<(u32, String)>,
}

unsafe extern "C" fn on_event(user_data: *mut c_void, kind: u32, message: *const c_char) {
    if user_data.is_null() {
        return;
    }
    let collected = unsafe { &mut *(user_data as *mut Collected) };
    let msg = if message.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned()
    };
    collected.events.push((kind, msg));
}

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}

#[test]
fn test_ready_reports_jsc_engine_and_lifecycle_events() {
    let data_dir = temp_dir("data");
    let pkg = temp_dir("pkg");
    write_package(&pkg, "dev.ios.glue", "1 + 1;", true);
    let dir_c = cstr(data_dir.to_str().unwrap());
    let mut collected = Box::new(Collected::default());
    let cb_ptr: *mut Collected = &mut *collected;
    let handle = omnilet_ios_create(dir_c.as_ptr(), Some(on_event), cb_ptr as *mut c_void);
    assert!(!handle.is_null());
    assert_eq!(
        omnilet_ios_attach_view(handle, std::ptr::dangling_mut::<c_void>()),
        0
    );
    let pkg_c = cstr(pkg.to_str().unwrap());
    assert_eq!(omnilet_ios_open(handle, pkg_c.as_ptr()), 0);
    let ready = collected
        .events
        .iter()
        .find(|(kind, _)| *kind == 1)
        .expect("READY event missing");
    #[cfg(feature = "jsc")]
    let expected_engine = "\"engine\":\"jsc\"";
    #[cfg(not(feature = "jsc"))]
    let expected_engine = "\"engine\":\"v8\"";
    assert!(ready.1.contains(expected_engine), "{}", ready.1);
    assert_eq!(omnilet_ios_foreground(handle), 0);
    assert_eq!(omnilet_ios_background(handle), 0);
    assert_eq!(omnilet_ios_destroy(handle), 0);
    assert!(collected.events.iter().any(|(k, _)| *k == 2));
    assert!(collected.events.iter().any(|(k, _)| *k == 3));
    assert!(collected.events.iter().any(|(k, _)| *k == 4));
    let _ = std::fs::remove_dir_all(data_dir);
    let _ = std::fs::remove_dir_all(pkg);
}

#[test]
fn test_storage_round_trip_and_permission_fail_closed() {
    let data_dir = temp_dir("storage-data");
    let pkg = temp_dir("storage-pkg");
    write_package(&pkg, "dev.ios.storage", "1 + 1;", true);
    let dir_c = cstr(data_dir.to_str().unwrap());
    let handle = omnilet_ios_create(dir_c.as_ptr(), None, std::ptr::null_mut());
    assert!(!handle.is_null());
    assert_eq!(
        omnilet_ios_attach_view(handle, std::ptr::dangling_mut::<c_void>()),
        0
    );
    let pkg_c = cstr(pkg.to_str().unwrap());
    assert_eq!(omnilet_ios_open(handle, pkg_c.as_ptr()), 0);
    let key = cstr("k");
    let value = cstr("v");
    assert_eq!(omnilet_ios_storage_set(handle, key.as_ptr(), value.as_ptr()), 0);
    let got = omnilet_ios_storage_get(handle, key.as_ptr());
    assert!(!got.is_null());
    let got_text = unsafe { CStr::from_ptr(got) }.to_str().unwrap().to_owned();
    assert_eq!(got_text, "v");
    omnilet_ios_free_string(got);
    assert_eq!(omnilet_ios_destroy(handle), 0);

    let deny_pkg = temp_dir("storage-deny");
    write_package(&deny_pkg, "dev.ios.denied", "1 + 1;", false);
    let handle2 = omnilet_ios_create(dir_c.as_ptr(), None, std::ptr::null_mut());
    assert!(!handle2.is_null());
    assert_eq!(
        omnilet_ios_attach_view(handle2, std::ptr::dangling_mut::<c_void>()),
        0
    );
    let deny_c = cstr(deny_pkg.to_str().unwrap());
    assert_eq!(omnilet_ios_open(handle2, deny_c.as_ptr()), 0);
    assert_ne!(omnilet_ios_storage_set(handle2, key.as_ptr(), value.as_ptr()), 0);
    assert!(omnilet_ios_storage_get(handle2, key.as_ptr()).is_null());
    assert_eq!(omnilet_ios_destroy(handle2), 0);
    let _ = std::fs::remove_dir_all(data_dir);
    let _ = std::fs::remove_dir_all(pkg);
    let _ = std::fs::remove_dir_all(deny_pkg);
}
