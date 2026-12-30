use omnilet_hmi_host::perf::{PerfMonitor, PerfSample};

#[test]
fn perf_monitor_percentiles_and_reset() {
    let mut m = PerfMonitor::new();
    m.record(PerfSample { frame_ms: 16.0, work_ms: 2.0, raster_ms: Some(3.0) });
    m.record(PerfSample { frame_ms: 16.0, work_ms: 4.0, raster_ms: Some(5.0) });
    m.record(PerfSample { frame_ms: 20.0, work_ms: 6.0, raster_ms: Some(7.0) });
    m.record(PerfSample { frame_ms: 40.0, work_ms: 8.0, raster_ms: Some(9.0) });
    let s = m.snapshot();
    assert_eq!(s.frames, 4);
    assert_eq!(s.frame_ms_p50, Some(16.0));
    assert_eq!(s.frame_ms_p95, Some(40.0));
    assert_eq!(s.render_ms_p50, Some(9.0));
    assert_eq!(s.render_ms_p95, Some(17.0));
    assert_eq!(s.fps, Some(43.48));
    m.reset();
    assert_eq!(m.snapshot().frames, 0);
    assert_eq!(m.snapshot().fps, None);
}

#[test]
fn perf_monitor_nearest_rank_larger_sample_and_trailing_fps() {
    let mut m = PerfMonitor::new();
    for i in 1..=100 {
        m.record(PerfSample { frame_ms: i as f32, work_ms: i as f32, raster_ms: Some(1.0) });
    }
    let s = m.snapshot();
    assert_eq!(s.frames, 100);
    assert_eq!(s.frame_ms_p50, Some(50.0));
    assert_eq!(s.frame_ms_p95, Some(95.0));
    assert_eq!(s.render_ms_p50, Some(51.0));
    assert_eq!(s.render_ms_p95, Some(96.0));
    m.reset();
    for _ in 0..80 {
        m.record(PerfSample { frame_ms: 20.0, work_ms: 1.0, raster_ms: Some(1.0) });
    }
    // trailing 1000ms keeps the newest 50 samples at 20ms => 50 fps
    assert_eq!(m.snapshot().fps, Some(50.0));
}
