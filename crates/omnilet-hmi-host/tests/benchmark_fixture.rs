use omnilet_displaylist::Op;
use omnilet_hmi_host::benchmark::{build_fixture, percentiles};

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
