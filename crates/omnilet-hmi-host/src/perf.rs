//! Rolling frame/work/raster metrics for the gallery Canvas stress HUD.
use std::collections::VecDeque;

pub const WINDOW: usize = 120;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PerfSample {
    pub frame_ms: f32,
    pub work_ms: f32,
    pub raster_ms: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PerfSnapshot {
    pub frames: usize,
    pub fps: Option<f32>,
    pub frame_ms_p50: Option<f32>,
    pub frame_ms_p95: Option<f32>,
    pub work_ms_p50: Option<f32>,
    pub work_ms_p95: Option<f32>,
    pub render_ms_p50: Option<f32>,
    pub render_ms_p95: Option<f32>,
    pub raster_ms_p50: Option<f32>,
    pub raster_ms_p95: Option<f32>,
}

#[derive(Debug, Default)]
pub struct PerfMonitor {
    samples: VecDeque<PerfSample>,
}

fn percentile(sorted: &[f32], p: f32) -> Option<f32> {
    if sorted.is_empty() {
        return None;
    }
    let rank = ((p / 100.0) * sorted.len() as f32).ceil() as usize;
    let idx = rank.max(1).min(sorted.len()) - 1;
    Some((sorted[idx] * 100.0).round() / 100.0)
}

fn pcts(values: &[f32]) -> (Option<f32>, Option<f32>) {
    let mut sorted: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    (percentile(&sorted, 50.0), percentile(&sorted, 95.0))
}

impl PerfMonitor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.samples.clear();
    }

    pub fn record(&mut self, sample: PerfSample) {
        if self.samples.len() >= WINDOW {
            self.samples.pop_front();
        }
        self.samples.push_back(sample);
    }

    pub fn snapshot(&self) -> PerfSnapshot {
        let frames = self.samples.len();
        if frames == 0 {
            return PerfSnapshot::default();
        }
        let frame_vals: Vec<f32> = self.samples.iter().map(|s| s.frame_ms).collect();
        let work_vals: Vec<f32> = self.samples.iter().map(|s| s.work_ms).collect();
        let render_vals: Vec<f32> = self.samples.iter().filter_map(|s| s.raster_ms.map(|r| s.work_ms + r)).collect();
        let raster_vals: Vec<f32> = self.samples.iter().filter_map(|s| s.raster_ms).collect();
        let fps = {
            let mut count = 0usize;
            let mut total = 0.0f32;
            for value in frame_vals.iter().rev() {
                if !value.is_finite() || *value <= 0.0 {
                    continue;
                }
                if count > 0 && total + *value > 1000.0 {
                    break;
                }
                total += *value;
                count += 1;
            }
            if count > 0 && total > 0.0 {
                Some(((count as f32 * 1000.0 / total) * 100.0).round() / 100.0)
            } else {
                None
            }
        };
        let (frame_ms_p50, frame_ms_p95) = pcts(&frame_vals);
        let (work_ms_p50, work_ms_p95) = pcts(&work_vals);
        let (render_ms_p50, render_ms_p95) = pcts(&render_vals);
        let (raster_ms_p50, raster_ms_p95) = pcts(&raster_vals);
        PerfSnapshot { frames, fps, frame_ms_p50, frame_ms_p95, work_ms_p50, work_ms_p95, render_ms_p50, render_ms_p95, raster_ms_p50, raster_ms_p95 }
    }
}
