use std::path::PathBuf;
use std::process::Command;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/testlab/fixtures/engine_matrix")
        .join(name)
}

fn runner() -> Command {
    Command::new(env!("CARGO_BIN_EXE_omnilet-engine-runner"))
}

#[cfg(feature = "rquickjs")]
#[test]
fn rquickjs_runs_both_shared_fixtures() {
    let output = runner()
        .args(["--engine", "rquickjs", "--script"])
        .arg(fixture("business_api.js"))
        .output()
        .expect("run rquickjs business fixture");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        r#"{"counter":2,"echo":"ok","storage":"v"}"#
    );
    let worker = runner()
        .args(["--engine", "rquickjs", "--script"])
        .arg(fixture("worker_l1.js"))
        .output()
        .expect("run rquickjs worker fixture");
    assert!(worker.status.success(), "{worker:?}");
    assert_eq!(
        String::from_utf8_lossy(&worker.stdout).trim(),
        r#"{"sum":3}"#
    );
}

#[cfg(feature = "v8")]
#[test]
fn v8_runs_both_shared_fixtures() {
    let output = runner()
        .args(["--engine", "v8", "--script"])
        .arg(fixture("business_api.js"))
        .output()
        .expect("run v8 business fixture");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        r#"{"counter":2,"echo":"ok","storage":"v"}"#
    );
    let worker = runner()
        .args(["--engine", "v8", "--script"])
        .arg(fixture("worker_l1.js"))
        .output()
        .expect("run v8 worker fixture");
    assert!(worker.status.success(), "{worker:?}");
    assert_eq!(
        String::from_utf8_lossy(&worker.stdout).trim(),
        r#"{"sum":3}"#
    );
}

#[cfg(all(feature = "jsc", target_os = "linux"))]
#[test]
fn jsc_runs_both_shared_fixtures_on_linux() {
    let output = runner()
        .args(["--engine", "jsc", "--script"])
        .arg(fixture("business_api.js"))
        .output()
        .expect("run jsc business fixture");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        r#"{"counter":2,"echo":"ok","storage":"v"}"#
    );
    let worker = runner()
        .args(["--engine", "jsc", "--script"])
        .arg(fixture("worker_l1.js"))
        .output()
        .expect("run jsc worker fixture");
    assert!(worker.status.success(), "{worker:?}");
    assert_eq!(
        String::from_utf8_lossy(&worker.stdout).trim(),
        r#"{"sum":3}"#
    );
}

#[cfg(not(all(feature = "jsc", target_os = "linux")))]
#[test]
fn jsc_reports_named_blocked_reason() {
    let output = runner()
        .args(["--engine", "jsc", "--script"])
        .arg(fixture("business_api.js"))
        .output()
        .expect("run jsc");
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(r#""status":"blocked""#), "{stdout}");
    assert!(
        stdout.contains(r#""reason":"JSC_REQUIRES_MACOS""#),
        "{stdout}"
    );
}

#[test]
fn unknown_engine_reports_unavailable() {
    let output = runner()
        .args(["--engine", "nope", "--script"])
        .arg(fixture("business_api.js"))
        .output()
        .expect("run unknown engine");
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(r#""status":"blocked""#), "{stdout}");
    assert!(
        stdout.contains(r#""reason":"ENGINE_UNAVAILABLE""#),
        "{stdout}"
    );
}
