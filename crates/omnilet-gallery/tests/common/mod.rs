#![allow(dead_code)]
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::{DynamicNode, ViewportSize};

pub const VIEWPORT: ViewportSize = ViewportSize {
    width: 1024,
    height: 712,
};

pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

pub fn compile_gallery(target: &str) -> PathBuf {
    let root = workspace_root();
    let gallery = root.join("examples/hmi-gallery");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let out = std::env::temp_dir().join(format!(
        "omnilet-gallery-{target}-{}-{nanos}",
        std::process::id()
    ));
    let output = Command::new("pnpm")
        .current_dir(&root)
        .env_remove("RECORD_GOLDEN")
        .env_remove("OMNILET_SIGNING_KEY")
        .env_remove("OMNILET_SIGNING_KEY_ID")
        .args([
            "--dir",
            "compiler",
            "exec",
            "tsx",
            "src/cli.ts",
            "--dir",
            gallery.to_str().expect("gallery path utf8"),
            "--out",
            out.to_str().expect("out path utf8"),
            "--target",
            target,
            "--app-id",
            "dev.omnilet.gallery",
        ])
        .output()
        .expect("spawn pnpm compiler");
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        panic!("gallery {target} compile failed: stdout={stdout} stderr={stderr}");
    }
    out
}

pub fn gallery_hmi_dir() -> &'static PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| compile_gallery("hmi"))
}

pub fn gallery_hmi_script() -> &'static str {
    static SCRIPT: OnceLock<String> = OnceLock::new();
    SCRIPT.get_or_init(|| {
        let path = gallery_hmi_dir().join("pages/index/index.hmi.js");
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
    })
}

pub fn load_gallery_session() -> DynamicSession {
    DynamicSession::load(gallery_hmi_script(), VIEWPORT).expect("load gallery session")
}

pub fn find_tap_uid(node: &DynamicNode, method: &str) -> Option<String> {
    if node.tap.as_deref() == Some(method) {
        return Some(node.uid.clone());
    }
    node.children
        .iter()
        .find_map(|child| find_tap_uid(child, method))
}

pub fn tree_has_text(node: &DynamicNode, text: &str) -> bool {
    node.text.as_deref().is_some_and(|t| t.contains(text))
        || node.children.iter().any(|c| tree_has_text(c, text))
}

pub fn input_uid(node: &DynamicNode, index: usize) -> Option<String> {
    fn walk(node: &DynamicNode, seen: &mut usize, target: usize) -> Option<String> {
        if node.input.is_some() {
            if *seen == target {
                return Some(node.uid.clone());
            }
            *seen += 1;
        }
        node.children
            .iter()
            .find_map(|c| walk(c, seen, target))
    }
    let mut seen = 0;
    walk(node, &mut seen, index)
}

pub fn node_center(session: &DynamicSession, uid: &str) -> (f32, f32) {
    let rect = session
        .frame()
        .nodes
        .iter()
        .find(|n| n.uid == uid)
        .unwrap_or_else(|| panic!("node {uid} not in frame"))
        .rect;
    (
        rect.x as f32 + rect.width as f32 / 2.0,
        rect.y as f32 + rect.height as f32 / 2.0,
    )
}

pub fn tap_method(session: &mut DynamicSession, method: &str) {
    let uid = find_tap_uid(session.tree(), method)
        .unwrap_or_else(|| panic!("tap method {method} not found"));
    session.apply_event(&uid).expect("apply event");
}

pub fn state_json(session: &DynamicSession) -> serde_json::Value {
    serde_json::from_str(session.state_json()).expect("state json")
}
