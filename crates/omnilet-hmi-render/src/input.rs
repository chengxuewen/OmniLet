//! Pointer hit testing over layout hit regions (D1: press only).

use crate::layout::HitRegion;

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

pub fn inject_pointer(hits: &[HitRegion], event: PointerEvent) -> Option<u32> {
    hit_test(hits, event.x, event.y)
}
