# Gate A1 — renderer-level performance benchmark record

- Date: 2026-12-23
- Operator: automated harness `scripts/renderer_benchmark.py` (Task 4, user-authorized execution; record-only ruling by user)
- Host/Build: Linux x86_64 (12th Gen Intel Core i9-12950HX, 8 CPUs, 8.3 GB RAM), rustc 1.97.1, node v26.10.0, commit ffba283 (harness retry fix included in Task 4 working tree), X11 windowed display `:0`
- Fixture/Scenario: `compiler/tests/fixtures/perf-render` (1500-bar large-data chart + labels; sha256 `b30329c8649079c2a5c598936d4cb106dfd8f535212ae606322253056eee54aa`), target `web`, mode `prod`
- Renderer/Engine: own runtime standard CEF WebView path (`rendererMode: standard-cef`; HMI self-draw renderer not built)
- Baseline: Playwright Chromium `136.0.7103.25`, same windowed display and CDP measurement
- Metrics: startup_ms own median 213.1 (max 314.0) vs baseline median 349.2 (max 612.7); peak_mb own median 772.6 (max 776.2) vs baseline median 803.9 (max 808.4); frame_ms own p50 20.0 / p95 20.1 / max 20.1 vs baseline p50 20.0 / p95 20.1 / max 20.1; size_delta_b 3057072 (stripped release container 3395216 B - stripped minimal stub 338144 B)
- Result: pass (record-only per Adjudication 1 ruling A: benchmark evidence complete/reproducible; NOT a performance-superiority claim)
- Evidence: `docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.json` (raw samples, environment, fixture hash, size hashes)
- Notes: runs 5, warmup 2; gaps recorded in JSON: HMI self-draw renderer not built (standard CEF path measured), frameMs is 120 rAF intervals under a CDP transform mutation (not a paint-breakdown trace), memoryPeakMb is max summed process-tree RSS sampled every 100ms from spawn through 2s after ready (not GNU time wait4 peak RSS), baseline Chromium version may differ from CEF Chromium version. Numeric performance thresholds/superiority claims require a separate later ruling. Size-delta release binary was built with a throwaway ephemeral release key for measurement only, not a shipping key.
