#![cfg(feature = "jsc")]

use base64::Engine as _;
use omnilet_abi::{
    OM_EVENT_READY, OM_OK, OmAbiConfig, om_container_attach_view, om_container_create,
    om_container_destroy, om_container_open, om_container_set_event_callback,
};
use ring::signature::Ed25519KeyPair;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!("omnilet-abi-jsc-{tag}-{}-{n}", std::process::id()));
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

fn write_signed_package(dir: &Path, app_id: &str, version: &str) {
    let files: &[(&str, &[u8])] = &[("index.html", b"<b>ok</b>"), ("app.js", b"1 + 1;")];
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
fn jsc_engine_ready_reports_jsc() {
    let data_dir = temp_dir("data");
    let pkg = temp_dir("pkg");
    write_signed_package(&pkg, "dev.jsc.app", "0.1.0");
    let data_c = cstr(data_dir.to_str().unwrap());
    let cfg = OmAbiConfig {
        struct_size: std::mem::size_of::<OmAbiConfig>() as u32,
        data_dir: data_c.as_ptr(),
    };
    let mut container: *mut omnilet_abi::OmContainer = std::ptr::null_mut();
    assert_eq!(om_container_create(&cfg, &mut container), OM_OK);
    let mut collected = Box::new(Collected::default());
    let cb_ptr: *mut Collected = &mut *collected;
    assert_eq!(
        om_container_set_event_callback(container, Some(on_event), cb_ptr as *mut c_void),
        OM_OK
    );
    assert_eq!(
        om_container_attach_view(container, std::ptr::dangling_mut::<c_void>()),
        OM_OK
    );
    let pkg_c = cstr(pkg.to_str().unwrap());
    assert_eq!(om_container_open(container, pkg_c.as_ptr()), OM_OK);
    let ready = collected
        .events
        .iter()
        .find(|(kind, _)| *kind == OM_EVENT_READY)
        .expect("READY event missing");
    assert!(
        ready.1.contains("\"engine\":\"jsc\""),
        "READY message did not report jsc: {}",
        ready.1
    );
    assert_eq!(om_container_destroy(container), OM_OK);
    let _ = std::fs::remove_dir_all(data_dir);
    let _ = std::fs::remove_dir_all(pkg);
}
