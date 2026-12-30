use std::path::PathBuf;
use std::time::Instant;

use omnilet_displaylist::{Color, Op, encode};
use omnilet_hmi_host::benchmark::{
    SCENE_BENCH_HEIGHT, SCENE_BENCH_MATRIX, SCENE_BENCH_WIDTH, build_scene_fixture,
    build_scene_hits, build_scene_layout, percentiles,
};
use omnilet_hmi_render::font::{FontRegistry, shape_text};
use omnilet_hmi_render::input::{HitIndex, hit_test};
use omnilet_hmi_render::layout::{HitRegion, Size, layout_tree};
use omnilet_hmi_render::renderer::{
    rasterize_damage_pixels_with_fonts, rasterize_pixels_with_fonts,
};
use serde_json::{Value, json};

struct Options {
    out: PathBuf,
    warmup: usize,
    samples: usize,
}

fn parse_args() -> Result<Options, String> {
    let mut out: Option<PathBuf> = None;
    let mut warmup = 5usize;
    let mut samples = 30usize;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => {
                let value = args.next().ok_or_else(|| "--out requires a path".to_string())?;
                out = Some(PathBuf::from(value));
            }
            "--warmup" => {
                let value = args.next().ok_or_else(|| "--warmup requires a number".to_string())?;
                warmup = value
                    .parse()
                    .map_err(|_| format!("invalid --warmup value: {value}"))?;
            }
            "--samples" => {
                let value = args.next().ok_or_else(|| "--samples requires a number".to_string())?;
                samples = value
                    .parse()
                    .map_err(|_| format!("invalid --samples value: {value}"))?;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    let out = out.ok_or_else(|| "missing --out <path>".to_string())?;
    if warmup == 0 || samples == 0 {
        return Err("--warmup and --samples must be greater than zero".into());
    }
    Ok(Options { out, warmup, samples })
}

fn timing<F>(warmup: usize, samples: usize, mut work: F) -> Result<Value, String>
where
    F: FnMut() -> Result<(), String>,
{
    let mut values = Vec::with_capacity(samples);
    for iteration in 0..warmup + samples {
        let start = Instant::now();
        work()?;
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        if iteration >= warmup {
            values.push(elapsed);
        }
    }
    let summary = percentiles(&values)?;
    Ok(json!({
        "p50": summary.p50,
        "p95": summary.p95,
        "max": summary.max,
    }))
}

fn query_points(hits: &[HitRegion]) -> Vec<(f32, f32)> {
    let mut points = Vec::with_capacity(256);
    for hit in hits.iter().take(16) {
        let r = hit.rect;
        points.push((r.x, r.y));
        points.push((r.x + r.width, r.y));
        points.push((r.x, r.y + r.height));
        points.push((r.x + r.width, r.y + r.height));
        points.push((r.x + r.width / 2.0, r.y + r.height / 2.0));
    }
    for row in 0..12 {
        for col in 0..12 {
            points.push((col as f32 * 85.0 + 0.5, row as f32 * 59.0 + 0.5));
        }
    }
    for point in [
        (-10.0, -10.0),
        (-0.5, 0.5),
        (SCENE_BENCH_WIDTH as f32, 0.0),
        (0.0, SCENE_BENCH_HEIGHT as f32),
        (50.25, 50.75),
        (500.5, 300.5),
        (SCENE_BENCH_WIDTH as f32 - 0.5, SCENE_BENCH_HEIGHT as f32 - 0.5),
        (-1_000_000.0, 1_000_000.0),
    ] {
        points.push(point);
    }
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    while points.len() < 256 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = ((state >> 33) % 1200) as f32 / 10.0 - 20.0;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let y = ((state >> 33) % 900) as f32 / 10.0 - 20.0;
        points.push((x, y));
    }
    points.truncate(256);
    points
}

fn run_matrix(options: &Options) -> Result<Value, String> {
    let fonts = FontRegistry::new();
    let mut runs = Vec::new();
    for (items, texts) in SCENE_BENCH_MATRIX {
        let fixture = build_scene_fixture(items, texts)?;
        let layout = build_scene_layout(items)?;
        let hits = build_scene_hits(items)?;
        let text_samples: Vec<String> = fixture
            .initial
            .ops
            .iter()
            .filter_map(|op| match op {
                Op::DrawTextV3 { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect();
        let initial_pixels =
            rasterize_pixels_with_fonts(&fixture.initial, &fonts).map_err(|e| format!("{e:?}"))?;
        let points = query_points(&hits);
        let index = HitIndex::new(&hits);
        for &(x, y) in &points {
            let indexed = index.hit_test(x, y);
            let linear = hit_test(&hits, x, y);
            if indexed != linear {
                return Err(format!(
                    "hit index mismatch at ({x}, {y}) for items={items}: indexed={indexed:?} linear={linear:?}"
                ));
            }
        }
        let viewport = Size {
            width: SCENE_BENCH_WIDTH,
            height: SCENE_BENCH_HEIGHT,
        };
        let clear = Color {
            r: 255,
            g: 255,
            b: 255,
            a: 255,
        };
        let layout_stage = timing(options.warmup, options.samples, || {
            layout_tree(&layout, viewport, clear).map_err(|e| format!("{e:?}"))?;
            Ok(())
        })?;
        let shaping_stage = timing(options.warmup, options.samples, || {
            for text in &text_samples {
                shape_text(&fonts, "default", text, 12.0, 96.0)
                    .map_err(|e| format!("{e:?}"))?;
            }
            Ok(())
        })?;
        let encode_stage = timing(options.warmup, options.samples, || {
            encode(&fixture.initial).map_err(|e| format!("{e:?}"))?;
            Ok(())
        })?;
        let raster_full_stage = timing(options.warmup, options.samples, || {
            rasterize_pixels_with_fonts(&fixture.initial, &fonts)
                .map_err(|e| format!("{e:?}"))?;
            Ok(())
        })?;
        let mut raster_damage_map = serde_json::Map::new();
        for scenario in &fixture.scenarios {
            if scenario.damage.is_empty() {
                continue;
            }
            let value = timing(options.warmup, options.samples, || {
                rasterize_damage_pixels_with_fonts(
                    &fixture.updated,
                    &fonts,
                    &initial_pixels,
                    &scenario.damage,
                )
                .map_err(|e| format!("{e:?}"))?;
                Ok(())
            })?;
            raster_damage_map.insert(scenario.name.to_string(), value);
        }
        let hit_index_build_stage = timing(options.warmup, options.samples, || {
            let _ = HitIndex::new(&hits);
            Ok(())
        })?;
        let hit_index_query_stage = timing(options.warmup, options.samples, || {
            for &(x, y) in &points {
                let _ = index.hit_test(x, y);
            }
            Ok(())
        })?;
        let linear_hit_query_stage = timing(options.warmup, options.samples, || {
            for &(x, y) in &points {
                let _ = hit_test(&hits, x, y);
            }
            Ok(())
        })?;
        let stages = json!({
            "layout": layout_stage,
            "shaping": shaping_stage,
            "encode": encode_stage,
            "rasterFull": raster_full_stage,
            "rasterDamage": Value::Object(raster_damage_map),
            "hitIndexBuild": hit_index_build_stage,
            "hitIndexQuery": hit_index_query_stage,
            "linearHitQuery": linear_hit_query_stage,
        });
        let total_pixels = u64::from(SCENE_BENCH_WIDTH) * u64::from(SCENE_BENCH_HEIGHT);
        let full_bytes = total_pixels * 4;
        let scenarios: Vec<Value> = fixture
            .scenarios
            .iter()
            .map(|scenario| {
                let area: u64 = scenario
                    .damage
                    .iter()
                    .map(|rect| u64::from(rect.width) * u64::from(rect.height))
                    .sum();
                json!({
                    "name": scenario.name,
                    "damageArea": area,
                    "damageAreaRatio": area as f64 / total_pixels as f64,
                    "uploadBytesFull": full_bytes,
                    "uploadBytesPartial": area * 4,
                })
            })
            .collect();
        runs.push(json!({
            "items": items,
            "texts": texts,
            "width": SCENE_BENCH_WIDTH,
            "height": SCENE_BENCH_HEIGHT,
            "opCount": fixture.initial.ops.len(),
            "stages": stages,
            "scenarios": scenarios,
        }));
    }
    Ok(json!({
        "schemaVersion": 1,
        "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
        "scope": "raw-cpu-backend",
        "warmup": options.warmup,
        "samples": options.samples,
        "runs": runs,
    }))
}

fn write_output(path: &PathBuf, value: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| format!("json encode: {e}"))?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create out dir: {e}"))?;
        }
    }
    std::fs::write(path, text).map_err(|e| format!("write output: {e}"))?;
    Ok(())
}

fn main() {
    let result = (|| -> Result<(), String> {
        let options = parse_args()?;
        let report = run_matrix(&options)?;
        write_output(&options.out, &report)?;
        println!("HMI_CPU_SCENE_BASELINE written={}", options.out.display());
        Ok(())
    })();
    if let Err(error) = result {
        eprintln!("scene_bench: {error}");
        std::process::exit(1);
    }
}
