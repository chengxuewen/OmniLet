use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use omnilet_displaylist::encode;
use omnilet_hmi_host::benchmark::{Fixture, build_fixture, percentiles};
use omnilet_hmi_host::gpu::{GpuRenderer, GpuSurface, probe_offscreen};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::{
    FrameMode, HeadlessRenderer, HeadlessSurface, rasterize_damage_pixels_with_fonts,
    rasterize_damage_with_fonts, rasterize_pixels_with_fonts, rasterize_with_fonts,
};
use omnilet_render::{
    DamageRect, DamageReport, RenderCommands, Renderer, SurfaceHandle,
};
use serde_json::{Value, json};

const WARMUP: usize = 5;
const SAMPLES: usize = 30;

fn main() {
    if let Err(error) = run() {
        eprintln!("HMI_RENDERER_BASELINE_ERROR {error}");
        std::process::exit(1);
    }
}

fn parse_out() -> Result<PathBuf, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 2 && args[0] == "--out" {
        return Ok(PathBuf::from(&args[1]));
    }
    if args.is_empty() {
        return Err("missing --out <path>".into());
    }
    Err(format!("usage: --out <path>; got {args:?}"))
}

fn timing_json(samples: &[f64]) -> Result<Value, String> {
    let summary = percentiles(samples)?;
    Ok(json!({
        "p50": summary.p50,
        "p95": summary.p95,
        "max": summary.max,
        "samplesMs": samples,
    }))
}

fn measure_ms(mut f: impl FnMut() -> Result<(), String>) -> Result<Vec<f64>, String> {
    for _ in 0..WARMUP {
        f()?;
    }
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let start = Instant::now();
        f()?;
        samples.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    Ok(samples)
}

fn damage_area(rects: &[DamageRect]) -> u64 {
    rects.iter().map(|rect| u64::from(rect.width) * u64::from(rect.height)).sum()
}

fn cpu_baseline(fixture: &Fixture, initial_bytes: &[u8]) -> Result<Value, String> {
    let fonts = FontRegistry::new();
    let initial_pixels = rasterize_pixels_with_fonts(&fixture.initial, &fonts)
        .map_err(|error| format!("initial pixels: {error:?}"))?;
    let initial_frame = rasterize_with_fonts(&fixture.initial, &fonts)
        .map_err(|error| format!("initial frame: {error:?}"))?;
    let full_pixels = fixture.width as u64 * fixture.height as u64;
    let mut scenarios = Vec::new();
    for scenario in fixture.scenarios.iter().filter(|scenario| !scenario.damage.is_empty()) {
        let damage = scenario.damage.clone();
        let pixel_full = measure_ms(|| {
            let out = rasterize_pixels_with_fonts(&fixture.updated, &fonts)
                .map_err(|error| format!("pixel full: {error:?}"))?;
            let _ = black_box(out);
            Ok(())
        })?;
        let pixel_partial = measure_ms(|| {
            let out = rasterize_damage_pixels_with_fonts(
                &fixture.updated,
                &fonts,
                &initial_pixels,
                &damage,
            )
            .map_err(|error| format!("pixel partial: {error:?}"))?;
            let _ = black_box(out);
            Ok(())
        })?;
        let frame_full = measure_ms(|| {
            let out = rasterize_with_fonts(&fixture.updated, &fonts)
                .map_err(|error| format!("frame full: {error:?}"))?;
            let _ = black_box(out);
            Ok(())
        })?;
        let frame_partial = measure_ms(|| {
            let out = rasterize_damage_with_fonts(
                &fixture.updated,
                &fonts,
                &initial_frame,
                &damage,
            )
            .map_err(|error| format!("frame partial: {error:?}"))?;
            let _ = black_box(out);
            Ok(())
        })?;
        let area = damage_area(&damage);
        scenarios.push(json!({
            "name": scenario.name,
            "damageArea": area,
            "damageAreaRatio": area as f64 / full_pixels as f64,
            "pixelFull": timing_json(&pixel_full)?,
            "pixelPartial": timing_json(&pixel_partial)?,
            "frameFull": timing_json(&frame_full)?,
            "framePartial": timing_json(&frame_partial)?,
        }));
    }

    let mut headless = HeadlessRenderer::new();
    headless
        .attach(SurfaceHandle(Box::new(HeadlessSurface {
            width: fixture.width,
            height: fixture.height,
        })))
        .map_err(|error| format!("headless attach: {error:?}"))?;
    headless.report_damage(DamageReport { full_redraw: true });
    headless
        .submit(RenderCommands { payload: initial_bytes })
        .map_err(|error| format!("headless initial: {error:?}"))?;
    let empty_reuse = measure_ms(|| {
        headless.report_damage_rects(&[]);
        headless.report_damage(DamageReport { full_redraw: false });
        let before = headless.stats();
        headless
            .submit(RenderCommands { payload: initial_bytes })
            .map_err(|error| format!("headless empty: {error:?}"))?;
        let after = headless.stats();
        if after.empty != before.empty + 1
            || after.full != before.full
            || after.partial != before.partial
            || headless.last_mode() != Some(FrameMode::Empty)
        {
            return Err(format!(
                "headless empty mode mismatch full={} partial={} empty={}",
                after.full - before.full,
                after.partial - before.partial,
                after.empty - before.empty
            ));
        }
        Ok(())
    })?;

    Ok(json!({
        "scenarios": scenarios,
        "emptyDamageReuse": timing_json(&empty_reuse)?,
    }))
}

enum GpuError {
    Blocked(String),
    ModeMismatch(String),
}

fn gpu_baseline(
    fixture: &Fixture,
    initial_bytes: &[u8],
    updated_bytes: &[u8],
) -> Result<Value, GpuError> {
    let probe = probe_offscreen().map_err(GpuError::Blocked)?;
    let mut renderer = GpuRenderer::new().map_err(|error| GpuError::Blocked(format!("{error:?}")))?;
    renderer
        .attach(SurfaceHandle(Box::new(GpuSurface::Offscreen {
            width: fixture.width,
            height: fixture.height,
        })))
        .map_err(|error| GpuError::Blocked(format!("gpu attach: {error:?}")))?;
    let full_bytes = u64::from(fixture.width) * u64::from(fixture.height) * 4;
    let total_pixels = u64::from(fixture.width) * u64::from(fixture.height);
    let reset = |renderer: &mut GpuRenderer| -> Result<(), GpuError> {
        renderer.report_damage(DamageReport { full_redraw: true });
        renderer
            .submit(RenderCommands { payload: initial_bytes })
            .map_err(|error| GpuError::Blocked(format!("gpu reset: {error:?}")))?;
        if renderer.last_mode() != Some(FrameMode::Full) {
            return Err(GpuError::ModeMismatch("gpu reset was not Full".into()));
        }
        Ok(())
    };

    let mut scenarios = Vec::new();
    for scenario in fixture.scenarios.iter().filter(|scenario| !scenario.damage.is_empty()) {
        let damage = scenario.damage.clone();
        let area = damage_area(&damage);
        let expected_partial_bytes = area * 4;
        let mut full_samples = Vec::with_capacity(SAMPLES);
        for iteration in 0..(WARMUP + SAMPLES) {
            renderer.report_damage(DamageReport { full_redraw: true });
            let before = renderer.stats();
            let start = Instant::now();
            renderer
                .submit(RenderCommands { payload: updated_bytes })
                .map_err(|error| GpuError::Blocked(format!("gpu full submit: {error:?}")))?;
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            let after = renderer.stats();
            if after.full != before.full + 1
                || after.partial != before.partial
                || after.empty != before.empty
                || after.uploaded_bytes != before.uploaded_bytes + full_bytes
                || renderer.last_mode() != Some(FrameMode::Full)
            {
                return Err(GpuError::ModeMismatch("gpu full sample mode mismatch".into()));
            }
            if iteration >= WARMUP {
                full_samples.push(elapsed);
            }
        }

        let mut partial_samples = Vec::with_capacity(SAMPLES);
        for iteration in 0..(WARMUP + SAMPLES) {
            reset(&mut renderer)?;
            renderer.report_damage_rects(&damage);
            renderer.report_damage(DamageReport { full_redraw: false });
            let before = renderer.stats();
            let start = Instant::now();
            renderer
                .submit(RenderCommands { payload: updated_bytes })
                .map_err(|error| GpuError::Blocked(format!("gpu partial submit: {error:?}")))?;
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            let after = renderer.stats();
            if after.partial != before.partial + 1
                || after.full != before.full
                || after.empty != before.empty
                || after.uploaded_bytes != before.uploaded_bytes + expected_partial_bytes
                || renderer.last_mode() != Some(FrameMode::Partial)
            {
                return Err(GpuError::ModeMismatch(format!(
                    "gpu partial sample mode mismatch for {}",
                    scenario.name
                )));
            }
            if iteration >= WARMUP {
                partial_samples.push(elapsed);
            }
        }
        scenarios.push(json!({
            "name": scenario.name,
            "damageArea": area,
            "damageAreaRatio": area as f64 / total_pixels as f64,
            "uploadedBytesFull": full_bytes,
            "uploadedBytesPartial": expected_partial_bytes,
            "fullSubmit": timing_json(&full_samples).map_err(GpuError::Blocked)?,
            "partialSubmit": timing_json(&partial_samples).map_err(GpuError::Blocked)?,
        }));
    }

    reset(&mut renderer)?;
    let mut empty_samples = Vec::with_capacity(SAMPLES);
    for iteration in 0..(WARMUP + SAMPLES) {
        renderer.report_damage_rects(&[]);
        renderer.report_damage(DamageReport { full_redraw: false });
        let before = renderer.stats();
        let start = Instant::now();
        renderer
            .submit(RenderCommands { payload: updated_bytes })
            .map_err(|error| GpuError::Blocked(format!("gpu empty submit: {error:?}")))?;
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        let after = renderer.stats();
        if after.empty != before.empty + 1
            || after.full != before.full
            || after.partial != before.partial
            || after.uploaded_bytes != before.uploaded_bytes
            || renderer.last_mode() != Some(FrameMode::Empty)
        {
            return Err(GpuError::ModeMismatch("gpu empty sample mode mismatch".into()));
        }
        if iteration >= WARMUP {
            empty_samples.push(elapsed);
        }
    }

    Ok(json!({
        "status": "pass",
        "adapterName": probe.adapter_name,
        "backend": probe.backend,
        "timingScope": "composite offscreen submit includes CPU pixel raster, GPU texture upload, full blit and offscreen readback",
        "scenarios": scenarios,
        "emptyDamageReuse": timing_json(&empty_samples).map_err(GpuError::Blocked)?,
    }))
}

fn run() -> Result<(), String> {
    let out = parse_out()?;
    let fixture = build_fixture();
    let initial_bytes = encode(&fixture.initial).map_err(|error| format!("encode initial: {error:?}"))?;
    let updated_bytes = encode(&fixture.updated).map_err(|error| format!("encode updated: {error:?}"))?;
    let cpu = cpu_baseline(&fixture, &initial_bytes)?;
    let gpu = match gpu_baseline(&fixture, &initial_bytes, &updated_bytes) {
        Ok(value) => value,
        Err(GpuError::Blocked(reason)) => json!({"status": "blocked", "reason": reason}),
        Err(GpuError::ModeMismatch(reason)) => return Err(reason),
    };
    let report = json!({
        "schemaVersion": 1,
        "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
        "warmup": WARMUP,
        "samples": SAMPLES,
        "fixture": {
            "width": fixture.width,
            "height": fixture.height,
            "initialOpCount": fixture.initial.ops.len(),
            "updatedOpCount": fixture.updated.ops.len(),
            "scenarioCount": fixture.scenarios.len(),
        },
        "cpu": cpu,
        "gpu": gpu,
    });
    let text = serde_json::to_string_pretty(&report)
        .map_err(|error| format!("json encode: {error}"))?;
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("create out dir: {error}"))?;
        }
    }
    std::fs::write(&out, text).map_err(|error| format!("write baseline: {error}"))?;
    println!("HMI_RENDERER_BASELINE written={}", out.display());
    Ok(())
}
