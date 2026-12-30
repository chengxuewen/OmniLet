# HMI CPU Scene Index Foundation Implementation Plan

> Status: ⏳ planned | opened 2026-12-30
> Goal: implement D66 Phase 1: thresholded spatial indexing for hit testing/culling, scene-scale damage/full-raster parity proofs, and a record-only CPU benchmark baseline for 100/1k/10k items.
> Attachments: none — PLAN.md only
> Rulings: D66 (2026-12-30, user ruling A: CPU reference backend borrows Qt Graphics View scene/item/index/dirty-viewport semantics; GPU optional accelerator; embedded/MCU separate profile); D55 (Track H baseline); D28/D33/C4/C2 (plan shape, English-only, no circled glyphs); always-on constraints 1-5.
> Execution gate: **NOT opened** — nothing below runs until the user says go.

## Global Constraints

- CPU reference backend (`skia-safe` CPU raster) stays the default/reference/fallback; no DisplayList version or application-visible semantic change.
- No new dependencies; no Qt/Slint runtime or code dependency; borrow only the Graphics View scene/index/dirty-viewport pattern.
- `crates/omnilet-hmi-host/src/session.rs` is already 1003 lines (>800 cap): do not grow it in this round; put new tests in new integration files and benchmark helpers in `crates/omnilet-hmi-host/src/benchmark.rs`.
- Performance output is record-only; no pass/fail threshold is invented here. Every measurement records fixture metadata, resolution, item/text counts, damage area ratios and stage timings.
- All commands go through `pixi run` (D11); each task ends with one reviewable commit and evidence.
- Fixed-X11 gallery exact lines and `gate-gallery-parity` thresholds stay unchanged; `section_render` pins must remain identical.
- Memory budget stays <= 18000 tok hard / <= 17000 warn; active ledgers stay under `scripts/memory-rotate.py` limits; tracked docs/comments English-only (D33/C4).
- No broad `cargo fmt`; format touched `.rs` files with `rustfmt --edition 2024 <file>` only when needed; clippy `-D warnings`; no `unwrap()` outside tests.

## Review Focus

1. **Indexed hit testing changes topmost order or half-open edge behavior** — a point on overlapping rects, shared edges, zero-size rects, oversized rects and non-finite coordinates must return exactly what the linear reference returns; pinned by indexed-vs-linear equivalence tests in Task 1.
2. **Index build/query overhead regresses small scenes or large-rect scenes** — small sets and non-finite inputs use the linear fallback; oversized rects are handled without cell explosion; pinned by boundary/oversized tests in Task 1 and the benchmark in Task 3.
3. **Partial damage misses changed pixels or diverges from full raster** — changing a node in a 256-item session must produce damage rects covering every changed pixel and byte-identical partial/full RGBA; pinned by `tests/damage_coverage.rs` in Task 2.
4. **Benchmark fixture is not representative or evidence overclaims** — fixture counts/dimensions/damage areas must be validated for 100/1k/10k items and text-heavy cases; evidence must include adapter/profile metadata, no thresholds, and honest CPU-only scope; pinned by fixture tests in Task 2 and the evidence validator in Task 3.
5. **Current Linux gates or exact output lines regress** — `ci-all` stays 0 red / 24, `section_render` hashes unchanged, fixed-X11 `--check`/`--smoke` lines unchanged; pinned by Task 2/3 verification commands.

---

### Task 1: Thresholded hit-region index and InputRouter integration

**Files:**
- Modify: `crates/omnilet-hmi-render/src/input.rs`
- Modify: `crates/omnilet-hmi-host/src/input.rs`
- Create: `crates/omnilet-hmi-render/tests/input_indexed.rs`
- Create: `crates/omnilet-hmi-host/tests/input_indexed.rs`

**Interfaces:**
- Consumes: existing `omnilet_hmi_render::layout::HitRegion { id: u32, rect: Rect }`, existing linear `pub fn hit_test(hits: &[HitRegion], x: f32, y: f32) -> Option<u32>`, and `omnilet_hmi_host::input::InputRouter::{new, replace_hits, down, up, cancel, pressed}`.
- Produces in `omnilet_hmi_render::input`:
  - `pub const HIT_INDEX_THRESHOLD: usize = 64;`
  - `pub struct HitIndex` with `pub fn new(hits: &[HitRegion]) -> Self` and `pub fn hit_test(&self, x: f32, y: f32) -> Option<u32>`.
  - Semantics: if `hits.len() < HIT_INDEX_THRESHOLD` or any rect field is non-finite, store the hits linearly and delegate to existing `hit_test`; otherwise build a 64px grid (`HashMap<(i32, i32), Vec<usize>>` keyed by `floor(coord / 64.0) as i32`), skip zero/negative-size rects, put rects spanning more than 64 cells in `oversized: Vec<usize>`, and for a finite query point inspect the point cell bucket plus `oversized` and return the containing candidate with the greatest original index (topmost last-emitted). Non-finite query points return `None`.
  - Existing `hit_test` remains unchanged as the linear reference implementation.
- Produces in `omnilet_hmi_host::input`: `InputRouter` stores a `HitIndex`, rebuilds it in `new` and `replace_hits`, and uses `self.index.hit_test(x, y)` in `down`/`up`.

- [ ] **Step 1: Write failing equivalence and router tests (RED)**

In `crates/omnilet-hmi-render/tests/input_indexed.rs` add:
- deterministic fixed-seed LCG generation of 2,048 rects inside 1024x712 with overlaps, plus a query loop over >= 256 points including rect corners, shared edges, outside points and non-finite coordinates; assert `HitIndex::new(&hits).hit_test(x, y) == hit_test(&hits, x, y)` everywhere;
- topmost last-emitted overlap case (two overlapping rects, later index wins);
- oversized full-screen rect plus small topmost rect case;
- non-finite rect fallback case where `HitIndex` matches linear `hit_test`;
- zero-size and outside rectangles return `None`.

In `crates/omnilet-hmi-host/tests/input_indexed.rs` add a router test: construct overlapping `HitRegion`s, call `InputRouter::down/up`, replace hits with a new set and verify up/down/cancel/pressed behavior uses the rebuilt index.

Run: `pixi run cargo test -p omnilet-hmi-render --test input_indexed`
Expected: FAIL to compile — `HitIndex` / `HIT_INDEX_THRESHOLD` not found.

- [ ] **Step 2: Implement the index and router integration (GREEN)**

Implement `HitIndex` in `crates/omnilet-hmi-render/src/input.rs` with the exact fallback/grid/oversized semantics above. Update `InputRouter` in `crates/omnilet-hmi-host/src/input.rs` to hold and query the index. Do not change `hit_test` semantics or DisplayList.

- [ ] **Step 3: Verify focused tests and clippy**

Run:
```bash
pixi run cargo test -p omnilet-hmi-render --test input_indexed
pixi run cargo test -p omnilet-hmi-host --test input_indexed
pixi run cargo test -p omnilet-hmi-render -p omnilet-hmi-host
pixi run cargo clippy -p omnilet-hmi-render -p omnilet-hmi-host --all-targets -- -D warnings
```
Expected: all tests PASS; clippy rc=0.

- [ ] **Step 4: Commit**

```bash
git add crates/omnilet-hmi-render/src/input.rs crates/omnilet-hmi-host/src/input.rs crates/omnilet-hmi-render/tests/input_indexed.rs crates/omnilet-hmi-host/tests/input_indexed.rs
git commit -m "feat(hmi): add thresholded hit-region index" -m "- Memory: none (CPU hit-index foundation only)"
```
Expected: commit-msg hook passes; working tree clean.

---

### Task 2: Scene-scale fixture and damage/full-raster coverage proof

**Files:**
- Modify: `crates/omnilet-hmi-host/src/benchmark.rs`
- Modify: `crates/omnilet-hmi-host/tests/benchmark_fixture.rs`
- Create: `crates/omnilet-hmi-host/tests/damage_coverage.rs`

**Interfaces:**
- Consumes: existing `omnilet_hmi_host::benchmark::{BENCH_WIDTH, BENCH_HEIGHT, Fixture, Scenario, percentiles}`; `omnilet_hmi_render::layout::{Direction, LayoutNode, Size, layout_tree}`; `omnilet_hmi_render::dynamic::{parse_dynamic_tree, layout_dynamic, damage_rects, ViewportSize}`; `omnilet_hmi_render::font::FontRegistry`; `omnilet_hmi_render::renderer::{rasterize_pixels_with_fonts, rasterize_damage_pixels_with_fonts}`; `omnilet_hmi_host::session::DynamicSession`.
- Produces in `omnilet_hmi_host::benchmark`:
  - `pub const SCENE_BENCH_WIDTH: u32 = 1024;`, `pub const SCENE_BENCH_HEIGHT: u32 = 712;`
  - `pub const SCENE_BENCH_MATRIX: [(usize, usize); 4] = [(100, 10), (1000, 100), (10000, 0), (10000, 1000)];`
  - `pub struct SceneFixture { pub width: u32, pub height: u32, pub items: usize, pub texts: usize, pub initial: DisplayList, pub updated: DisplayList, pub scenarios: Vec<Scenario> }`
  - `pub fn build_scene_fixture(items: usize, texts: usize) -> SceneFixture` — validate `items > 0` and `texts <= items` (panic only in tests? return Result? Use `Result<SceneFixture, String>` to avoid panic; `pub fn build_scene_fixture(items: usize, texts: usize) -> Result<SceneFixture, String>`). Deterministic grid of `items` fixed boxes inside 1024x712 with `texts` `DrawTextV3` default-font ops; initial/updated differ in one text and one box position; scenarios exactly `small_text`, `medium_block`, `large_full`, `empty` with areas valid inside bounds and ordered small < medium < large = full.
  - `pub fn build_scene_layout(items: usize) -> Result<LayoutNode, String>` — deterministic row/column `LayoutNode` tree with `items` fixed boxes in 1024x712 for the layout stage; `items > 0`.
- Produces in `tests/damage_coverage.rs`: session-level damage proof using `DynamicSession::load` with a deterministic 256-item script (generated script with grid rows and state-driven text/size change) and `apply_event`: after each update, `frame_rgba()` equals full `rasterize_pixels_with_fonts`, every pixel byte that changed between before/after lies inside at least one returned `damage_rects` rect, and no-change event yields empty damage.

- [ ] **Step 1: Write failing fixture and damage tests (RED)**

Extend `crates/omnilet-hmi-host/tests/benchmark_fixture.rs` with tests for `SCENE_BENCH_MATRIX`, `build_scene_fixture(100,10)`, `(1000,100)`, `(10000,0)`, `(10000,1000)`:
- dimensions 1024x712, `initial.ops.len() == items + texts + 2` (clear + background + item rects + text ops), updated differs and op count matches;
- scenario names/areas ordered and within bounds; same input builds equal DisplayLists deterministically;
- `build_scene_fixture(0,0)` and `build_scene_fixture(10,11)` return `Err`;
- `build_scene_layout(1000)` has 1000 descendant boxes (depth bounded by row/col grid) and lays out successfully at 1024x712.

Create `crates/omnilet-hmi-host/tests/damage_coverage.rs` with the 256-item session test. Run:
`pixi run cargo test -p omnilet-hmi-host --test benchmark_fixture`
Expected: FAIL to compile — `build_scene_fixture` / `SCENE_BENCH_MATRIX` / `build_scene_layout` not found.

- [ ] **Step 2: Implement fixture helpers (GREEN)**

Add the constants, `SceneFixture`, `build_scene_fixture`, and `build_scene_layout` to `crates/omnilet-hmi-host/src/benchmark.rs`. Keep existing `build_fixture()` behavior and `percentiles()` unchanged.

- [ ] **Step 3: Verify focused tests, damage coverage, and pins**

Run:
```bash
pixi run cargo test -p omnilet-hmi-host --test benchmark_fixture
pixi run cargo test -p omnilet-hmi-host --test damage_coverage
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
pixi run cargo test -p omnilet-gallery --test section_render
pixi run cargo test -p omnilet-gallery --test section_render
```
Expected: fixture/damage tests PASS; clippy rc=0; both `section_render` runs PASS with the existing Linux pins unchanged.

- [ ] **Step 4: Commit**

```bash
git add crates/omnilet-hmi-host/src/benchmark.rs crates/omnilet-hmi-host/tests/benchmark_fixture.rs crates/omnilet-hmi-host/tests/damage_coverage.rs
git commit -m "perf(hmi): add scene-scale fixture and damage coverage proof" -m "- Memory: none (CPU scene fixture and coverage tests only)"
```
Expected: commit-msg hook passes; working tree clean.

---

### Task 3: Record-only CPU scene benchmark baseline

**Files:**
- Create: `crates/omnilet-hmi-host/examples/scene_bench.rs`
- Create: `docs/plans/hmi-cpu-scene-index/evidence/cpu-scene-baseline.json`
- Create: `docs/plans/hmi-cpu-scene-index/evidence/cpu-scene-baseline.md`

**Interfaces:**
- Consumes: `omnilet_hmi_host::benchmark::{SCENE_BENCH_HEIGHT, SCENE_BENCH_MATRIX, SCENE_BENCH_WIDTH, build_scene_fixture, build_scene_layout, percentiles}`; `omnilet_displaylist::{Op, encode}`; `omnilet_hmi_render::font::{FontRegistry, shape_text}`; `omnilet_hmi_render::layout::{Size, layout_tree}`; `omnilet_hmi_render::renderer::{rasterize_pixels_with_fonts, rasterize_damage_pixels_with_fonts}`; `omnilet_displaylist::Color`.
- Produces CLI example `scene_bench` accepting `--out <path>` (optional `--warmup <n>` default 5, `--samples <n>` default 30; reject unknown args with non-zero exit). It runs `SCENE_BENCH_MATRIX` and writes JSON:
  ```json
  {"schemaVersion":1,"profile":"release","warmup":5,"samples":30,
   "runs":[{"items":100,"texts":10,"width":1024,"height":712,"opCount":112,
            "stages":{"layout":{"p50":0.0,"p95":0.0,"max":0.0},
                      "shaping":{...},"encode":{...},"rasterFull":{...},
                      "rasterDamage":{"small_text":{...},"medium_block":{...},"large_full":{...}}},
            "scenarios":[{"name":"small_text","damageArea":...,"damageAreaRatio":...,
                          "uploadBytesFull":...,"uploadBytesPartial":...}, ...]}]}
  ```
  No thresholds/verdict fields; stage timings are milliseconds. Default run is CPU-only and does not require a wgpu adapter.

- [ ] **Step 1: Observe missing example (RED)**

Run: `pixi run cargo run --release -p omnilet-hmi-host --example scene_bench -- --out /tmp/opencode/scene_bench_probe.json`
Expected: FAIL — no example target named `scene_bench`.

- [ ] **Step 2: Implement the example**

Create `crates/omnilet-hmi-host/examples/scene_bench.rs`. For each matrix entry build `build_scene_fixture(items, texts)` and `build_scene_layout(items)`, run `layout_tree`, shape all `DrawTextV3` texts with `shape_text`, `encode(&fixture.initial)`, `rasterize_pixels_with_fonts(&fixture.initial, &fonts)`, and per non-empty scenario `rasterize_damage_pixels_with_fonts(&fixture.updated, &fonts, &initial_pixels, &scenario.damage)`. Record warmup/samples percentiles using `percentiles`, plus full/partial upload byte formulas. Keep existing `hmi_render_bench.rs` unchanged.

- [ ] **Step 3: Run matrix and write evidence**

Run:
```bash
pixi run cargo run --release -p omnilet-hmi-host --example scene_bench -- --out docs/plans/hmi-cpu-scene-index/evidence/cpu-scene-baseline.json
```
Expected: exit 0; `HMI_CPU_SCENE_BASELINE written=<path>`; JSON contains 4 runs matching `SCENE_BENCH_MATRIX`, all stage fields present, finite non-negative numbers. Write `cpu-scene-baseline.md` summarizing host, profile, matrix, stage p50/p95/max and damage ratios; explicitly label record-only / CPU-only / no threshold and state no GPU claim.

- [ ] **Step 4: Validate evidence and gates**

Run:
```bash
python3 - <<'PY'
import json, math
d = json.load(open("docs/plans/hmi-cpu-scene-index/evidence/cpu-scene-baseline.json"))
assert d["schemaVersion"] == 1 and d["profile"] == "release"
runs = d["runs"]
assert [(r["items"], r["texts"]) for r in runs] == [(100, 10), (1000, 100), (10000, 0), (10000, 1000)]
for r in runs:
    for name in ("layout", "shaping", "encode", "rasterFull"):
        for key in ("p50", "p95", "max"):
            v = r["stages"][name][key]
            assert isinstance(v, (int, float)) and math.isfinite(v) and v >= 0
    assert r["width"] == 1024 and r["height"] == 712
    for s in r["scenarios"]:
        assert s["uploadBytesFull"] == 1024 * 712 * 4
        assert 0 <= s["uploadBytesPartial"] <= s["uploadBytesFull"]
assert "threshold" not in json.dumps(d).lower()
PY
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
pixi run ci-all
```
Expected: python exit 0; clippy rc=0; `ci-all: 0 red / 24 check tasks (no early exit)`.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-host/examples/scene_bench.rs docs/plans/hmi-cpu-scene-index/evidence/cpu-scene-baseline.json docs/plans/hmi-cpu-scene-index/evidence/cpu-scene-baseline.md
git commit -m "perf(hmi): record CPU scene benchmark baseline" -m "- Memory: none (CPU scene benchmark evidence only)"
```
Expected: commit-msg hook passes; working tree clean.

---

## Self-review (writing-plans)

- [x] D66 Phase 1 requirements map to tasks: spatial index (Task 1), dirty/damage coverage + 1k/10k fixture (Task 2), record-only benchmark baseline (Task 3); GPU and embedded/MCU remain under their own gates.
- [x] Every implementation task has a failing-first step: Task 1 missing `HitIndex`; Task 2 missing fixture functions; Task 3 missing example target before creation.
- [x] Interfaces: `HitIndex::{new, hit_test}`, `InputRouter` integration, `SceneFixture`, `build_scene_fixture`, `build_scene_layout`, `SCENE_BENCH_MATRIX`, `scene_bench` CLI are named in earlier Produces blocks and consumed by later tasks.
- [x] Global Constraints carry exact caps, gates and file rules; `session.rs` is not grown.
- [x] Review Focus lines map to owning tasks: 1/2 -> Task 1, 3/4 -> Task 2/3, 5 -> Task 2/3 verification.
- [x] `docs/plans/README.md` gets one planned row; execution gate remains NOT opened.
