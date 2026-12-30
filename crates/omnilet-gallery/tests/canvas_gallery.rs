mod common;

use common::*;
use omnilet_hmi_render::dynamic::DynamicNode;

fn fnv1a(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn find_canvas_uid(node: &DynamicNode) -> Option<String> {
    if matches!(node.role, omnilet_displaylist::NodeRole::Canvas) {
        return Some(node.uid.clone());
    }
    node.children.iter().find_map(find_canvas_uid)
}

#[test]
fn gallery_has_two_groups_and_fifteen_unique_sections() {
    let mut session = load_gallery_session();
    assert_eq!(state_json(&session)["activeGroup"], "functional");
    assert_eq!(state_json(&session)["activeSection"], "layout");
    let functional = [
        ("selectLayout", "layout", "Layout: flex row and column"),
        ("selectText", "text", "Text display: sizes and colors"),
        ("selectButtons", "buttons", "Buttons: tap counter and event echo"),
        ("selectLists", "lists", "Conditional panel visible"),
        ("selectState", "state", "Reactive count: 0"),
        ("selectInput", "input", "Shortcuts: selection, undo, redo, word move, clipboard"),
        ("selectUpdates", "updates", "Partial update note: ready"),
    ];
    for (method, name, marker) in functional {
        tap_method(&mut session, method);
        assert_eq!(state_json(&session)["activeSection"], name);
        assert!(tree_has_text(session.tree(), marker), "missing {marker}");
        assert!(tree_has_text(session.tree(), &format!("Gallery section: {name}")));
    }
    let canvas = [
        ("selectHello", "hello", "Canvas hello: gradient circle"),
        ("selectColors", "colors", "Canvas colors: solid alpha"),
        ("selectPaths", "paths", "Canvas paths: arcs ellipses"),
        ("selectTransform", "transform", "Canvas transform: static transforms"),
        ("selectFont", "font", "Canvas font: regular bold"),
        ("selectAlign", "align", "Canvas align: left center"),
        ("selectStress", "stress", "Canvas stress: ruler circles"),
        ("selectPointer", "pointer", "Canvas pointer: hover press"),
    ];
    tap_method(&mut session, "selectGroupCanvas");
    assert_eq!(state_json(&session)["activeGroup"], "canvas");
    assert_eq!(state_json(&session)["activeSection"], "hello");
    for (index, (method, name, marker)) in canvas.iter().enumerate() {
        tap_method(&mut session, method);
        assert_eq!(state_json(&session)["activeSection"], *name);
        assert!(tree_has_text(session.tree(), marker), "missing {marker}");
        assert!(tree_has_text(session.tree(), &format!("Gallery section: {name}")));
        let other = canvas[(index + 1) % canvas.len()].2;
        assert!(!tree_has_text(session.tree(), other), "leaked {other}");
    }
    tap_method(&mut session, "selectGroupFunctional");
    assert_eq!(state_json(&session)["activeGroup"], "functional");
    assert_eq!(state_json(&session)["activeSection"], "layout");
}

#[test]
fn canvas_pages_have_deterministic_initial_frames() {
    let sections = [
        ("selectHello", "hello"),
        ("selectColors", "colors"),
        ("selectPaths", "paths"),
        ("selectTransform", "transform"),
        ("selectFont", "font"),
        ("selectAlign", "align"),
        ("selectStress", "stress"),
        ("selectPointer", "pointer"),
    ];
    let mut hashes = Vec::new();
    for (method, name) in sections {
        let mut session = load_gallery_session();
        tap_method(&mut session, "selectGroupCanvas");
        tap_method(&mut session, method);
        let pixels = session.frame_rgba();
        assert_eq!(pixels.len(), 1024 * 712 * 4, "{name} size");
        hashes.push(fnv1a(pixels));
    }
    let expected = [
        "c93f9e9edcd4e057",
        "9333a8a725674423",
        "d41d65dde0231b08",
        "0c500b19c2fb0cf6",
        "587130aefcff1f82",
        "bf370deb21879450",
        "8d45b4070539258e",
        "73282181154dc867",
    ];
    assert_eq!(hashes, expected);
}

#[test]
fn transform_animation_is_paused_until_toggle_and_tick_changes_frame() {
    let mut session = load_gallery_session();
    tap_method(&mut session, "selectGroupCanvas");
    tap_method(&mut session, "selectTransform");
    assert!(!session.wants_animation_frame().expect("idle check"));
    let before = session.frame_rgba().to_vec();
    tap_method(&mut session, "toggleTransformAnimate");
    assert!(session.wants_animation_frame().expect("pending after toggle"));
    let frame = session.animation_tick(16).expect("tick").expect("animation frame");
    assert!(!frame.damage_rects.is_empty());
    let after = session.frame_rgba().to_vec();
    assert_ne!(before, after, "transform frame changed after tick");
    tap_method(&mut session, "toggleTransformAnimate");
    assert!(!session.wants_animation_frame().expect("idle after off"));
}

#[test]
fn stress_page_has_idle_hud_and_controls_redraw() {
    let mut session = load_gallery_session();
    tap_method(&mut session, "selectGroupCanvas");
    tap_method(&mut session, "selectStress");
    assert!(tree_has_text(session.tree(), "HUD idle"));
    assert!(tree_has_text(session.tree(), "Stress count: 32"));
    let before = session.frame_rgba().to_vec();
    tap_method(&mut session, "toggleStressShapes");
    let shapes_off = session.frame_rgba().to_vec();
    assert_ne!(before, shapes_off, "shape toggle redraws canvas");
    tap_method(&mut session, "cycleStressCount");
    assert!(tree_has_text(session.tree(), "Stress count: 48"));
    tap_method(&mut session, "toggleStressAnimate");
    assert!(session.wants_animation_frame().expect("stress animate pending"));
    let tick = session.animation_tick(16).expect("stress tick").expect("frame");
    assert!(!tick.damage_rects.is_empty());
    tap_method(&mut session, "toggleStressAnimate");
    assert!(!session.wants_animation_frame().expect("stress idle after off"));
}

#[test]
fn pointer_page_reacts_to_pointer_events() {
    let mut session = load_gallery_session();
    tap_method(&mut session, "selectGroupCanvas");
    tap_method(&mut session, "selectPointer");
    assert!(tree_has_text(session.tree(), "Pointer: idle"));
    let uid = find_canvas_uid(session.tree()).expect("canvas node");
    let (cx, cy) = node_center(&session, &uid);
    let initial = session.frame_rgba().to_vec();
    session.pointer_move(cx, cy).expect("move");
    assert_eq!(state_json(&session)["pointerStatus"], "Pointer: hover");
    session.pointer_down(cx, cy).expect("down");
    assert_eq!(state_json(&session)["pointerStatus"], "Pointer: down");
    session.pointer_move(cx + 12.0, cy + 8.0).expect("drag");
    assert_eq!(state_json(&session)["pointerStatus"], "Pointer: drag");
    assert_eq!(state_json(&session)["pointerDx"], 12);
    assert_eq!(state_json(&session)["pointerDy"], 8);
    session.pointer_up(cx + 12.0, cy + 8.0).expect("up");
    assert_eq!(state_json(&session)["pointerStatus"], "Pointer: up");
    assert!(tree_has_text(session.tree(), "Pointer: up"));
    let after = session.frame_rgba().to_vec();
    assert_ne!(initial, after, "pointer canvas redraw changed pixels");
}
