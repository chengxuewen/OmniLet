//! Track H D6 fixture and statistics helpers for the standalone renderer baseline.

use omnilet_displaylist::{Color, DisplayList, Op, Rect};
use omnilet_hmi_render::layout::{Direction, HitRegion, LayoutNode};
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

pub const SCENE_BENCH_WIDTH: u32 = 1024;
pub const SCENE_BENCH_HEIGHT: u32 = 712;
pub const SCENE_BENCH_MATRIX: [(usize, usize); 4] =
    [(100, 10), (1000, 100), (10000, 0), (10000, 1000)];

#[derive(Debug, Clone)]
pub struct SceneFixture {
    pub width: u32,
    pub height: u32,
    pub items: usize,
    pub texts: usize,
    pub initial: DisplayList,
    pub updated: DisplayList,
    pub scenarios: Vec<Scenario>,
}

struct SceneGrid {
    cols: usize,
    rows: usize,
    rects: Vec<(f32, f32, f32, f32)>,
}

fn scene_grid(items: usize) -> Result<SceneGrid, String> {
    if items == 0 {
        return Err("items must be greater than zero".into());
    }
    let aspect = f64::from(SCENE_BENCH_WIDTH) / f64::from(SCENE_BENCH_HEIGHT);
    let cols = ((items as f64 * aspect).sqrt().ceil() as usize).max(1);
    let rows = items.div_ceil(cols);
    let cell_w = SCENE_BENCH_WIDTH as f32 / cols as f32;
    let cell_h = SCENE_BENCH_HEIGHT as f32 / rows as f32;
    let pad = if cell_w > 2.0 && cell_h > 2.0 { 1.0 } else { 0.0 };
    let box_w = (cell_w - 2.0 * pad).max(0.5);
    let box_h = (cell_h - 2.0 * pad).max(0.5);
    let mut rects = Vec::with_capacity(items);
    for idx in 0..items {
        let col = idx % cols;
        let row = idx / cols;
        let x = col as f32 * cell_w + pad;
        let y = row as f32 * cell_h + pad;
        let max_w = (SCENE_BENCH_WIDTH as f32 - x).max(0.25);
        let max_h = (SCENE_BENCH_HEIGHT as f32 - y).max(0.25);
        rects.push((x, y, box_w.min(max_w), box_h.min(max_h)));
    }
    Ok(SceneGrid { cols, rows, rects })
}

fn int_damage(x: f32, y: f32, width: f32, height: f32) -> DamageRect {
    let x = (x.floor().max(0.0) as u32).min(SCENE_BENCH_WIDTH - 1);
    let y = (y.floor().max(0.0) as u32).min(SCENE_BENCH_HEIGHT - 1);
    let max_w = SCENE_BENCH_WIDTH.saturating_sub(x);
    let max_h = SCENE_BENCH_HEIGHT.saturating_sub(y);
    let width = (width.ceil().max(1.0) as u32).min(max_w).max(1);
    let height = (height.ceil().max(1.0) as u32).min(max_h).max(1);
    DamageRect { x: x as i32, y: y as i32, width, height }
}

pub fn build_scene_fixture(items: usize, texts: usize) -> Result<SceneFixture, String> {
    if items == 0 {
        return Err("items must be greater than zero".into());
    }
    if texts > items {
        return Err("texts must be less than or equal to items".into());
    }
    let grid = scene_grid(items)?;
    let build = |updated: bool| -> DisplayList {
        let mut ops = Vec::with_capacity(items + texts + 2);
        ops.push(Op::Clear { color: Color { r: 255, g: 255, b: 255, a: 255 } });
        ops.push(Op::FillRect {
            rect: Rect { x: 0.0, y: 0.0, width: SCENE_BENCH_WIDTH as f32, height: SCENE_BENCH_HEIGHT as f32 },
            color: Color { r: 240, g: 240, b: 240, a: 255 },
        });
        for (idx, &(x, y, width, height)) in grid.rects.iter().enumerate() {
            let moved = updated && idx == if items > 1 { 1 } else { 0 };
            let x = if moved {
                if x + width + 0.5 <= SCENE_BENCH_WIDTH as f32 { x + 0.5 } else { (x - 0.5).max(0.0) }
            } else {
                x
            };
            ops.push(Op::FillRect {
                rect: Rect { x, y, width, height },
                color: Color { r: 220, g: 228, b: 238, a: 255 },
            });
            if idx < texts {
                let text = if idx == 0 {
                    if updated { "item 0!".to_owned() } else { "item 0".to_owned() }
                } else {
                    format!("item {idx}")
                };
                ops.push(Op::DrawTextV3 {
                    rect: Rect { x, y, width, height },
                    color: Color { r: 20, g: 30, b: 40, a: 255 },
                    font_size: 12.0,
                    font: "default".into(),
                    text,
                });
            }
        }
        DisplayList { width: SCENE_BENCH_WIDTH, height: SCENE_BENCH_HEIGHT, ops }
    };
    let initial = build(false);
    let updated = build(true);
    let (x0, y0, w0, h0) = grid.rects[0];
    let small = int_damage(x0, y0, w0.min(96.0), h0.min(32.0));
    let medium = int_damage(x0, y0, 384.0, 160.0);
    let scenarios = vec![
        Scenario { name: "small_text", damage: vec![small] },
        Scenario { name: "medium_block", damage: vec![medium] },
        Scenario { name: "large_full", damage: vec![DamageRect { x: 0, y: 0, width: SCENE_BENCH_WIDTH, height: SCENE_BENCH_HEIGHT }] },
        Scenario { name: "empty", damage: Vec::new() },
    ];
    Ok(SceneFixture { width: SCENE_BENCH_WIDTH, height: SCENE_BENCH_HEIGHT, items, texts, initial, updated, scenarios })
}

pub fn build_scene_layout(items: usize) -> Result<LayoutNode, String> {
    let grid = scene_grid(items)?;
    let box_h = grid.rects[0].3;
    let mut rows = Vec::with_capacity(grid.rows);
    for row in 0..grid.rows {
        let mut children = Vec::new();
        for col in 0..grid.cols {
            let idx = row * grid.cols + col;
            if idx >= items {
                break;
            }
            children.push(LayoutNode {
                id: Some(idx as u32 + 1),
                direction: Direction::Row,
                width: Some(grid.rects[idx].2),
                height: Some(grid.rects[idx].3),
                padding: 0.0,
                gap: 0.0,
                fill: Some(Color { r: 220, g: 228, b: 238, a: 255 }),
                stroke: None,
                children: vec![],
            });
        }
        rows.push(LayoutNode {
            id: None,
            direction: Direction::Row,
            width: Some(SCENE_BENCH_WIDTH as f32),
            height: Some(box_h),
            padding: 0.0,
            gap: 0.0,
            fill: None,
            stroke: None,
            children,
        });
    }
    Ok(LayoutNode {
        id: None,
        direction: Direction::Column,
        width: Some(SCENE_BENCH_WIDTH as f32),
        height: Some(SCENE_BENCH_HEIGHT as f32),
        padding: 0.0,
        gap: 0.0,
        fill: Some(Color { r: 240, g: 240, b: 240, a: 255 }),
        stroke: None,
        children: rows,
    })
}

pub fn build_scene_hits(items: usize) -> Result<Vec<HitRegion>, String> {
    let grid = scene_grid(items)?;
    Ok(grid
        .rects
        .iter()
        .enumerate()
        .map(|(idx, &(x, y, width, height))| HitRegion {
            id: idx as u32 + 1,
            rect: Rect { x, y, width, height },
        })
        .collect())
}
