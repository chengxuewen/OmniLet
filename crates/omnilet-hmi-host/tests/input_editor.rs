use omnilet_hmi_host::editor::{
    EditKey, EditorCall, InputEditor, InputEvent, InputEventType,
};
use omnilet_hmi_host::ime::ImeComposition;
use omnilet_hmi_host::runtime::DynamicError;
use omnilet_hmi_render::dynamic::{DynamicNode, parse_dynamic_tree};
use serde_json::{Value, json};

fn tree_json() -> Value {
    json!({
        "uid": "1",
        "role": "box",
        "style": { "width": 375, "height": 667, "flexDirection": "column", "padding": 8, "gap": 4 },
        "children": [
            input_json("2", "ab\u{4f60}"),
            input_json("3", "cd"),
            input_json("4", "e")
        ]
    })
}

fn input_json(uid: &str, value: &str) -> Value {
    json!({
        "uid": uid,
        "role": "input",
        "style": {
            "width": 359,
            "height": 40,
            "flexDirection": "row",
            "padding": 8,
            "gap": 0,
            "fill": "#ffffff"
        },
        "input": {
            "value": value,
            "placeholder": "Type",
            "input": "onInput",
            "confirm": "onConfirm",
            "focus": "onFocus",
            "blur": "onBlur"
        },
        "children": []
    })
}

fn parse(value: &Value) -> DynamicNode {
    parse_dynamic_tree(&value.to_string()).expect("valid tree")
}

fn tree() -> DynamicNode {
    parse(&tree_json())
}

fn call(uid: &str, method: &str, kind: InputEventType, value: &str) -> EditorCall {
    EditorCall {
        uid: uid.into(),
        method: method.into(),
        event: InputEvent { event_type: kind, value: value.into() },
    }
}

#[test]
fn focus_cycle_blur_and_invalid_targets_follow_the_contract() {
    let tree = tree();
    let mut editor = InputEditor::new();
    let focus = editor.focus_uid(&tree, "2").expect("focus first");
    assert!(focus.focus_changed);
    assert_eq!(focus.calls, vec![call("2", "onFocus", InputEventType::Focus, "ab\u{4f60}")]);
    assert_eq!(editor.focused_uid(), Some("2"));
    assert_eq!(editor.value(), "ab\u{4f60}");
    assert_eq!(editor.cursor(), 5);
    assert_eq!(editor.preedit(), None);

    let next = editor.focus_next(&tree, false);
    assert!(next.focus_changed);
    assert_eq!(
        next.calls,
        vec![
            call("2", "onBlur", InputEventType::Blur, "ab\u{4f60}"),
            call("3", "onFocus", InputEventType::Focus, "cd"),
        ]
    );
    assert_eq!(editor.focused_uid(), Some("3"));
    assert_eq!(editor.value(), "cd");
    assert_eq!(editor.cursor(), 2);

    let third = editor.focus_next(&tree, false);
    assert_eq!(
        third.calls,
        vec![
            call("3", "onBlur", InputEventType::Blur, "cd"),
            call("4", "onFocus", InputEventType::Focus, "e"),
        ]
    );
    let cyclic = editor.focus_next(&tree, false);
    assert_eq!(
        cyclic.calls,
        vec![
            call("4", "onBlur", InputEventType::Blur, "e"),
            call("2", "onFocus", InputEventType::Focus, "ab\u{4f60}"),
        ]
    );
    let backward = editor.focus_next(&tree, true);
    assert_eq!(
        backward.calls,
        vec![
            call("2", "onBlur", InputEventType::Blur, "ab\u{4f60}"),
            call("4", "onFocus", InputEventType::Focus, "e"),
        ]
    );
    assert_eq!(editor.focused_uid(), Some("4"));

    assert_eq!(
        editor.focus_uid(&tree, "1").unwrap_err(),
        DynamicError::InvalidTarget("input uid 1".into())
    );
    assert_eq!(
        editor.focus_uid(&tree, "99").unwrap_err(),
        DynamicError::InvalidTarget("input uid 99".into())
    );

    editor.focus_uid(&tree, "2").expect("focus first again");
    editor.ime_preedit("ni", None).expect("preedit");
    let blurred = editor.blur(&tree);
    assert!(blurred.focus_changed);
    assert_eq!(blurred.calls, vec![call("2", "onBlur", InputEventType::Blur, "ab\u{4f60}")]);
    assert_eq!(editor.focused_uid(), None);
    assert_eq!(editor.value(), "");
    assert_eq!(editor.cursor(), 0);
    assert_eq!(editor.preedit(), None);
    assert!(editor.blur(&tree).calls.is_empty());
}

#[test]
fn cursor_keys_insert_backspace_delete_confirm_escape_and_limits() {
    let mut raw = tree_json();
    raw["children"][0]["input"]["value"] = json!("a\u{4f60}\u{1f600}");
    let tree = parse(&raw);
    let mut editor = InputEditor::new();
    editor.focus_uid(&tree, "2").expect("focus");
    assert_eq!(editor.value(), "a\u{4f60}\u{1f600}");
    assert_eq!(editor.cursor(), 8);

    editor.handle_key(&tree, EditKey::Left).expect("left");
    assert_eq!(editor.cursor(), 4);
    editor.handle_key(&tree, EditKey::Left).expect("left");
    assert_eq!(editor.cursor(), 1);
    editor.handle_key(&tree, EditKey::Right).expect("right");
    assert_eq!(editor.cursor(), 4);
    editor.handle_key(&tree, EditKey::Home).expect("home");
    assert_eq!(editor.cursor(), 0);
    editor.handle_key(&tree, EditKey::End).expect("end");
    assert_eq!(editor.cursor(), 8);

    editor.handle_key(&tree, EditKey::Home).expect("home");
    let inserted = editor.insert_text(&tree, "Hi").expect("insert ascii");
    assert!(inserted.value_changed);
    assert_eq!(inserted.calls, vec![call("2", "onInput", InputEventType::Input, "Hia\u{4f60}\u{1f600}")]);
    assert_eq!(editor.value(), "Hia\u{4f60}\u{1f600}");
    assert_eq!(editor.cursor(), 2);
    let deleted_back = editor.handle_key(&tree, EditKey::Backspace).expect("backspace");
    assert_eq!(
        deleted_back.calls,
        vec![call("2", "onInput", InputEventType::Input, "Ha\u{4f60}\u{1f600}")]
    );
    assert_eq!(editor.value(), "Ha\u{4f60}\u{1f600}");
    assert_eq!(editor.cursor(), 1);
    editor.handle_key(&tree, EditKey::Home).expect("home");
    let no_backspace = editor.handle_key(&tree, EditKey::Backspace).expect("bs bound");
    assert!(no_backspace.calls.is_empty());
    let deleted = editor.handle_key(&tree, EditKey::Delete).expect("delete");
    assert_eq!(deleted.calls, vec![call("2", "onInput", InputEventType::Input, "a\u{4f60}\u{1f600}")]);
    assert_eq!(editor.value(), "a\u{4f60}\u{1f600}");
    assert_eq!(editor.cursor(), 0);
    editor.handle_key(&tree, EditKey::End).expect("end");
    let no_delete = editor.handle_key(&tree, EditKey::Delete).expect("del bound");
    assert!(no_delete.calls.is_empty());
    assert!(editor.insert_text(&tree, "").expect("empty insert").calls.is_empty());

    let confirm = editor.handle_key(&tree, EditKey::Enter).expect("enter");
    assert_eq!(
        confirm.calls,
        vec![call("2", "onConfirm", InputEventType::Confirm, "a\u{4f60}\u{1f600}")]
    );
    assert_eq!(editor.value(), "a\u{4f60}\u{1f600}");
    let escape = editor.handle_key(&tree, EditKey::Escape).expect("escape");
    assert!(escape.calls.is_empty());

    editor.focus_uid(&tree, "3").expect("focus second");
    let tab = editor.handle_key(&tree, EditKey::Tab).expect("tab");
    assert_eq!(editor.focused_uid(), Some("4"));
    assert_eq!(
        tab.calls,
        vec![
            call("3", "onBlur", InputEventType::Blur, "cd"),
            call("4", "onFocus", InputEventType::Focus, "e"),
        ]
    );
    let backtab = editor.handle_key(&tree, EditKey::BackTab).expect("backtab");
    assert_eq!(editor.focused_uid(), Some("3"));
    assert_eq!(
        backtab.calls,
        vec![
            call("4", "onBlur", InputEventType::Blur, "e"),
            call("3", "onFocus", InputEventType::Focus, "cd"),
        ]
    );

    let cjk_tree = parse(&tree_json());
    editor.focus_uid(&cjk_tree, "3").expect("focus second");
    let cjk = editor.insert_text(&cjk_tree, "\u{4f60}\u{1f600}").expect("insert cjk emoji");
    assert_eq!(cjk.calls[0].event.value, "cd\u{4f60}\u{1f600}");
    assert_eq!(editor.cursor(), 9);
    editor.handle_key(&cjk_tree, EditKey::Left).expect("left emoji");
    assert_eq!(editor.cursor(), 5);
    editor.handle_key(&cjk_tree, EditKey::Left).expect("left cjk");
    assert_eq!(editor.cursor(), 2);
    let deleted_cjk = editor.handle_key(&cjk_tree, EditKey::Delete).expect("delete cjk");
    assert_eq!(deleted_cjk.calls[0].event.value, "cd\u{1f600}");
    assert_eq!(editor.cursor(), 2);

    let mut limit_raw = tree_json();
    limit_raw["children"][0]["input"]["value"] = json!("a".repeat(1023));
    let limit_tree = parse(&limit_raw);
    editor.focus_uid(&limit_tree, "2").expect("focus limit");
    let over = editor.insert_text(&limit_tree, "bc");
    assert!(matches!(over, Err(DynamicError::Input(_))));
    assert_eq!(editor.value().len(), 1023);
    assert_eq!(editor.cursor(), 1023);
    let fits = editor.insert_text(&limit_tree, "b").expect("exact fit");
    assert_eq!(fits.calls[0].event.value.len(), 1024);
    let over_again = editor.insert_text(&limit_tree, "c");
    assert!(matches!(over_again, Err(DynamicError::Input(_))));
    assert_eq!(editor.value().len(), 1024);
    assert_eq!(editor.cursor(), 1024);
    let nul = editor.insert_text(&limit_tree, "a\u{0}b");
    assert!(matches!(nul, Err(DynamicError::Input(_))));
    assert_eq!(editor.value().len(), 1024);
}

#[test]
fn ime_preedit_commit_cancel_and_failures_preserve_state() {
    let tree = tree();
    let mut editor = InputEditor::new();
    editor.focus_uid(&tree, "2").expect("focus");
    editor.ime_preedit("ni", Some(2)).expect("preedit");
    assert_eq!(
        editor.preedit(),
        Some(&ImeComposition { text: "ni".into(), cursor: Some(2) })
    );
    assert_eq!(editor.value(), "ab\u{4f60}");
    assert_eq!(editor.cursor(), 5);
    assert!(matches!(
        editor.ime_preedit(&"x".repeat(257), None),
        Err(DynamicError::Input(_))
    ));
    assert!(matches!(
        editor.ime_preedit("\u{4f60}", Some(1)),
        Err(DynamicError::Input(_))
    ));
    editor.ime_preedit("\u{4f60}", Some(3)).expect("valid preedit cursor");
    editor.ime_preedit("ni", None).expect("preedit reset");
    let committed = editor.ime_commit(&tree, "\u{4f60}").expect("commit");
    assert!(committed.value_changed);
    assert_eq!(
        committed.calls,
        vec![call("2", "onInput", InputEventType::Input, "ab\u{4f60}\u{4f60}")]
    );
    assert_eq!(editor.value(), "ab\u{4f60}\u{4f60}");
    assert_eq!(editor.cursor(), 8);
    assert_eq!(editor.preedit(), None);

    editor.ime_preedit("ni", None).expect("preedit cancel");
    assert!(editor.ime_cancel());
    assert!(!editor.ime_cancel());
    assert_eq!(editor.preedit(), None);
    assert_eq!(editor.value(), "ab\u{4f60}\u{4f60}");

    editor.ime_preedit("ni", None).expect("preedit long commit");
    let before_value = editor.value().to_string();
    let before_cursor = editor.cursor();
    assert!(matches!(
        editor.ime_commit(&tree, &"x".repeat(257)),
        Err(DynamicError::Input(_))
    ));
    assert_eq!(
        editor.preedit(),
        Some(&ImeComposition { text: "ni".into(), cursor: None })
    );
    assert_eq!(editor.value(), before_value);
    assert_eq!(editor.cursor(), before_cursor);
    assert!(matches!(
        editor.ime_commit(&tree, "a\u{0}b"),
        Err(DynamicError::Input(_))
    ));
    assert_eq!(
        editor.preedit(),
        Some(&ImeComposition { text: "ni".into(), cursor: None })
    );

    editor.blur(&tree);
    let mut limit_raw = tree_json();
    limit_raw["children"][0]["input"]["value"] = json!("a".repeat(1023));
    let limit_tree = parse(&limit_raw);
    editor.focus_uid(&limit_tree, "2").expect("focus limit");
    editor.ime_preedit("ni", None).expect("preedit limit");
    assert!(matches!(
        editor.ime_commit(&limit_tree, "ab"),
        Err(DynamicError::Input(_))
    ));
    assert_eq!(
        editor.preedit(),
        Some(&ImeComposition { text: "ni".into(), cursor: None })
    );
    assert_eq!(editor.value().len(), 1023);
    assert_eq!(editor.cursor(), 1023);

    let mut idle = InputEditor::new();
    idle.ime_preedit("ni", None).expect("idle preedit no-op");
    assert_eq!(idle.preedit(), None);
    let idle_insert = idle.insert_text(&tree, "x").expect("idle insert no-op");
    assert!(idle_insert.calls.is_empty());
    assert_eq!(idle.value(), "");
    let idle_commit = idle.ime_commit(&tree, "x").expect("idle commit no-op");
    assert!(idle_commit.calls.is_empty());
    assert!(!idle.ime_cancel());
    let idle_key = idle.handle_key(&tree, EditKey::Left).expect("idle key no-op");
    assert!(idle_key.calls.is_empty());
}

#[test]
fn reconcile_tracks_tree_state_and_event_json_is_exact() {
    let tree = tree();
    let mut editor = InputEditor::new();
    editor.focus_uid(&tree, "2").expect("focus");
    editor.handle_key(&tree, EditKey::Home).expect("home");
    editor.handle_key(&tree, EditKey::Right).expect("right");
    editor.handle_key(&tree, EditKey::Right).expect("right2");
    editor.ime_preedit("ni", None).expect("preedit");
    assert_eq!(editor.cursor(), 2);
    assert!(!editor.reconcile(&tree));
    assert_eq!(editor.cursor(), 2);
    assert_eq!(
        editor.preedit(),
        Some(&ImeComposition { text: "ni".into(), cursor: None })
    );

    let mut changed_raw = tree_json();
    changed_raw["children"][0]["input"]["value"] = json!("z");
    let changed = parse(&changed_raw);
    assert!(editor.reconcile(&changed));
    assert_eq!(editor.value(), "z");
    assert_eq!(editor.cursor(), 1);
    assert_eq!(editor.preedit(), None);
    assert_eq!(editor.focused_uid(), Some("2"));
    assert!(!editor.reconcile(&changed));

    let mut removed_raw = tree_json();
    removed_raw["children"]
        .as_array_mut()
        .expect("children array")
        .remove(0);
    let removed = parse(&removed_raw);
    assert!(editor.reconcile(&removed));
    assert_eq!(editor.focused_uid(), None);
    assert_eq!(editor.value(), "");
    assert_eq!(editor.cursor(), 0);

    editor.focus_uid(&tree, "2").expect("refocus");
    let mut noninput_raw = tree_json();
    noninput_raw["children"][0] = json!({
        "uid": "2",
        "role": "box",
        "style": { "width": 359, "height": 40, "flexDirection": "row", "padding": 8, "gap": 0 },
        "text": "x",
        "children": []
    });
    let noninput = parse(&noninput_raw);
    assert!(editor.reconcile(&noninput));
    assert_eq!(editor.focused_uid(), None);

    assert_eq!(InputEventType::Input.as_str(), "input");
    assert_eq!(InputEventType::Confirm.as_str(), "confirm");
    assert_eq!(InputEventType::Focus.as_str(), "focus");
    assert_eq!(InputEventType::Blur.as_str(), "blur");
    let event = InputEvent {
        event_type: InputEventType::Input,
        value: "a\"b\\c\n\u{4f60}".into(),
    };
    assert_eq!(
        event.to_json(),
        "{\"type\":\"input\",\"value\":\"a\\\"b\\\\c\\n\u{4f60}\"}"
    );
}
