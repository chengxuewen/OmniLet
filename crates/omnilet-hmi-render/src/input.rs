//! Pointer hit testing over layout hit regions (D1: press only).

use std::collections::HashMap;

use crate::layout::HitRegion;

pub const HIT_INDEX_THRESHOLD: usize = 64;
const CELL_SIZE: f64 = 64.0;
const MAX_INDEXED_CELLS: f64 = 64.0;
const SAFE_CELL_MIN: f64 = -1_000_000_000.0;
const SAFE_CELL_MAX: f64 = 1_000_000_000.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerEvent {
    pub x: f32,
    pub y: f32,
}

/// Return the topmost (last-emitted) hit region containing the point.
/// Rects are half-open: `[x, x + width) x [y, y + height)`.
pub fn hit_test(hits: &[HitRegion], x: f32, y: f32) -> Option<u32> {
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    hits.iter().rev().find_map(|hit| {
        let rect = hit.rect;
        let inside = rect.width > 0.0
            && rect.height > 0.0
            && x >= rect.x
            && x < rect.x + rect.width
            && y >= rect.y
            && y < rect.y + rect.height;
        inside.then_some(hit.id)
    })
}

#[derive(Debug, Clone)]
pub struct HitIndex {
    inner: HitIndexInner,
}

#[derive(Debug, Clone)]
enum HitIndexInner {
    Linear(Vec<HitRegion>),
    Grid {
        hits: Vec<HitRegion>,
        cells: HashMap<(i32, i32), Vec<usize>>,
        oversized: Vec<usize>,
    },
}

fn rect_fields_finite(rect: crate::layout::HitRegion) -> bool {
    let rect = rect.rect;
    rect.x.is_finite()
        && rect.y.is_finite()
        && rect.width.is_finite()
        && rect.height.is_finite()
}

fn contains(rect: crate::layout::HitRegion, x: f32, y: f32) -> bool {
    let rect = rect.rect;
    rect.width > 0.0
        && rect.height > 0.0
        && x >= rect.x
        && x < rect.x + rect.width
        && y >= rect.y
        && y < rect.y + rect.height
}

fn cell_span(rect: crate::layout::HitRegion) -> Option<(i32, i32, i32, i32)> {
    let rect = rect.rect;
    let min_col = (f64::from(rect.x) / CELL_SIZE).floor();
    let max_col = ((f64::from(rect.x) + f64::from(rect.width)) / CELL_SIZE).floor();
    let min_row = (f64::from(rect.y) / CELL_SIZE).floor();
    let max_row = ((f64::from(rect.y) + f64::from(rect.height)) / CELL_SIZE).floor();
    let bounds = [min_col, max_col, min_row, max_row];
    if bounds
        .iter()
        .any(|v| !v.is_finite() || *v < SAFE_CELL_MIN || *v > SAFE_CELL_MAX)
    {
        return None;
    }
    let cols = max_col - min_col + 1.0;
    let rows = max_row - min_row + 1.0;
    if !cols.is_finite() || !rows.is_finite() || cols * rows > MAX_INDEXED_CELLS {
        return None;
    }
    Some((min_col as i32, min_row as i32, max_col as i32, max_row as i32))
}

impl HitIndex {
    pub fn new(hits: &[HitRegion]) -> Self {
        if hits.len() < HIT_INDEX_THRESHOLD || hits.iter().any(|&hit| !rect_fields_finite(hit)) {
            return Self {
                inner: HitIndexInner::Linear(hits.to_vec()),
            };
        }
        let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        let mut oversized = Vec::new();
        for (index, &hit) in hits.iter().enumerate() {
            let rect = hit.rect;
            if !(rect.width > 0.0 && rect.height > 0.0) {
                continue;
            }
            match cell_span(hit) {
                Some((min_col, min_row, max_col, max_row)) => {
                    for col in min_col..=max_col {
                        for row in min_row..=max_row {
                            cells.entry((col, row)).or_default().push(index);
                        }
                    }
                }
                None => oversized.push(index),
            }
        }
        Self {
            inner: HitIndexInner::Grid {
                hits: hits.to_vec(),
                cells,
                oversized,
            },
        }
    }

    pub fn hit_test(&self, x: f32, y: f32) -> Option<u32> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        match &self.inner {
            HitIndexInner::Linear(hits) => hit_test(hits, x, y),
            HitIndexInner::Grid {
                hits,
                cells,
                oversized,
            } => {
                let mut best: Option<usize> = None;
                let col = (f64::from(x) / CELL_SIZE).floor();
                let row = (f64::from(y) / CELL_SIZE).floor();
                if col.is_finite()
                    && row.is_finite()
                    && (SAFE_CELL_MIN..=SAFE_CELL_MAX).contains(&col)
                    && (SAFE_CELL_MIN..=SAFE_CELL_MAX).contains(&row)
                {
                    if let Some(bucket) = cells.get(&(col as i32, row as i32)) {
                        for &index in bucket {
                            if contains(hits[index], x, y)
                                && best.is_none_or(|current| index > current)
                            {
                                best = Some(index);
                            }
                        }
                    }
                }
                for &index in oversized {
                    if contains(hits[index], x, y) && best.is_none_or(|current| index > current)
                    {
                        best = Some(index);
                    }
                }
                best.map(|index| hits[index].id)
            }
        }
    }
}

pub fn inject_pointer(hits: &[HitRegion], event: PointerEvent) -> Option<u32> {
    hit_test(hits, event.x, event.y)
}
