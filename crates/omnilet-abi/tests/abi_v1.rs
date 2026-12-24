use base64::Engine as _;
use omnilet_abi::{
    OmAbiConfig, OM_EVENT_BACKGROUND, OM_EVENT_DESTROYED, OM_EVENT_ERROR, OM_EVENT_FOREGROUND,
    OM_EVENT_READY, OM_ERR_INVALID_ARG, OM_ERR_INVALID_STATE, OM_ERR_VERIFY, OM_OK,
    om_abi_version, om_container_attach_view, om_container_background, om_container_create,
    om_container_destroy, om_container_detach_view, om_container_foreground, om_container_open,
    om_container_post_event, om_container_set_event_callback,
};
use ring::signature::Ed25519KeyPair;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!("omnilet-abi-{tag}-{}-{n}", std::process::id()));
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

fn sign_manifest(dir: &Path, manifest: &str) {
    let pair = dev_pair();
    std::fs::write(dir.join("manifest.json"), manifest).unwrap();
    let sig = pair.sign(manifest.as_bytes());
    let sig_json = format!(
        "{{\"algorithm\":\"ed25519\",\"keyId\":\"dev-1\",\"value\":\"{}\"}}\n",
        base64::engine::general_purpose::STANDARD.encode(sig.as_ref())
    );
    std::fs::write(dir.join("manifest.sig"), sig_json).unwrap();
}

fn write_signed_package(dir: &Path, app_id: &str, version: &str) {
    let files: &[(&str, &[u8])] = &[("index.html", b"<b>ok</b>")];
    let mut entries = Vec::new();
    for (name, bytes) in files {
        std::fs::write(dir.join(name), bytes).unwrap();
        let digest = ring::digest::digest(&ring::digest::SHA256, bytes);
        entries.push(format!(
            "{{\"path\":\"{name}\",\"hash\":\"sha256:{}\",\"size\":{}}}",
            hex(digest.as_ref()),
            bytes.len()
        ));
    }
    let manifest = format!(
        "{{\"schemaVersion\":1,\"appId\":\"{app_id}\",\"minEngineVersion\":\"0.1.0\",\"packageVersion\":\"{version}\",\"files\":[{}]}}\n",
        entries.join(",")
    );
    sign_manifest(dir, &manifest);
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

fn create(data_dir: &Path) -> (*mut omnilet_abi::OmContainer, CString) {
    let dir_c = cstr(data_dir.to_str().unwrap());
    let cfg = OmAbiConfig {
        struct_size: std::mem::size_of::<OmAbiConfig>() as u32,
        data_dir: dir_c.as_ptr(),
    };
    let mut ptr: *mut omnilet_abi::OmContainer = std::ptr::null_mut();
    assert_eq!(om_container_create(&cfg, &mut ptr), OM_OK);
    (ptr, dir_c)
}

#[test]
fn abi_version_and_invalid_args_fail_closed() {
    assert_eq!(om_abi_version(), 1);
    let mut out: *mut omnilet_abi::OmContainer = std::ptr::null_mut();
    assert_eq!(om_container_create(std::ptr::null(), &mut out), OM_ERR_INVALID_ARG);
    assert!(out.is_null());
    let dir = temp_dir("args");
    let dir_c = cstr(dir.to_str().unwrap());
    let wrong_size = OmAbiConfig { struct_size: 4, data_dir: dir_c.as_ptr() };
    assert_eq!(om_container_create(&wrong_size, &mut out), OM_ERR_INVALID_ARG);
    let empty = cstr("");
    let empty_cfg = OmAbiConfig {
        struct_size: std::mem::size_of::<OmAbiConfig>() as u32,
        data_dir: empty.as_ptr(),
    };
    assert_eq!(om_container_create(&empty_cfg, &mut out), OM_ERR_INVALID_ARG);
    let missing = cstr("/definitely/not/here/omnilet-abi");
    let missing_cfg = OmAbiConfig {
        struct_size: std::mem::size_of::<OmAbiConfig>() as u32,
        data_dir: missing.as_ptr(),
    };
    assert_eq!(om_container_create(&missing_cfg, &mut out), OM_ERR_INVALID_ARG);
    assert_eq!(om_container_destroy(std::ptr::null_mut()), OM_ERR_INVALID_ARG);
    assert_eq!(om_container_attach_view(std::ptr::null_mut(), std::ptr::dangling_mut::<c_void>()), OM_ERR_INVALID_ARG);
    assert_eq!(om_container_detach_view(std::ptr::null_mut()), OM_ERR_INVALID_ARG);
    assert_eq!(om_container_open(std::ptr::null_mut(), dir_c.as_ptr()), OM_ERR_INVALID_ARG);
    assert_eq!(om_container_foreground(std::ptr::null_mut()), OM_ERR_INVALID_ARG);
    assert_eq!(om_container_background(std::ptr::null_mut()), OM_ERR_INVALID_ARG);
    assert_eq!(
        om_container_set_event_callback(std::ptr::null_mut(), None, std::ptr::null_mut()),
        OM_ERR_INVALID_ARG
    );
    assert_eq!(om_container_post_event(std::ptr::null_mut(), dir_c.as_ptr()), OM_ERR_INVALID_ARG);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn open_invalid_package_reports_error_and_valid_package_ready_lifecycle() {
    let data_dir = temp_dir("data");
    let bad_pkg = temp_dir("bad-pkg");
    let good_pkg = temp_dir("good-pkg");
    write_signed_package(&good_pkg, "dev.abi.app", "0.1.0");
    let (ptr, _dir_c) = create(&data_dir);
    assert_eq!(om_container_attach_view(ptr, std::ptr::null_mut()), OM_ERR_INVALID_ARG);
    let mut collected = Box::new(Collected::default());
    let cb_ptr: *mut Collected = &mut *collected;
    assert_eq!(
        om_container_set_event_callback(
            ptr,
            Some(on_event),
            cb_ptr as *mut c_void,
        ),
        OM_OK
    );
    assert_eq!(om_container_open(ptr, cstr(good_pkg.to_str().unwrap()).as_ptr()), OM_ERR_INVALID_STATE);
    assert_eq!(om_container_attach_view(ptr, std::ptr::dangling_mut::<c_void>()), OM_OK);
    assert_eq!(om_container_attach_view(ptr, std::ptr::dangling_mut::<u8>() as *mut c_void), OM_ERR_INVALID_STATE);

    let bad_c = cstr(bad_pkg.to_str().unwrap());
    assert_eq!(om_container_open(ptr, bad_c.as_ptr()), OM_ERR_VERIFY);
    assert!(collected.events.iter().any(|(k, _)| *k == OM_EVENT_ERROR));

    collected.events.clear();
    let good_c = cstr(good_pkg.to_str().unwrap());
    assert_eq!(om_container_open(ptr, good_c.as_ptr()), OM_OK);
    let ready = collected
        .events
        .iter()
        .find(|(k, _)| *k == OM_EVENT_READY)
        .expect("READY event");
    let value: serde_json::Value = serde_json::from_str(&ready.1).unwrap();
    assert_eq!(value["entry"], "index.html");
    assert_eq!(value["appId"], "dev.abi.app");
    assert_eq!(value["version"], "0.1.0");
    assert_eq!(value["packageRoot"], std::fs::canonicalize(&good_pkg).unwrap().to_string_lossy().as_ref());

    let ok_up = cstr("{\"viewSeq\":1,\"kind\":\"tap\",\"target\":\"btn\"}");
    assert_eq!(om_container_post_event(ptr, ok_up.as_ptr()), OM_OK);
    let bad_json = cstr("{not json");
    assert_eq!(om_container_post_event(ptr, bad_json.as_ptr()), OM_ERR_INVALID_ARG);
    let bad_kind = cstr("{\"viewSeq\":1,\"kind\":\"hover\",\"target\":\"btn\"}");
    assert_eq!(om_container_post_event(ptr, bad_kind.as_ptr()), OM_ERR_INVALID_ARG);

    collected.events.clear();
    assert_eq!(om_container_foreground(ptr), OM_OK);
    assert_eq!(om_container_background(ptr), OM_OK);
    let kinds: Vec<u32> = collected.events.iter().map(|(k, _)| *k).collect();
    assert_eq!(kinds, vec![OM_EVENT_FOREGROUND, OM_EVENT_BACKGROUND]);

    assert_eq!(om_container_detach_view(ptr), OM_OK);
    assert_eq!(om_container_open(ptr, good_c.as_ptr()), OM_ERR_INVALID_STATE);
    assert_eq!(om_container_destroy(ptr), OM_OK);
    assert_eq!(collected.events.last().map(|(k, _)| *k), Some(OM_EVENT_DESTROYED));
    let _ = std::fs::remove_dir_all(data_dir);
    let _ = std::fs::remove_dir_all(bad_pkg);
    let _ = std::fs::remove_dir_all(good_pkg);
}

#[test]
fn open_executes_verified_app_js_in_compile_time_engine() {
    let data_dir = temp_dir("engine-data");
    let pkg = temp_dir("engine-pkg");
    let html = b"<b>ok</b>";
    let app_js = b"(function(){ return 'engine-' + 'ok'; })();";
    for (name, bytes) in [("index.html", html.as_slice()), ("app.js", app_js.as_slice())] {
        std::fs::write(pkg.join(name), bytes).unwrap();
    }
    let entries = format!(
        "{{\"path\":\"app.js\",\"hash\":\"sha256:{}\",\"size\":{}}},{{\"path\":\"index.html\",\"hash\":\"sha256:{}\",\"size\":{}}}",
        hex(ring::digest::digest(&ring::digest::SHA256, app_js).as_ref()),
        app_js.len(),
        hex(ring::digest::digest(&ring::digest::SHA256, html).as_ref()),
        html.len()
    );
    let manifest = format!(
        "{{\"schemaVersion\":1,\"appId\":\"dev.abi.engine\",\"minEngineVersion\":\"0.1.0\",\"packageVersion\":\"0.1.0\",\"files\":[{entries}]}}\n"
    );
    sign_manifest(&pkg, &manifest);

    let (ptr, _dir_c) = create(&data_dir);
    let mut collected = Box::new(Collected::default());
    assert_eq!(
        om_container_set_event_callback(ptr, Some(on_event), &mut *collected as *mut Collected as *mut c_void),
        OM_OK
    );
    assert_eq!(om_container_attach_view(ptr, std::ptr::dangling_mut::<c_void>()), OM_OK);
    let pkg_c = cstr(pkg.to_str().unwrap());
    assert_eq!(om_container_open(ptr, pkg_c.as_ptr()), OM_OK);
    let ready = collected.events.iter().find(|(k, _)| *k == OM_EVENT_READY).expect("READY");
    let value: serde_json::Value = serde_json::from_str(&ready.1).unwrap();
    #[cfg(feature = "v8")]
    let expected_engine = "v8";
    #[cfg(all(not(feature = "v8"), feature = "jsc"))]
    let expected_engine = "jsc";
    #[cfg(all(not(feature = "v8"), not(feature = "jsc")))]
    let expected_engine = "rquickjs";
    assert_eq!(value["engine"], expected_engine);
    assert_eq!(value["engineResult"], "engine-ok");
    assert_eq!(om_container_destroy(ptr), OM_OK);
    let _ = std::fs::remove_dir_all(data_dir);
    let _ = std::fs::remove_dir_all(pkg);
}

#[test]
fn open_ignores_unlisted_app_js_and_reports_script_failure() {
    let data_dir = temp_dir("engine-unsafe-data");
    let pkg = temp_dir("engine-unlisted");
    write_signed_package(&pkg, "dev.abi.unlisted", "0.1.0");
    std::fs::write(pkg.join("app.js"), "throw new Error('must not run')").unwrap();
    let (ptr, _dir_c) = create(&data_dir);
    let mut collected = Box::new(Collected::default());
    assert_eq!(
        om_container_set_event_callback(ptr, Some(on_event), &mut *collected as *mut Collected as *mut c_void),
        OM_OK
    );
    assert_eq!(om_container_attach_view(ptr, std::ptr::dangling_mut::<c_void>()), OM_OK);
    let pkg_c = cstr(pkg.to_str().unwrap());
    assert_eq!(om_container_open(ptr, pkg_c.as_ptr()), OM_OK);
    let ready = collected.events.iter().find(|(k, _)| *k == OM_EVENT_READY).expect("READY");
    let value: serde_json::Value = serde_json::from_str(&ready.1).unwrap();
    assert!(value.get("engineResult").is_none());
    assert_eq!(om_container_destroy(ptr), OM_OK);

    let broken = temp_dir("engine-broken");
    let html = b"<b>ok</b>";
    let app_js = b"throw new Error('boom');";
    std::fs::write(broken.join("index.html"), html).unwrap();
    std::fs::write(broken.join("app.js"), app_js).unwrap();
    let manifest = format!(
        "{{\"schemaVersion\":1,\"appId\":\"dev.abi.broken\",\"minEngineVersion\":\"0.1.0\",\"packageVersion\":\"0.1.0\",\"files\":[{{\"path\":\"app.js\",\"hash\":\"sha256:{}\",\"size\":{}}},{{\"path\":\"index.html\",\"hash\":\"sha256:{}\",\"size\":{}}}]}}\n",
        hex(ring::digest::digest(&ring::digest::SHA256, app_js).as_ref()),
        app_js.len(),
        hex(ring::digest::digest(&ring::digest::SHA256, html).as_ref()),
        html.len()
    );
    sign_manifest(&broken, &manifest);
    let (ptr2, _dir_c2) = create(&data_dir);
    let mut collected2 = Box::new(Collected::default());
    assert_eq!(
        om_container_set_event_callback(ptr2, Some(on_event), &mut *collected2 as *mut Collected as *mut c_void),
        OM_OK
    );
    assert_eq!(om_container_attach_view(ptr2, std::ptr::dangling_mut::<c_void>()), OM_OK);
    let broken_c = cstr(broken.to_str().unwrap());
    assert_eq!(om_container_open(ptr2, broken_c.as_ptr()), omnilet_abi::OM_ERR_INTERNAL);
    assert!(collected2.events.iter().any(|(k, msg)| *k == OM_EVENT_ERROR && msg.contains("ENGINE_EVAL_FAILED")));
    assert_eq!(om_container_destroy(ptr2), OM_OK);
    let _ = std::fs::remove_dir_all(data_dir);
    let _ = std::fs::remove_dir_all(pkg);
    let _ = std::fs::remove_dir_all(broken);
}

#[test]
fn path_traversal_and_symlink_package_data_are_rejected() {
    let data_dir = temp_dir("unsafe-data");
    let traversal = temp_dir("traversal");
    let payload = b"escape";
    sign_manifest(
        &traversal,
        &format!(
            "{{\"schemaVersion\":1,\"appId\":\"dev.abi.traversal\",\"minEngineVersion\":\"0.1.0\",\"packageVersion\":\"0.1.0\",\"files\":[{{\"path\":\"../escape.txt\",\"hash\":\"sha256:{}\",\"size\":{}}}]}}\n",
            hex(ring::digest::digest(&ring::digest::SHA256, payload).as_ref()),
            payload.len()
        ),
    );
    let (ptr, _dir_c) = create(&data_dir);
    assert_eq!(om_container_attach_view(ptr, std::ptr::dangling_mut::<c_void>()), OM_OK);
    let traversal_c = cstr(traversal.to_str().unwrap());
    assert_eq!(om_container_open(ptr, traversal_c.as_ptr()), OM_ERR_VERIFY);
    assert_eq!(om_container_destroy(ptr), OM_OK);

    let linked = temp_dir("linked");
    std::fs::write(linked.join("real.txt"), payload).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(linked.join("real.txt"), linked.join("link.txt")).unwrap();
    sign_manifest(
        &linked,
        &format!(
            "{{\"schemaVersion\":1,\"appId\":\"dev.abi.linked\",\"minEngineVersion\":\"0.1.0\",\"packageVersion\":\"0.1.0\",\"files\":[{{\"path\":\"link.txt\",\"hash\":\"sha256:{}\",\"size\":{}}}]}}\n",
            hex(ring::digest::digest(&ring::digest::SHA256, payload).as_ref()),
            payload.len()
        ),
    );
    let (ptr2, _dir_c2) = create(&data_dir);
    assert_eq!(om_container_attach_view(ptr2, std::ptr::dangling_mut::<c_void>()), OM_OK);
    let linked_c = cstr(linked.to_str().unwrap());
    assert_eq!(om_container_open(ptr2, linked_c.as_ptr()), OM_ERR_VERIFY);
    assert_eq!(om_container_destroy(ptr2), OM_OK);

    let _ = std::fs::remove_dir_all(data_dir);
    let _ = std::fs::remove_dir_all(traversal);
    let _ = std::fs::remove_dir_all(linked);
}
