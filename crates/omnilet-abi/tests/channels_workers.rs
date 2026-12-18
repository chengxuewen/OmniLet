use base64::Engine as _;
use omnilet_abi::{
    OmAbiConfig, OM_EVENT_FRAME, OM_EVENT_READY, OM_ERR_INVALID_ARG, OM_OK, om_container_attach_view,
    om_container_create, om_container_destroy, om_container_open, om_container_post_event,
    om_container_set_event_callback,
};
use omnilet_channel::ring::{HEADER_BYTES, SharedRingBuffer};
use omnilet_channel::StructuredChannel;
use omnilet_patch::{Patch, apply_patch};
use ring::signature::Ed25519KeyPair;
use serde_json::json;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!("omnilet-ch-{tag}-{}-{n}", std::process::id()));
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

fn write_pkg_with_app(dir: &Path, app_js: &str) {
    let html = b"<html><body>ok</body></html>";
    let app = app_js.as_bytes();
    std::fs::write(dir.join("index.html"), html).unwrap();
    std::fs::write(dir.join("app.js"), app).unwrap();
    let entries = format!(
        "{{\"path\":\"app.js\",\"hash\":\"sha256:{}\",\"size\":{}}},{{\"path\":\"index.html\",\"hash\":\"sha256:{}\",\"size\":{}}}",
        hex(ring::digest::digest(&ring::digest::SHA256, app).as_ref()),
        app.len(),
        hex(ring::digest::digest(&ring::digest::SHA256, html).as_ref()),
        html.len()
    );
    let manifest = format!(
        "{{\"schemaVersion\":1,\"appId\":\"dev.abi.channels\",\"minEngineVersion\":\"0.1.0\",\"packageVersion\":\"0.1.0\",\"files\":[{entries}]}}\n"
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

fn frames_from_events(collected: &Collected) -> Vec<(u64, Patch)> {
    collected
        .events
        .iter()
        .filter(|(kind, _)| *kind == OM_EVENT_FRAME)
        .map(|(_, msg)| {
            let frame = StructuredChannel::decode_down(msg).expect("valid frame JSON");
            (frame.seq, frame.patch)
        })
        .collect()
}

fn write_storage_pkg(dir: &Path, app_id: &str, app_js: &str, declare_storage: bool) {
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
    sign_manifest(dir, &manifest);
}

#[test]
fn storage_bridge_uses_permission_lane_and_persists_per_app() {
    let data_dir = temp_dir("storage-data");
    let pkg = temp_dir("storage-pkg");
    write_storage_pkg(
        &pkg,
        "dev.abi.storage",
        "storageSet('k', 'v'); JSON.stringify({k: storageGet('k')});",
        true,
    );
    let (ptr, _dir_c) = create(&data_dir);
    let mut collected = Box::new(Collected::default());
    assert_eq!(
        om_container_set_event_callback(
            ptr,
            Some(on_event),
            &mut *collected as *mut Collected as *mut c_void
        ),
        OM_OK
    );
    assert_eq!(om_container_attach_view(ptr, std::ptr::dangling_mut::<c_void>()), OM_OK);
    let pkg_c = cstr(pkg.to_str().unwrap());
    assert_eq!(om_container_open(ptr, pkg_c.as_ptr()), OM_OK);
    let ready = collected.events.iter().find(|(k, _)| *k == OM_EVENT_READY).expect("READY");
    let ready_json: serde_json::Value = serde_json::from_str(&ready.1).unwrap();
    assert_eq!(ready_json["engineResult"], "{\"k\":\"v\"}");
    assert_eq!(
        omnilet_abi::mobile_storage_get(ptr, "k").unwrap().as_deref(),
        Some("v")
    );
    assert!(data_dir.join("apps/dev.abi.storage/storage/store.json").is_file());
    assert!(data_dir.join("apps/dev.abi.storage/audit.jsonl").is_file());
    assert_eq!(om_container_destroy(ptr), OM_OK);

    let deny_pkg = temp_dir("storage-deny-pkg");
    write_storage_pkg(
        &deny_pkg,
        "dev.abi.denied",
        "storageSet('k', 'v'); JSON.stringify({k: storageGet('k')});",
        false,
    );
    let (ptr2, _dir_c2) = create(&data_dir);
    let mut collected2 = Box::new(Collected::default());
    assert_eq!(
        om_container_set_event_callback(
            ptr2,
            Some(on_event),
            &mut *collected2 as *mut Collected as *mut c_void
        ),
        OM_OK
    );
    assert_eq!(om_container_attach_view(ptr2, std::ptr::dangling_mut::<c_void>()), OM_OK);
    let deny_c = cstr(deny_pkg.to_str().unwrap());
    assert_eq!(om_container_open(ptr2, deny_c.as_ptr()), OM_OK);
    let ready2 = collected2.events.iter().find(|(k, _)| *k == OM_EVENT_READY).expect("READY2");
    let ready2_json: serde_json::Value = serde_json::from_str(&ready2.1).unwrap();
    assert_eq!(ready2_json["engineResult"], "{\"k\":null}");
    let err = omnilet_abi::mobile_storage_set(ptr2, "k", "v").expect_err("undeclared storage denied");
    assert!(err.contains("CAPABILITY_DENIED"), "{err}");
    assert_eq!(om_container_destroy(ptr2), OM_OK);
    let _ = std::fs::remove_dir_all(data_dir);
    let _ = std::fs::remove_dir_all(pkg);
    let _ = std::fs::remove_dir_all(deny_pkg);
}

#[test]
fn setdata_worker_and_post_event_route_through_abi() {
    let data_dir = temp_dir("data");
    let pkg = temp_dir("pkg");
    let worker_fixture = include_str!("../../../scripts/testlab/fixtures/engine_matrix/worker_l1.js");
    let quoted_fixture = serde_json::to_string(worker_fixture).unwrap();
    let app_js = format!(
        "omnilet.setData('/probe', 0);\n\
         omnilet.onWorkerMessage = function (id, msg) {{ omnilet.setData('/worker', msg); }};\n\
         omnilet.createWorker({quoted_fixture}, 'L1');\n\
         omnilet.onEvent = function (e) {{ if (e.kind === 'tap' && e.target === 'btn') {{ omnilet.setData('/probe', 1); }} }};\n\
         JSON.stringify({{ ok: true }});"
    );
    write_pkg_with_app(&pkg, &app_js);

    let (ptr, _dir_c) = create(&data_dir);
    let mut collected = Box::new(Collected::default());
    assert_eq!(
        om_container_set_event_callback(
            ptr,
            Some(on_event),
            &mut *collected as *mut Collected as *mut c_void
        ),
        OM_OK
    );
    assert_eq!(om_container_attach_view(ptr, std::ptr::dangling_mut::<c_void>()), OM_OK);
    let pkg_c = cstr(pkg.to_str().unwrap());
    assert_eq!(om_container_open(ptr, pkg_c.as_ptr()), OM_OK);

    let ready = collected.events.iter().find(|(k, _)| *k == OM_EVENT_READY).expect("READY");
    let ready_json: serde_json::Value = serde_json::from_str(&ready.1).unwrap();
    assert_eq!(ready_json["engineResult"], "{\"ok\":true}");

    let frames = frames_from_events(&collected);
    assert_eq!(frames.len(), 2, "setData + worker result frames");
    let mut doc = json!({});
    for (seq, patch) in &frames {
        assert!(*seq >= 1);
        doc = apply_patch(&doc, patch).unwrap();
    }
    assert_eq!(doc, json!({"probe": 0, "worker": {"sum": 3}}));

    // HMI non-pixel test-double: same emitted frames through the binary ring.
    let mut ring = SharedRingBuffer::new(HEADER_BYTES + 1024).unwrap();
    let mut ring_doc = json!({});
    for (_, patch) in &frames {
        let frame = omnilet_channel::DownFrame { seq: 9, patch: patch.clone() };
        ring.push_frame(&frame).unwrap();
        let popped = ring.pop_frame().unwrap().unwrap();
        assert_eq!(popped.patch, *patch);
        ring_doc = apply_patch(&ring_doc, &popped.patch).unwrap();
    }
    assert_eq!(ring_doc, doc);

    // D40 host-to-core event dispatch: handler calls setData -> FRAME event.
    let ok_up = cstr("{\"viewSeq\":2,\"kind\":\"tap\",\"target\":\"btn\"}");
    assert_eq!(om_container_post_event(ptr, ok_up.as_ptr()), OM_OK);
    let frames = frames_from_events(&collected);
    assert_eq!(frames.len(), 3);
    let (_, last_patch) = frames.last().unwrap();
    doc = apply_patch(&doc, last_patch).unwrap();
    assert_eq!(doc["probe"], 1);

    let bad_up = cstr("{\"viewSeq\":2,\"kind\":\"hover\",\"target\":\"btn\"}");
    assert_eq!(om_container_post_event(ptr, bad_up.as_ptr()), OM_ERR_INVALID_ARG);
    assert_eq!(om_container_destroy(ptr), OM_OK);
    let _ = std::fs::remove_dir_all(data_dir);
    let _ = std::fs::remove_dir_all(pkg);
}
