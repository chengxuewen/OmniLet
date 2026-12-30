use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use omnilet_displaylist::NodeRole;
use omnilet_hmi_host::runtime::DynamicError;
use omnilet_hmi_host::session::{DynamicSession, FrameOutcome};
use omnilet_hmi_render::dynamic::{DynamicNode, ViewportSize};
use serde_json::{Value, json};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

fn compile_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

fn compile_fixture_hmi_script() -> String {
    let _guard = compile_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let root = workspace_root();
    let fixture = root.join("compiler/tests/fixtures/dynamic-hmi-card");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let out = std::env::temp_dir().join(format!("omnilet-d5-parity-rs-{}-{nanos}", std::process::id()));
    let output = Command::new("pnpm")
        .current_dir(&root)
        .args([
            "--dir",
            "compiler",
            "exec",
            "tsx",
            "src/cli.ts",
            "--dir",
            fixture.to_str().expect("fixture path utf8"),
            "--out",
            out.to_str().expect("out path utf8"),
            "--target",
            "hmi",
            "--app-id",
            "dev.omnilet.dynamiccard",
        ])
        .output()
        .expect("spawn pnpm compiler");
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        panic!("HMI fixture compile failed: stdout={stdout} stderr={stderr}");
    }
    let script_path = out.join("pages/index/index.hmi.js");
    let script = fs::read_to_string(&script_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", script_path.display()));
    let _ = fs::remove_dir_all(&out);
    script
}

fn dynamic_tree_to_sem_json(node: &DynamicNode) -> Value {
    let mut children: Vec<Value> = node
        .children
        .iter()
        .map(dynamic_tree_to_sem_json)
        .collect();
    if let Some(text) = &node.text {
        children.insert(
            0,
            json!({
                "role": "text",
                "text": text,
                "style": {
                    "color": node.style.text_color.clone().unwrap_or_else(|| "#000000".into()),
                    "fontSize": node.style.font_size.unwrap_or(16),
                },
                "children": [],
            }),
        );
    }
    let role = match node.role {
        NodeRole::Box => "box",
        NodeRole::Text => "text",
        NodeRole::Button => "button",
        NodeRole::Canvas => "canvas",
    };
    let mut style = serde_json::Map::new();
    if let Some(fill) = &node.style.fill {
        style.insert("fill".into(), json!(fill));
    }
    if let Some(stroke) = &node.style.stroke {
        style.insert("stroke".into(), json!(stroke));
    }
    let mut obj = serde_json::Map::new();
    obj.insert("role".into(), json!(role));
    if !style.is_empty() {
        obj.insert("style".into(), Value::Object(style));
    }
    obj.insert("children".into(), Value::Array(children));
    Value::Object(obj)
}

fn snapshot_state(name: &str, session: &DynamicSession) -> Value {
    json!({
        "name": name,
        "tree": [dynamic_tree_to_sem_json(session.tree())],
    })
}

fn tap_uid(session: &mut DynamicSession, uid: &str) -> FrameOutcome {
    let rect = session
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .unwrap_or_else(|| panic!("missing node uid {uid}"))
        .rect;
    let x = rect.x as f32 + rect.width as f32 / 2.0;
    let y = rect.y as f32 + rect.height as f32 / 2.0;
    session
        .tap_at(x, y)
        .unwrap_or_else(|e| panic!("tap {uid} failed: {e}"))
        .outcome
        .unwrap_or_else(|| panic!("tap {uid} produced no frame outcome"))
}

#[test]
fn hmi_dynamic_states_match_shared_web_golden() {
    let script = compile_fixture_hmi_script();
    let mut session = DynamicSession::load(&script, ViewportSize { width: 375, height: 667 })
        .expect("HMI dynamic session load");
    let mut states = Vec::new();
    states.push(snapshot_state("initial", &session));

    let first = tap_uid(&mut session, "8");
    assert_eq!(first.seq, 1);
    states.push(snapshot_state("after_tap_1", &session));

    let second = tap_uid(&mut session, "8");
    assert_eq!(second.seq, 2);
    states.push(snapshot_state("after_tap_2", &session));

    let added = tap_uid(&mut session, "9");
    assert_eq!(added.seq, 3);
    states.push(snapshot_state("after_list_add", &session));

    let removed = tap_uid(&mut session, "7/b");
    assert_eq!(removed.seq, 4);
    states.push(snapshot_state("after_list_remove", &session));

    let actual = json!({ "states": states });
    let golden_path = workspace_root().join("compiler/tests/golden-output/d5-dynamic-parity.json");
    let golden_text = fs::read_to_string(&golden_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", golden_path.display()));
    let golden: Value = serde_json::from_str(&golden_text).expect("golden JSON parse");
    assert_eq!(actual, golden, "HMI dynamic semantic snapshots drift from shared golden");
}

#[test]
fn hmi_dynamic_fail_closed_duplicate_key_preserves_last_good_frame() {
    let script = compile_fixture_hmi_script();
    let mut session = DynamicSession::load(&script, ViewportSize { width: 375, height: 667 })
        .expect("HMI dynamic session load");
    let first = tap_uid(&mut session, "9");
    assert_eq!(first.seq, 1);
    let frame_before = session.frame().clone();
    let state_before = session.state_json().to_string();
    let err = session
        .apply_event("9")
        .expect_err("duplicate key render must fail closed");
    assert!(matches!(err, DynamicError::Render(_) | DynamicError::Tree(_)));
    assert_eq!(session.frame(), &frame_before);
    assert_eq!(session.state_json(), state_before.as_str());
    assert_eq!(session.last_applied_seq(), 1);
}
