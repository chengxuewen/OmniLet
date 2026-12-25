# Track H D6 — Damage-Rect Partial Redraw and Renderer Performance Baseline Implementation Plan

> Status: ⏳ planned | opened 2026-12-25 | adjudications 1-6 ruled 2026-12-25 (A/A/A/A/A/A) | execution gate: **NOT opened** — nothing below runs until the user says go
> Goal: use D5 damage rects to repaint only damaged CPU regions and upload only damaged GPU texture regions, preserving byte-identical output and safe full-redraw fallback, and record a reproducible HMI renderer performance baseline on the fixed Linux X11 host.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling); D15-1/D15-2/D15-3 (key-path patches, backpressure, seq/view_seq ordering); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs); Adjudications 1-6 (2026-12-25, user-adjudicated one by one; A/A/A/A/A/A; see Adjudication record).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D; delivered dependencies `docs/plans/_archive/track-h-displaylist-v1/PLAN.md`, `docs/plans/_archive/track-h-d2-compiler-hmi-target/PLAN.md`, `docs/plans/_archive/track-h-d3-hmi-host-surface/PLAN.md`, `docs/plans/_archive/track-h-d4-font-shaping/PLAN.md`, and `docs/plans/_archive/track-h-d5-dynamic-hmi/PLAN.md`.
> Adjudicated decisions (2026-12-25, A/A/A/A/A/A): (1) D6 covers CPU partial rasterization plus GPU partial texture upload, while window presentation remains a full-surface blit and no OS-level partial presentation is attempted; (2) the existing one-shot `Renderer::report_damage_rects` slot and `report_damage(false)` carry the next frame's damage without changing the frozen trait signature; (3) partial rasterization uses the previous frame's RGBA pixels as the base, clips and replays the DisplayList per normalized damage rectangle on a full-size surface, and leaves the full-frame API and all D1-D5 goldens byte-identical; (4) missing, invalid, out-of-bounds, or mismatched damage hints fall back safely to full redraw, while an explicit empty list reuses the cached frame, and production does not run a full frame as a second correctness check; (5) the renderer performance baseline is a standalone HMI harness recording full-versus-partial CPU and GPU numbers with warmup, multiple samples, and environment metadata, record-only with no hard thresholds and no change to A1; (6) acceptance includes byte-parity tests, adapter-gated GPU offscreen parity, and a new fixed-X11 `PARTIAL_SMOKE` proof line, with all existing golden hashes unchanged.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate; evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12); format only touched files with `rustfmt --edition 2024 <file>`.
- No new dependencies are planned. If a manifest change happens, it ships with `Cargo.lock` and exact workspace-lock versions; `deny.toml` is never edited or waived; `pixi run gate-cargo-deny` must pass.
- The frozen `Renderer` trait in `crates/omnilet-render/src/lib.rs` keeps its three core method signatures and existing extension slots unchanged; D6 consumes `report_damage_rects(rects)` plus `report_damage(DamageReport { full_redraw: false })` as a one-shot hint for the next `submit`, and no DisplayList v4 is introduced.
- Damage decision rules are exact and shared by `HeadlessRenderer` and `GpuRenderer`: full redraw when there is no previous frame, when `full_redraw` is true, when no damage rects were reported, when any reported rectangle has negative coordinates or extends beyond the surface (including overflow), or after `resize`, `detach`, `device_lost`, or surface reattach; an explicitly reported empty list or only zero-area rectangles means `Empty` (reuse cached pixels without rasterization or upload); otherwise normalized non-empty rectangles mean `Partial`. Zero-area rectangles are dropped; overlapping or touching rectangles are merged deterministically with `merge_damage_rects`; malformed or dimension-mismatched DisplayList payloads remain `RenderError::CommandsRejected` with no committed corrupt frame.
- Partial CPU raster contract: `rasterize_damage_with_fonts(list, fonts, previous, damage_rects) -> Result<Frame, RenderError>` requires the list to start with exactly one leading opaque `Op::Clear` (`a == 255`) and no later `Op::Clear`; otherwise it returns an error and callers fall back to full raster. It validates/normalizes damage rects, seeds a full-size raster surface from `previous.rgba`, paints the clear color only within each normalized damage rect, replays the list with the damage rect as an outer clip while preserving `PushClip`/`PopClip` and node-stack pairing, skips draw ops whose rect does not intersect the current damage rect, and returns a complete `Frame` whose `rgba` and `png` are byte-identical to full `rasterize_with_fonts` for the same list and fonts. Empty damage returns a frame equal to `previous`. No persistent Skia surface or tile/node cache is added.
- Partial GPU contract: `GpuRenderer` keeps one persistent source texture and bind group per attached target size. `Full` rasterizes and uploads the full frame; `Partial` rasterizes the partial CPU frame and writes only the normalized damage rectangles into the source texture with `Queue::write_texture` origin/extent sub-uploads; `Empty` performs no CPU raster and no texture upload but still presents/blits the existing source texture (offscreen readback keeps the previous `frame_rgba`). Offscreen and window presentation remain full-surface blits; resize/reattach recreates the persistent texture and forces `Full`.
- Both renderers expose `stats() -> RenderStats { full, partial, empty }` and `last_mode() -> Option<FrameMode>` for tests and smoke evidence; stats are cumulative for the renderer lifetime and count the mode actually executed (fallback counts as `full`).
- Fixed Linux X11 baseline remains the only D6 host target (Ubuntu 20.04 x86_64, `DISPLAY=:0`, `XAUTHORITY=/run/user/1000/gdm/Xauthority` passed explicitly in commands, never hardcoded in source). Adapter-dependent wgpu tests remain `#[ignore = "requires wgpu adapter (hardware or lavapipe)"]` and must run explicitly; no adapter/display means record blocked, never fake a pass.
- X11 smoke output order is exactly: `INPUT_SMOKE active=2 ime_bytes=2`, `A11Y_SMOKE nodes=2`, `FONT_SMOKE font=default`, `DYNAMIC_SMOKE taps=1 patches=1`, `PARTIAL_SMOKE partial=1 empty=0 full=0`, `WINDOW_SMOKE frames=2 resized=true size=360x240`. The `PARTIAL_SMOKE` numbers are the delta across the dynamic update's partial submit after the initial dynamic frame was submitted full; the initial dynamic full submit is not part of that delta.
- Performance baseline is record-only (Adjudications 5 and A1 record-only ruling): warmup 5 iterations, 30 measured samples per scenario, median/p50 and nearest-rank p95/max, fixed deterministic 800x600 HMI fixture generated in code, CPU scenarios `small_text`, `medium_block`, `large_full`, plus `empty_damage_reuse` measured through `HeadlessRenderer`; GPU offscreen scenarios use the same fixture and are adapter-gated with a `blocked` JSON status when unavailable. No new benchmark dependency; no hard CI threshold; A1 files and `accept-mvp` manifest pass status stay unchanged.
- D6 does not add OS-level partial window presentation, persistent Skia canvas retention, node-level/tile caches, DisplayList v4, new compiler template syntax, new events/components/pages, non-X11/Wayland/Windows/macOS hosts, OS IME/AT-SPI, local WebView OSR, font/CSS changes, WebView/CEF comparison, or numeric performance thresholds/superiority claims. MVP checklist entries, T4 real-device sampling, screenshot pixel check, Windows runner/`ci.yml`, and backlog items stay unchanged.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- Keep `.agents/memorys/status.md` under `gate-memory-budget` (18000 tokens); compress replaced text if needed.

## Review Focus

1. **Partial pixels differ from full-frame pixels** — anti-aliased text, clipping, overlapping rectangles, semi-transparent fills, and the leading `Clear` must produce the same bytes as full raster; a missing or non-opaque leading `Clear` must fail and fall back instead of blending over stale pixels. Pinned by `crates/omnilet-hmi-render/tests/partial_raster.rs` and `crates/omnilet-hmi-render/tests/partial_renderer.rs`.
2. **A bad or stale damage hint corrupts or blocks a frame** — missing report, explicit empty report, invalid/out-of-bounds rect, one-shot consumption, resize/detach/device_lost, and fallback after a partial raster error must leave the last good frame intact or redraw safely. Pinned by `partial_renderer.rs` and `crates/omnilet-hmi-host/tests/gpu.rs`.
3. **GPU partial upload updates the wrong region or loses the persistent source** — offscreen readback after a partial upload must equal full CPU raster, empty damage must not upload, and lifecycle rebuild must force a full upload. Pinned by the required ignored GPU tests and the fixed-X11 `PARTIAL_SMOKE` run.
4. **Smoke order, stats, or D1-D5 goldens drift** — existing smoke lines and golden hashes must stay unchanged, and the new `PARTIAL_SMOKE` line must appear in exact order with exact delta counters. Pinned by the X11 smoke command and the golden hash list in `evidence/d6.log`.
5. **The performance baseline is not reproducible or hides its scope** — fixture dimensions/scenarios, warmup/sample counts, profile, host, adapter/backend, and blocked GPU status must be recorded, and the result must stay record-only with no threshold or WebView comparison claim. Pinned by `crates/omnilet-hmi-host/tests/benchmark_fixture.rs` and `evidence/hmi-renderer-baseline.md`.

---

### Task 1: Partial CPU rasterization with byte-identical output

**Files:**
- Modify: `crates/omnilet-hmi-render/src/renderer.rs`
- Create: `crates/omnilet-hmi-render/tests/partial_raster.rs`
- Create: `docs/plans/track-h-d6-partial-redraw/evidence/d6.log`

**Interfaces:**
- Consumes: existing `DisplayList`, `Op`, `Frame`, `FontRegistry`, `DamageRect`, `RenderError`, `rasterize_with_fonts`, and `dynamic::merge_damage_rects`; Skia raster surface seeding/clipping APIs confirmed from fetched `skia-safe 0.159.0` sources before writing code.
- Produces:
  - `pub fn normalize_damage_rects(rects: &[DamageRect], width: u32, height: u32) -> Option<Vec<DamageRect>>`: validates non-negative coordinates and right/bottom bounds using checked `i64` arithmetic, drops zero-area rects, merges overlapping/touching rects deterministically via `merge_damage_rects`, returns `None` on any invalid/out-of-bounds/overflowing rectangle, and returns `Some(vec![])` when all inputs are empty or zero-area.
  - `pub fn rasterize_damage_with_fonts(list: &DisplayList, fonts: &FontRegistry, previous: &Frame, damage_rects: &[DamageRect]) -> Result<Frame, RenderError>`: validates previous dimensions and damage rects, requires exactly one leading opaque `Op::Clear` and no later `Op::Clear`, returns `previous.clone()` for empty normalized damage, otherwise seeds a full-size Skia raster surface from `previous.rgba`, fills and replays clipped to each normalized damage rect (skipping non-intersecting draw ops), reads back complete RGBA, and encodes PNG with the same deterministic path as `rasterize_with_fonts`; errors on mismatched dimensions, invalid rects, missing/non-opaque/later Clear, or Skia failures.

- [ ] **Step 1: Write failing partial raster tests**

Create `crates/omnilet-hmi-render/tests/partial_raster.rs` covering:
- a fixture list with opaque leading `Clear`, background `FillRect`, `PushClip`/`PopClip`, `DrawTextV3` default-font text, and a second state where one text/rect changes; `frame_a = rasterize_with_fonts(&list_a, &fonts)`, `frame_b = rasterize_with_fonts(&list_b, &fonts)`, then `rasterize_damage_with_fonts(&list_b, &fonts, &frame_a, &[changed_rect])` asserts `rgba` and `png` equal `frame_b` byte-for-byte;
- overlapping/touching damage rectangles merge before replay and a semi-transparent fill inside the damage rect still matches full raster (proves the leading Clear replacement prevents double-blending);
- empty damage returns `Frame` equal to `previous`;
- lists without a leading Clear, with a later Clear, with a non-opaque leading Clear, with mismatched previous dimensions, or with out-of-bounds/overflowing damage rects return `Err(RenderError::CommandsRejected(_))`;
- `normalize_damage_rects` drops zero-area rects, merges touching/overlapping rects, returns sorted deterministic output, returns `Some(vec![])` for empty/zero-only input, and returns `None` for negative/out-of-bounds/overflowing rects.

Run: `pixi run cargo test -p omnilet-hmi-render --test partial_raster`
Expected: FAIL — unresolved function names `normalize_damage_rects` / `rasterize_damage_with_fonts`.

- [ ] **Step 2: Confirm Skia APIs and record baseline hashes**

Inspect `~/.cargo/registry/src/*/skia-safe-0.159.0` for the exact raster surface creation/seeding, canvas clip, readback, and PNG encode APIs; record the confirmed API names and D1-D5 golden hashes (same files/hashes as archived D5 evidence) in `docs/plans/track-h-d6-partial-redraw/evidence/d6.log`. Do not add dependencies or change golden files.

- [ ] **Step 3: Implement `normalize_damage_rects` and `rasterize_damage_with_fonts`**

In `crates/omnilet-hmi-render/src/renderer.rs` add the two functions above beside `rasterize_with_fonts`. Keep the full-raster path untouched so D1-D5 goldens remain byte-identical. For partial replay, validate the leading Clear, paint its color into each normalized damage rect before replaying the remaining ops under that rect's clip, keep PushClip/PopClip save/restore balanced per damage rect, skip `FillRect`/`StrokeRect`/`DrawText`/`DrawTextV3` ops whose rect does not intersect the current damage rect (using checked reach checks), and read back RGBA plus PNG exactly like the full path. No `unwrap()` in production code.

- [ ] **Step 4: Run the partial raster tests and clippy**

Run:
```bash
pixi run cargo test -p omnilet-hmi-render --test partial_raster
pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings
pixi run cargo test -p omnilet-hmi-render
```
Expected: PASS — new tests green, existing `hmi-render` tests and golden bytes unchanged, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-render docs/plans/track-h-d6-partial-redraw/evidence/d6.log
git commit -m "feat(hmi): add damage-clipped partial CPU raster"
```

---

### Task 2: Shared damage plan and HeadlessRenderer integration

**Files:**
- Modify: `crates/omnilet-hmi-render/src/renderer.rs`
- Create: `crates/omnilet-hmi-render/tests/partial_renderer.rs`

**Interfaces:**
- Consumes: Task 1 `normalize_damage_rects`, `rasterize_damage_with_fonts`; existing `HeadlessRenderer::{attach, submit, report_damage, report_damage_rects, resize, detach, device_lost}` and `rasterize_with_fonts`.
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum FrameMode { Full, Partial, Empty }`
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct RenderStats { pub full: u64, pub partial: u64, pub empty: u64 }`
  - `pub fn plan_damage(has_previous_frame: bool, full_redraw: bool, pending_damage: Option<&[DamageRect]>, width: u32, height: u32) -> (FrameMode, Vec<DamageRect>)`: follows the Global Constraints' exact fallback/empty/partial rules; `pending_damage = None` or invalid rects returns `(FrameMode::Full, vec![])`; explicit empty/zero-only rects returns `(FrameMode::Empty, vec![])`; valid non-empty returns `(FrameMode::Partial, normalized_rects)`.
  - `HeadlessRenderer` gains `pub fn stats(&self) -> RenderStats` and `pub fn last_mode(&self) -> Option<FrameMode>`; `report_damage_rects` and `report_damage` record a one-shot pending hint, and `submit` consumes it after selecting/executing `Full`, `Partial`, or `Empty`. A partial raster error falls back to full raster and records `Full`.

- [ ] **Step 1: Write failing HeadlessRenderer tests**

Create `crates/omnilet-hmi-render/tests/partial_renderer.rs` covering:
- attach a 375x48 `HeadlessSurface`, submit list A with `full_redraw: true` (stats full=1, mode Full), then report a valid changed-rect hint for list B and submit B: stats partial=1, last mode Partial, `frame()` equals a fresh full `rasterize_with_fonts(&list_b)` in `rgba` and `png`;
- explicit empty damage hint after a committed frame submits the same payload: stats empty=1, frame unchanged; missing report on the next submit falls back Full; pending hint is one-shot (report partial, submit partial, next submit without report is Full);
- out-of-bounds/overflow/negative damage hint falls back Full with no error and correct frame; invalid hint followed by no report is full;
- `resize`, `detach`, and `device_lost` clear previous frame/pending hint so the next valid submit is Full; existing `damage_rects()`/`full_redraw()` getters keep their D3 semantics before submit;
- `plan_damage` directly covers each branch: no previous frame, full_redraw true, pending None, invalid rect, explicit empty, zero-only, valid partial.

Run: `pixi run cargo test -p omnilet-hmi-render --test partial_renderer`
Expected: FAIL — missing `FrameMode`, `RenderStats`, `plan_damage`, and partial renderer behavior.

- [ ] **Step 2: Implement plan_damage, stats, and renderer state machine**

Add the public types/function to `crates/omnilet-hmi-render/src/renderer.rs`; add `pending_damage`, `last_mode`, and `stats` fields to `HeadlessRenderer`. Keep `submit` decode/dimension validation errors unchanged. On Full use `rasterize_with_fonts`; on Partial use `rasterize_damage_with_fonts` with the stored frame and fall back to `rasterize_with_fonts` plus `FrameMode::Full` if the partial call errors; on Empty retain the stored frame without rasterizing. Consume the pending hint on every successful submit and reset pending state on resize/detach/device_lost.

- [ ] **Step 3: Run tests and clippy**

Run:
```bash
pixi run cargo test -p omnilet-hmi-render --test partial_renderer
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings
```
Expected: PASS — new and existing renderer/lifecycle/golden tests green, clippy clean.

- [ ] **Step 4: Commit**

```bash
git add crates/omnilet-hmi-render
git commit -m "feat(hmi): consume one-shot damage hints in headless renderer"
```

---

### Task 3: Persistent GPU source texture and partial texture upload

**Files:**
- Modify: `crates/omnilet-hmi-host/src/gpu.rs`
- Modify: `crates/omnilet-hmi-host/tests/gpu.rs`

**Interfaces:**
- Consumes: Task 1 `rasterize_with_fonts`/`rasterize_damage_with_fonts` and Task 2 `plan_damage`, `FrameMode`, `RenderStats`; wgpu `Queue::write_texture` with non-zero origin/extent confirmed in Task 1 preflight; existing `GpuRenderer` attach/submit/report_damage/report_damage_rects/resize/detach/device_lost API.
- Produces:
  - `GpuRenderer` keeps persistent `source_texture`/`source_bind_group` resources sized to the attached target, recreates them on attach/resize/reattach, and no longer allocates a fresh full-size source texture per submit.
  - `GpuRenderer::stats(&self) -> RenderStats` and `GpuRenderer::last_mode(&self) -> Option<FrameMode>`.
  - Submit behavior: `Full` full CPU raster + full `write_texture`; `Partial` partial CPU raster + one `write_texture` sub-upload per normalized damage rect from the complete frame RGBA; `Empty` no CPU raster/upload, reuse existing source texture and `frame_rgba` (offscreen) while still presenting/blitting. Partial-raster failure or invalid hint falls back to Full; blit/readback/present paths still render the full target frame.

- [ ] **Step 1: Write failing GPU partial tests**

Add to `crates/omnilet-hmi-host/tests/gpu.rs` (keeping `#[ignore = "requires wgpu adapter (hardware or lavapipe)"]` and `lock_gpu()`):
- `gpu_offscreen_partial_submit_matches_full_cpu_raster`: submit fixture/full frame with `full_redraw: true`, report a valid damage rect and submit an updated v3-text/dynamic frame; assert stats partial=1, full=1, `frame_rgba()` equals a fresh full CPU `rasterize_with_fonts` for the updated list;
- `gpu_offscreen_empty_damage_reuses_frame_without_upload`: report empty damage and submit the same payload; assert stats empty=1, partial unchanged, `frame_rgba()` unchanged;
- `gpu_offscreen_invalid_damage_and_resize_fall_back_full`: out-of-bounds damage falls back full and still matches CPU; resize clears frame/previous state and next submit increments full and matches CPU;
- existing `gpu_offscreen_records_damage_rects` and lifecycle/parity tests stay green.

Run: `pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored`
Expected: FAIL — no partial upload behavior/stats; new tests fail assertions or compile against missing methods.

- [ ] **Step 2: Implement persistent source resources and partial upload**

Refactor `GpuResources` to own the source texture and bind group; create them at attach with the target dimensions and recreate on resize/reattach. Replace `prepare_source` with full-upload and per-rect sub-upload helpers using `Queue::write_texture` (copy each rect's rows from `frame.rgba` into a dense temporary buffer with `bytes_per_row = Some(rect.width * 4)`). Wire Task 2's `plan_damage`/stats/last_mode state machine into `GpuRenderer::submit`; keep offscreen `render_offscreen`/window `present_window` blitting from the persistent bind group and existing readback padding logic. `Empty` presents the existing bind group without writing. Clear pending/frame state on resize/detach/device_lost as required by Global Constraints. No `unwrap()` in production code.

- [ ] **Step 3: Run GPU tests and clippy**

Run:
```bash
pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored
pixi run cargo test -p omnilet-hmi-host
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
```
Expected: PASS — all ignored GPU tests green on the available adapter (or record blocked if no adapter, never fake), default host tests green, clippy clean.

- [ ] **Step 4: Commit**

```bash
git add crates/omnilet-hmi-host
git commit -m "feat(hmi): persist GPU source texture and upload damage rects"
```

---

### Task 4: Fixed-X11 `PARTIAL_SMOKE` proof

**Files:**
- Modify: `crates/omnilet-hmi-host/examples/window_smoke.rs`
- Modify: `docs/plans/track-h-d6-partial-redraw/evidence/d6.log`

**Interfaces:**
- Consumes: Task 2/3 `RenderStats`, `FrameMode`, `GpuRenderer::stats`/`last_mode`, existing `DynamicSession::load`, `tap_at`, `report_damage_to`, `display_list`, `encode`, and the existing `window_smoke` lifecycle.
- Produces: in `Smoke::dynamic_smoke`, after the existing dynamic tap succeeds, encode the initial and updated session display lists; submit the initial dynamic frame with `report_damage(DamageReport { full_redraw: true })`; capture `stats_before`; call `session.report_damage_to(renderer)`; submit the updated display list; require the delta to be exactly `partial=1, empty=0, full=0` and record the partial submit on the window path; print `DYNAMIC_SMOKE taps=1 patches=1` then `PARTIAL_SMOKE partial=1 empty=0 full=0` before `WINDOW_SMOKE...`.

- [ ] **Step 1: Capture the failing smoke expectation**

Run the existing fixed-X11 smoke command before changing the example and record in `evidence/d6.log` that the output has `DYNAMIC_SMOKE` but no `PARTIAL_SMOKE` line:
```bash
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 \
  pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: FAIL against the D6 six-line expectation — `PARTIAL_SMOKE` is missing; existing five lines remain in their current order.

- [ ] **Step 2: Implement the dynamic partial window submission**

Extend `dynamic_smoke` as described in Interfaces. Handle encode/submit errors through the existing `Result<(), String>`/`fail` path; never print `PARTIAL_SMOKE` on failure. Preserve the 360x240 dynamic viewport matching the resized window target and all existing smoke assertions.

- [ ] **Step 3: Run the smoke and verify exact output**

Run:
```bash
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 \
  pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: exit 0 and stdout lines in exactly this order:
```text
INPUT_SMOKE active=2 ime_bytes=2
A11Y_SMOKE nodes=2
FONT_SMOKE font=default
DYNAMIC_SMOKE taps=1 patches=1
PARTIAL_SMOKE partial=1 empty=0 full=0
WINDOW_SMOKE frames=2 resized=true size=360x240
```
Record the command, exit code, adapter/backend, and output in `evidence/d6.log`; if X11/display/adapter is unavailable, record blocked instead of a pass.

- [ ] **Step 4: Commit**

```bash
git add crates/omnilet-hmi-host/examples/window_smoke.rs docs/plans/track-h-d6-partial-redraw/evidence/d6.log
git commit -m "test(hmi): prove partial submit on fixed X11 smoke"
```

---

### Task 5: Standalone HMI renderer performance baseline

**Files:**
- Create: `crates/omnilet-hmi-host/src/benchmark.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Create: `crates/omnilet-hmi-host/examples/hmi_render_bench.rs`
- Create: `crates/omnilet-hmi-host/tests/benchmark_fixture.rs`
- Create: `docs/plans/track-h-d6-partial-redraw/evidence/hmi-renderer-baseline.json`
- Create: `docs/plans/track-h-d6-partial-redraw/evidence/hmi-renderer-baseline.md`

**Interfaces:**
- Consumes: Task 1 `rasterize_with_fonts`/`rasterize_damage_with_fonts`, Task 2/3 renderer APIs and `RenderStats`, existing `serde_json = "=1.0.157"`, existing `pixi run cargo`.
- Produces:
  - `#[doc(hidden)] pub mod benchmark;` with `pub struct Scenario { pub name: &'static str, pub damage: Vec<DamageRect> }`, `pub struct Fixture { pub width: u32, pub height: u32, pub initial: DisplayList, pub updated: DisplayList, pub scenarios: Vec<Scenario> }`, `pub fn build_fixture() -> Fixture`, `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Percentiles { pub p50: f64, pub p95: f64, pub max: f64 }`, `pub fn percentiles(samples: &[f64]) -> Result<Percentiles, String>`.
  - Fixed fixture: 800x600, leading opaque `Clear`, enough static shapes and default-font `DrawTextV3` cells to stress clipping/text (at least 60 draw ops), initial and updated lists differ in one text cell; scenarios exactly `small_text`, `medium_block`, `large_full`, `empty` with in-bounds increasing damage areas (large_full covers the full surface, empty has no rects).
  - `examples/hmi_render_bench.rs`: `--out <path>` writes JSON; warmup 5, samples 30; CPU `small_text`/`medium_block`/`large_full` compare full vs partial raster; `empty_damage_reuse` measures `HeadlessRenderer` empty-damage submit after a full initial submit; GPU section attaches `GpuRenderer::Offscreen` at 800x600 and records full vs partial submit timings for the same fixture/scenarios or a `{"status":"blocked","reason":...}` object when no adapter is available; JSON records fixture dimensions/op count, scenario damage area ratios, sample counts, percentiles (p50/p95/max), and `profile` (`debug`/`release`).
  - `evidence/hmi-renderer-baseline.md` records date, commit, command, host CPU/OS, rustc/node/pixi versions, build profile, adapter/backend or blocked reason, warmup/samples, raw JSON path, and the record-only/no-threshold note referencing Adjudications 5 and A1.

- [ ] **Step 1: Write failing benchmark fixture tests**

Create `crates/omnilet-hmi-host/tests/benchmark_fixture.rs` covering:
- `build_fixture()` returns 800x600 with leading opaque `Clear`, at least 60 ops including default-font `DrawTextV3`, `initial != updated`, scenario names exactly `["small_text","medium_block","large_full","empty"]`, every non-empty rect in bounds, damage areas monotonically increasing with `large_full == 800*600`, and empty has zero rects;
- `percentiles(&[1.0, 2.0, 3.0, 4.0, 5.0])` returns `p50 == 3.0`, `p95 == 5.0`, `max == 5.0`; empty, negative, or non-finite sample sets return `Err`.

Run: `pixi run cargo test -p omnilet-hmi-host --test benchmark_fixture`
Expected: FAIL — `omnilet_hmi_host::benchmark` module does not exist.

- [ ] **Step 2: Implement fixture, statistics helper, and benchmark example**

Add `src/benchmark.rs` (English-only, no new dependencies; use `std::time::Instant`, `std::hint::black_box`, and existing `serde_json` for output). Keep the fixture deterministic and the leading Clear opaque so the Task 1 partial contract applies. Implement the example CLI and JSON output; on GPU attach failure or runtime GPU error write the blocked object with the exact error reason instead of failing the whole CPU baseline.

- [ ] **Step 3: Run fixture tests and produce tracked baseline evidence**

Run:
```bash
pixi run cargo test -p omnilet-hmi-host --test benchmark_fixture
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
pixi run cargo run -p omnilet-hmi-host --release --example hmi_render_bench -- \
  --out docs/plans/track-h-d6-partial-redraw/evidence/hmi-renderer-baseline.json
```
Expected: fixture tests PASS; clippy clean; baseline JSON written and non-empty; `evidence/hmi-renderer-baseline.md` completed with host/profile/adapter/command and record-only note; if GPU adapter unavailable, JSON `gpu.status` is `blocked` with reason and no pass is claimed; if X11/display is required for any GPU leg and unavailable, record blocked. Append the commands/results to `evidence/d6.log`.

- [ ] **Step 4: Commit**

```bash
git add crates/omnilet-hmi-host docs/plans/track-h-d6-partial-redraw/evidence
git commit -m "perf(hmi): add damage-redraw renderer baseline harness"
```

---

### Task 6: Documentation, gates, and round closeout

**Files:**
- Create: `docs/modules/hmi-partial.md`
- Modify: `docs/modules/hmi-renderer.md`, `docs/modules/hmi-host.md`, `docs/modules/hmi-dynamic.md`, `docs/modules/README.md`
- Modify: `docs/plans/mvp-long-range/PLAN.md`, `docs/plans/README.md`, `.agents/memorys/status.md`
- Modify: `docs/plans/track-h-d6-partial-redraw/PLAN.md` and `docs/plans/track-h-d6-partial-redraw/evidence/d6.log`

**Interfaces:**
- Consumes: all Task 1-5 outputs and evidence; existing gate commands and docs placement conventions (D28, D33/C4, C10).
- Produces: a living `docs/modules/hmi-partial.md` contract (damage trust/fallback table, explicit empty semantics, leading-Clear requirement, byte parity, persistent GPU texture/partial upload, stats/smoke line, record-only baseline summary, non-goals); updated module status lines/non-goals; a delivered/archived plan at `docs/plans/_archive/track-h-d6-partial-redraw/PLAN.md` once the user authorizes and all tasks are green; updated plans index, long-range Status, and `status.md` within memory budget.

- [ ] **Step 1: Write the module contract and sync docs**

Document the exact modes/fallback rules, `FrameMode`/`RenderStats`, leading-Clear partial algorithm, GPU upload behavior, `PARTIAL_SMOKE` exact line/order, benchmark method and record-only status, and explicit D6 non-goals. Update `hmi-renderer.md`/`hmi-host.md`/`hmi-dynamic.md` status and non-goal wording; update `docs/modules/README.md` row; add the D6 plan reference to `docs/plans/mvp-long-range/PLAN.md` Phase D and `docs/plans/README.md`; update `.agents/memorys/status.md` and compress any replaced text to stay under budget.

- [ ] **Step 2: Run the full verification matrix and record evidence**

Run and record in `evidence/d6.log`:
```bash
pixi run cargo test -p omnilet-displaylist
pixi run cargo test -p omnilet-render
pixi run cargo test -p omnilet-hmi-render
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run check-goldens
pixi run test-unit
pixi run ci-all
pixi run accept-mvp
```
Then run the fixed-X11 smoke command from Task 4 (record blocked if no display/adapter), compare D1-D5 golden hashes against the Task 1 baseline list, and run `python3 scripts/check-memory-budget.py`. Expected: all owned tests green, ignored GPU tests green on the recorded adapter (or blocked), clippy clean, `check-goldens` pass, `test-unit` pass, `ci-all` 0 red, `accept-mvp` pass, smoke six exact lines, golden hashes unchanged, memory budget under 18000.

- [ ] **Step 3: Archive the delivered plan and commit**

Mark the plan header delivered with the actual date/outcome, move the plan directory with `git mv docs/plans/track-h-d6-partial-redraw docs/plans/_archive/track-h-d6-partial-redraw` (updating relative links/evidence paths), update the plans index row to `✅ delivered`, and commit with a memory-disposition trailer. Only archive after the full matrix and evidence are green; if any required environment is blocked, keep the plan active and list the blocked item explicitly.

```bash
git add docs .agents/memorys/status.md
git commit -m "docs(hmi): close Track H D6 partial redraw round"
```
Expected: commit accepted by `commit-msg` gate (subject <=120 chars, memory disposition staged); worktree clean after commit.

---

## Adjudication record (2026-12-25, user-adjudicated one by one)

| # | Decision | Ruling | Key note |
|---|---|---|---|
| 1 | Partial-redraw layer | **A** | CPU partial raster + GPU partial texture upload; window presentation remains full-surface blit; no OS-level partial presentation |
| 2 | Damage handoff API | **A** | Reuse one-shot `report_damage_rects`/`report_damage(false)` next-frame slot; no frozen trait change; safe fallback rules |
| 3 | Partial raster algorithm | **A** | Previous RGBA base + full-size surface clipped replay per normalized rect; byte-identical output; no persistent Skia surface |
| 4 | Invalid/missing hint policy | **A** | Safe full-redraw fallback; explicit empty list reuses cached frame; test-only byte verification; no production double raster |
| 5 | Performance baseline shape | **A** | Standalone HMI harness, warmup + multiple samples, stage breakdown, record-only no hard threshold; A1 untouched |
| 6 | Acceptance evidence | **A** | Byte-parity tests + adapter-gated GPU offscreen parity + X11 `PARTIAL_SMOKE` line; old goldens unchanged |

Open items: none. Deferred items are named in Global Constraints (OS partial present, persistent surface/tile cache, DisplayList v4, richer templates/events, non-X11 hosts/OSR, thresholds/WebView comparison).

## Self-review (writing-plans)

| Check | Result | Confirmation |
|---|---|---|
| Every spec requirement maps to a task or is named in a non-goal | Pass | Adjudications 1-6 map to Tasks 1-5; D6 non-goals are listed in Global Constraints; A1/MVP residuals untouched. |
| Every task has a test that fails first | Pass | Task 1 unresolved imports; Task 2 missing plan/stats and partial behavior; Task 3 missing GPU partial behavior/stats; Task 4 missing `PARTIAL_SMOKE` on existing smoke; Task 5 missing benchmark module; Task 6 closes only after the full matrix and evidence are green. |
| Every Produces name appears in a later Consumes | Pass | Task 1 functions feed Tasks 2/3/5; Task 2 types/plan/stats feed Tasks 3/4/5; Task 3 GPU stats feed Tasks 4/5; Task 4/5 evidence feeds Task 6. |
| Every command in a verification step is a real `pixi` task | Pass | `cargo test`, `cargo clippy`, `cargo run`, `check-goldens`, `test-unit`, `ci-all`, `accept-mvp` are existing tasks; the only direct command is the documented memory-budget script check. |
| No step decides nothing; plan does not write code | Pass | Each step fixes names, signatures, exact rules, or test assertions; bodies remain for the implementer. |
| Global Constraints carry exact values | Pass | Trait freeze, leading-Clear/fallback rules, exact smoke lines, warmup/sample counts, fixture dimensions, and record-only rule are copied verbatim from the adjudications. |
| Review Focus lines each have an owning test | Pass | Five focus items name `partial_raster.rs`, `partial_renderer.rs`, ignored `gpu.rs`, X11 smoke/evidence log, and `benchmark_fixture.rs`. |
| Duplicate-authority risk | Pass | The plan header is authoritative for this round; plans index/long-range/status only restate it; archive happens only at closeout. |
