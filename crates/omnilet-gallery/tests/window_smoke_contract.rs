use omnilet_gallery::smoke::smoke_success_line;

#[cfg(target_os = "linux")]
use omnilet_gallery::smoke::SMOKE_SUCCESS_LINE;

#[cfg(target_os = "linux")]
use omnilet_gallery::xtest_smoke::{InputCleanup, client_to_root};

#[cfg(target_os = "linux")]
#[test]
fn window_smoke_success_line_is_pinned_exact() {
    assert_eq!(
        smoke_success_line(),
        "GALLERY_WINDOW_SMOKE native=ok web=ok toggle=ok sections=7 caret=exact input=xtest"
    );
    assert_eq!(SMOKE_SUCCESS_LINE, smoke_success_line());
    assert!(!SMOKE_SUCCESS_LINE.contains("GALLERY_ERROR"));
}

#[cfg(target_os = "linux")]
#[test]
fn xtest_client_coordinates_and_guards_fail_closed() {
    assert_eq!(client_to_root((100, 200), (10, 20), (1024, 768)), Ok((110, 220)));
    assert_eq!(client_to_root((0, 0), (0, 0), (1024, 768)), Ok((0, 0)));
    assert!(client_to_root((0, 0), (-1, 0), (1024, 768)).is_err());
    assert!(client_to_root((0, 0), (0, -1), (1024, 768)).is_err());
    assert!(client_to_root((0, 0), (1024, 0), (1024, 768)).is_err());
    assert!(client_to_root((0, 0), (0, 768), (1024, 768)).is_err());
    assert!(client_to_root((i32::MAX, 0), (1, 0), (1024, 768)).is_err());
}

#[cfg(target_os = "linux")]
#[test]
fn xtest_cleanup_tracks_button_and_keys_for_drop_release() {
    let mut cleanup = InputCleanup::default();
    assert_eq!(cleanup.pending_releases(), (false, Vec::new()));
    cleanup.mark_button_down();
    cleanup.mark_key_down(38);
    cleanup.mark_key_down(38);
    cleanup.mark_key_down(39);
    assert_eq!(cleanup.pending_releases(), (true, vec![38, 39]));
    cleanup.mark_button_up();
    cleanup.mark_key_up(38);
    assert_eq!(cleanup.pending_releases(), (false, vec![39]));
    cleanup.clear();
    assert_eq!(cleanup.pending_releases(), (false, Vec::new()));
}

#[cfg(target_os = "macos")]
#[test]
fn macos_smoke_contract_compiles() {
    assert!(!smoke_success_line().is_empty());
}
