//! Gallery host performance sampling and HUD metrics JSON for Native animation ticks.

use omnilet_hmi_host::perf::{PerfMonitor, PerfSample, PerfSnapshot};
use serde_json::json;

/// Backend label table for the Canvas stress HUD.
pub fn backend_label(engine_id: &str) -> &'static str {
    match engine_id {
        "cef" => "cef-osr",
        "wkwebview" => "wkwebview",
        _ => "browser",
    }
}

pub fn metrics_json(
    snapshot: &PerfSnapshot,
    mode: &str,
    backend: &str,
    width: u32,
    height: u32,
    dpr: f32,
    active: bool,
) -> String {
    json!({
        "mode": mode,
        "backend": backend,
        "width": width,
        "height": height,
        "dpr": dpr,
        "active": active,
        "frames": snapshot.frames,
        "fps": snapshot.fps,
        "frameMsP50": snapshot.frame_ms_p50,
        "frameMsP95": snapshot.frame_ms_p95,
        "workMsP50": snapshot.work_ms_p50,
        "workMsP95": snapshot.work_ms_p95,
        "renderMsP50": snapshot.render_ms_p50,
        "renderMsP95": snapshot.render_ms_p95,
        "rasterMsP50": snapshot.raster_ms_p50,
        "rasterMsP95": snapshot.raster_ms_p95,
    })
    .to_string()
}

pub fn idle_metrics_json(
    mode: &str,
    backend: &str,
    width: u32,
    height: u32,
    dpr: f32,
) -> String {
    metrics_json(&PerfSnapshot::default(), mode, backend, width, height, dpr, false)
}

#[derive(Default)]
pub struct HostPerf {
    monitor: PerfMonitor,
    last_tick_ms: Option<u64>,
}

impl HostPerf {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.monitor.reset();
        self.last_tick_ms = None;
    }

    /// Record one animation tick; the first tick only establishes the frame timestamp.
    pub fn record_tick(&mut self, now_ms: u64, work_ms: f32, raster_ms: f32) {
        if let Some(previous) = self.last_tick_ms {
            self.monitor.record(PerfSample {
                frame_ms: now_ms.saturating_sub(previous) as f32,
                work_ms,
                raster_ms: Some(raster_ms),
            });
        }
        self.last_tick_ms = Some(now_ms);
    }

    pub fn snapshot(&self) -> PerfSnapshot {
        self.monitor.snapshot()
    }
}
