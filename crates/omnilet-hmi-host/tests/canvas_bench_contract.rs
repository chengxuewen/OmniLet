use std::process::Command;
use serde_json::Value;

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
    let value: Value = serde_json::from_str(&text).expect("valid json");
    assert_eq!(value["schemaVersion"], 1);
    assert_eq!(value["profile"], "release");
    assert_eq!(value["scope"], "canvas-cpu-backend");
    assert!(value["notes"].as_str().is_some_and(|n| n.contains("no GPU claim")));
    let runs = value["runs"].as_array().expect("runs");
    assert_eq!(runs.len(), 2);
    for (run, shapes) in runs.iter().zip([100u64, 1000u64]) {
        assert_eq!(run["fixture"], format!("canvas-shapes-{shapes}"));
        assert_eq!(run["shapes"], shapes);
        assert!(run["encodedBytes"].as_u64().unwrap_or(0) > 0);
        assert!(run["encode"]["p50"].as_f64().unwrap_or(0.0) >= 0.0);
        assert!(run["encode"]["p95"].as_f64().is_some());
        assert!(run["rasterFull"]["p50"].as_f64().unwrap_or(0.0) >= 0.0);
        assert!(run["rasterFull"]["p95"].as_f64().is_some());
        assert!(run["rasterDamage"]["p50"].is_null());
        assert!(run["rasterDamage"]["unsupported"].as_str().is_some());
        assert!(run["checksum"].as_u64().unwrap_or(0) > 0);
    }
    let _ = std::fs::remove_file(out);
}
