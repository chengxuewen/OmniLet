//! Dump the native gallery layout tree for all 15 sections (two groups) or 10 interactive states as JSON.
//! Used by scripts/gallery_parity.py to compare native and web geometry/styles.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use omnilet_displaylist::{NodeRole, Op};
use omnilet_gallery::interactive_states::{STATE_SCENARIOS, apply_native, check_markers};
use omnilet_gallery::native_view::NativeView;
use omnilet_hmi_render::dynamic::DynamicNode;
use serde_json::{Value, json};

fn role_name(node: &DynamicNode) -> &'static str {
    if node.input.is_some() {
        return "input";
    }
    match node.role {
        NodeRole::Box => "box",
        NodeRole::Text => "text",
        NodeRole::Button => "button",
            NodeRole::Canvas => "canvas",
    }
}

fn dump_node(
    node: &DynamicNode,
    rects: &HashMap<&str, (i32, i32, u32, u32)>,
    text_rects: &HashMap<&str, (i32, i32, u32, u32)>,
) -> Value {
    let rect = rects
        .get(node.uid.as_str())
        .copied()
        .unwrap_or((0, 0, 0, 0));
    let has_text = node.text.is_some() || node.input.is_some();
    let text_rect = if node.text.is_some() {
        text_rects
            .get(node.uid.as_str())
            .map(|r| json!([r.0, r.1, r.2, r.3]))
            .unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    json!({
        "role": role_name(node),
        "text": node.text,
        "rect": [rect.0, rect.1, rect.2, rect.3],
        "text_rect": text_rect,
        "background": node.style.fill,
        "border_color": node.style.stroke,
        "border_width": node.style.stroke_width,
        "outline_width": 0,
        "outline_color": null,
        "text_color": if has_text { node.style.text_color.clone() } else { None },
        "font_size": if has_text { node.style.font_size } else { None },
        "children": node.children.iter().map(|c| dump_node(c, rects, text_rects)).collect::<Vec<_>>(),
    })
}

fn dump_current(view: &NativeView, frames_dir: Option<&PathBuf>, stem: &str) -> Value {
    let rects: HashMap<&str, (i32, i32, u32, u32)> = view
        .session()
        .frame()
        .nodes
        .iter()
        .map(|n| {
            (
                n.uid.as_str(),
                (n.rect.x, n.rect.y, n.rect.width, n.rect.height),
            )
        })
        .collect();
    let mut text_rect_by_id: HashMap<u32, (i32, i32, u32, u32)> = HashMap::new();
    let mut stack: Vec<u32> = Vec::new();
    for op in &view.session().display_list().ops {
        match op {
            Op::PushNode { id, .. } => stack.push(*id),
            Op::PopNode => {
                stack.pop();
            }
            Op::DrawTextV3 { rect, .. } | Op::DrawTextV4 { rect, .. } => {
                if let Some(id) = stack.last()
                    && !text_rect_by_id.contains_key(id)
                {
                    text_rect_by_id.insert(
                        *id,
                        (
                            rect.x.round() as i32,
                            rect.y.round() as i32,
                            rect.width.round() as u32,
                            rect.height.round() as u32,
                        ),
                    );
                }
            }
            _ => {}
        }
    }
    let text_rects: HashMap<&str, (i32, i32, u32, u32)> = view
        .session()
        .frame()
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(idx, n)| {
            text_rect_by_id
                .get(&(idx as u32 + 1))
                .map(|r| (n.uid.as_str(), *r))
        })
        .collect();
    let tree = dump_node(view.session().tree(), &rects, &text_rects);
    if let Some(dir) = frames_dir {
        write_ppm(view, &dir.join(format!("{stem}.ppm")));
    }
    tree
}

fn write_ppm(view: &NativeView, path: &Path) {
    let rgba = view.session().frame_rgba();
    let mut ppm = Vec::with_capacity(1024 * 712 * 3 + 32);
    ppm.extend_from_slice(format!("P6\n{} {}\n255\n", 1024, 712).as_bytes());
    for px in rgba.chunks_exact(4) {
        ppm.extend_from_slice(&px[..3]);
    }
    let mut file = fs::File::create(path).expect("write frame");
    file.write_all(&ppm).expect("write ppm frame");
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut hmi_dir = PathBuf::from("build/gallery/hmi");
    let mut frames_dir: Option<PathBuf> = None;
    let mut mode = String::from("sections");
    let mut group = String::from("all");
    while let Some(arg) = args.next() {
        if arg == "--hmi-dir" {
            hmi_dir = PathBuf::from(args.next().expect("missing --hmi-dir value"));
        } else if arg == "--frames-dir" {
            frames_dir = Some(PathBuf::from(
                args.next().expect("missing --frames-dir value"),
            ));
        } else if arg == "--mode" {
            mode = args.next().expect("missing --mode value");
        } else if arg == "--group" {
            group = args.next().expect("missing --group value");
        }
    }
    if let Some(dir) = &frames_dir {
        fs::create_dir_all(dir).expect("create frames dir");
    }
    if mode == "states" {
        let mut out = Vec::new();
        for scenario in STATE_SCENARIOS {
            let mut view = NativeView::load(&hmi_dir).expect("load native gallery");
            apply_native(&mut view, scenario).expect("apply native state");
            check_markers(view.session().tree(), scenario).expect("check native markers");
            let tree = dump_current(&view, frames_dir.as_ref(), scenario.name);
            let mask_rects: Vec<[u32; 4]> = view
                .caret()
                .expect("native caret")
                .map(|caret| [caret.x, caret.y, caret.width, caret.height])
                .into_iter()
                .collect();
            out.push(json!({
                "state": scenario.name,
                "tree": tree,
                "mask_rects": mask_rects,
            }));
        }
        println!("{}", Value::Array(out));
        return;
    }
    let mut view = NativeView::load(&hmi_dir).expect("load native gallery");
    let sections = [
        ("functional", "selectLayout", "layout"),
        ("functional", "selectText", "text"),
        ("functional", "selectButtons", "buttons"),
        ("functional", "selectLists", "lists"),
        ("functional", "selectState", "state"),
        ("functional", "selectInput", "input"),
        ("functional", "selectUpdates", "updates"),
        ("canvas", "selectHello", "hello"),
        ("canvas", "selectColors", "colors"),
        ("canvas", "selectPaths", "paths"),
        ("canvas", "selectTransform", "transform"),
        ("canvas", "selectFont", "font"),
        ("canvas", "selectAlign", "align"),
        ("canvas", "selectStress", "stress"),
        ("canvas", "selectPointer", "pointer"),
    ];
    let mut out = Vec::new();
    let mut active_group = "";
    for (section_group, method, name) in sections {
        if group != "all" && group != section_group {
            continue;
        }
        if active_group != section_group {
            let group_method = if section_group == "canvas" {
                "selectGroupCanvas"
            } else {
                "selectGroupFunctional"
            };
            view.tap_method(group_method).expect("switch native group");
            active_group = section_group;
        }
        view.tap_method(method).expect("switch native section");
        let tree = dump_current(&view, frames_dir.as_ref(), name);
        out.push(json!({"section": name, "tree": tree}));
    }
    println!("{}", Value::Array(out));
}
