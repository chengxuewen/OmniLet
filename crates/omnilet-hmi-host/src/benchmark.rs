//! Track H D6 fixture and statistics helpers for the standalone renderer baseline.

use omnilet_displaylist::{Color, DisplayList, Op, Rect};
use omnilet_render::DamageRect;

pub const BENCH_WIDTH: u32 = 800;
pub const BENCH_HEIGHT: u32 = 600;

#[derive(Debug, Clone)]
pub struct Scenario {
    pub name: &'static str,
    pub damage: Vec<DamageRect>,
}

#[derive(Debug, Clone)]
pub struct Fixture {
    pub width: u32,
    pub height: u32,
    pub initial: DisplayList,
    pub updated: DisplayList,
    pub scenarios: Vec<Scenario>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Percentiles {
    pub p50: f64,
    pub p95: f64,
    pub max: f64,
}

fn grid_ops(updated: bool) -> Vec<Op> {
    let mut ops = vec![
        Op::Clear { color: Color { r: 255, g: 255, b: 255, a: 255 } },
        Op::FillRect {
            rect: Rect { x: 0.0, y: 0.0, width: 800.0, height: 600.0 },
            color: Color { r: 240, g: 240, b: 240, a: 255 },
        },
    ];
    for row in 0..8 {
        for col in 0..8 {
            let index = row * 8 + col;
            let x = 16.0 + col as f32 * 96.0;
            let y = 16.0 + row as f32 * 40.0;
            ops.push(Op::FillRect {
                rect: Rect { x, y, width: 88.0, height: 24.0 },
                color: Color { r: 220, g: 228, b: 238, a: 255 },
            });
            let text = if updated && index == 0 {
                "cell 0!".to_owned()
            } else {
                format!("cell {index}")
            };
            ops.push(Op::DrawTextV3 {
                rect: Rect { x: x + 4.0, y: y + 4.0, width: 80.0, height: 16.0 },
                color: Color { r: 20, g: 30, b: 40, a: 255 },
                font_size: 14.0,
                font: "default".into(),
                text,
            });
        }
    }
    ops
}

pub fn build_fixture() -> Fixture {
    let initial = DisplayList { width: BENCH_WIDTH, height: BENCH_HEIGHT, ops: grid_ops(false) };
    let updated = DisplayList { width: BENCH_WIDTH, height: BENCH_HEIGHT, ops: grid_ops(true) };
    let scenarios = vec![
        Scenario {
            name: "small_text",
            damage: vec![DamageRect { x: 12, y: 12, width: 96, height: 32 }],
        },
        Scenario {
            name: "medium_block",
            damage: vec![DamageRect { x: 12, y: 12, width: 384, height: 160 }],
        },
        Scenario {
            name: "large_full",
            damage: vec![DamageRect { x: 0, y: 0, width: BENCH_WIDTH, height: BENCH_HEIGHT }],
        },
        Scenario { name: "empty", damage: Vec::new() },
    ];
    Fixture { width: BENCH_WIDTH, height: BENCH_HEIGHT, initial, updated, scenarios }
}

pub fn percentiles(samples: &[f64]) -> Result<Percentiles, String> {
    if samples.is_empty() {
        return Err("samples must not be empty".into());
    }
    if samples.iter().any(|value| !value.is_finite() || *value < 0.0) {
        return Err("samples must be finite non-negative numbers".into());
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let count = sorted.len();
    let p50 = if count % 2 == 1 {
        sorted[count / 2]
    } else {
        (sorted[count / 2 - 1] + sorted[count / 2]) / 2.0
    };
    let p95_index = ((0.95 * count as f64).ceil() as usize)
        .saturating_sub(1)
        .min(count - 1);
    Ok(Percentiles { p50, p95: sorted[p95_index], max: sorted[count - 1] })
}
