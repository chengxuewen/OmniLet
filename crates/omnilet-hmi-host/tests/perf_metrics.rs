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
    assert_eq!(s.render_ms_p50, Some(7.0));
    assert_eq!(s.render_ms_p95, Some(11.0));
    assert!(s.fps.unwrap() > 0.0);
    m.reset();
    assert_eq!(m.snapshot().frames, 0);
    assert_eq!(m.snapshot().fps, None);
}
