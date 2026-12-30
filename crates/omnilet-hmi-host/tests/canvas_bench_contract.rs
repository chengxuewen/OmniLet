use std::process::Command;
#[test]
fn canvas_bench_writes_record_only_json() {
    let out = std::env::temp_dir().join(format!("canvas-bench-{}.json", std::process::id()));
    let status = Command::new("cargo")
        .args(["run", "--quiet", "-p", "omnilet-hmi-host", "--example", "canvas_bench", "--", "--out"])
        .arg(&out)
        .status()
        .expect("spawn");
    assert!(status.success());
    let text = std::fs::read_to_string(&out).expect("json");
    assert!(text.contains("\"scope\":\"canvas-cpu-backend\""));
    assert!(text.contains("\"shapes\":1000"));
    let _ = std::fs::remove_file(out);
}
