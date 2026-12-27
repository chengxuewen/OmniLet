use omnilet_hmi_host::editor::{EditKey, InputEditor, InputEventType};
use omnilet_hmi_render::dynamic::{DynamicNode, parse_dynamic_tree};
use serde_json::{Value, json};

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

fn tree_with_value(value: &str) -> DynamicNode {
    let raw = json!({
        "uid": "1",
        "role": "box",
        "style": { "width": 375, "height": 667, "flexDirection": "column", "padding": 8, "gap": 4 },
        "children": [input_json("2", value)]
    });
    parse_dynamic_tree(&raw.to_string()).expect("valid tree")
}

fn focused(value: &str) -> (DynamicNode, InputEditor) {
    let tree = tree_with_value(value);
    let mut editor = InputEditor::new();
    editor.focus_uid(&tree, "2").expect("focus");
    (tree, editor)
}

#[test]
fn word_movement_ascii_cjk_bounds() {
    let value = "ab  cd_1 \u{4f60}\u{597d}x";
    let (tree, mut editor) = focused(value);
    let expected_left = [(16, 15), (15, 12), (12, 9), (9, 4), (4, 0), (0, 0)];
    for (from, to) in expected_left {
        editor.set_caret(&tree, from).expect("caret");
        let transition = editor
            .handle_key(&tree, EditKey::WordLeft)
            .expect("word left");
        assert!(transition.calls.is_empty());
        assert_eq!(editor.cursor(), to, "word left from {from}");
        assert_eq!(editor.selection(), None);
    }
    let expected_right = [(0, 2), (2, 8), (8, 12), (12, 15), (15, 16), (16, 16)];
    for (from, to) in expected_right {
        editor.set_caret(&tree, from).expect("caret");
        let transition = editor
            .handle_key(&tree, EditKey::WordRight)
            .expect("word right");
        assert!(transition.calls.is_empty());
        assert_eq!(editor.cursor(), to, "word right from {from}");
        assert_eq!(editor.selection(), None);
    }
    let (adjacent, mut editor) = focused("\u{4f60}\u{597d}");
    editor.set_caret(&adjacent, 0).expect("caret start");
    editor
        .handle_key(&adjacent, EditKey::WordRight)
        .expect("cjk right");
    assert_eq!(editor.cursor(), 3);
    editor
        .handle_key(&adjacent, EditKey::WordLeft)
        .expect("cjk left");
    assert_eq!(editor.cursor(), 0);
}

#[test]
fn word_selection_collapse_and_delete() {
    let (tree, mut editor) = focused("ab cd");
    editor.set_selection(&tree, 1, 4).expect("selection");
    editor
        .handle_key(&tree, EditKey::WordLeft)
        .expect("word left");
    assert_eq!(editor.cursor(), 1);
    assert_eq!(editor.selection(), None);

    editor.set_selection(&tree, 1, 4).expect("selection");
    editor
        .handle_key(&tree, EditKey::WordRight)
        .expect("word right");
    assert_eq!(editor.cursor(), 4);
    assert_eq!(editor.selection(), None);

    editor.set_selection(&tree, 1, 4).expect("selection");
    let transition = editor
        .handle_key(&tree, EditKey::DeleteWordLeft)
        .expect("delete selection left");
    assert_eq!(transition.calls.len(), 1);
    assert_eq!(transition.calls[0].event.event_type, InputEventType::Input);
    assert_eq!(transition.calls[0].event.value, "ad");
    assert_eq!(editor.value(), "ad");
    assert_eq!(editor.cursor(), 1);
    assert_eq!(editor.selection(), None);

    let (tree, mut editor) = focused("ab cd");
    editor.set_selection(&tree, 1, 4).expect("selection");
    let transition = editor
        .handle_key(&tree, EditKey::DeleteWordRight)
        .expect("delete selection right");
    assert_eq!(transition.calls.len(), 1);
    assert_eq!(editor.value(), "ad");
    assert_eq!(editor.cursor(), 1);
    assert_eq!(editor.selection(), None);
}

#[test]
fn word_delete_left_right_history_callbacks() {
    let (tree, mut editor) = focused("ab cd");
    let transition = editor
        .handle_key(&tree, EditKey::DeleteWordLeft)
        .expect("delete word left");
    assert_eq!(transition.calls.len(), 1);
    assert_eq!(transition.calls[0].event.value, "ab ");
    assert_eq!(editor.value(), "ab ");
    assert_eq!(editor.cursor(), 3);
    let undo = editor.undo(&tree).expect("undo");
    assert_eq!(undo.calls.len(), 1);
    assert_eq!(editor.value(), "ab cd");
    assert_eq!(editor.cursor(), 5);
    let redo = editor.redo(&tree).expect("redo");
    assert_eq!(redo.calls.len(), 1);
    assert_eq!(editor.value(), "ab ");

    let (tree, mut editor) = focused("ab cd");
    editor.set_caret(&tree, 3).expect("caret");
    let transition = editor
        .handle_key(&tree, EditKey::DeleteWordRight)
        .expect("delete word right");
    assert_eq!(transition.calls.len(), 1);
    assert_eq!(transition.calls[0].event.value, "ab ");
    assert_eq!(editor.value(), "ab ");
    assert_eq!(editor.cursor(), 3);
    let undo = editor.undo(&tree).expect("undo right");
    assert_eq!(undo.calls.len(), 1);
    assert_eq!(editor.value(), "ab cd");
    assert_eq!(editor.cursor(), 3);

    let (tree, mut editor) = focused("ab cd");
    editor.set_caret(&tree, 2).expect("caret");
    editor
        .handle_key(&tree, EditKey::DeleteWordRight)
        .expect("delete separator and next word");
    assert_eq!(editor.value(), "ab");
    assert_eq!(editor.cursor(), 2);

    let (tree, mut editor) = focused("abc");
    editor.set_caret(&tree, 0).expect("caret start");
    let transition = editor
        .handle_key(&tree, EditKey::DeleteWordLeft)
        .expect("noop left");
    assert!(transition.calls.is_empty());
    let transition = editor
        .handle_key(&tree, EditKey::DeleteWordLeft)
        .expect("noop left again");
    assert!(transition.calls.is_empty());
    let undo = editor.undo(&tree).expect("noop undo");
    assert!(undo.calls.is_empty());
    assert_eq!(editor.value(), "abc");
    editor.set_caret(&tree, 3).expect("caret end");
    let transition = editor
        .handle_key(&tree, EditKey::DeleteWordRight)
        .expect("noop right");
    assert!(transition.calls.is_empty());
    assert_eq!(editor.value(), "abc");
}

#[test]
fn word_actions_noop_preedit_and_coalescing() {
    let (tree, mut editor) = focused("");
    editor.insert_text(&tree, "ab").expect("type");
    editor.handle_key(&tree, EditKey::WordLeft).expect("break");
    editor.insert_text(&tree, "c").expect("insert after break");
    assert_eq!(editor.value(), "cab");
    editor.undo(&tree).expect("undo second group");
    assert_eq!(editor.value(), "ab");
    let undo_first = editor.undo(&tree).expect("undo first group");
    assert_eq!(undo_first.calls.len(), 1);
    assert_eq!(editor.value(), "");

    let (tree, mut editor) = focused("ab ");
    editor.ime_preedit("ni", None).expect("preedit");
    let transition = editor
        .handle_key(&tree, EditKey::DeleteWordLeft)
        .expect("delete with preedit");
    assert_eq!(transition.calls.len(), 1);
    assert_eq!(editor.preedit(), None);
    assert_eq!(editor.value(), "");
    assert_eq!(editor.cursor(), 0);

    let (tree, mut editor) = focused("ab cd");
    editor.ime_preedit("ni", Some(1)).expect("preedit");
    let transition = editor
        .handle_key(&tree, EditKey::WordLeft)
        .expect("move preedit");
    assert!(transition.calls.is_empty());
    assert_eq!(editor.cursor(), 3);
    assert!(editor.preedit().is_some());
}

#[test]
fn word_limits_utf8_safe() {
    let value = "a\u{4f60}b \u{1f600}c";
    let (tree, mut editor) = focused(value);
    editor.set_caret(&tree, value.len()).expect("end");
    let transition = editor
        .handle_key(&tree, EditKey::DeleteWordLeft)
        .expect("delete ascii tail");
    assert_eq!(transition.calls.len(), 1);
    assert_eq!(editor.value(), "a\u{4f60}b \u{1f600}");
    assert_eq!(editor.cursor(), value.len() - 1);
    editor
        .handle_key(&tree, EditKey::DeleteWordLeft)
        .expect("delete emoji word unit");
    assert_eq!(editor.value(), "a\u{4f60}b ");
    assert_eq!(editor.cursor(), 6);
    assert!(editor.value().is_char_boundary(editor.cursor()));
    editor
        .handle_key(&tree, EditKey::WordLeft)
        .expect("word left bounded");
    assert!(editor.cursor() <= editor.value().len());
    assert!(editor.value().is_char_boundary(editor.cursor()));
}
