use omnilet_displaylist::{Color, Op};
use omnilet_hmi_host::benchmark::{
    SCENE_BENCH_HEIGHT, SCENE_BENCH_MATRIX, SCENE_BENCH_WIDTH, build_fixture,
    build_scene_fixture, build_scene_hits, build_scene_layout, percentiles,
};
use omnilet_hmi_render::layout::{LayoutNode, Size, layout_tree};

#[test]
fn fixture_has_expected_dimensions_ops_and_damage_scenarios() {
    let fixture = build_fixture();
    assert_eq!(fixture.width, 800);
    assert_eq!(fixture.height, 600);
    assert!(fixture.initial.ops.len() >= 60);
    assert!(matches!(
        fixture.initial.ops.first(),
        Some(Op::Clear { color }) if color.a == 255
    ));
    assert_ne!(fixture.initial, fixture.updated);
    assert!(fixture.initial.ops.iter().any(|op| matches!(op, Op::DrawTextV3 { font, .. } if font == "default")));
    let names: Vec<&str> = fixture.scenarios.iter().map(|scenario| scenario.name).collect();
    assert_eq!(names, vec!["small_text", "medium_block", "large_full", "empty"]);

    let area = |name: &str| -> u64 {
        fixture
            .scenarios
            .iter()
            .find(|scenario| scenario.name == name)
            .map(|scenario| {
                scenario
                    .damage
                    .iter()
                    .map(|rect| u64::from(rect.width) * u64::from(rect.height))
                    .sum()
            })
            .expect("scenario")
    };
    for scenario in &fixture.scenarios {
        for rect in &scenario.damage {
            assert!(rect.x >= 0 && rect.y >= 0);
            assert!(rect.x as u64 + u64::from(rect.width) <= 800);
            assert!(rect.y as u64 + u64::from(rect.height) <= 600);
        }
    }
    assert!(area("small_text") > 0);
    assert!(area("small_text") < area("medium_block"));
    assert!(area("medium_block") < area("large_full"));
    assert_eq!(area("large_full"), 800 * 600);
    assert_eq!(area("empty"), 0);
}

#[test]
fn percentiles_use_median_p50_and_nearest_rank_p95() {
    let summary = percentiles(&[1.0, 2.0, 3.0, 4.0, 5.0]).expect("valid samples");
    assert_eq!(summary.p50, 3.0);
    assert_eq!(summary.p95, 5.0);
    assert_eq!(summary.max, 5.0);
    assert!(percentiles(&[]).is_err());
    assert!(percentiles(&[-1.0, 1.0]).is_err());
    assert!(percentiles(&[f64::NAN, 1.0]).is_err());
    assert!(percentiles(&[f64::INFINITY, 1.0]).is_err());
}

fn scene_area(scenario: &omnilet_hmi_host::benchmark::Scenario) -> u64 {
    scenario
        .damage
        .iter()
        .map(|rect| u64::from(rect.width) * u64::from(rect.height))
        .sum()
}

fn box_count(node: &LayoutNode) -> usize {
    if node.children.is_empty() {
        1
    } else {
        node.children.iter().map(box_count).sum()
    }
}

#[test]
fn scene_matrix_and_fixtures_are_deterministic_and_ordered() {
    assert_eq!(
        SCENE_BENCH_MATRIX,
        [(100, 10), (1000, 100), (10000, 0), (10000, 1000)]
    );
    for (items, texts) in SCENE_BENCH_MATRIX {
        let fixture = build_scene_fixture(items, texts).expect("scene fixture");
        assert_eq!(fixture.width, SCENE_BENCH_WIDTH);
        assert_eq!(fixture.height, SCENE_BENCH_HEIGHT);
        assert_eq!(fixture.items, items);
        assert_eq!(fixture.texts, texts);
        assert_eq!(fixture.initial.ops.len(), items + texts + 2);
        assert_eq!(fixture.updated.ops.len(), items + texts + 2);
        assert_ne!(fixture.initial, fixture.updated);
        let names: Vec<&str> = fixture.scenarios.iter().map(|scenario| scenario.name).collect();
        assert_eq!(names, vec!["small_text", "medium_block", "large_full", "empty"]);
        let small = scene_area(&fixture.scenarios[0]);
        let medium = scene_area(&fixture.scenarios[1]);
        let large = scene_area(&fixture.scenarios[2]);
        let empty = scene_area(&fixture.scenarios[3]);
        assert!(small > 0 && small < medium);
        assert!(medium < large);
        assert_eq!(large, u64::from(SCENE_BENCH_WIDTH) * u64::from(SCENE_BENCH_HEIGHT));
        assert_eq!(empty, 0);
        for scenario in &fixture.scenarios {
            for rect in &scenario.damage {
                assert!(rect.x >= 0 && rect.y >= 0);
                assert!(rect.x as u64 + u64::from(rect.width) <= u64::from(SCENE_BENCH_WIDTH));
                assert!(rect.y as u64 + u64::from(rect.height) <= u64::from(SCENE_BENCH_HEIGHT));
            }
        }
        let again = build_scene_fixture(items, texts).expect("repeat fixture");
        assert_eq!(fixture.initial, again.initial);
        assert_eq!(fixture.updated, again.updated);
    }
    assert!(build_scene_fixture(0, 0).is_err());
    assert!(build_scene_fixture(10, 11).is_err());
}

#[test]
fn scene_layout_and_hits_match_item_counts() {
    assert!(build_scene_layout(0).is_err());
    assert!(build_scene_hits(0).is_err());
    for items in [100usize, 1000, 10000] {
        let layout = build_scene_layout(items).expect("scene layout");
        assert_eq!(box_count(&layout), items);
        let out = layout_tree(
            &layout,
            Size { width: SCENE_BENCH_WIDTH, height: SCENE_BENCH_HEIGHT },
            Color { r: 255, g: 255, b: 255, a: 255 },
        )
        .expect("layout succeeds");
        assert!(!out.display_list.ops.is_empty());
        let hits = build_scene_hits(items).expect("scene hits");
        assert_eq!(hits.len(), items);
        for (index, hit) in hits.iter().enumerate() {
            assert_eq!(hit.id as usize, index + 1);
            assert!(hit.rect.width > 0.0 && hit.rect.height > 0.0);
            assert!(hit.rect.x >= 0.0 && hit.rect.y >= 0.0);
            assert!(hit.rect.x + hit.rect.width <= SCENE_BENCH_WIDTH as f32);
            assert!(hit.rect.y + hit.rect.height <= SCENE_BENCH_HEIGHT as f32);
        }
        assert_eq!(hits, build_scene_hits(items).expect("repeat hits"));
    }
}
