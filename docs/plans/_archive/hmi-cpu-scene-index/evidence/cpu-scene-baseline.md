# CPU Scene Benchmark Baseline (record-only)

- Date: 2026-12-30
- Host: Ubuntu Linux `5.15.0-139-generic` x86_64, CPU-only run (no wgpu adapter used)
- Code baseline: `9882d7d` + Task 3 example
- Scope: `raw-cpu-backend` — layout, shaping, DisplayList encode, CPU raster, hit-index build/query and upload byte formulas only; no JS/DynamicSession end-to-end timing
- Profile: release, warmup 5, samples 30; timings are milliseconds (p50/p95/max)
- Raw JSON: `cpu-scene-baseline.json` (authoritative)
- **Record-only: no pass/fail threshold is invented and no GPU/WebView comparison claim is made.**

## Matrix

`[(100 items, 10 texts), (1000, 100), (10000, 0), (10000, 1000)]` at `1024x712`.

## Stage timings (p50 ms)

| Items / texts | opCount | layout | shaping | encode | rasterFull | hitIndexBuild | hitIndexQuery | linearHitQuery |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 100 / 10 | 112 | 0.072 | 0.546 | 0.001 | 3.020 | 0.023 | 0.009 | 0.037 |
| 1000 / 100 | 1102 | 0.626 | 5.602 | 0.015 | 8.813 | 0.078 | 0.015 | 0.351 |
| 10000 / 0 | 10002 | 7.579 | 0.000 | 0.138 | 3.525 | 0.463 | 0.037 | 3.986 |
| 10000 / 1000 | 11002 | 9.134 | 62.834 | 0.167 | 70.295 | 0.492 | 0.038 | 4.162 |

p95 values are in the JSON; notable: `rasterFull` 5.919 / 10.980 / 5.693 / 78.142 ms; `hitIndexQuery` 0.009 / 0.019 / 0.042 / 0.044 ms; `linearHitQuery` 0.039 / 0.365 / 4.146 / 4.490 ms.

## Damage raster scenarios (p50 / p95 ms)

| Items / texts | small_text | medium_block | large_full |
|---|---:|---:|---:|
| 100 / 10 | 2.957 / 5.308 | 3.321 / 5.550 | 3.966 / 6.106 |
| 1000 / 100 | 3.166 / 4.306 | 6.257 / 9.474 | 10.495 / 19.698 |
| 10000 / 0 | 1.234 / 1.446 | 1.591 / 4.094 | 4.663 / 6.901 |
| 10000 / 1000 | 1.528 / 2.833 | 28.601 / 33.775 | 71.253 / 79.947 |

Damage area ratios per matrix run: `small_text` 0.0037 / 0.0009 / 0.0001 / 0.0001 (100/1000/10000-0/10000-1000 items), `medium_block` 0.0843 for all runs, `large_full` 1.0 for all runs; upload bytes full = 2,916,352 (1024*712*4), partial = area*4 (authoritative values in JSON).

## Observations (record-only)

- Hit-index query is faster than linear scan as item counts grow (10000 items: 0.038 ms vs 4.162 ms p50 per 256-point batch); index build is 0.492 ms for 10000 hits and is paid lazily on first pointer query, not per frame.
- Text-heavy scene (10000 items / 1000 texts) is dominated by shaping (62.8 ms) and full raster (70.3 ms); damage clipping cuts small_text to 1.5 ms but large_full remains 71.3 ms.
- Raw DisplayList encode is cheap (0.167 ms at 11002 ops); layout grows with item count (9.1 ms at 10000).
- These numbers are CPU-only raw-backend evidence; no hardware GPU or end-to-end DynamicSession claim.
