# Canvas Stress Baseline (record-only)

- Date: 2026-12-30
- Host: Ubuntu Linux x86_64 (5.15.0-139-generic), release profile example.
- Commit: master `505cdda` (benchmark code refreshed in the closeout workspace).
- Scope: direct DisplayList v6 Canvas raster benchmark (`canvas-cpu-backend`); no layout, JS facade, compiler, or HUD overhead; no GPU claim; no FPS or pass/fail threshold; warm-cache, 5 samples per run.
- Raw JSON: `canvas-stress-baseline.json` (authoritative).
- Fixtures: `canvas-shapes-100` and `canvas-shapes-1000` (triangle / dashed stroke / linear-gradient rect) drawn through DisplayList v6 Canvas ops on CPU Skia.
- Observed: encode p50 0.0023 ms / 0.0242 ms; rasterFull p50 1.156 ms / 4.570 ms, p95 1.516 ms / 4.696 ms.
- `rasterDamage` is recorded as null/unsupported because Canvas ops in this subset fall back to full raster on partial damage.
