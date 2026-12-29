mod common;

use common::{gallery_hmi_dir, input_uid, node_center};
use omnilet_gallery::native_view::NativeView;
use omnilet_gallery::GalleryError;
use omnilet_hmi_host::editor::EditKey;
use omnilet_hmi_host::host_input::{
    HostImeEvent, HostInputEvent, HostInputOutcome, HostModifiers, HostShortcut, HostWindowAction,
    ImeCursorArea,
};
use omnilet_hmi_host::keymap::{BindingKey, KeyChord};

fn focused_view() -> (NativeView, HostInputOutcome) {
    let mut view = NativeView::load(gallery_hmi_dir()).expect("load gallery view");
    view.tap_method("selectInput").expect("select input section");
    let uid = input_uid(view.session().tree(), 0).expect("first input");
    let (cx, cy) = node_center(view.session(), &uid);
    let outcome = view
        .handle(HostInputEvent::PointerTap { x: cx, y: cy })
        .expect("tap input");
    (view, outcome)
}

fn text(text: &str) -> HostInputEvent {
    HostInputEvent::Key {
        key: None,
        text: Some(text.to_string()),
        repeat: false,
    }
}

fn key(key: EditKey) -> HostInputEvent {
    HostInputEvent::Key {
        key: Some(key),
        text: None,
        repeat: false,
    }
}

fn chord(ch: char, modifiers: HostModifiers) -> HostInputEvent {
    HostInputEvent::Chord {
        chord: KeyChord::new(BindingKey::Char(ch), modifiers).expect("valid chord"),
        repeat: false,
    }
}

fn ctrl() -> HostModifiers {
    HostModifiers {
        control: true,
        ..Default::default()
    }
}

fn cmd() -> HostModifiers {
    HostModifiers {
        super_key: true,
        ..Default::default()
    }
}

#[cfg(target_os = "macos")]
#[test]
fn native_view_macos_uses_command_keymap_aliases() {
    let (mut view, _) = focused_view();
    view.handle(text("ab cd")).expect("type text");
    view.handle(chord('a', cmd())).expect("cmd+a");
    assert_eq!(view.session().editor().selection(), Some((0, 5)));
    view.handle(chord('c', cmd())).expect("cmd+c");
    view.handle(key(EditKey::End)).expect("end");
    view.handle(key(EditKey::Right)).expect("deselect");
    view.handle(chord('v', cmd())).expect("cmd+v");
    assert_eq!(common::state_json(view.session())["first"], "ab cdab cd");
    view.handle(chord('a', ctrl())).expect("ctrl+a still works");
    assert_eq!(view.session().editor().selection(), Some((0, 10)));
}

#[cfg(target_os = "linux")]
#[test]
fn native_view_linux_has_no_command_keymap_aliases() {
    let (mut view, _) = focused_view();
    view.handle(text("ab")).expect("type text");
    view.handle(chord('a', cmd())).expect("cmd+a ignored");
    assert_eq!(view.session().editor().selection(), None);
    view.handle(chord('a', ctrl())).expect("ctrl+a");
    assert_eq!(view.session().editor().selection(), Some((0, 2)));
}

#[test]
fn native_load_ok_and_fails_closed_on_missing_or_invalid_script() {
    let view = NativeView::load(gallery_hmi_dir()).expect("load compiled gallery HMI");
    assert_eq!(view.frame_rgba().len(), 1024 * 712 * 4);
    assert_eq!(
        common::state_json(view.session())["activeSection"],
        "layout"
    );

    let missing = NativeView::load(std::path::Path::new("/nonexistent/gallery-dir"));
    assert!(matches!(missing, Err(GalleryError::NativeLoad(_))));

    let empty_dir = std::env::temp_dir().join(format!(
        "omnilet-gallery-empty-{}",
        std::process::id()
    ));
    let pages = empty_dir.join("pages/index");
    std::fs::create_dir_all(&pages).expect("create temp dir");
    std::fs::write(pages.join("index.hmi.js"), "   \n").expect("write empty script");
    let empty = NativeView::load(&empty_dir);
    assert!(matches!(empty, Err(GalleryError::NativeLoad(_))));
    let _ = std::fs::remove_dir_all(&empty_dir);

    let invalid = NativeView::load_script("this is not valid javascript {{{");
    assert!(matches!(invalid, Err(GalleryError::NativeLoad(_))));
}

#[test]
fn native_input_tap_key_text_ime_confirm_focus_blur_and_caret_action() {
    let (mut view, focus_outcome) = focused_view();
    assert!(
        focus_outcome
            .actions
            .iter()
            .any(|a| matches!(a, HostWindowAction::SetImeAllowed(true)))
    );
    let caret = view.caret().expect("caret").expect("focused caret pixels");
    let expected_area = ImeCursorArea {
        x: caret.x,
        y: caret.y,
        width: caret.width,
        height: caret.height,
    };
    assert!(
        focus_outcome
            .actions
            .iter()
            .any(|a| matches!(a, HostWindowAction::SetImeCursorArea(area) if *area == expected_area)),
        "SetImeCursorArea must equal session caret pixels"
    );

    view.handle(text("A")).expect("type A");
    assert_eq!(common::state_json(view.session())["first"], "A");
    view.handle(HostInputEvent::Ime(HostImeEvent::Preedit {
        text: "ni".into(),
        cursor: Some(2),
    }))
    .expect("preedit");
    assert_eq!(view.session().editor().preedit().map(|p| p.text.as_str()), Some("ni"));
    view.handle(HostInputEvent::Ime(HostImeEvent::Commit("你".into())))
        .expect("commit");
    assert_eq!(common::state_json(view.session())["first"], "A你");
    view.handle(key(EditKey::Enter)).expect("confirm");
    let state = common::state_json(view.session());
    assert_eq!(state["lastEvent"], "confirm");
    assert_eq!(state["confirmCount"], 1);

    // Menu section tap via real pointer coordinates.
    let buttons_uid = common::find_tap_uid(view.session().tree(), "selectState")
        .expect("state menu button");
    let (bx, by) = node_center(view.session(), &buttons_uid);
    view.handle(HostInputEvent::PointerTap { x: bx, y: by })
        .expect("tap state menu");
    assert_eq!(common::state_json(view.session())["activeSection"], "state");
    view.tap_method("selectInput").expect("back to input");

    view.handle(HostInputEvent::Focused(false)).expect("blur window");
    let state = common::state_json(view.session());
    assert_eq!(state["lastEvent"], "blur");
    assert!(state["blurCount"].as_u64().unwrap_or(0) >= 1);
}

#[test]
fn native_edit_shortcuts_clipboard_word_move_and_keymap() {
    let (mut view, _) = focused_view();
    view.handle(text("ab cd")).expect("type text");
    assert_eq!(common::state_json(view.session())["first"], "ab cd");

    view.handle(HostInputEvent::Shortcut {
        shortcut: HostShortcut::Undo,
        repeat: false,
    })
    .expect("undo");
    assert_eq!(common::state_json(view.session())["first"], "");
    view.handle(HostInputEvent::Shortcut {
        shortcut: HostShortcut::Redo,
        repeat: false,
    })
    .expect("redo");
    assert_eq!(common::state_json(view.session())["first"], "ab cd");

    view.handle(HostInputEvent::Shortcut {
        shortcut: HostShortcut::SelectAll,
        repeat: false,
    })
    .expect("select all");
    assert_eq!(view.session().editor().selection(), Some((0, 5)));
    view.handle(chord('c', ctrl())).expect("copy");
    assert_eq!(
        view.session().editor().selected_text(),
        Some("ab cd")
    );
    // Move to end, paste duplicated text, then cut/word/edit paths.
    view.handle(key(EditKey::End)).expect("end");
    view.handle(key(EditKey::Right)).expect("deselect");
    view.handle(chord('v', ctrl())).expect("paste");
    assert_eq!(common::state_json(view.session())["first"], "ab cdab cd");
    view.handle(chord('a', ctrl())).expect("ctrl+a select all");
    view.handle(chord('x', ctrl())).expect("cut");
    assert_eq!(common::state_json(view.session())["first"], "");

    view.handle(HostInputEvent::Shortcut {
        shortcut: HostShortcut::Undo,
        repeat: false,
    })
    .expect("undo cut");
    view.handle(key(EditKey::End)).expect("end");
    view.handle(chord('v', ctrl())).expect("paste again");
    assert_eq!(
        common::state_json(view.session())["first"],
        "ab cdab cdab cdab cd"
    );
    // Word move: ctrl+Left jumps to start of the previous word.
    let word_left = KeyChord::new(BindingKey::Named(EditKey::Left), ctrl()).expect("chord");
    for expected in [18, 13] {
        view.handle(HostInputEvent::Chord {
            chord: word_left,
            repeat: false,
        })
        .expect("word left");
        assert_eq!(view.session().editor().cursor(), expected);
    }
}
