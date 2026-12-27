mod common;

use common::*;
use omnilet_hmi_host::host_input::{HostImeEvent, HostInputAdapter, HostInputEvent};

#[test]
fn gallery_sections_all_seven_switch_and_render_unique_content() {
    let mut session = load_gallery_session();
    let sections = [
        ("layout", "Layout: flex row and column"),
        ("text", "Text display: sizes and colors"),
        ("buttons", "Buttons: tap counter and event echo"),
        ("lists", "Conditional panel visible"),
        ("state", "Reactive count: 0"),
        ("input", "Shortcuts: selection, undo, redo, word move, clipboard"),
        ("updates", "Partial update note: ready"),
    ];
    assert_eq!(state_json(&session)["activeSection"], "layout");
    for (index, (name, marker)) in sections.iter().enumerate() {
        let method = format!(
            "select{}",
            match *name {
                "layout" => "Layout",
                "text" => "Text",
                "buttons" => "Buttons",
                "lists" => "Lists",
                "state" => "State",
                "input" => "Input",
                "updates" => "Updates",
                _ => unreachable!(),
            }
        );
        tap_method(&mut session, &method);
        assert_eq!(state_json(&session)["activeSection"], *name);
        assert!(
            tree_has_text(session.tree(), marker),
            "section {name} marker missing: {marker}"
        );
        assert!(tree_has_text(session.tree(), &format!("Gallery section: {name}")));
        let other = sections[(index + 1) % sections.len()].1;
        assert!(
            !tree_has_text(session.tree(), other),
            "section {name} leaked next section marker {other}"
        );
    }
}

#[test]
fn gallery_state_reactive_ref_computed_watch_and_buttons_lists() {
    let mut session = load_gallery_session();
    tap_method(&mut session, "selectState");
    tap_method(&mut session, "incState");
    let after_inc = state_json(&session);
    assert_eq!(after_inc["count"], 1);
    assert_eq!(after_inc["doubled"], 2);
    assert_eq!(after_inc["watchLog"], "0 -> 1");
    assert!(tree_has_text(session.tree(), "Computed doubled: 2"));
    assert!(tree_has_text(session.tree(), "Watch log: 0 -> 1"));
    tap_method(&mut session, "bumpRef");
    assert_eq!(state_json(&session)["counter"], 8);
    assert!(tree_has_text(session.tree(), "Ref counter: 8"));
    tap_method(&mut session, "resetState");
    let reset = state_json(&session);
    assert_eq!(reset["count"], 0);
    assert_eq!(reset["counter"], 0);
    assert_eq!(reset["doubled"], 0);

    tap_method(&mut session, "selectButtons");
    tap_method(&mut session, "incButton");
    tap_method(&mut session, "incButton");
    assert_eq!(state_json(&session)["tapCount"], 2);
    assert_eq!(state_json(&session)["clickEcho"], "increment");
    tap_method(&mut session, "echoButton");
    assert_eq!(state_json(&session)["clickEcho"], "tapped");
    tap_method(&mut session, "resetButton");
    assert_eq!(state_json(&session)["tapCount"], 0);
    assert_eq!(state_json(&session)["clickEcho"], "reset");

    tap_method(&mut session, "selectLists");
    tap_method(&mut session, "addItem");
    let added = state_json(&session);
    assert_eq!(added["itemCount"], 3);
    assert!(tree_has_text(session.tree(), "Item 3"));
    tap_method(&mut session, "removeItem");
    assert_eq!(state_json(&session)["itemCount"], 2);
    assert!(!tree_has_text(session.tree(), "Item 3"));
    tap_method(&mut session, "togglePanel");
    assert!(!tree_has_text(session.tree(), "Conditional panel visible"));
    tap_method(&mut session, "togglePanel");
    assert!(tree_has_text(session.tree(), "Conditional panel visible"));
}

#[test]
fn gallery_input_echo_ime_and_updates_paths() {
    let mut session = load_gallery_session();
    tap_method(&mut session, "selectInput");
    let first_uid = input_uid(session.tree(), 0).expect("first input");
    let (cx, cy) = node_center(&session, &first_uid);
    let mut adapter = HostInputAdapter::new();
    let focused = adapter
        .handle(&mut session, HostInputEvent::PointerTap { x: cx, y: cy })
        .expect("tap input");
    assert!(focused.input.is_some());
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key {
                key: None,
                text: Some("A".into()),
                repeat: false,
            },
        )
        .expect("type A");
    assert_eq!(state_json(&session)["first"], "A");
    assert!(tree_has_text(session.tree(), "Echo: input=A"));
    adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Preedit {
                text: "ni".into(),
                cursor: Some(2),
            }),
        )
        .expect("preedit");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Ime(HostImeEvent::Commit("你".into())),
        )
        .expect("commit");
    assert_eq!(state_json(&session)["first"], "A你");
    adapter
        .handle(
            &mut session,
            HostInputEvent::Key {
                key: Some(omnilet_hmi_host::editor::EditKey::Enter),
                text: None,
                repeat: false,
            },
        )
        .expect("confirm");
    let after_confirm = state_json(&session);
    assert_eq!(after_confirm["lastEvent"], "confirm");
    assert_eq!(after_confirm["confirmCount"], 1);
    assert_eq!(after_confirm["inputCount"], 2);

    tap_method(&mut session, "selectUpdates");
    tap_method(&mut session, "tickUpdate");
    assert_eq!(state_json(&session)["updatesCount"], 1);
    assert!(tree_has_text(session.tree(), "Updates: 1"));
    assert!(tree_has_text(session.tree(), "Partial update note: tick 1"));
    tap_method(&mut session, "resetUpdates");
    assert_eq!(state_json(&session)["updatesCount"], 0);
    assert!(tree_has_text(session.tree(), "Partial update note: reset"));
}
