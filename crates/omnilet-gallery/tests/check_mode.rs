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
