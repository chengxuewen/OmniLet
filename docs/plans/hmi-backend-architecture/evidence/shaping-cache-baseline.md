# Shaping Cache Baseline (record-only)

- Date: 2026-12-30
- Code: `c586315 perf(hmi): cache shaped text runs in FontRegistry`
- Host: Ubuntu Linux x86_64, CPU-only; `scene_bench` release, warmup 5, samples 30
- Scope: `raw-cpu-backend` (layout/shaping/encode/raster/hit-index/upload byte formulas); no JS/DynamicSession end-to-end timing and no GPU claim
- Raw JSON: `shaping-cache-baseline.json` (authoritative)

## Before/after comparison (p50 ms, same host/fixture)

Before = archived `_archive/hmi-cpu-scene-index/evidence/cpu-scene-baseline.json` (no shaping cache).
After = this file (FontRegistry shaped-text cache, bounded 4096 entries, clears wholesale on overflow, cleared on font register).

| Items / texts | rasterFull before | rasterFull after | shaping stage before | shaping stage after |
|---|---:|---:|---:|---:|
| 100 / 10 | 3.020 | 2.282 | 0.546 | 0.002 |
| 1000 / 100 | 8.813 | 2.804 | 5.602 | 0.026 |
| 10000 / 0 | 3.525 | 3.431 | 0.000 | 0.000 |
| 10000 / 1000 | 70.295 | 5.467 | 62.834 | 0.295 |

Damage raster p50 (after, ms; small_text / medium_block / large_full): 100/10 4.640 / 2.948 / 3.266; 1000/100 2.871 / 3.280 / 3.974; 10000/0 1.158 / 1.389 / 4.112; 10000/1000 1.231 / 2.418 / 6.386. Authoritative per-scenario numbers are in the JSON. Cold first-frame shaping cost remains the limiting factor for large unique-text scenes; warm cache cuts full raster to 5.467 ms at 10000/1000.

## Cache behavior and limits

- Warm-cache shaping hits return cloned `ShapedText` without rebuilding cosmic-text `Database`/`FontSystem`; this is why steady-state rasterFull drops sharply.
- First (cold) frame still pays full shaping cost for uncached unique text (old shaping p50 62.8 ms for 1000 texts); the benchmark's shaping stage measures warm cache lookups after warmup.
- Cache capacity is 4096 entries; insertion at capacity clears the whole cache then inserts the new entry (overflow test `shape_cache_overflow_clears_wholesale_then_inserts_new_entry`); very large unique-text workloads can thrash and need an LRU or pre-shaping decision later.
- No threshold or pass/fail claim is made; all numbers are record-only.
