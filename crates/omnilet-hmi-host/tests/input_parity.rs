use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use omnilet_displaylist::NodeRole;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::{DynamicNode, ViewportSize};
use serde_json::{Value, json};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

fn compile_fixture_hmi_script() -> String {
    let root = workspace_root();
    let fixture = root.join("compiler/tests/fixtures/input-hmi-card");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let out = std::env::temp_dir().join(format!(
        "omnilet-d7-parity-rs-{}-{nanos}",
        std::process::id()
    ));
    let output = Command::new("pnpm")
        .current_dir(&root)
        .env_remove("RECORD_GOLDEN")
        .env_remove("OMNILET_SIGNING_KEY")
        .env_remove("OMNILET_SIGNING_KEY_ID")
        .env_remove("OMNILET_RECORD_D5_PARITY")
        .env_remove("OMNILET_RECORD_D7_GOLDEN")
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
            "dev.omnilet.inputcard",
        ])
        .output()
        .expect("spawn pnpm compiler");
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        panic!("HMI fixture compile failed: stdout={stdout} stderr={stderr}");
    }
    let script_path = out.join("pages/index/index.hmi.js");
    let binary_path = out.join("pages/index/index.hmi.bin");
    assert!(!binary_path.exists(), "input fixture must not emit hmi.bin");
    let script = fs::read_to_string(&script_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", script_path.display()));
    let _ = fs::remove_dir_all(&out);
    script
}

fn dynamic_tree_to_sem_json(node: &DynamicNode) -> Value {
    let mut children: Vec<Value> = node.children.iter().map(dynamic_tree_to_sem_json).collect();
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
    let root_role = match node.role {
        NodeRole::Box => "box",
        NodeRole::Text => "text",
        NodeRole::Button => "button",
        NodeRole::Canvas => "canvas",
    };
    let role = if node.input.is_some() { "input" } else { root_role };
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
    if let Some(input) = &node.input {
        let mut payload = serde_json::Map::new();
        payload.insert("value".into(), json!(input.value));
        if let Some(placeholder) = &input.placeholder {
            payload.insert("placeholder".into(), json!(placeholder));
        }
        obj.insert("input".into(), Value::Object(payload));
    }
    obj.insert("children".into(), Value::Array(children));
    Value::Object(obj)
}

fn collect_input_uids(node: &DynamicNode, out: &mut Vec<String>) {
    if node.input.is_some() {
        out.push(node.uid.clone());
    }
    for child in &node.children {
        collect_input_uids(child, out);
    }
}

fn focus_index(session: &DynamicSession) -> Option<usize> {
    let focused = session.editor().focused_uid()?;
    let mut uids = Vec::new();
    collect_input_uids(session.tree(), &mut uids);
    uids.iter().position(|uid| uid == focused)
}

fn snapshot_state(name: &str, session: &DynamicSession) -> Value {
    json!({
        "name": name,
        "tree": [dynamic_tree_to_sem_json(session.tree())],
        "focus": focus_index(session),
    })
}

fn center(session: &DynamicSession, uid: &str) -> (f32, f32) {
    let rect = session
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .unwrap_or_else(|| panic!("missing node uid {uid}"))
        .rect;
    (
        rect.x as f32 + rect.width as f32 / 2.0,
        rect.y as f32 + rect.height as f32 / 2.0,
    )
}

#[test]
fn hmi_input_states_match_shared_web_golden() {
    let script = compile_fixture_hmi_script();
    let mut session = DynamicSession::load(&script, ViewportSize { width: 375, height: 667 })
        .expect("HMI input session load");
    let mut states = Vec::new();
    states.push(snapshot_state("initial", &session));

    let (x, y) = center(&session, "2");
    session.pointer_tap(x, y).expect("focus first");
    states.push(snapshot_state("after_focus_first", &session));

    session.insert_text("ab").expect("insert ab");
    states.push(snapshot_state("after_input_ascii", &session));

    session.ime_preedit("ni", None).expect("preedit");
    assert!(session.editor().preedit().is_some());
    session.ime_commit("\u{4f60}").expect("ime commit");
    assert!(session.editor().preedit().is_none());
    states.push(snapshot_state("after_ime_commit", &session));

    session
        .handle_key(omnilet_hmi_host::editor::EditKey::Backspace)
        .expect("backspace");
    states.push(snapshot_state("after_backspace", &session));

    session
        .handle_key(omnilet_hmi_host::editor::EditKey::Tab)
        .expect("tab second");
    states.push(snapshot_state("after_tab_second", &session));

    session.insert_text("cd").expect("insert second");
    states.push(snapshot_state("after_input_second", &session));

    session
        .handle_key(omnilet_hmi_host::editor::EditKey::Enter)
        .expect("confirm second");
    states.push(snapshot_state("after_confirm", &session));

    session.pointer_tap(400.0, 700.0).expect("tap outside");
    states.push(snapshot_state("after_blur", &session));

    assert_eq!(
        states
            .iter()
            .map(|state| state["name"].as_str().expect("name"))
            .collect::<Vec<_>>(),
        vec![
            "initial",
            "after_focus_first",
            "after_input_ascii",
            "after_ime_commit",
            "after_backspace",
            "after_tab_second",
            "after_input_second",
            "after_confirm",
            "after_blur",
        ]
    );
    assert_eq!(states[0]["focus"], Value::Null);
    assert_eq!(states[1]["focus"], json!(0));
    assert_eq!(
        states[3]["tree"][0]["children"][0]["input"],
        json!({"value": "ab\u{4f60}", "placeholder": "First"})
    );
    assert_eq!(states[5]["focus"], json!(1));
    assert_eq!(
        states[7]["tree"][0]["children"][1]["input"],
        json!({"value": "cd", "placeholder": "Second"})
    );
    assert_eq!(states[8]["focus"], Value::Null);

    let actual = json!({ "states": states });
    let golden_path = workspace_root().join("compiler/tests/golden-output/d7-input-parity.json");
    if std::env::var("OMNILET_RECORD_D7_PARITY").ok().as_deref() == Some("1") {
        let text = format!(
            "{}\n",
            serde_json::to_string_pretty(&actual).expect("serialize golden")
        );
        fs::write(&golden_path, text)
            .unwrap_or_else(|e| panic!("write {}: {e}", golden_path.display()));
        return;
    }
    let golden_text = fs::read_to_string(&golden_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", golden_path.display()));
    let golden: Value = serde_json::from_str(&golden_text).expect("golden JSON parse");
    assert_eq!(actual, golden, "HMI input semantic snapshots drift from shared golden");
}
