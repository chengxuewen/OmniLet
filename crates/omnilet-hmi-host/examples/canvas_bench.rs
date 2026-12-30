//! Record-only Canvas 2D stress baseline (direct DisplayList v6 raster scope).
use std::time::Instant;

use omnilet_displaylist::{
    CanvasPaint, Color, DisplayList, FillRule, GradientStop, LineCap, LineJoin, Op, PathVerb, encode,
};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color { r, g, b, a }
}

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
                path: vec![
                    PathVerb::MoveTo { x, y },
                    PathVerb::LineTo { x: x + 24.0, y },
                    PathVerb::LineTo { x: x + 12.0, y: y + 18.0 },
                    PathVerb::Close,
                ],
            });
        } else if i % 3 == 1 {
            ops.push(Op::CanvasStrokePath {
                paint: paint.clone(),
                width: 2.0,
                cap: LineCap::Round,
                join: LineJoin::Round,
                miter_limit: 4.0,
                dash: vec![4.0, 2.0],
                dash_offset: 0.0,
                path: vec![
                    PathVerb::MoveTo { x, y },
                    PathVerb::LineTo { x: x + 24.0, y: y + 18.0 },
                ],
            });
        } else {
            ops.push(Op::CanvasFillPath {
                rule: FillRule::EvenOdd,
                paint: CanvasPaint::Linear {
                    x0: x,
                    y0: y,
                    x1: x + 24.0,
                    y1: y + 18.0,
                    stops: vec![
                        GradientStop { offset: 0.0, color: rgba(255, 0, 0, 255) },
                        GradientStop { offset: 1.0, color: rgba(0, 0, 255, 255) },
                    ],
                },
                path: vec![
                    PathVerb::MoveTo { x, y },
                    PathVerb::LineTo { x: x + 24.0, y },
                    PathVerb::LineTo { x: x + 24.0, y: y + 18.0 },
                    PathVerb::LineTo { x, y: y + 18.0 },
                    PathVerb::Close,
                ],
            });
        }
    }
    ops.push(Op::CanvasPopState);
    DisplayList { width: 1024, height: 712, ops }
}

fn p50_p95(mut samples: Vec<f64>) -> (f64, f64) {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p50 = samples[samples.len() / 2];
    let p95 = samples[samples.len() - 1];
    (p50, p95)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut out = String::new();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--out" && i + 1 < args.len() {
            out = args[i + 1].clone();
            i += 2;
        } else {
            i += 1;
        }
    }
    let fonts = FontRegistry::new();
    let mut runs = Vec::new();
    for shapes in [100usize, 1000usize] {
        let list = fixture(shapes);
        let encoded = encode(&list).expect("encode");
        let mut encode_samples = Vec::new();
        for _ in 0..5 {
            let start = Instant::now();
            let _ = encode(&list).expect("encode");
            encode_samples.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        let (encode_p50, encode_p95) = p50_p95(encode_samples);
        let mut raster_samples = Vec::new();
        let mut checksum = 0u64;
        for _ in 0..5 {
            let start = Instant::now();
            let frame = rasterize_pixels_with_fonts(&list, &fonts).expect("raster");
            raster_samples.push(start.elapsed().as_secs_f64() * 1000.0);
            checksum = 0xcbf2_9ce4_8422_2325;
            for byte in &frame.rgba {
                checksum ^= u64::from(*byte);
                checksum = checksum.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        let (full_p50, full_p95) = p50_p95(raster_samples);
        runs.push(serde_json::json!({
            "fixture": format!("canvas-shapes-{shapes}"),
            "shapes": shapes,
            "encodedBytes": encoded.len(),
            "encode": {"p50": encode_p50, "p95": encode_p95},
            "rasterFull": {"p50": full_p50, "p95": full_p95},
            "rasterDamage": {
                "p50": serde_json::Value::Null,
                "p95": serde_json::Value::Null,
                "unsupported": "canvas ops fall back to full raster in this subset"
            },
            "checksum": checksum,
        }));
    }
    let json = serde_json::json!({
        "schemaVersion": 1,
        "profile": "release",
        "scope": "canvas-cpu-backend",
        "notes": "record-only direct DisplayList v6 raster; no layout/JS-facade/HUD overhead; no GPU claim; no FPS gate",
        "runs": runs,
    });
    let text = json.to_string();
    if out.is_empty() {
        println!("{text}");
    } else {
        std::fs::write(out, text).expect("write");
    }
}
