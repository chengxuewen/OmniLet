//! Dump the native gallery layout tree for all 7 sections as JSON.
//! Used by scripts/gallery_parity.py to compare native and web geometry/styles.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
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
    let mut frames_dir: Option<PathBuf> = None;
    while let Some(arg) = args.next() {
        if arg == "--hmi-dir" {
            hmi_dir = PathBuf::from(args.next().expect("missing --hmi-dir value"));
        } else if arg == "--frames-dir" {
            frames_dir = Some(PathBuf::from(
                args.next().expect("missing --frames-dir value"),
            ));
        }
    }
    if let Some(dir) = &frames_dir {
        fs::create_dir_all(dir).expect("create frames dir");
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
        if let Some(dir) = &frames_dir {
            let rgba = view.session().frame_rgba();
            let mut ppm = Vec::with_capacity(1024 * 712 * 3 + 32);
            ppm.extend_from_slice(format!("P6\n{} {}\n255\n", 1024, 712).as_bytes());
            for px in rgba.chunks_exact(4) {
                ppm.extend_from_slice(&px[..3]);
            }
            let mut file = fs::File::create(dir.join(format!("{name}.ppm"))).expect("write frame");
            file.write_all(&ppm).expect("write ppm frame");
        }
        out.push(json!({"section": name, "tree": tree}));
    }
    println!("{}", Value::Array(out));
}
