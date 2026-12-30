//! Record-only Canvas 2D stress baseline (direct DisplayList v6 raster scope).
use std::time::Instant;
use omnilet_displaylist::{CanvasPaint, Color, DisplayList, FillRule, LineCap, LineJoin, Op, PathVerb, encode};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color { Color { r, g, b, a } }

fn fixture(shapes: usize) -> DisplayList {
    let mut ops = vec![Op::CanvasPushState];
    let paint = CanvasPaint::Solid(rgba(40, 120, 220, 255));
    for i in 0..shapes {
        let x = (i % 32) as f32 * 30.0 + 10.0;
        let y = (i / 32) as f32 * 20.0 + 10.0;
        if i % 3 == 0 {
            ops.push(Op::CanvasFillPath {
                rule: FillRule::NonZero,
                paint: paint.clone(),
                path: vec![PathVerb::MoveTo { x, y }, PathVerb::LineTo { x: x + 24.0, y }, PathVerb::LineTo { x: x + 12.0, y: y + 18.0 }, PathVerb::Close],
            });
        } else if i % 3 == 1 {
            ops.push(Op::CanvasStrokePath {
                paint: paint.clone(), width: 2.0, cap: LineCap::Round, join: LineJoin::Round, miter_limit: 4.0,
                dash: vec![4.0, 2.0], dash_offset: 0.0,
                path: vec![PathVerb::MoveTo { x, y }, PathVerb::LineTo { x: x + 24.0, y: y + 18.0 }],
            });
        } else {
            ops.push(Op::CanvasFillPath {
                rule: FillRule::EvenOdd,
                paint: CanvasPaint::Linear { x0: x, y0: y, x1: x + 24.0, y1: y + 18.0, stops: vec![
                    omnilet_displaylist::GradientStop { offset: 0.0, color: rgba(255, 0, 0, 255) },
                    omnilet_displaylist::GradientStop { offset: 1.0, color: rgba(0, 0, 255, 255) },
                ] },
                path: vec![PathVerb::MoveTo { x, y }, PathVerb::LineTo { x: x + 24.0, y }, PathVerb::LineTo { x: x + 24.0, y: y + 18.0 }, PathVerb::LineTo { x, y: y + 18.0 }, PathVerb::Close],
            });
        }
    }
    ops.push(Op::CanvasPopState);
    DisplayList { width: 1024, height: 712, ops }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut out = String::new();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--out" && i + 1 < args.len() { out = args[i + 1].clone(); i += 2; } else { i += 1; }
    }
    let fonts = FontRegistry::new();
    let mut runs = Vec::new();
    for shapes in [100usize, 1000usize] {
        let list = fixture(shapes);
        let encoded = encode(&list).expect("encode");
        let mut samples = Vec::new();
        let mut checksum = 0u64;
        for _ in 0..5 {
            let start = Instant::now();
            let frame = rasterize_pixels_with_fonts(&list, &fonts).expect("raster");
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            samples.push(ms);
            checksum = checksum.wrapping_add(frame.rgba.iter().take(64).map(|b| u64::from(*b)).sum::<u64>());
        }
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let p50 = samples[samples.len() / 2];
        let p95 = samples[samples.len() - 1];
        runs.push(format!("{{\"shapes\":{shapes},\"encodedBytes\":{},\"rasterFull\":{{\"p50\":{p50:.3},\"p95\":{p95:.3}}},\"checksum\":{checksum}}}", encoded.len()));
    }
    let json = format!("{{\"schemaVersion\":1,\"profile\":\"release\",\"scope\":\"canvas-cpu-backend\",\"notes\":\"record-only direct DisplayList v6 raster; no layout/JS-facade/HUD overhead\",\"runs\":[{}]}}", runs.join(","));
    if out.is_empty() { println!("{json}"); } else { std::fs::write(out, json).expect("write"); }
}
