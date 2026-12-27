use omnilet_hmi_host::editor::{
    EditKey, EditorCall, InputEditor, InputEvent, InputEventType, MAX_HISTORY_BYTES,
    MAX_HISTORY_ENTRIES,
};
use omnilet_hmi_host::runtime::DynamicError;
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

fn tree_with_values(values: &[(&str, &str)]) -> DynamicNode {
    let children: Vec<Value> = values
        .iter()
        .map(|(uid, value)| input_json(uid, value))
        .collect();
    let raw = json!({
        "uid": "1",
        "role": "box",
        "style": { "width": 375, "height": 667, "flexDirection": "column", "padding": 8, "gap": 4 },
        "children": children
    });
    parse_dynamic_tree(&raw.to_string()).expect("valid tree")
}

fn tree() -> DynamicNode {
    tree_with_values(&[("2", "ab\u{4f60}"), ("3", "cd"), ("4", "e")])
}

fn call(uid: &str, method: &str, kind: InputEventType, value: &str) -> EditorCall {
    EditorCall {
        uid: uid.into(),
        method: method.into(),
        event: InputEvent {
            event_type: kind,
            value: value.into(),
        },
    }
}

#[test]
fn selection_keyboard_and_bounds() {
    let tree = tree();
    let mut editor = InputEditor::new();
    editor.focus_uid(&tree, "2").expect("focus");
    assert_eq!(editor.selection(), None);
    editor.set_caret(&tree, 2).expect("caret mid char boundary");
    assert_eq!(editor.cursor(), 2);

    editor
        .handle_key_extend(&tree, EditKey::Right)
        .expect("extend right");
    assert_eq!(editor.selection(), Some((2, 5)));
    assert_eq!(editor.cursor(), 5);
    editor
        .handle_key_extend(&tree, EditKey::Left)
        .expect("shrink back");
    assert_eq!(editor.selection(), None);
    assert_eq!(editor.cursor(), 2);

    editor
        .handle_key_extend(&tree, EditKey::Left)
        .expect("extend left");
    assert_eq!(editor.selection(), Some((1, 2)));
    assert_eq!(editor.cursor(), 1);
    editor
        .handle_key_extend(&tree, EditKey::Left)
        .expect("extend left two");
    assert_eq!(editor.selection(), Some((0, 2)));
    assert_eq!(editor.cursor(), 0);
    editor
        .handle_key_extend(&tree, EditKey::Left)
        .expect("boundary left");
    assert_eq!(editor.selection(), Some((0, 2)));
    assert_eq!(editor.cursor(), 0);
    editor
        .handle_key_extend(&tree, EditKey::End)
        .expect("extend end");
    assert_eq!(editor.selection(), Some((2, 5)));
    assert_eq!(editor.cursor(), 5);
    editor
        .handle_key_extend(&tree, EditKey::Home)
        .expect("extend home");
    assert_eq!(editor.selection(), Some((0, 2)));
    assert_eq!(editor.cursor(), 0);

    editor
        .handle_key(&tree, EditKey::Right)
        .expect("collapse right");
    assert_eq!(editor.selection(), None);
    assert_eq!(editor.cursor(), 2);
    editor
        .handle_key_extend(&tree, EditKey::Right)
        .expect("select 2..5");
    assert_eq!(editor.selection(), Some((2, 5)));
    assert_eq!(editor.cursor(), 5);
    editor
        .handle_key(&tree, EditKey::Left)
        .expect("collapse left");
    assert_eq!(editor.selection(), None);
    assert_eq!(editor.cursor(), 2);
    editor
        .handle_key_extend(&tree, EditKey::Left)
        .expect("select 1..2");
    editor
        .handle_key(&tree, EditKey::Right)
        .expect("collapse right");
    assert_eq!(editor.selection(), None);
    assert_eq!(editor.cursor(), 2);

    editor
        .set_selection(&tree, 1, 5)
        .expect("normalized selection");
    assert_eq!(editor.selection(), Some((1, 5)));
    assert_eq!(editor.cursor(), 5);
    editor
        .set_selection(&tree, 5, 0)
        .expect("reversed selection");
    assert_eq!(editor.selection(), Some((0, 5)));
    assert_eq!(editor.cursor(), 0);
    editor
        .handle_key(&tree, EditKey::Home)
        .expect("collapse home");
    assert_eq!(editor.selection(), None);
    assert_eq!(editor.cursor(), 0);
    editor.set_selection(&tree, 0, 5).expect("select again");
    editor
        .handle_key(&tree, EditKey::End)
        .expect("collapse end");
    assert_eq!(editor.selection(), None);
    assert_eq!(editor.cursor(), 5);

    editor.select_all(&tree).expect("select all");
    assert_eq!(editor.selection(), Some((0, 5)));
    assert_eq!(editor.cursor(), 5);

    let empty_tree = tree_with_values(&[("2", "")]);
    let mut empty = InputEditor::new();
    empty.focus_uid(&empty_tree, "2").expect("focus empty");
    empty.select_all(&empty_tree).expect("select all empty");
    assert_eq!(empty.selection(), None);
    assert_eq!(empty.cursor(), 0);

    editor.set_caret(&tree, 2).expect("reset caret");
    editor.set_selection(&tree, 0, 2).expect("reset selection");
    for bad in [3usize, 6usize] {
        assert!(matches!(
            editor.set_caret(&tree, bad),
            Err(DynamicError::Input(_))
        ));
    }
    for (anchor, head) in [(0, 3), (1, 4), (3, 5), (0, 6)] {
        assert!(matches!(
            editor.set_selection(&tree, anchor, head),
            Err(DynamicError::Input(_))
        ));
    }
    assert_eq!(editor.selection(), Some((0, 2)));
    assert_eq!(editor.cursor(), 2);

    editor.ime_preedit("ni", None).expect("preedit precedence");
    editor
        .select_all(&tree)
        .expect("select all ignored while composing");
    editor
        .handle_key_extend(&tree, EditKey::Right)
        .expect("extend ignored while composing");
    assert_eq!(editor.selection(), Some((0, 2)));
    assert_eq!(editor.cursor(), 2);
    assert!(editor.preedit().is_some());
    editor.ime_cancel();
}

#[test]
fn selection_editing_replaces_and_deletes() {
    let tree = tree();
    let mut editor = InputEditor::new();
    editor.focus_uid(&tree, "2").expect("focus");
    editor.set_selection(&tree, 1, 5).expect("select b你");
    let replaced = editor.insert_text(&tree, "X").expect("replace selection");
    assert!(replaced.value_changed);
    assert_eq!(
        replaced.calls,
        vec![call("2", "onInput", InputEventType::Input, "aX")]
    );
    assert_eq!(editor.value(), "aX");
    assert_eq!(editor.cursor(), 2);
    assert_eq!(editor.selection(), None);
    assert_eq!(editor.preedit(), None);

    let mut back = InputEditor::new();
    back.focus_uid(&tree, "2").expect("focus back");
    back.set_selection(&tree, 0, 2).expect("select ab");
    let deleted = back
        .handle_key(&tree, EditKey::Backspace)
        .expect("delete selection");
    assert_eq!(
        deleted.calls,
        vec![call("2", "onInput", InputEventType::Input, "\u{4f60}")]
    );
    assert_eq!(back.value(), "\u{4f60}");
    assert_eq!(back.cursor(), 0);
    assert_eq!(back.selection(), None);

    let mut delete = InputEditor::new();
    delete.focus_uid(&tree, "2").expect("focus delete");
    delete.set_selection(&tree, 2, 5).expect("select cjk");
    let deleted = delete
        .handle_key(&tree, EditKey::Delete)
        .expect("delete selection");
    assert_eq!(
        deleted.calls,
        vec![call("2", "onInput", InputEventType::Input, "ab")]
    );
    assert_eq!(delete.value(), "ab");
    assert_eq!(delete.cursor(), 2);
    assert_eq!(delete.selection(), None);

    let mut ime = InputEditor::new();
    ime.focus_uid(&tree, "2").expect("focus ime");
    ime.set_selection(&tree, 1, 5).expect("select b你");
    ime.ime_preedit("ni", None).expect("preedit preserves");
    assert_eq!(ime.value(), "ab\u{4f60}");
    assert_eq!(ime.cursor(), 5);
    assert_eq!(ime.selection(), Some((1, 5)));
    assert_eq!(ime.preedit().map(|p| p.text.as_str()), Some("ni"));
    let committed = ime.ime_commit(&tree, "\u{597d}").expect("commit replaces");
    assert!(committed.value_changed);
    assert_eq!(
        committed.calls,
        vec![call("2", "onInput", InputEventType::Input, "a\u{597d}")]
    );
    assert_eq!(ime.value(), "a\u{597d}");
    assert_eq!(ime.cursor(), 4);
    assert_eq!(ime.selection(), None);
    assert_eq!(ime.preedit(), None);

    let mut cancel = InputEditor::new();
    cancel.focus_uid(&tree, "2").expect("focus cancel");
    cancel.set_selection(&tree, 0, 2).expect("select ab");
    cancel.ime_preedit("ni", None).expect("preedit");
    assert_eq!(cancel.selection(), Some((0, 2)));
    assert!(cancel.ime_cancel());
    assert_eq!(cancel.value(), "ab\u{4f60}");
    assert_eq!(cancel.cursor(), 2);
    assert_eq!(cancel.selection(), Some((0, 2)));
    assert_eq!(cancel.preedit(), None);

    let full = "a".repeat(1024);
    let full_tree = tree_with_values(&[("2", &full)]);
    let mut boundary = InputEditor::new();
    boundary.focus_uid(&full_tree, "2").expect("focus full");
    boundary.select_all(&full_tree).expect("select full");
    let shrunk = boundary
        .insert_text(&full_tree, "bc")
        .expect("replace within cap");
    assert_eq!(shrunk.calls[0].event.value, "bc");
    assert_eq!(boundary.value(), "bc");
    boundary.set_selection(&full_tree, 0, 1).expect("select b");
    let fits = boundary
        .insert_text(&full_tree, &"x".repeat(1023))
        .expect("exact cap");
    assert_eq!(fits.calls[0].event.value.len(), 1024);
    boundary
        .set_selection(&full_tree, 0, 1)
        .expect("select first");
    let before = boundary.value().to_string();
    let over = boundary.insert_text(&full_tree, &"x".repeat(1024));
    assert!(matches!(over, Err(DynamicError::Input(_))));
    assert_eq!(boundary.value(), before);
    assert_eq!(boundary.selection(), Some((0, 1)));

    let mut errors = InputEditor::new();
    errors.focus_uid(&tree, "2").expect("focus errors");
    errors.insert_text(&tree, "x").expect("history seed");
    let before_value = errors.value().to_string();
    let before_cursor = errors.cursor();
    assert!(matches!(
        errors.insert_text(&tree, "a\u{0}b"),
        Err(DynamicError::Input(_))
    ));
    assert!(matches!(
        errors.insert_text(&tree, &"z".repeat(1025)),
        Err(DynamicError::Input(_))
    ));
    assert_eq!(errors.value(), before_value);
    assert_eq!(errors.cursor(), before_cursor);
    errors.undo(&tree).expect("undo after errors");
    assert_eq!(errors.value(), "ab\u{4f60}");
}

#[test]
fn history_coalesces_plain_typing_and_breaks() {
    let tree = tree();
    let mut editor = InputEditor::new();
    editor.focus_uid(&tree, "2").expect("focus");
    editor.insert_text(&tree, "x").expect("x");
    editor.insert_text(&tree, "y").expect("y");
    editor.insert_text(&tree, "z").expect("z");
    assert_eq!(editor.value(), "ab\u{4f60}xyz");
    let undo = editor.undo(&tree).expect("undo group");
    assert!(undo.value_changed);
    assert_eq!(
        undo.calls,
        vec![call("2", "onInput", InputEventType::Input, "ab\u{4f60}")]
    );
    assert_eq!(editor.value(), "ab\u{4f60}");
    assert_eq!(editor.cursor(), 5);
    let redo = editor.redo(&tree).expect("redo group");
    assert!(redo.value_changed);
    assert_eq!(redo.calls[0].event.value, "ab\u{4f60}xyz");
    assert_eq!(editor.value(), "ab\u{4f60}xyz");
    assert_eq!(editor.cursor(), 8);

    editor
        .handle_key(&tree, EditKey::Left)
        .expect("movement breaks");
    editor.insert_text(&tree, "Q").expect("Q after movement");
    assert_eq!(editor.value(), "ab\u{4f60}xyQz");
    editor.undo(&tree).expect("undo Q only");
    assert_eq!(editor.value(), "ab\u{4f60}xyz");
    assert_eq!(editor.cursor(), 7);
    editor.undo(&tree).expect("undo original group");
    assert_eq!(editor.value(), "ab\u{4f60}");

    editor.insert_text(&tree, "x").expect("x");
    editor.insert_text(&tree, "y").expect("y");
    editor
        .handle_key(&tree, EditKey::Backspace)
        .expect("backspace breaks");
    assert_eq!(editor.value(), "ab\u{4f60}x");
    editor.insert_text(&tree, "z").expect("z");
    assert_eq!(editor.value(), "ab\u{4f60}xz");
    editor.undo(&tree).expect("undo z");
    assert_eq!(editor.value(), "ab\u{4f60}x");
    editor.undo(&tree).expect("undo backspace");
    assert_eq!(editor.value(), "ab\u{4f60}xy");
    editor.undo(&tree).expect("undo xy group");
    assert_eq!(editor.value(), "ab\u{4f60}");

    editor.insert_text(&tree, "x").expect("x");
    editor.set_selection(&tree, 0, 2).expect("selection breaks");
    editor.insert_text(&tree, "Z").expect("replace breaks");
    assert_eq!(editor.value(), "Z\u{4f60}x");
    editor.undo(&tree).expect("undo replacement");
    assert_eq!(editor.value(), "ab\u{4f60}x");
    assert_eq!(editor.selection(), Some((0, 2)));
    editor.undo(&tree).expect("undo x group");
    assert_eq!(editor.value(), "ab\u{4f60}");

    editor.insert_text(&tree, "x").expect("x");
    editor.ime_preedit("ni", None).expect("preedit breaks");
    assert!(editor.ime_cancel());
    editor.ime_preedit("ni", None).expect("preedit again");
    assert_eq!(editor.value(), "ab\u{4f60}x");
    assert!(editor.ime_cancel());
    editor.insert_text(&tree, "y").expect("y after cancel");
    editor.undo(&tree).expect("undo y only");
    assert_eq!(editor.value(), "ab\u{4f60}x");
    editor.undo(&tree).expect("undo x group");
    assert_eq!(editor.value(), "ab\u{4f60}");

    editor.insert_text(&tree, "x").expect("x");
    editor.ime_preedit("ni", None).expect("preedit");
    editor.ime_commit(&tree, "\u{4f60}").expect("commit");
    assert_eq!(editor.value(), "ab\u{4f60}x\u{4f60}");
    editor.insert_text(&tree, "y").expect("y after commit");
    editor.undo(&tree).expect("undo y");
    assert_eq!(editor.value(), "ab\u{4f60}x\u{4f60}");
    editor.undo(&tree).expect("undo commit");
    assert_eq!(editor.value(), "ab\u{4f60}x");
    editor.undo(&tree).expect("undo x");
    assert_eq!(editor.value(), "ab\u{4f60}");

    editor.insert_text(&tree, "x").expect("x");
    editor
        .set_caret(&tree, editor.value().len())
        .expect("caret break");
    editor.insert_text(&tree, "y").expect("y");
    editor.undo(&tree).expect("undo y only");
    assert_eq!(editor.value(), "ab\u{4f60}x");
    editor.undo(&tree).expect("undo x group");
    assert_eq!(editor.value(), "ab\u{4f60}");

    editor.insert_text(&tree, "x").expect("x");
    editor.insert_text(&tree, "y").expect("y");
    editor.undo(&tree).expect("undo xy");
    editor.insert_text(&tree, "z").expect("z after undo");
    editor.insert_text(&tree, "w").expect("w coalesces with z");
    assert_eq!(editor.value(), "ab\u{4f60}zw");
    assert!(!editor.redo(&tree).expect("redo cleared").value_changed);
    assert_eq!(editor.value(), "ab\u{4f60}zw");
    editor.undo(&tree).expect("undo zw group");
    assert_eq!(editor.value(), "ab\u{4f60}");

    let mut blur = InputEditor::new();
    blur.focus_uid(&tree, "2").expect("focus blur");
    blur.insert_text(&tree, "x").expect("x");
    blur.blur(&tree);
    blur.focus_uid(&tree, "2").expect("refocus");
    blur.insert_text(&tree, "y").expect("y");
    assert_eq!(blur.value(), "ab\u{4f60}y");
    blur.undo(&tree).expect("undo y");
    assert_eq!(blur.value(), "ab\u{4f60}");
}

#[test]
fn history_is_per_input_bounded_and_restores_snapshots() {
    let tree = tree();
    let mut editor = InputEditor::new();
    editor.focus_uid(&tree, "2").expect("focus");
    editor
        .set_selection(&tree, 5, 0)
        .expect("cursor at selection start");
    editor.insert_text(&tree, "Z").expect("replace");
    editor.undo(&tree).expect("undo replacement");
    assert_eq!(editor.value(), "ab\u{4f60}");
    assert_eq!(editor.cursor(), 0);
    assert_eq!(editor.selection(), Some((0, 5)));

    editor
        .set_selection(&tree, 0, 5)
        .expect("cursor at selection end");
    editor.insert_text(&tree, "Z").expect("replace");
    editor.undo(&tree).expect("undo replacement");
    assert_eq!(editor.value(), "ab\u{4f60}");
    assert_eq!(editor.cursor(), 5);
    assert_eq!(editor.selection(), Some((0, 5)));

    editor.set_caret(&tree, 5).expect("caret");
    editor.insert_text(&tree, "x").expect("edit uid2");
    let updated2 = tree_with_values(&[("2", "ab\u{4f60}x"), ("3", "cd")]);
    editor.focus_uid(&updated2, "3").expect("focus uid3");
    editor.insert_text(&updated2, "y").expect("edit uid3");
    let updated3 = tree_with_values(&[("2", "ab\u{4f60}x"), ("3", "cdy")]);
    editor.focus_uid(&updated3, "2").expect("back uid2");
    assert_eq!(editor.value(), "ab\u{4f60}x");
    editor.undo(&updated3).expect("undo uid2");
    assert_eq!(editor.value(), "ab\u{4f60}");
    editor.undo(&updated3).expect("uid2 exhausted");
    assert_eq!(editor.value(), "ab\u{4f60}");
    editor.redo(&updated3).expect("redo uid2");
    assert_eq!(editor.value(), "ab\u{4f60}x");
    editor.focus_uid(&updated3, "3").expect("uid3 again");
    editor.undo(&updated3).expect("undo uid3");
    assert_eq!(editor.value(), "cd");

    let empty_tree = tree_with_values(&[("2", "")]);
    let mut bounded = InputEditor::new();
    bounded.focus_uid(&empty_tree, "2").expect("focus bounded");
    for index in 0..70usize {
        bounded.insert_text(&empty_tree, "a").expect("insert");
        let len = bounded.value().len();
        bounded.set_caret(&empty_tree, len).expect("break group");
        let _ = index;
    }
    assert_eq!(bounded.value().len(), 70);
    let mut undos = 0usize;
    while bounded.undo(&empty_tree).expect("undo step").value_changed {
        undos += 1;
    }
    assert_eq!(undos, MAX_HISTORY_ENTRIES);
    assert_eq!(bounded.value().len(), 6);

    let big = "a".repeat(1024);
    let big_tree = tree_with_values(&[("2", &big)]);
    let mut bytes = InputEditor::new();
    bytes.focus_uid(&big_tree, "2").expect("focus big");
    for _ in 0..70 {
        bytes.set_selection(&big_tree, 0, 1).expect("select first");
        bytes.insert_text(&big_tree, "b").expect("replace first");
        bytes
            .set_selection(&big_tree, 0, 1)
            .expect("select first again");
        bytes.insert_text(&big_tree, "a").expect("replace back");
    }
    assert_eq!(bytes.value().len(), 1024);
    let mut big_undos = 0usize;
    while bytes.undo(&big_tree).expect("big undo").value_changed {
        big_undos += 1;
        assert_eq!(bytes.value().len(), 1024);
    }
    assert_eq!(big_undos, MAX_HISTORY_ENTRIES);
    assert_eq!(MAX_HISTORY_BYTES, MAX_HISTORY_ENTRIES * 1024);

    let mut noop = InputEditor::new();
    noop.focus_uid(&tree, "2").expect("focus noop");
    noop.handle_key(&tree, EditKey::Home).expect("home");
    noop.handle_key(&tree, EditKey::Backspace)
        .expect("boundary backspace");
    noop.insert_text(&tree, "").expect("empty insert");
    assert!(!noop.undo(&tree).expect("no history").value_changed);
    noop.insert_text(&tree, "x").expect("x");
    assert!(noop.undo(&tree).expect("undo x").value_changed);
    assert_eq!(noop.value(), "ab\u{4f60}");

    let mut ext = InputEditor::new();
    ext.focus_uid(&tree, "2").expect("focus ext");
    ext.insert_text(&tree, "x").expect("history uid2");
    ext.set_selection(&tree, 0, 2).expect("selection to clear");
    let external = tree_with_values(&[("2", "EXT"), ("3", "cd")]);
    assert!(ext.reconcile(&external));
    assert_eq!(ext.value(), "EXT");
    assert_eq!(ext.cursor(), 3);
    assert_eq!(ext.selection(), None);
    assert_eq!(ext.preedit(), None);
    assert!(!ext.undo(&external).expect("history cleared").value_changed);
    ext.focus_uid(&tree, "3").expect("focus uid3");
    ext.insert_text(&tree, "y").expect("history uid3");
    ext.focus_uid(&external, "2").expect("focus uid2 external");
    let same_tree = tree_with_values(&[("2", "EXT"), ("3", "cdy")]);
    ext.focus_uid(&same_tree, "3").expect("focus uid3 again");
    ext.focus_uid(&same_tree, "3").expect("same uid focus");
    ext.set_selection(&same_tree, 0, 1).expect("selection");
    assert!(!ext.reconcile(&same_tree));
    assert_eq!(ext.selection(), Some((0, 1)));
    ext.undo(&same_tree).expect("uid3 history survives");
    assert_eq!(ext.value(), "cd");
}
