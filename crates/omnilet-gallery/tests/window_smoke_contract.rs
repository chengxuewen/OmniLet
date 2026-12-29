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

#[cfg(target_os = "macos")]
mod macos_smoke_contract {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use omnilet_gallery::macos_smoke::{
        FAILURE_TOKENS, MacInputHelper, macos_smoke_success_line, native_shown_state,
        release_inputs, smoke_failure, validate_helper_status,
    };

    fn fake_helper(name: &str, fail_restore: bool) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "omnilet-smoke-test-{}-{}",
            name,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        let log = dir.join("calls.log");
        let script = dir.join("fake_helper.sh");
        let restore_body = if fail_restore {
            r#"printf '{"error":"HELPER_FAILED"}\n'; exit 1"#
        } else {
            r#"printf '{"ok":true}\n'"#
        };
        let body = format!(
            r#"#!/bin/sh
echo "$@ offset=$OMNILET_MACOS_CONTENT_OFFSET_X,$OMNILET_MACOS_CONTENT_OFFSET_Y" >> "{log}"
case "$1" in
  status) printf '{{"axTrusted":true,"inputSource":"com.apple.keylayout.ABC","sources":["com.apple.keylayout.ABC","com.apple.inputmethod.SCIM.ITABC"]}}\n' ;;
  ime-restore) {restore_body} ;;
  *) printf '{{"ok":true}}\n' ;;
esac
"#,
            log = log.display()
        );
        fs::write(&script, body).expect("script");
        let mut perms = fs::metadata(&script).expect("meta").permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&script, perms).expect("chmod");
        (script, log)
    }

    #[test]
    fn macos_smoke_success_line_is_exact() {
        assert_eq!(
            macos_smoke_success_line(2.0),
            "GALLERY_WINDOW_SMOKE native=ok web=ok cef=ok toggle=ok sections=7 caret=exact edit=ok state=ok ime=ok clipboard=ok keymap=ok input=cgevent scale=2"
        );
        assert!(macos_smoke_success_line(1.0).ends_with("scale=1"));
    }

    #[test]
    fn smoke_fails_closed_without_ax_trust() {
        let json = r#"{"axTrusted":false,"inputSource":"com.apple.keylayout.ABC","sources":["com.apple.inputmethod.SCIM.ITABC"]}"#;
        let error = validate_helper_status(json).expect_err("untrusted AX must fail");
        assert_eq!(error.stage, "input");
        assert_eq!(error.reason, "AX_TRUSTED_MISSING");
    }

    #[test]
    fn smoke_fails_closed_without_scim_source() {
        let json = r#"{"axTrusted":true,"inputSource":"com.apple.keylayout.ABC","sources":["com.apple.keylayout.ABC"]}"#;
        let error = validate_helper_status(json).expect_err("missing SCIM must fail");
        assert_eq!(error.stage, "ime");
        assert_eq!(error.reason, "INPUT_SOURCE_MISSING");
    }

    #[test]
    fn smoke_fails_closed_with_cef_boot_fault() {
        assert_eq!(
            omnilet_cef::macos::boot_failure_token(true, true),
            Err("CEF_BOOT_FAILED")
        );
        assert_eq!(
            omnilet_cef::macos::boot_failure_token(false, false),
            Err("CEF_BUNDLE_MISSING")
        );
        let error = omnilet_gallery::smoke_macos::require_engine(
            "cef",
            omnilet_cef::macos::boot_failure_token(true, true),
        )
        .expect_err("boot fault must fail closed");
        assert_eq!(error.stage, "web_engine");
        assert_eq!(error.reason, "CEF_BOOT_FAILED");
        assert_eq!(
            format!("GALLERY_ERROR {} {}", error.stage, error.reason),
            "GALLERY_ERROR web_engine CEF_BOOT_FAILED"
        );
    }

    #[test]
    fn smoke_releases_inputs_on_failure() {
        let (script, log) = fake_helper("release-ok", false);
        let helper = MacInputHelper::new(script);
        let status = helper.status().expect("status");
        release_inputs(&helper, &status.input_source).expect("release ok");
        let calls = fs::read_to_string(&log).expect("calls log");
        assert!(calls.contains("ime-restore"));
        assert!(calls.contains("status"));

        let (failing, _) = fake_helper("release-fail", true);
        let failing_helper = MacInputHelper::new(failing);
        let error = release_inputs(&failing_helper, "com.apple.keylayout.ABC")
            .expect_err("restore failure must fail closed");
        assert_eq!(error.stage, "smoke");
        assert_eq!(error.reason, "RELEASE_INPUT_FAILED");
    }

    #[test]
    fn smoke_helper_passes_content_offset() {
        let (script, log) = fake_helper("content-offset", false);
        let helper = MacInputHelper::new(script).with_content_offset(0.0, 28.0);
        helper.click(10, 20).expect("click");
        let calls = fs::read_to_string(&log).expect("calls log");
        assert!(calls.contains("click 10 20 offset=0,28"), "{calls}");
    }

    #[test]
    fn smoke_engine_state_independent_and_retained() {
        assert!(FAILURE_TOKENS.contains(&("smoke", "STATE_ASSERTION_FAILED")));
        let error = smoke_failure("STATE_ASSERTION_FAILED");
        assert_eq!(
            format!("GALLERY_ERROR {} {}", error.stage, error.reason),
            "GALLERY_ERROR smoke STATE_ASSERTION_FAILED"
        );
    }

    #[test]
    fn smoke_edit_closure_sequence_assertions() {
        let error = smoke_failure("EDIT_ASSERTION_FAILED");
        assert_eq!(
            format!("GALLERY_ERROR {} {}", error.stage, error.reason),
            "GALLERY_ERROR smoke EDIT_ASSERTION_FAILED"
        );
        let shown_a = native_shown_state(
            r#"{"value":"ab cd","activeSection":"input","blurCount":1,"lastEvent":"blur"}"#,
        )
        .expect("state");
        let shown_b = native_shown_state(
            r#"{"value":"ab cd","activeSection":"input","blurCount":2,"lastEvent":"input"}"#,
        )
        .expect("state");
        assert_eq!(shown_a, shown_b);
        let changed =
            native_shown_state(r#"{"value":"changed","activeSection":"input"}"#).expect("state");
        assert_ne!(shown_a, changed);
    }

    #[test]
    fn smoke_assertion_failure_tokens_are_exact() {
        for token in [
            "IME_ASSERTION_FAILED",
            "CLIPBOARD_ASSERTION_FAILED",
            "KEYMAP_ASSERTION_FAILED",
        ] {
            assert!(FAILURE_TOKENS.contains(&("smoke", token)), "missing {token}");
            let error = smoke_failure(token);
            assert_eq!(error.stage, "smoke");
            assert_eq!(error.reason, token);
            assert_eq!(
                format!("GALLERY_ERROR {} {}", error.stage, error.reason),
                format!("GALLERY_ERROR smoke {token}")
            );
        }
    }
}
