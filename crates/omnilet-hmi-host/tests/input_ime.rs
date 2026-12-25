use omnilet_displaylist::Rect;
use omnilet_hmi_host::ime::{IME_MAX_BYTES, ImeError, ImeState};
use omnilet_hmi_host::input::InputRouter;
use omnilet_hmi_render::layout::HitRegion;

fn hits() -> Vec<HitRegion> {
    vec![
        HitRegion {
            id: 1,
            rect: Rect { x: 0.0, y: 0.0, width: 40.0, height: 20.0 },
        },
        HitRegion {
            id: 2,
            rect: Rect { x: 10.0, y: 0.0, width: 40.0, height: 20.0 },
        },
    ]
}

#[test]
fn activation_requires_down_and_up_on_the_same_topmost_region() {
    let mut router = InputRouter::new(hits());
    assert_eq!(router.down(15.0, 5.0), Some(2));
    assert_eq!(router.up(15.0, 5.0), Some(2));
    assert_eq!(router.down(15.0, 5.0), Some(2));
    assert_eq!(router.up(5.0, 5.0), None);
    assert_eq!(router.pressed(), None);
}

#[test]
fn ime_preedit_commit_is_bounded_and_clears_state() {
    let mut ime = ImeState::new();
    ime.preedit("ni", Some(2)).expect("preedit");
    assert_eq!(ime.composition().unwrap().text, "ni");
    assert_eq!(
        ime.commit("\u{4f60}\u{597d}").expect("commit"),
        Some("\u{4f60}\u{597d}".to_owned())
    );
    assert!(ime.composition().is_none());
    let too_long = "a".repeat(257);
    assert_eq!(ime.commit(&too_long), Err(ImeError::TooLong { max_bytes: 256 }));
}

#[test]
fn down_outside_or_non_finite_returns_none() {
    let mut router = InputRouter::new(hits());
    assert_eq!(router.down(80.0, 5.0), None);
    assert_eq!(router.pressed(), None);
    assert_eq!(router.down(f32::NAN, 5.0), None);
    assert_eq!(router.pressed(), None);
    assert_eq!(router.down(15.0, f32::INFINITY), None);
    assert_eq!(router.pressed(), None);
    assert_eq!(router.up(15.0, 5.0), None);
}

#[test]
fn replace_hits_clears_armed_press() {
    let mut router = InputRouter::new(hits());
    assert_eq!(router.down(15.0, 5.0), Some(2));
    assert_eq!(router.pressed(), Some(2));
    router.replace_hits(vec![HitRegion {
        id: 3,
        rect: Rect { x: 10.0, y: 0.0, width: 40.0, height: 20.0 },
    }]);
    assert_eq!(router.pressed(), None);
    assert_eq!(router.up(15.0, 5.0), None);
    assert_eq!(router.down(15.0, 5.0), Some(3));
}

#[test]
fn cancel_clears_press_and_composition() {
    let mut router = InputRouter::new(hits());
    assert_eq!(router.down(15.0, 5.0), Some(2));
    router.cancel();
    assert_eq!(router.pressed(), None);
    assert_eq!(router.up(15.0, 5.0), None);
    let mut ime = ImeState::new();
    ime.preedit("ni", Some(1)).expect("preedit");
    ime.cancel();
    assert!(ime.composition().is_none());
}

#[test]
fn preedit_rejects_invalid_cursor_and_retains_state() {
    let mut ime = ImeState::new();
    assert_eq!(ime.preedit("abc", Some(4)), Err(ImeError::InvalidCursor));
    assert!(ime.composition().is_none());
    ime.preedit("\u{4f60}\u{597d}", Some(3)).expect("valid boundary");
    assert_eq!(ime.preedit("\u{4f60}\u{597d}", Some(1)), Err(ImeError::InvalidCursor));
    assert_eq!(ime.composition().unwrap().text, "\u{4f60}\u{597d}");
    let too_long = "a".repeat(IME_MAX_BYTES + 1);
    assert_eq!(
        ime.preedit(&too_long, None),
        Err(ImeError::TooLong { max_bytes: IME_MAX_BYTES })
    );
    assert_eq!(ime.composition().unwrap().text, "\u{4f60}\u{597d}");
}

#[test]
fn commit_without_preedit_returns_text_and_clears_composition() {
    let mut ime = ImeState::new();
    assert_eq!(ime.commit("abc").expect("commit"), Some("abc".to_owned()));
    assert!(ime.composition().is_none());
    ime.preedit("ni", Some(2)).expect("preedit");
    let too_long = "b".repeat(IME_MAX_BYTES + 1);
    assert_eq!(
        ime.commit(&too_long),
        Err(ImeError::TooLong { max_bytes: IME_MAX_BYTES })
    );
    assert_eq!(ime.composition().unwrap().text, "ni");
}

#[test]
fn empty_commit_returns_none() {
    let mut ime = ImeState::new();
    ime.preedit("ni", Some(2)).expect("preedit");
    assert_eq!(ime.commit("").expect("empty commit"), None);
    assert!(ime.composition().is_none());
}
