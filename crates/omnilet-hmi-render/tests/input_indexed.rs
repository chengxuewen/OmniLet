use omnilet_displaylist::Rect;
use omnilet_hmi_render::input::{HitIndex, hit_test};
use omnilet_hmi_render::layout::HitRegion;

fn lcg(state: &mut u64) -> u32 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*state >> 33) as u32
}

fn region(id: u32, x: f32, y: f32, width: f32, height: f32) -> HitRegion {
    HitRegion {
        id,
        rect: Rect { x, y, width, height },
    }
}

#[test]
fn indexed_matches_linear_for_deterministic_grid_and_edges() {
    let mut state = 0x1234_5678_9abc_def0u64;
    let mut hits = Vec::with_capacity(2048);
    for id in 1..=2048u32 {
        let x = (lcg(&mut state) % 1200) as f32 / 10.0 - 20.0;
        let y = (lcg(&mut state) % 900) as f32 / 10.0 - 20.0;
        let width = (lcg(&mut state) % 300) as f32 / 10.0;
        let height = (lcg(&mut state) % 200) as f32 / 10.0;
        hits.push(region(id, x, y, width, height));
    }
    let index = HitIndex::new(&hits);
    let mut points = Vec::new();
    for col in 0..=64 {
        for row in 0..=32 {
            let x = col as f32 * 16.0;
            let y = row as f32 * 22.25;
            points.push((x, y));
            points.push((x + 0.001, y - 0.001));
            points.push((-x, -y));
        }
    }
    for hit in hits.iter().take(120) {
        let r = hit.rect;
        points.push((r.x, r.y));
        points.push((r.x + r.width, r.y));
        points.push((r.x, r.y + r.height));
        points.push((r.x + r.width / 2.0, r.y + r.height / 2.0));
    }
    for (x, y) in points {
        assert_eq!(
            index.hit_test(x, y),
            hit_test(&hits, x, y),
            "point ({x}, {y})"
        );
    }
}

#[test]
fn overlapping_regions_pick_topmost_last_emitted() {
    let mut hits: Vec<HitRegion> = (0..70)
        .map(|id| region(id + 1, 200.0 + id as f32, 200.0, 10.0, 10.0))
        .collect();
    hits.push(region(1, 0.0, 0.0, 100.0, 100.0));
    hits.push(region(2, 50.0, 0.0, 100.0, 100.0));
    hits.push(region(3, 10.0, 10.0, 0.0, 10.0));
    let index = HitIndex::new(&hits);
    assert_eq!(index.hit_test(10.0, 10.0), Some(1));
    assert_eq!(index.hit_test(50.0, 10.0), Some(2));
    assert_eq!(index.hit_test(100.0, 10.0), Some(2));
    assert_eq!(index.hit_test(150.0, 10.0), None);
    assert_eq!(index.hit_test(10.0, 100.0), None);
    assert_eq!(index.hit_test(f32::NAN, 10.0), None);
    assert_eq!(index.hit_test(50.0, 10.0), hit_test(&hits, 50.0, 10.0));
}

#[test]
fn oversized_rects_and_edges_match_linear() {
    let mut hits: Vec<HitRegion> = (0..70)
        .map(|id| region(id + 10, 300.0 + id as f32, 300.0, 5.0, 5.0))
        .collect();
    hits.push(region(1, 0.0, 0.0, 1024.0, 712.0));
    hits.push(region(2, 100.0, 100.0, 20.0, 20.0));
    let index = HitIndex::new(&hits);
    for (x, y) in [
        (0.0, 0.0),
        (1023.999, 711.999),
        (1024.0, 0.0),
        (-0.001, 0.0),
        (100.0, 100.0),
        (119.999, 119.999),
        (120.0, 120.0),
        (50.5, 50.5),
    ] {
        assert_eq!(index.hit_test(x, y), hit_test(&hits, x, y), "({x}, {y})");
    }
    assert_eq!(index.hit_test(50.5, 50.5), Some(1));
    assert_eq!(index.hit_test(100.0, 100.0), Some(2));
}

#[test]
fn huge_finite_and_negative_coordinates_match_linear() {
    let mut hits: Vec<HitRegion> = (0..70)
        .map(|id| region(id + 10, 10.0 + id as f32, 10.0, 2.0, 2.0))
        .collect();
    hits.push(region(1, 0.0, 0.0, f32::MAX, 100.0));
    hits.push(region(2, -1.0e30, -1.0e30, 1.0e30, 1.0e30));
    hits.push(region(3, f32::MAX / 4.0, 0.0, f32::MAX / 4.0, 10.0));
    hits.push(region(4, -10.25, -20.75, 30.5, 40.25));
    let index = HitIndex::new(&hits);
    for (x, y) in [
        (0.0, 0.0),
        (10.0, 10.0),
        (-1.0, -1.0),
        (-1.0e29, -1.0e29),
        (f32::MAX / 4.0, 1.0),
        (f32::MAX / 2.0, 5.0),
        (f32::MAX / 2.0, 10.0),
        (-10.25, -20.75),
        (-9.999, -20.749),
        (20.25, 19.5),
        (20.25, 20.0),
    ] {
        assert_eq!(
            index.hit_test(x, y),
            hit_test(&hits, x, y),
            "huge/negative point ({x}, {y})"
        );
    }
}

#[test]
fn nonfinite_rect_fields_fall_back_to_linear() {
    let mut hits: Vec<HitRegion> = (0..70)
        .map(|id| region(id + 1, 10.0 + id as f32, 10.0, 5.0, 5.0))
        .collect();
    hits.push(region(900, -1.0, 0.0, f32::INFINITY, 100.0));
    hits.push(region(901, 0.0, 0.0, f32::NAN, 10.0));
    let index = HitIndex::new(&hits);
    for (x, y) in [
        (0.0, 0.0),
        (5.5, 5.5),
        (50.0, 50.0),
        (f32::INFINITY, 1.0),
        (f32::NAN, 1.0),
    ] {
        assert_eq!(index.hit_test(x, y), hit_test(&hits, x, y), "({x}, {y})");
    }
    assert_eq!(index.hit_test(5000.0, 50.0), Some(900));
}

#[test]
fn small_sets_zero_size_and_outside_match_linear() {
    let hits = vec![
        region(1, 0.0, 0.0, 0.0, 0.0),
        region(2, 5.0, 5.0, 0.0, 0.0),
        region(3, -5.0, -5.0, 10.0, 10.0),
    ];
    let index = HitIndex::new(&hits);
    assert_eq!(index.hit_test(5.0, 5.0), hit_test(&hits, 5.0, 5.0));
    assert_eq!(index.hit_test(0.0, 0.0), hit_test(&hits, 0.0, 0.0));
    assert_eq!(index.hit_test(f32::INFINITY, 5.0), None);
    assert_eq!(index.hit_test(1.0, 1.0), Some(3));
    assert_eq!(index.hit_test(10.0, 10.0), None);
    assert_eq!(HitIndex::new(&[]).hit_test(0.0, 0.0), None);
}
