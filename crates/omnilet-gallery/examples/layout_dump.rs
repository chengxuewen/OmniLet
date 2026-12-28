//! Dump the native gallery layout tree for all 7 sections as JSON.
//! Used by scripts/gallery_parity.py to compare native and web geometry/styles.

use std::collections::HashMap;
use std::path::PathBuf;

use omnilet_displaylist::NodeRole;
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
    }
}

fn dump_node(node: &DynamicNode, rects: &HashMap<&str, (i32, i32, u32, u32)>) -> Value {
    let rect = rects
        .get(node.uid.as_str())
        .copied()
        .unwrap_or((0, 0, 0, 0));
    let has_text = node.text.is_some() || node.input.is_some();
    json!({
        "role": role_name(node),
        "text": node.text,
        "rect": [rect.0, rect.1, rect.2, rect.3],
        "background": node.style.fill,
        "border_color": node.style.stroke,
        "border_width": node.style.stroke_width,
        "text_color": if has_text { node.style.text_color.clone() } else { None },
        "font_size": if has_text { node.style.font_size } else { None },
        "children": node.children.iter().map(|c| dump_node(c, rects)).collect::<Vec<_>>(),
    })
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut hmi_dir = PathBuf::from("build/gallery/hmi");
    while let Some(arg) = args.next() {
        if arg == "--hmi-dir" {
            hmi_dir = PathBuf::from(args.next().expect("missing --hmi-dir value"));
        }
    }
    let mut view = NativeView::load(&hmi_dir).expect("load native gallery");
    let sections = [
        ("selectLayout", "layout"),
        ("selectText", "text"),
        ("selectButtons", "buttons"),
        ("selectLists", "lists"),
        ("selectState", "state"),
        ("selectInput", "input"),
        ("selectUpdates", "updates"),
    ];
    let mut out = Vec::new();
    for (method, name) in sections {
        view.tap_method(method).expect("switch native section");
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
        let tree = dump_node(view.session().tree(), &rects);
        out.push(json!({"section": name, "tree": tree}));
    }
    println!("{}", Value::Array(out));
}
