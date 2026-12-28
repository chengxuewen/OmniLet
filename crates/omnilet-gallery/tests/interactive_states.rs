mod common;
use common::gallery_hmi_dir;
use omnilet_gallery::interactive_states::{
    STATE_SCENARIOS, StateScenario, apply_native, check_markers,
};
use omnilet_gallery::native_view::NativeView;

#[test]
fn state_scenarios_cover_interaction_states() {
    let names: Vec<&str> = STATE_SCENARIOS.iter().map(|s| s.name).collect();
    assert_eq!(
        names,
        vec![
            "buttons-increment",
            "buttons-echo",
            "buttons-reset",
            "lists-add-toggle",
            "state-reactive-ref",
            "state-reset",
            "input-focused",
            "input-edited",
            "updates-tick",
            "updates-reset",
        ]
    );
    assert!(
        STATE_SCENARIOS
            .iter()
            .all(|s| !s.actions.is_empty() && !s.markers.is_empty())
    );
}

#[test]
fn state_scenarios_reach_expected_native_markers() {
    for scenario in STATE_SCENARIOS {
        let mut view = NativeView::load(gallery_hmi_dir()).unwrap();
        apply_native(&mut view, scenario).unwrap();
        check_markers(view.session().tree(), scenario).unwrap();
    }
    let bogus = StateScenario {
        name: "bogus",
        actions: &[],
        markers: &["missing marker"],
        absent: &[],
    };
    let view = NativeView::load(gallery_hmi_dir()).unwrap();
    assert!(check_markers(view.session().tree(), &bogus).is_err());
}
