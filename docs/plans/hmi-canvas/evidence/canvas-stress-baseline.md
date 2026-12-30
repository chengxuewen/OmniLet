# Canvas Stress Baseline (record-only)

- Date: 2026-12-30
- Scope: direct DisplayList v6 Canvas raster benchmark (`canvas-cpu-backend`); does not measure layout, JS facade, compiler, or HUD overhead; no perf pass/fail threshold.
- Raw JSON: `canvas-stress-baseline.json` (authoritative).
- Fixtures: 100 and 1000 shapes (triangle / dashed line / linear-gradient rect) drawn through DisplayList v6 Canvas ops and rasterized on CPU Skia.
- Host: Ubuntu Linux x86_64, release example; record-only warmup/sampling (5 samples).
