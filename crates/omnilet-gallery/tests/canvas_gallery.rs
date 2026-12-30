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
        "31f253cd2650663f",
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


fn leaf_texts(node: &DynamicNode, out: &mut Vec<String>) {
    if let Some(text) = &node.text {
        out.push(text.clone());
    }
    for child in &node.children {
        leaf_texts(child, out);
    }
}

fn has_exact_text(node: &DynamicNode, text: &str) -> bool {
    let mut leaves = Vec::new();
    leaf_texts(node, &mut leaves);
    leaves.iter().any(|leaf| leaf == text)
}

fn load_stress() -> omnilet_hmi_host::session::DynamicSession {
    let mut session = load_gallery_session();
    tap_method(&mut session, "selectGroupCanvas");
    tap_method(&mut session, "selectStress");
    let _ = session.take_perf_reset().expect("consume page switch reset");
    session
}

#[test]
fn stress_hud_idle_off_and_formatting_vectors() {
    let mut session = load_gallery_session();
    tap_method(&mut session, "selectGroupCanvas");
    tap_method(&mut session, "selectStress");
    assert!(has_exact_text(session.tree(), "HUD idle"));
    let _ = session.take_perf_reset().expect("consume page switch reset");
    tap_method(&mut session, "toggleStressHud");
    assert!(has_exact_text(session.tree(), "HUD off"));
    assert!(!session.wants_animation_frame().expect("no rAF when HUD off"));
    assert!(session.take_perf_reset().expect("hud toggle reset"));
    assert!(!session.take_perf_reset().expect("reset clears once"));
    tap_method(&mut session, "toggleStressHud");
    assert!(has_exact_text(session.tree(), "HUD idle"));

    let native_metrics = r#"{"mode":"native","backend":"hmi-cpu-skia","width":760,"height":420,"dpr":1,"active":true,"frames":12,"fps":60,"frameMsP50":16,"frameMsP95":20,"workMsP50":2,"workMsP95":4,"renderMsP50":5,"renderMsP95":7,"rasterMsP50":3,"rasterMsP95":5}"#;
    session.set_perf_metrics(native_metrics).expect("inject native metrics");
    tap_method(&mut session, "toggleStressAnimate");
    assert!(session.wants_animation_frame().expect("animation pending"));
    let _ = session.take_perf_reset().expect("animate start reset");
    let frame = session.animation_tick(16).expect("tick").expect("frame");
    assert!(!frame.full_redraw);
    assert!(frame.damage_rects.iter().all(|rect| !(rect.x == 0 && rect.y == 0 && rect.width == 1024 && rect.height == 712)));
    let expected_native = "HUD native/hmi-cpu-skia 760x420@1 FPS 60 frame 16/20ms work 2/4ms render 5/7ms raster 3/5ms";
    assert!(has_exact_text(session.tree(), expected_native), "{:?}", {
        let mut leaves = Vec::new();
        leaf_texts(session.tree(), &mut leaves);
        leaves
    });

    let web_metrics = r#"{"mode":"web","backend":"browser","width":760,"height":420,"dpr":1,"active":true,"frames":4,"fps":30,"frameMsP50":16,"frameMsP95":18,"workMsP50":2,"workMsP95":3,"renderMsP50":null,"renderMsP95":null,"rasterMsP50":null,"rasterMsP95":null}"#;
    session.set_perf_metrics(web_metrics).expect("inject web metrics");
    let _ = session.animation_tick(32).expect("tick 32").expect("frame");
    let _ = session.animation_tick(100).expect("tick 100").expect("frame");
    assert!(has_exact_text(session.tree(), expected_native), "HUD throttled below 250ms");
    let _ = session.animation_tick(300).expect("tick 300").expect("frame");
    let expected_web = "HUD web/browser 760x420@1 FPS 30 frame 16/18ms work 2/3ms render n/a raster n/a";
    assert!(has_exact_text(session.tree(), expected_web));

    tap_method(&mut session, "toggleStressAnimate");
    assert!(!session.wants_animation_frame().expect("animation stopped"));
    assert!(has_exact_text(session.tree(), "HUD idle"));
    assert!(session.take_perf_reset().expect("animate stop reset"));
    assert!(!session.take_perf_reset().expect("reset clears once"));
}

#[test]
fn stress_settings_toggle_resets_perf_and_pointer_does_not() {
    let mut session = load_stress();
    tap_method(&mut session, "toggleStressShapes");
    assert!(session.take_perf_reset().expect("shapes reset"));
    assert!(!session.take_perf_reset().expect("reset clears once"));
    tap_method(&mut session, "cycleStressCount");
    assert!(session.take_perf_reset().expect("count reset"));
    tap_method(&mut session, "toggleStressAnimate");
    assert!(session.take_perf_reset().expect("animate start reset"));
    assert!(session.wants_animation_frame().expect("pending"));
    let _ = session.animation_tick(16).expect("tick").expect("frame");
    tap_method(&mut session, "toggleStressAnimate");
    assert!(session.take_perf_reset().expect("animate stop reset"));
    assert!(!session.wants_animation_frame().expect("idle after stop"));
    assert!(has_exact_text(session.tree(), "HUD idle"));

    let mut pointer = load_gallery_session();
    tap_method(&mut pointer, "selectGroupCanvas");
    tap_method(&mut pointer, "selectPointer");
    let _ = pointer.take_perf_reset().expect("consume switch reset");
    let uid = find_canvas_uid(pointer.tree()).expect("canvas node");
    let (cx, cy) = node_center(&pointer, &uid);
    pointer.pointer_move(cx, cy).expect("move");
    pointer.pointer_down(cx, cy).expect("down");
    pointer.pointer_move(cx + 4.0, cy + 2.0).expect("drag");
    pointer.pointer_up(cx + 4.0, cy + 2.0).expect("up");
    assert!(!pointer.take_perf_reset().expect("pointer leaves reset clear"));
}

#[test]
fn perf_backend_labels_and_host_snapshot_json_shape() {
    use omnilet_gallery::anim_loop::{HostPerf, backend_label, idle_metrics_json, metrics_json};
    assert_eq!(backend_label("cef"), "cef-osr");
    assert_eq!(backend_label("wkwebview"), "wkwebview");
    assert_eq!(backend_label("browser"), "browser");
    assert_eq!(backend_label("unknown"), "browser");
    let mut host = HostPerf::new();
    host.record_tick(100, 99.0, 99.0);
    host.record_tick(116, 2.0, 3.0);
    let json = metrics_json(&host.snapshot(), "native", "hmi-cpu-skia", 760, 420, 1.0, true);
    let value: serde_json::Value = serde_json::from_str(&json).expect("metrics json");
    assert_eq!(value["mode"], "native");
    assert_eq!(value["backend"], "hmi-cpu-skia");
    assert_eq!(value["width"], 760);
    assert_eq!(value["height"], 420);
    assert_eq!(value["dpr"], 1.0);
    assert_eq!(value["active"], true);
    assert_eq!(value["frames"], 1);
    assert_eq!(value["frameMsP50"], 16.0);
    assert_eq!(value["renderMsP50"], 5.0);
    let idle: serde_json::Value = serde_json::from_str(&idle_metrics_json(
        "native", "hmi-cpu-skia", 760, 420, 1.0,
    ))
    .expect("idle json");
    assert_eq!(idle["active"], false);
    assert_eq!(idle["frames"], 0);
    assert!(idle["fps"].is_null());
    host.reset();
    assert_eq!(host.snapshot().frames, 0);
}
