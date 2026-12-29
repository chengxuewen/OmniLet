mod common;

use common::gallery_hmi_dir;
use omnilet_gallery::smoke::{CheckReport, run_backend_stage, run_native_stage};

#[test]
fn check_report_lines_match_pinned_contract() {
    let report = CheckReport {
        native_sections: 7,
        input_ok: true,
        edit_ok: true,
        painted: true,
        served: 5,
        click_ok: true,
        key_ok: true,
        native_enabled: 2,
    };
    assert_eq!(
        report.lines(),
        vec![
            "GALLERY_NATIVE sections=7 input=ok edit=ok".to_string(),
            "GALLERY_WEB painted=1 served=5 click=ok key=ok".to_string(),
            "GALLERY_BACKENDS native_enabled=2 webgl=disabled webgpu=disabled".to_string(),
            "GALLERY_CHECK ok".to_string(),
        ]
    );
    assert!(report.lines().iter().all(|line| !line.contains("GALLERY_ERROR")));
    assert_eq!(report.lines().last().map(String::as_str), Some("GALLERY_CHECK ok"));
}

#[test]
fn check_native_stage_drives_all_sections_input_and_edit_paths() {
    run_native_stage(gallery_hmi_dir()).expect("native check stage passes");
    run_native_stage(gallery_hmi_dir()).expect("native check stage deterministic");
}

#[test]
fn check_native_stage_fails_closed_with_named_stage() {
    let error = run_native_stage(std::path::Path::new("/nonexistent/gallery-hmi"))
        .expect_err("missing hmi dir must fail");
    assert_eq!(error.stage, "native");
    assert!(error.reason.contains("missing") || error.reason.contains("load"));
}

#[test]
fn check_backend_stage_reports_enabled_native_and_disabled_web() {
    let enabled = run_backend_stage().expect("backend probe stage passes");
    assert!(enabled >= 1, "Linux host must probe at least one native backend");
}

#[test]
fn linux_check_lines_unchanged() {
    let report = CheckReport {
        native_sections: 7,
        input_ok: true,
        edit_ok: true,
        painted: true,
        served: 4,
        click_ok: true,
        key_ok: true,
        native_enabled: 2,
    };
    assert_eq!(
        report.lines(),
        vec![
            "GALLERY_NATIVE sections=7 input=ok edit=ok".to_string(),
            "GALLERY_WEB painted=1 served=4 click=ok key=ok".to_string(),
            "GALLERY_BACKENDS native_enabled=2 webgl=disabled webgpu=disabled".to_string(),
            "GALLERY_CHECK ok".to_string(),
        ]
    );
}

#[cfg(target_os = "macos")]
mod macos_checks {
    use omnilet_gallery::smoke_macos::{MacCheckReport, MacWebCheck, require_engine};

    fn report(scale: f32) -> MacCheckReport {
        MacCheckReport {
            scale,
            native_frame_width: 2048,
            native_frame_height: 1424,
            wkwebview: MacWebCheck {
                engine: "wkwebview",
                painted: true,
                served: 5,
                click_ok: true,
                key_ok: true,
                frame_width: 2048,
                frame_height: 1424,
            },
            cef: MacWebCheck {
                engine: "cef",
                painted: true,
                served: 6,
                click_ok: true,
                key_ok: true,
                frame_width: 2048,
                frame_height: 1424,
            },
            native_enabled: 1,
        }
    }

    #[test]
    fn macos_check_lines_are_exact_in_order() {
        let lines = report(2.0).lines().expect("scale 2 report lines");
        assert_eq!(
            lines,
            vec![
                "GALLERY_NATIVE sections=7 input=ok edit=ok".to_string(),
                "GALLERY_DISPLAY logical=1024x768 scale=2 physical=2048x1536 topbar=112"
                    .to_string(),
                "GALLERY_WEB engine=wkwebview painted=1 served=5 click=ok key=ok".to_string(),
                "GALLERY_WEB engine=cef painted=1 served=6 click=ok key=ok".to_string(),
                "GALLERY_BACKENDS native_enabled=1 webgl=disabled webgpu=disabled".to_string(),
                "GALLERY_CHECK ok scale=2".to_string(),
            ]
        );
    }

    #[test]
    fn macos_check_display_line_scale_two_is_2048x1536_topbar_112() {
        let lines = report(2.0).lines().expect("lines");
        assert_eq!(
            lines[1],
            "GALLERY_DISPLAY logical=1024x768 scale=2 physical=2048x1536 topbar=112"
        );
        let scale_one = MacCheckReport {
            scale: 1.0,
            native_frame_width: 1024,
            native_frame_height: 712,
            wkwebview: MacWebCheck {
                frame_width: 1024,
                frame_height: 712,
                ..report(2.0).wkwebview
            },
            cef: MacWebCheck {
                frame_width: 1024,
                frame_height: 712,
                ..report(2.0).cef
            },
            native_enabled: 1,
        };
        let lines_one = scale_one.lines().expect("scale 1 lines");
        assert_eq!(
            lines_one[1],
            "GALLERY_DISPLAY logical=1024x768 scale=1 physical=1024x768 topbar=56"
        );
    }

    #[test]
    fn macos_check_fails_closed_when_cef_unavailable() {
        let error = require_engine("cef", Err("CEF_BUNDLE_MISSING")).expect_err("cef unavailable");
        assert_eq!(error.stage, "web_engine");
        assert_eq!(error.reason, "CEF_BUNDLE_MISSING");
        assert_eq!(
            format!("GALLERY_ERROR {} {}", error.stage, error.reason),
            "GALLERY_ERROR web_engine CEF_BUNDLE_MISSING"
        );
        let boot = require_engine("cef", Err("CEF_BOOT_FAILED")).expect_err("boot failure");
        assert_eq!(boot.reason, "CEF_BOOT_FAILED");
    }

    #[test]
    fn macos_check_fails_closed_on_wkwebview_unavailable() {
        let error =
            require_engine("wkwebview", Err("WKWEBVIEW_UNAVAILABLE")).expect_err("wk unavailable");
        assert_eq!(error.stage, "web_engine");
        assert_eq!(error.reason, "WKWEBVIEW_UNAVAILABLE");
        assert_eq!(
            format!("GALLERY_ERROR {} {}", error.stage, error.reason),
            "GALLERY_ERROR web_engine WKWEBVIEW_UNAVAILABLE"
        );
    }

    #[test]
    fn macos_check_fails_closed_on_frame_dimension_mismatch() {
        let mut bad_native = report(2.0);
        bad_native.native_frame_height = 712;
        let error = bad_native.lines().expect_err("native mismatch");
        assert_eq!(error.stage, "render");
        assert_eq!(error.reason, "SCALE_DIMENSION_MISMATCH");

        let mut bad_cef = report(2.0);
        bad_cef.cef.frame_width = 1024;
        let error = bad_cef.lines().expect_err("cef mismatch");
        assert_eq!(error.stage, "render");
        assert_eq!(error.reason, "SCALE_DIMENSION_MISMATCH");

        let mut bad_wk = report(2.0);
        bad_wk.wkwebview.frame_height = 712;
        let error = bad_wk.lines().expect_err("wk mismatch");
        assert_eq!(error.stage, "render");
        assert_eq!(error.reason, "SCALE_DIMENSION_MISMATCH");

        let mut bad_report = report(2.0);
        bad_report.scale = 1.0;
        let error = bad_report.lines().expect_err("scale mismatch");
        assert_eq!(error.stage, "render");
        assert_eq!(error.reason, "SCALE_DIMENSION_MISMATCH");
    }
}
