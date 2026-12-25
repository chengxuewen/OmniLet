# Track H D6 — HMI renderer performance baseline record

- Date: 2026-12-25
- Commit: `4b5896d` (plus docs/evidence commit for this record)
- Operator: standalone harness `crates/omnilet-hmi-host/examples/hmi_render_bench.rs` (Task 6)
- Command: `pixi run cargo run -p omnilet-hmi-host --release --example hmi_render_bench -- --out docs/plans/track-h-d6-partial-redraw/evidence/hmi-renderer-baseline.json`
- Host/Build: Linux x86_64 (`Linux-5.15.0-139-generic-x86_64-with-glibc2.29`), 12th Gen Intel(R) Core(TM) i9-12950HX, Ubuntu 20.04 baseline host; release profile; rustc 1.97.1 (pixi); node v24.15.0; pixi 0.77.1
- Adapter/Backend: llvmpipe (LLVM 12.0.0, 256 bits), Vulkan (GPU leg pass)
- Fixture: deterministic 800x600 HMI grid, 130 ops including 64 FillRect cells and 64 default-font DrawTextV3 cells; initial differs from updated in cell 0 text; scenarios small_text (0.64% area), medium_block (12.8%), large_full (100%), empty (0%).
- Method: warmup 5, samples 30 per scenario; median/p50 and nearest-rank p95/max; raw samples in JSON. CPU separates pure-pixel raster, Frame PNG wrapper, and HeadlessRenderer empty-damage reuse. GPU offscreen timing is composite (CPU pixel raster + texture upload + full blit + full offscreen readback), as labeled in JSON. Every GPU sample asserts actual FrameMode/stat deltas and uploaded bytes; any unexpected fallback aborts without success JSON.
- Result: pass (record-only, Adjudications 5 and A1 record-only ruling; no hard threshold or superiority claim).

## CPU p50 / p95 / max (ms)

| Scenario | Damage area | Pixel full | Pixel partial | Frame full | Frame partial |
|---|---:|---|---|---|---|
| small_text | 3072 px (0.64%) | p50 2.719 / p95 2.836 / max 2.881 | p50 0.426 / p95 0.449 / max 0.467 | p50 15.082 / p95 15.743 / max 15.803 | p50 13.296 / p95 14.221 / max 14.273 |
| medium_block | 61440 px (12.80%) | p50 2.569 / p95 2.625 / max 2.636 | p50 0.970 / p95 1.001 / max 1.069 | p50 15.289 / p95 16.067 / max 16.118 | p50 13.982 / p95 14.614 / max 14.722 |
| large_full | 480000 px (100.00%) | p50 2.763 / p95 3.098 / max 3.128 | p50 3.309 / p95 3.448 / max 3.900 | p50 15.083 / p95 15.916 / max 15.963 | p50 16.238 / p95 18.651 / max 18.725 |
| empty_damage_reuse (HeadlessRenderer) | 0 | p50 0.007 / p95 0.008 / max 0.008 | n/a | n/a | n/a |

## GPU offscreen composite p50 / p95 / max (ms) and uploaded bytes

| Scenario | Full submit | Partial submit | Uploaded full | Uploaded partial |
|---|---|---|---:|---:|
| small_text | p50 4.342 / p95 4.642 / max 6.704 | p50 1.643 / p95 1.916 / max 2.370 | 1920000 | 12288 |
| medium_block | p50 4.660 / p95 6.908 / max 7.185 | p50 2.573 / p95 3.597 / max 3.683 | 1920000 | 245760 |
| large_full | p50 4.831 / p95 6.433 / max 7.296 | p50 5.067 / p95 5.615 / max 7.468 | 1920000 | 1920000 |
| empty_damage_reuse | p50 0.930 / p95 1.298 / max 1.481 | n/a | 0 | 0 |

Notes: large_full is intentionally the worst case for partial redraw (full damage still pays seeding/clipping overhead); it is recorded as a boundary, not hidden. CPU pure-pixel partial improves small_text and medium_block; Frame PNG wrapper and offscreen composite timings include full-frame readback/PNG costs as separated above. No WebView/CEF comparison is made in D6; A1 evidence is unchanged.
