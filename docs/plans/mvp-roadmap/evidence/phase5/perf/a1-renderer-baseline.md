# Gate A1 — renderer-level performance benchmark record

- Date: 2026-12-23
- Operator: automated harness `scripts/renderer_benchmark.py` (Task 4 + review fix `2d3739f`; user-authorized execution; record-only ruling by user)
- Command: `pixi run measure-renderer -- --out docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.json`
- Host/Build: Linux x86_64 (12th Gen Intel Core i9-12950HX, 8 CPUs, 8.3 GB RAM), rustc 1.97.1, node v26.10.0, commit `2d3739f`, X11 windowed display `:0` (`x11-windowed`)
- Fixture/Scenario: `compiler/tests/fixtures/perf-render` (1500-bar large-data chart; sha256 `762605c188ebf3a494771d8b58ad574e9139670a2cb0cb33ce2510156ea0fa25`), target `web`, mode `prod`
- Renderer/Engine: own runtime standard CEF WebView path (`rendererMode: standard-cef`; measured host binary `target/debug/omnilet-container`, profile `debug`; HMI self-draw renderer not built)
- Baseline: Playwright Chromium `136.0.7103.25`, same windowed display and CDP measurement
- Metrics: startup_ms own median 207.5 (max 214.9) vs baseline median 261.8 (max 355.7); firstPaint_ms own median 293.9 (max 381.2) vs baseline median 621.1 (max 809.3); peak_mb own median 774.8 (max 777.5) vs baseline median 809.5 (max 813.4); frame_ms own p50 20.0 / p95 20.1 / max 20.1 vs baseline p50 20.0 / p95 20.1 / max 27.0; size_delta_b 3057072 (stripped release container 3395216 B - stripped minimal stub 338144 B)
- Result: pass (record-only per Adjudication 1 ruling A: benchmark evidence complete/reproducible; NOT a performance-superiority claim)
- Evidence: `docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.json` (raw samples, environment incl. harness sha256 `9f678034...f6fb`, fixture hash, size hashes)
- Notes: runs 5, warmup 2; no negative rAF intervals (first delta skipped); gaps recorded in JSON: HMI self-draw renderer not built (standard CEF path measured), performance leg uses debug container host binary while size_delta_b uses stripped release binary, frameMs is 120 rAF intervals under a CDP transform mutation (no CSS keyframes; not a paint-breakdown trace), labels hidden for deterministic layout and firstPaintMs includes DOM marker + CDP round-trip, memoryPeakMb is max summed process-tree RSS sampled every 100ms from spawn through 2s after ready (not GNU time wait4 peak RSS), baseline Chromium version may differ from CEF Chromium version. Numeric performance thresholds/superiority claims require a separate later ruling. Size-delta release binary was built with a throwaway ephemeral release key for measurement only, not a shipping key.
