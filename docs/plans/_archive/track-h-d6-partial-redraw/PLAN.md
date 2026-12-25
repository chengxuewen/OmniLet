# Track H D6 — Damage-Rect Partial Redraw and Renderer Performance Baseline Implementation Plan

> Status: ✅ delivered 2026-12-25 | opened 2026-12-25 | adjudications 1-6 and re-review 1-6 ruled 2026-12-25 (A/A/A/A/A/A each) | execution gate: OPENED 2026-12-25 by explicit user instruction (D6 start command) | Archival: delivered and archived 2026-12-25 (`docs/plans/_archive/track-h-d6-partial-redraw/PLAN.md`; evidence `docs/plans/_archive/track-h-d6-partial-redraw/evidence/d6.log`)
> Goal: use D5 damage rects to repaint only damaged CPU regions and upload only damaged GPU texture regions, preserving byte-identical output and safe full-redraw fallback, and record a reproducible HMI renderer performance baseline on the fixed Linux X11 host.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling); D15-1/D15-2/D15-3 (key-path patches, backpressure, seq/view_seq ordering); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs); Adjudications 1-6 (2026-12-25, user-adjudicated one by one; A/A/A/A/A/A; see Adjudication record); Re-review adjudications 1-6 (2026-12-25, user-adjudicated one by one; A/A/A/A/A/A; see Re-review adjudication record).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D; delivered dependencies `docs/plans/_archive/track-h-displaylist-v1/PLAN.md`, `docs/plans/_archive/track-h-d2-compiler-hmi-target/PLAN.md`, `docs/plans/_archive/track-h-d3-hmi-host-surface/PLAN.md`, `docs/plans/_archive/track-h-d4-font-shaping/PLAN.md`, and `docs/plans/_archive/track-h-d5-dynamic-hmi/PLAN.md`.
> Adjudicated decisions (2026-12-25, A/A/A/A/A/A): (1) D6 covers CPU partial rasterization plus GPU partial texture upload, while window presentation remains a full-surface blit and no OS-level partial presentation is attempted; (2) the existing one-shot `Renderer::report_damage_rects` slot and `report_damage(false)` carry the next frame's damage without changing the frozen trait signature; (3) partial rasterization uses the previous frame's RGBA pixels as the base, clips and replays the DisplayList per normalized damage rectangle on a full-size surface, and leaves the full-frame API and all D1-D5 goldens byte-identical; (4) missing, invalid, out-of-bounds, or mismatched damage hints fall back safely to full redraw, while an explicit empty list reuses the cached frame, and production does not run a full frame as a second correctness check; (5) the renderer performance baseline is a standalone HMI harness recording full-versus-partial CPU and GPU numbers with warmup, multiple samples, and environment metadata, record-only with no hard thresholds and no change to A1; (6) acceptance includes byte-parity tests, adapter-gated GPU offscreen parity, and a new fixed-X11 `PARTIAL_SMOKE` proof line, with all existing golden hashes unchanged.
> Re-review decisions (2026-12-25, A/A/A/A/A/A): (1) `DynamicSession` also uses partial rasterization: it keeps the previous `PixelFrame`, computes candidate damage before rasterizing, falls back to full pixel raster on a partial error, and keeps the existing transaction rollback/seq semantics; `load`/`replace_fonts` remain full; (2) `GpuRenderer` keeps the previous `PixelFrame` and clears pending damage and cached pixels on attach, resize, detach, device_lost, SurfaceLost, SurfaceOutdated, and reattach so the next submit is always full; tests include non-256-byte-aligned 375-wide rows and dirty-rect widths; (3) pixel rendering and PNG encoding are split: `PixelFrame { width, height, rgba }` plus pure-pixel raster functions are the hot-path API, existing `Frame` functions wrap them and encode PNG for compatibility/golden tests, and session/GPU use `PixelFrame` without PNG; (4) the report-damage state machine is exact: only `report_damage_rects` establishes a next-frame hint, `report_damage(true)` clears it, `report_damage(false)` alone does not establish a hint, and every `submit` attempt consumes it even on failure; (5) benchmark samples must assert the actual mode/stat deltas (a partial run must show `partial=+1, full=+0`; an empty run `empty=+1, full=+0`), `RenderStats` carries cumulative `uploaded_bytes`, CPU measures pure pixels, PNG wrapper, and empty reuse separately, and the GPU offscreen timing is labeled composite (includes full readback) with no timestamp queries or new timing API; (6) Task 5 snapshots the initial dynamic DisplayList before the tap, the plan adds the session partial task and tests, and Task 7 verification adds `--test preflight -- --ignored` plus session partial tests while keeping the fixed-X11 smoke recorded rather than default-CI-dependent.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate; evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12); format only touched files with `rustfmt --edition 2024 <file>`.
- No new dependencies are planned. If a manifest change happens, it ships with `Cargo.lock` and exact workspace-lock versions; `deny.toml` is never edited or waived; `pixi run gate-cargo-deny` must pass.
- The frozen `Renderer` trait in `crates/omnilet-hmi-render/src/lib.rs` keeps its three core method signatures and existing extension slots unchanged; D6 consumes `report_damage_rects(rects)` plus `report_damage(DamageReport { full_redraw: false })` as a one-shot hint for the next `submit`, and no DisplayList v4 is introduced.
- Exact one-shot report-damage state machine (shared by `HeadlessRenderer` and `GpuRenderer`): `report_damage_rects(rects)` stores/replaces the pending rectangles, sets `full_redraw=false`, and marks a hint present; `report_damage(DamageReport { full_redraw: true })` clears the pending hint and forces full; `report_damage(DamageReport { full_redraw: false })` alone does not create a hint; calling `report_damage(false)` after `report_damage_rects` keeps the pending hint; every `submit` attempt consumes the pending hint, including a failed submit (malformed payload or dimension mismatch), so a stale hint can never leak into a later frame; existing `damage_rects()`/`full_redraw()` getter behavior before submit stays compatible with D3 tests.
- Damage decision rules (shared): full redraw when there is no previous frame, `full_redraw` is true, no pending hint exists, the hint is invalid/out-of-bounds/overflowing, or after `resize`, `detach`, `device_lost`, `SurfaceLost`, `SurfaceOutdated`, or surface reattach; an explicitly reported empty list or only zero-area rectangles means `Empty` (reuse cached pixels without rasterization or upload); otherwise normalized non-empty rectangles mean `Partial`. Zero-area rectangles are dropped; overlapping or touching rectangles are merged deterministically with `merge_damage_rects`; malformed or dimension-mismatched DisplayList payloads remain `RenderError::CommandsRejected` with no committed corrupt frame.
- Pixel/Frame API: `PixelFrame { width: u32, height: u32, rgba: Vec<u8> }` is the hot-path pixel result. `rasterize_pixels_with_fonts(list, fonts)` and `rasterize_damage_pixels_with_fonts(list, fonts, previous: &PixelFrame, damage_rects)` return `PixelFrame` and never encode PNG. Existing `Frame { width, height, rgba, png }` functions `rasterize_with_fonts` and `rasterize_damage_with_fonts` wrap the pixel functions by encoding PNG and remain byte-identical for D1-D5 goldens; empty normalized damage returns `previous.clone()` (pixel or Frame equivalent). `HeadlessRenderer` keeps its `Frame`-returning `frame()` contract; `DynamicSession` and `GpuRenderer` store/use `PixelFrame` and never encode PNG in the hot path.
- Partial CPU raster contract: both pixel and Frame partial functions require the list to start with exactly one leading opaque `Op::Clear` (`a == 255`) and no later `Op::Clear`; otherwise they return `Err(RenderError::CommandsRejected(_))` and callers fall back to full raster. They validate/normalize damage rects, seed a full-size raster surface from `previous.rgba`, paint the clear color only within each normalized damage rect, replay the list with the damage rect as an outer clip while preserving `PushClip`/`PopClip` and node-stack pairing, skip draw ops whose conservative pixel/rect bounds do not intersect the current damage rect, and return a complete frame whose RGBA is byte-identical to full raster for the same list and fonts. No persistent Skia surface or tile/node cache is added.
- `DynamicSession` contract: it stores the previous committed `PixelFrame` (keeping public `frame_rgba()` returning `&[u8]`), computes candidate tree/layout/damage before rasterizing, calls `rasterize_damage_pixels_with_fonts` with the previous pixels and merged damage (including content-change damage) for normal updates, and retries with `rasterize_pixels_with_fonts` if partial raster errors; if the full retry also fails it propagates the typed `DynamicError` and restores the last good state/pixels/seq via existing rollback. `load`/`load_with_fonts` and `replace_fonts` remain full pixel raster; `replace_fonts` clears stale damage so the next report cannot reuse pre-font-change rectangles. No PNG is produced by the session.
- Partial GPU contract: `GpuRenderer` keeps one persistent source texture and bind group per attached target size plus the previous `PixelFrame` (`pixel_frame: Option<PixelFrame>`); `Full` full-rasterizes pixels and uploads full; `Partial` partial-rasterizes pixels and writes only normalized damage rectangles with `Queue::write_texture` origin/extent sub-uploads; `Empty` performs no CPU raster and no texture upload but still presents/blits the existing source texture (offscreen readback keeps previous `frame_rgba`). Offscreen/window presentation remains full-surface blits. `attach`, `resize`, `detach`, `device_lost`, `SurfaceLost`, `SurfaceOutdated`, and reattach clear pending damage and `pixel_frame` and force the next submit to `Full` with a recreated source texture/bind group. No PNG is produced by `GpuRenderer`.
- Renderer diagnostics: both renderers expose `stats() -> RenderStats { full, partial, empty, uploaded_bytes }` and `last_mode() -> Option<FrameMode>`; stats are cumulative for the renderer lifetime, count the mode actually executed (fallback counts as `full`), and `uploaded_bytes` is zero for `HeadlessRenderer`, full `width * height * 4` for a GPU Full upload, the sum of `width * height * 4` across normalized damage rects for GPU Partial, and zero for GPU Empty.
- Fixed Linux X11 baseline remains the only D6 host target (Ubuntu 20.04 x86_64, `DISPLAY=:0`, `XAUTHORITY=/run/user/1000/gdm/Xauthority` passed explicitly in commands, never hardcoded in source). Adapter-dependent wgpu tests remain `#[ignore = "requires wgpu adapter (hardware or lavapipe)"]` and must run explicitly; both `--test preflight -- --ignored` and `--test gpu -- --ignored` must be run and recorded; no adapter/display means record blocked, never fake a pass.
- X11 smoke output order is exactly: `INPUT_SMOKE active=2 ime_bytes=2`, `A11Y_SMOKE nodes=2`, `FONT_SMOKE font=default`, `DYNAMIC_SMOKE taps=1 patches=1`, `PARTIAL_SMOKE partial=1 empty=0 full=0`, `WINDOW_SMOKE frames=2 resized=true size=360x240`. The initial dynamic DisplayList is captured before the tap; the initial dynamic frame is submitted full; the `PARTIAL_SMOKE` delta covers only the dynamic partial submit after that initial full submit.
- Performance baseline is record-only (Adjudications 5 and A1 record-only ruling): warmup 5 iterations, 30 measured samples per scenario, median/p50 and nearest-rank p95/max, fixed deterministic 800x600 HMI fixture generated in code; CPU scenarios `small_text`, `medium_block`, `large_full`, plus `empty_damage_reuse` through `HeadlessRenderer`, and separate pure-pixel versus Frame-PNG-wrapper measurements; GPU offscreen scenarios use the same fixture and are adapter-gated with a `blocked` JSON status when unavailable. Every sample asserts the mode/stat delta (`Partial` has `partial +1, full +0`; `Empty` has `empty +1, full +0`; any unexpected fallback fails the run and writes no success evidence). GPU offscreen timing is explicitly labeled composite (includes full readback), and JSON records cumulative `uploaded_bytes`. No new benchmark dependency, no timestamp query, no public GPU timing API, no hard CI threshold; A1 files and `accept-mvp` manifest pass status stay unchanged.
- D6 does not add OS-level partial window presentation, persistent Skia canvas retention, node-level/tile caches, DisplayList v4, new compiler template syntax, new events/components/pages, non-X11/Wayland/Windows/macOS hosts, OS IME/AT-SPI, local WebView OSR, font/CSS changes, WebView/CEF comparison, or numeric performance thresholds/superiority claims. MVP checklist entries, T4 real-device sampling, screenshot pixel check, Windows runner/`ci.yml`, and backlog items stay unchanged.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- Keep `.agents/memorys/status.md` under `gate-memory-budget` (18000 tokens); compress replaced text if needed.

## Review Focus

1. **Partial pixels differ from full-frame pixels** — anti-aliased text, clipping, overlapping rectangles, semi-transparent fills, fractional/edge rects, and the leading `Clear` must produce the same bytes as full raster; a missing or non-opaque leading `Clear` must fail and fall back instead of blending over stale pixels. Pinned by `crates/omnilet-hmi-render/tests/partial_raster.rs` and `partial_renderer.rs`.
2. **Session or renderer state drifts from its committed pixels** — `DynamicSession` must compute damage before raster, match full raster bytes after taps, and preserve old pixels/seq on failure; one-shot hints, empty/report ordering, and every lifecycle transition must fall back safely. Pinned by `crates/omnilet-hmi-host/tests/dynamic_partial.rs`, `partial_renderer.rs`, and `dynamic_events.rs`.
3. **GPU partial upload updates the wrong region or loses the persistent source** — offscreen readback after partial upload must equal full CPU raster, non-256-aligned 375-wide rows and odd dirty widths must copy correctly, empty damage must not upload, and lifecycle rebuild must force full. Pinned by required ignored GPU tests and `PARTIAL_SMOKE`.
4. **Smoke order, stats, or D1-D5 goldens drift** — existing smoke lines and golden hashes stay unchanged, and `PARTIAL_SMOKE` appears in exact order with exact delta counters after an initial DisplayList snapshot. Pinned by the X11 smoke command and the golden hash list in `evidence/d6.log`.
5. **The performance baseline measures the wrong path or hides its scope** — every sample must assert actual `FrameMode` deltas, uploaded bytes must show partial reduction, GPU composite timing must be labeled with readback, and the result must stay record-only with no threshold or WebView comparison claim. Pinned by `benchmark_fixture.rs` and `evidence/hmi-renderer-baseline.md`.

---

### Task 1: PixelFrame core, partial CPU raster, and Frame wrappers

**Files:**
- Modify: `crates/omnilet-hmi-render/src/renderer.rs`
- Create: `crates/omnilet-hmi-render/tests/partial_raster.rs`
- Create: `docs/plans/_archive/track-h-d6-partial-redraw/evidence/d6.log`

**Interfaces:**
- Consumes: existing `DisplayList`, `Op`, `Frame`, `FontRegistry`, `DamageRect`, `RenderError`, `dynamic::merge_damage_rects`; Skia raster surface seeding/clipping APIs confirmed from fetched `skia-safe 0.159.0` sources before writing code.
- Produces:
  - `#[derive(Debug, Clone, PartialEq, Eq)] pub struct PixelFrame { pub width: u32, pub height: u32, pub rgba: Vec<u8> }`.
  - `pub fn normalize_damage_rects(rects: &[DamageRect], width: u32, height: u32) -> Option<Vec<DamageRect>>`: validates non-negative coordinates and right/bottom bounds using checked `i64` arithmetic, drops zero-area rects, merges overlapping/touching rects deterministically via `merge_damage_rects`, returns `None` on any invalid/out-of-bounds/overflowing rectangle, and returns `Some(vec![])` when all inputs are empty or zero-area.
  - `pub fn rasterize_pixels_with_fonts(list: &DisplayList, fonts: &FontRegistry) -> Result<PixelFrame, RenderError>`: deterministic full pixel raster (no PNG).
  - `pub fn rasterize_damage_pixels_with_fonts(list: &DisplayList, fonts: &FontRegistry, previous: &PixelFrame, damage_rects: &[DamageRect]) -> Result<PixelFrame, RenderError>`: validates dimensions/damage/leading-clear contract, returns `previous.clone()` for empty normalized damage, otherwise seeds a full-size raster surface from `previous.rgba`, fills and replays clipped to each normalized damage rect (skipping non-intersecting conservative draw bounds), reads back complete RGBA, no PNG.
  - Existing `rasterize_with_fonts(list, fonts)` and new `rasterize_damage_with_fonts(list, fonts, previous: &Frame, damage_rects)` wrap the pixel functions and encode PNG into `Frame`; empty normalized damage returns `previous.clone()` for the Frame wrapper; errors propagate as `RenderError::CommandsRejected` for mismatched dimensions, invalid rects, missing/non-opaque/later Clear, or Skia failures.

- [ ] **Step 1: Write failing pixel/partial raster tests**

Create `crates/omnilet-hmi-render/tests/partial_raster.rs` covering:
- a fixture list with opaque leading `Clear`, background `FillRect`, `PushClip`/`PopClip`, `DrawTextV3` default-font text, and a second state where one text/rect changes; `pixels_a = rasterize_pixels_with_fonts(&list_a, &fonts)`, `pixels_b = rasterize_pixels_with_fonts(&list_b, &fonts)`, then `rasterize_damage_pixels_with_fonts(&list_b, &fonts, &pixels_a, &[changed_rect])` asserts `rgba` equals `pixels_b.rgba` byte-for-byte and no PNG fields exist; Frame wrappers `rasterize_with_fonts`/`rasterize_damage_with_fonts` also match full `Frame` `rgba` and `png` byte-for-byte;
- overlapping/touching damage rectangles merge before replay, and a semi-transparent fill inside the damage rect still matches full raster (proves the leading Clear replacement prevents double-blending);
- empty damage returns a `PixelFrame` equal to `previous` and Frame equal to previous;
- lists without a leading Clear, with a later Clear, with a non-opaque leading Clear, mismatched previous dimensions, or out-of-bounds/overflowing damage rects return `Err(RenderError::CommandsRejected(_))`;
- fractional/edge draw rects touching a damage boundary are not skipped incorrectly (conservative bounds);
- `normalize_damage_rects` drops zero-area rects, merges touching/overlapping rects, returns sorted deterministic output, returns `Some(vec![])` for empty/zero-only input, and returns `None` for negative/out-of-bounds/overflowing rects.

Run: `pixi run cargo test -p omnilet-hmi-render --test partial_raster`
Expected: FAIL — missing `PixelFrame`, `rasterize_pixels_with_fonts`, `rasterize_damage_pixels_with_fonts`, `normalize_damage_rects`, and `rasterize_damage_with_fonts`.

- [ ] **Step 2: Confirm Skia APIs and record baseline hashes**

Inspect `~/.cargo/registry/src/*/skia-safe-0.159.0` for the exact raster surface creation/seeding, canvas clip, readback, and PNG encode APIs; record the confirmed API names and D1-D5 golden hashes (same files/hashes as archived D5 evidence) in `docs/plans/_archive/track-h-d6-partial-redraw/evidence/d6.log`. Do not add dependencies or change golden files.

- [ ] **Step 3: Implement PixelFrame and partial raster functions**

Refactor `crates/omnilet-hmi-render/src/renderer.rs`: extract the existing full raster drawing/readback into `rasterize_pixels_with_fonts`; implement `rasterize_pixels_with_fonts`, `normalize_damage_rects`, `rasterize_damage_pixels_with_fonts`, and PNG wrappers beside it. Keep full-raster pixel output and PNG output byte-identical for D1-D5 goldens. For partial replay, validate the leading Clear, paint its color into each normalized damage rect before replaying remaining ops under that rect's clip, keep PushClip/PopClip save/restore balanced per damage rect, skip draw ops whose conservative bounds do not intersect the current damage rect, and read back complete RGBA (PNG only in Frame wrappers). No `unwrap()` in production code.

- [ ] **Step 4: Run tests and clippy**

```bash
pixi run cargo test -p omnilet-hmi-render --test partial_raster
pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings
pixi run cargo test -p omnilet-hmi-render
```
Expected: PASS — new tests green, existing `hmi-render` tests and golden bytes unchanged, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-render docs/plans/_archive/track-h-d6-partial-redraw/evidence/d6.log
git commit -m "feat(hmi): add partial pixel raster core"
```

---

### Task 2: Shared damage plan, exact hint state machine, and HeadlessRenderer integration

**Files:**
- Modify: `crates/omnilet-hmi-render/src/renderer.rs`
- Create: `crates/omnilet-hmi-render/tests/partial_renderer.rs`

**Interfaces:**
- Consumes: Task 1 `normalize_damage_rects`, `rasterize_pixels_with_fonts`, `rasterize_damage_pixels_with_fonts`, Frame wrappers; existing `HeadlessRenderer` lifecycle/report methods and tests.
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum FrameMode { Full, Partial, Empty }`.
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct RenderStats { pub full: u64, pub partial: u64, pub empty: u64, pub uploaded_bytes: u64 }`.
  - `pub fn plan_damage(has_previous_frame: bool, full_redraw: bool, pending_damage: Option<&[DamageRect]>, width: u32, height: u32) -> (FrameMode, Vec<DamageRect>)`: follows the Global Constraints' exact fallback/empty/partial rules; `pending_damage = None` or invalid rects returns `(Full, vec![])`; explicit empty/zero-only rects returns `(Empty, vec![])`; valid non-empty returns `(Partial, normalized_rects)`.
  - `HeadlessRenderer` gains `pub fn stats(&self) -> RenderStats` and `pub fn last_mode(&self) -> Option<FrameMode>`; report-damage methods implement the exact one-shot state machine; `submit` consumes the hint on every attempt, uses `Frame` wrappers for `Frame` output, counts fallback as `Full`, keeps `uploaded_bytes` at 0, and preserves existing getter/lifecycle behavior.

- [ ] **Step 1: Write failing HeadlessRenderer and state-machine tests**

Create `crates/omnilet-hmi-render/tests/partial_renderer.rs` covering:
- attach a 375x48 `HeadlessSurface`, submit list A with `report_damage(true)` (stats full=1, mode Full), then `report_damage_rects` for changed rect + `report_damage(false)` and submit list B: stats partial=1, last mode Partial, `frame()` equals fresh full `rasterize_with_fonts(&list_b)` in `rgba` and `png`;
- exact transitions: `report_damage(false)` alone after a committed frame makes the next submit Full; `report_damage_rects(rects)` alone establishes a hint; `report_damage_rects` followed by `report_damage(false)` keeps it; repeated `report_damage_rects` replaces it; `report_damage(false)` without rects does not create an empty hint; `report_damage(true)` clears the hint; a failed `submit` (malformed payload or dimension mismatch) consumes the hint so the next submit without a new report is Full;
- explicit empty damage hint after a committed frame submits the same payload: stats empty=1, frame unchanged; partial hint is consumed on the successful submit (next submit without report is Full);
- out-of-bounds/overflow/negative damage hint falls back Full with no error and correct frame; invalid hint + no report is full;
- `resize`, `detach`, and `device_lost` clear previous frame/pending hint so the next valid submit is Full; existing `damage_rects()`/`full_redraw()` getters keep D3 semantics before submit;
- `plan_damage` directly covers every branch.

Run: `pixi run cargo test -p omnilet-hmi-render --test partial_renderer`
Expected: FAIL — missing `FrameMode`, `RenderStats`, `plan_damage`, and partial state-machine behavior.

- [ ] **Step 2: Implement plan_damage, stats, and HeadlessRenderer state**

Add the public types/function and fields `pending_damage`, `last_mode`, `stats` to `HeadlessRenderer`. Implement the report-damage transitions exactly as listed in Global Constraints. Keep `submit` decode/dimension errors unchanged; on success consume the hint and count the executed mode; on error consume the hint without committing a frame. Full uses `rasterize_with_fonts`; Partial uses `rasterize_damage_with_fonts` with stored frame and falls back to full on partial error; Empty retains stored frame without rasterizing. Reset pending state on resize/detach/device_lost. No `unwrap()` in production code.

- [ ] **Step 3: Run tests and clippy**

```bash
pixi run cargo test -p omnilet-hmi-render --test partial_renderer
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings
```
Expected: PASS — new and existing renderer/lifecycle/golden tests green, clippy clean.

- [ ] **Step 4: Commit**

```bash
git add crates/omnilet-hmi-render
git commit -m "feat(hmi): enforce one-shot damage state in headless renderer"
```

---

### Task 3: DynamicSession partial raster integration

**Files:**
- Modify: `crates/omnilet-hmi-host/src/session.rs`
- Create: `crates/omnilet-hmi-host/tests/dynamic_partial.rs`
- Modify: `crates/omnilet-hmi-host/tests/dynamic_events.rs` (only if helper imports need adjustment)

**Interfaces:**
- Consumes: Task 1 `PixelFrame`, `rasterize_pixels_with_fonts`, `rasterize_damage_pixels_with_fonts`; Task 2 behavior; existing `DynamicSession` public API, `layer`/damage/content_damage helpers, and rollback/channel logic.
- Produces:
  - `DynamicSession` stores the previous committed `PixelFrame` instead of only raw `frame_rgba` (or alongside it) and keeps `frame_rgba(&self) -> &[u8]`, `frame()`, `display_list()`, `state_json()`, `last_applied_seq()`, and `damage_rects()` unchanged.
  - `load`/`load_with_fonts`: full `rasterize_pixels_with_fonts`; `replace_fonts`: full pixel raster and clear damage so stale pre-font-change rects cannot be reported.
  - `finish_dispatch`: candidate state/tree/frame/damage are computed before raster; normal updates call `rasterize_damage_pixels_with_fonts` with previous committed pixels and merged damage (including `content_damage`); if partial raster errors, retry `rasterize_pixels_with_fonts`; if that also errors, propagate the typed error and restore last good state/pixels/seq via existing rollback. Commit candidate pixels/frame/tree/damage/seq atomically after all validation; no PNG is produced.

- [ ] **Step 1: Write failing session partial tests**

Create `crates/omnilet-hmi-host/tests/dynamic_partial.rs` (reuse the dynamic script shape from `dynamic_events.rs` and helper functions) covering:
- `session_partial_tap_matches_full_raster_bytes`: load a dynamic session, tap a button, compare `session.frame_rgba()` byte-for-byte with a fresh full `rasterize_pixels_with_fonts(session.display_list(), &FontRegistry::new())` (or equivalent full raster) after one or more taps; assert `last_applied_seq`/frame/damage behavior unchanged from D5;
- `session_partial_no_visual_change_reuses_pixels`: a handler changes only non-rendered state or produces empty damage; assert session pixels unchanged, no error, seq/patch ordering follows D5 channel behavior;
- `session_partial_failure_keeps_last_good_pixels_and_seq`: reuse a script with a handler exception, layout overflow, duplicate key, and invalid tree; assert `frame_rgba()`, `frame()`, `state_json()`, `last_applied_seq()`, and `damage_rects()` stay at last good values and a following valid tap still increments seq;
- `session_font_replacement_resets_damage_and_rebuilds_pixels`: register/use fonts, call `replace_fonts`, assert pixels equal full raster and damage is cleared/consistent;
- existing `dynamic_events.rs`/`dynamic_session.rs` tests remain green.

Run: `pixi run cargo test -p omnilet-hmi-host --test dynamic_partial`
Expected: FAIL — session still uses full-frame `rasterize_with_fonts` and lacks the new pixel/partial behavior.

- [ ] **Step 2: Implement session pixel storage and partial update path**

In `crates/omnilet-hmi-host/src/session.rs` replace the raw RGBA state with the previous `PixelFrame` (keep `frame_rgba()` returning its slice), use full pixel raster for `load`/`replace_fonts`, and reorder `finish_dispatch` to compute `candidate_tree`/`candidate_frame`/merged `candidate_damage` before calling `rasterize_damage_pixels_with_fonts`; fall back to `rasterize_pixels_with_fonts` on partial error and propagate typed errors to the existing rollback path if full fails. Preserve `Channel` seq/view_seq and transaction semantics exactly; no PNG calls in session code.

- [ ] **Step 3: Run session tests and clippy**

```bash
pixi run cargo test -p omnilet-hmi-host --test dynamic_partial
pixi run cargo test -p omnilet-hmi-host --test dynamic_events
pixi run cargo test -p omnilet-hmi-host --test dynamic_session
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
```
Expected: PASS — new/old session tests green, clippy clean.

- [ ] **Step 4: Commit**

```bash
git add crates/omnilet-hmi-host
git commit -m "feat(hmi): use partial pixels in dynamic session"
```

---

### Task 4: Persistent GPU source texture and partial texture upload

**Files:**
- Modify: `crates/omnilet-hmi-host/src/gpu.rs`
- Modify: `crates/omnilet-hmi-host/tests/gpu.rs`

**Interfaces:**
- Consumes: Task 1 `PixelFrame`, `rasterize_pixels_with_fonts`, `rasterize_damage_pixels_with_fonts`; Task 2 `plan_damage`, `FrameMode`, `RenderStats`; Task 3 session behavior only for consumers; wgpu `Queue::write_texture` non-zero origin/extent confirmed in Task 1 preflight.
- Produces:
  - `GpuRenderer` stores `pixel_frame: Option<PixelFrame>` and persistent `source_texture`/`source_bind_group` per attached target size; no fresh full-size source texture per submit and no PNG encoding.
  - `GpuRenderer::stats(&self) -> RenderStats` (with cumulative `uploaded_bytes`) and `GpuRenderer::last_mode(&self) -> Option<FrameMode>`; exact report-damage state machine from Task 2.
  - Submit behavior: `Full` full pixel raster + full upload; `Partial` partial pixel raster + one `write_texture` sub-upload per normalized damage rect from complete RGBA; `Empty` no CPU raster/upload, reuse existing source texture and offscreen `frame_rgba` while still presenting/blitting. Partial-raster failure or invalid hint falls back Full. `attach`, `resize`, `detach`, `device_lost`, `SurfaceLost`, `SurfaceOutdated`, and reattach clear `pending_damage`/`pixel_frame`/stale frame state and recreate or force rebuild of source resources so next submit is Full.

- [ ] **Step 1: Write failing GPU partial tests**

Add to `crates/omnilet-hmi-host/tests/gpu.rs` (keeping `#[ignore = "requires wgpu adapter (hardware or lavapipe)"]` and `lock_gpu()`):
- `gpu_offscreen_partial_submit_matches_full_cpu_raster`: use a 375-wide fixture/updated v3/dynamic list with a non-256-aligned dirty rect (for example x=13,y=7,width=37,height=11, and a dirty rect width whose row bytes are not 256-aligned); submit initial full with `full_redraw: true`, report damage + `report_damage(false)`, submit updated list; assert stats partial=1, full=1, `uploaded_bytes == 375*48*4 + 37*11*4`, and `frame_rgba()` equals a fresh full CPU `rasterize_pixels_with_fonts` for the updated list byte-for-byte;
- `gpu_offscreen_empty_damage_reuses_frame_without_upload`: report explicit empty damage and submit the same payload; assert stats empty=1, partial unchanged, uploaded_bytes unchanged, `frame_rgba()` unchanged;
- `gpu_offscreen_report_damage_state_machine_matches_headless`: `report_damage(false)` alone -> Full; `report_damage_rects` then `report_damage(false)` -> Partial; `report_damage(true)` clears hint; repeated rects replace; failed malformed/dimension submit consumes hint;
- `gpu_offscreen_invalid_damage_and_resize_fall_back_full`: out-of-bounds damage falls back full and matches CPU; resize clears frame/previous state and next submit increments full and matches CPU; detach/device_lost/reattach next submit full;
- existing not-aligned row padding, lifecycle, damage getter, and dynamic parity tests stay green.

Run: `pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored`
Expected: FAIL — no partial upload behavior, persistent source, stats/uploaded_bytes, or required fallback tests.

- [ ] **Step 2: Implement persistent source resources and partial upload**

Refactor `GpuResources` to own persistent source texture and bind group created at attach with target dimensions and recreated on resize/reattach. Replace `prepare_source` with full-upload and per-rect sub-upload helpers using `Queue::write_texture` (copy each rect's rows from complete `PixelFrame.rgba` into a dense temporary buffer with `bytes_per_row = Some(rect.width * 4)`). Wire the exact one-shot report-damage state machine, `plan_damage`, `stats` (`uploaded_bytes` accounting), and `last_mode` into `GpuRenderer::submit`; keep offscreen readback padding and window presentation behavior. Clear pending/pixel_frame/source state on every listed lifecycle/error transition; `Empty` presents existing bind group without writing. No `unwrap()` in production code.

- [ ] **Step 3: Run GPU tests and clippy**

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

### Task 5: Fixed-X11 `PARTIAL_SMOKE` proof

**Files:**
- Modify: `crates/omnilet-hmi-host/examples/window_smoke.rs`
- Modify: `docs/plans/_archive/track-h-d6-partial-redraw/evidence/d6.log`

**Interfaces:**
- Consumes: Task 2/4 `RenderStats`, `FrameMode`, `GpuRenderer::stats`/`last_mode`, `uploaded_bytes`; existing `DynamicSession::load`, `tap_at`, `report_damage_to`, `display_list`, `encode`, and existing `window_smoke` lifecycle; Task 3 session partial behavior.
- Produces: in `Smoke::dynamic_smoke`, before calling `tap_at`, clone/encode the initial dynamic DisplayList; load dynamic session at 360x240; submit the initial dynamic frame with `report_damage(DamageReport { full_redraw: true })`; capture stats; call the existing dynamic tap and validate target/seq/patch/frame assertions as before; call `session.report_damage_to(renderer)`; encode and submit the updated DisplayList; require the delta to be exactly `partial=1, empty=0, full=0` and uploaded bytes equal the damage rect area * 4; record the partial submit; print `DYNAMIC_SMOKE taps=1 patches=1` then `PARTIAL_SMOKE partial=1 empty=0 full=0` before `WINDOW_SMOKE...`. If any submit or assertion fails, print no `PARTIAL_SMOKE` line and fail through the existing path.

- [ ] **Step 1: Capture the failing smoke expectation**

Run the existing fixed-X11 smoke command before changing the example and record in `evidence/d6.log` that the output has `DYNAMIC_SMOKE` but no `PARTIAL_SMOKE` line:
```bash
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 \
  pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: FAIL against the D6 six-line expectation — `PARTIAL_SMOKE` is missing; existing five lines remain in their current order.

- [ ] **Step 2: Implement the initial snapshot, dynamic partial submission, and smoke line**

Extend `dynamic_smoke` as described in Interfaces. Capture the initial DisplayList before the tap; submit initial full, tap, report damage, submit updated partial, verify delta counters and uploaded bytes, and print the two smoke lines in the required order. Handle encode/submit errors through the existing `Result<(), String>`/`fail` path.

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
git add crates/omnilet-hmi-host/examples/window_smoke.rs docs/plans/_archive/track-h-d6-partial-redraw/evidence/d6.log
git commit -m "test(hmi): prove partial submit on fixed X11 smoke"
```

---

### Task 6: Standalone HMI renderer performance baseline

**Files:**
- Create: `crates/omnilet-hmi-host/src/benchmark.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Create: `crates/omnilet-hmi-host/examples/hmi_render_bench.rs`
- Create: `crates/omnilet-hmi-host/tests/benchmark_fixture.rs`
- Create: `docs/plans/_archive/track-h-d6-partial-redraw/evidence/hmi-renderer-baseline.json`
- Create: `docs/plans/_archive/track-h-d6-partial-redraw/evidence/hmi-renderer-baseline.md`

**Interfaces:**
- Consumes: Task 1 pure pixel/Frame APIs, Task 2/3/4 renderer/session stats and mode APIs, existing `serde_json = "=1.0.157"`, existing `pixi run cargo`.
- Produces:
  - `#[doc(hidden)] pub mod benchmark;` with `pub struct Scenario { pub name: &'static str, pub damage: Vec<DamageRect> }`, `pub struct Fixture { pub width: u32, pub height: u32, pub initial: DisplayList, pub updated: DisplayList, pub scenarios: Vec<Scenario> }`, `pub fn build_fixture() -> Fixture`, `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Percentiles { pub p50: f64, pub p95: f64, pub max: f64 }`, `pub fn percentiles(samples: &[f64]) -> Result<Percentiles, String>`.
  - Fixed fixture: 800x600, leading opaque `Clear`, at least 60 static shapes/default-font `DrawTextV3` cells; initial and updated lists differ in one text cell; scenario names exactly `small_text`, `medium_block`, `large_full`, `empty` with in-bounds increasing damage areas (`large_full` full surface, `empty` no rects).
  - `examples/hmi_render_bench.rs`: `--out <path>` writes JSON; warmup 5, samples 30; CPU records pure-pixel full vs partial raster per non-empty scenario, Frame-PNG-wrapper full vs partial timings separately, and `empty_damage_reuse` via `HeadlessRenderer`; GPU section attaches `GpuRenderer::Offscreen` at 800x600 and records full vs partial submit timings for the same fixture (reset to initial state untimed between partial samples), or a `{"status":"blocked","reason":...}` object when no adapter is available. Every GPU sample asserts the expected `FrameMode`/stat delta (`partial +1, full +0` for partial; `empty +1, full +0` for empty) and records cumulative `uploaded_bytes`; any unexpected fallback aborts the run and writes no success JSON. JSON records fixture dimensions/op count, scenario damage area ratios, sample counts, percentiles, profile, `uploadedBytes`, and explicitly labels GPU timing as composite including full offscreen readback.
  - `evidence/hmi-renderer-baseline.md` records date, commit, command, host CPU/OS, rustc/node/pixi versions, build profile, adapter/backend or blocked reason, warmup/samples, raw JSON path, composite-GPU caveat, and the record-only/no-threshold note referencing Adjudications 5 and A1.

- [ ] **Step 1: Write failing benchmark fixture tests**

Create `crates/omnilet-hmi-host/tests/benchmark_fixture.rs` covering:
- `build_fixture()` returns 800x600 with leading opaque `Clear`, at least 60 ops including default-font `DrawTextV3`, `initial != updated`, scenario names exactly `["small_text","medium_block","large_full","empty"]`, every non-empty rect in bounds, damage areas monotonically increasing with `large_full == 800*600`, and empty has zero rects;
- `percentiles(&[1.0, 2.0, 3.0, 4.0, 5.0])` returns `p50 == 3.0`, `p95 == 5.0`, `max == 5.0`; empty, negative, or non-finite sample sets return `Err`.

Run: `pixi run cargo test -p omnilet-hmi-host --test benchmark_fixture`
Expected: FAIL — `omnilet_hmi_host::benchmark` module does not exist.

- [ ] **Step 2: Implement fixture, statistics helper, and benchmark example**

Add `src/benchmark.rs` (English-only, no new dependencies; use `std::time::Instant`, `std::hint::black_box`, and existing `serde_json`). Keep the fixture deterministic and the leading Clear opaque. Implement CPU pure-pixel/Frame-wrapper/empty-reuse measurements and GPU offscreen composite measurements with per-sample mode/stat assertions; on GPU attach failure or runtime GPU error write the blocked object with the exact error reason instead of failing the CPU baseline. Do not write success JSON if a mode assertion fails.

- [ ] **Step 3: Run fixture tests and produce tracked baseline evidence**

```bash
pixi run cargo test -p omnilet-hmi-host --test benchmark_fixture
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
pixi run cargo run -p omnilet-hmi-host --release --example hmi_render_bench -- \
  --out docs/plans/_archive/track-h-d6-partial-redraw/evidence/hmi-renderer-baseline.json
```
Expected: fixture tests PASS; clippy clean; baseline JSON written and non-empty; `evidence/hmi-renderer-baseline.md` completed with host/profile/adapter/command, composite-GPU caveat, and record-only note; if GPU adapter unavailable, JSON `gpu.status` is `blocked` with reason and no pass claimed. Append commands/results to `evidence/d6.log`.

- [ ] **Step 4: Commit**

```bash
git add crates/omnilet-hmi-host docs/plans/_archive/track-h-d6-partial-redraw/evidence
git commit -m "perf(hmi): add damage-redraw renderer baseline harness"
```

---

### Task 7: Documentation, gates, and round closeout

**Files:**
- Create: `docs/modules/hmi-partial.md`
- Modify: `docs/modules/hmi-renderer.md`, `docs/modules/hmi-host.md`, `docs/modules/hmi-dynamic.md`, `docs/modules/README.md`
- Modify: `docs/plans/mvp-long-range/PLAN.md`, `docs/plans/README.md`, `.agents/memorys/status.md`
- Modify: `docs/plans/_archive/track-h-d6-partial-redraw/PLAN.md` and `docs/plans/_archive/track-h-d6-partial-redraw/evidence/d6.log`

**Interfaces:**
- Consumes: all Task 1-6 outputs and evidence; existing gate commands and docs placement conventions (D28, D33/C4, C10).
- Produces: living `docs/modules/hmi-partial.md` contract (damage trust/fallback and report-damage state machine, explicit empty semantics, leading-Clear requirement, PixelFrame/PNG split, partial session/GPU integration, persistent texture/lifecycle rules, stats/smoke line, record-only baseline summary, non-goals); updated module status lines/non-goals; delivered/archived plan at `docs/plans/_archive/track-h-d6-partial-redraw/PLAN.md` once authorized and all tasks green; updated plans index, long-range Status, and `status.md` within memory budget.

- [ ] **Step 1: Write the module contract and sync docs**

Document exact modes/fallback/report-damage transitions, `PixelFrame`/PNG split, leading-Clear partial algorithm, `DynamicSession` partial transaction, GPU lifecycle/upload behavior, `PARTIAL_SMOKE` exact line/order, benchmark method/mode assertions/composite caveat/record-only status, and explicit D6 non-goals. Update `hmi-renderer.md`/`hmi-host.md`/`hmi-dynamic.md` status and non-goal wording; update `docs/modules/README.md` row; update long-range Phase D and plans index; update `.agents/memorys/status.md` and compress replaced text to stay under budget.

- [ ] **Step 2: Run the full verification matrix and record evidence**

Run and record in `evidence/d6.log`:
```bash
pixi run cargo test -p omnilet-displaylist
pixi run cargo test -p omnilet-render
pixi run cargo test -p omnilet-hmi-render
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-host --test preflight -- --ignored
pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run check-goldens
pixi run test-unit
pixi run ci-all
pixi run accept-mvp
```
Also run the fixed-X11 smoke command from Task 5, compare D1-D5 golden hashes against the Task 1 baseline list, and run `python3 scripts/check-memory-budget.py`. Expected: all owned tests green, both ignored adapter suites green on the recorded adapter (or blocked), clippy clean, `check-goldens` pass, `test-unit` pass, `ci-all` 0 red, `accept-mvp` pass, smoke six exact lines, golden hashes unchanged, memory budget under 18000.

- [ ] **Step 3: Archive the delivered plan and commit**

Mark the plan header delivered with actual date/outcome, move the directory with `git mv docs/plans/_archive/track-h-d6-partial-redraw docs/plans/_archive/track-h-d6-partial-redraw` (updating relative links/evidence paths), update the plans index row to `✅ delivered`, and commit with a memory-disposition trailer. Only archive after the full matrix and evidence are green; if any required environment is blocked, keep the plan active and list the blocked item explicitly.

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

## Re-review adjudication record (2026-12-25, user-adjudicated one by one)

| # | Finding | Ruling | Key note |
|---|---|---|---|
| 1 | `DynamicSession` still full-rasterized per update | **A** | Integrate partial pixel raster into `DynamicSession`; compute damage before raster; fallback full; keep rollback/seq |
| 2 | GPU previous CPU pixels/lifecycle unspecified | **A** | Store previous `PixelFrame`; clear pending/cache/source on all lifecycle/error transitions; test 375-wide non-aligned rows |
| 3 | PNG encoding in hot path | **B** | Split `PixelFrame` pure pixel APIs from `Frame` PNG wrappers; session/GPU use `PixelFrame`, no PNG; wrappers keep goldens |
| 4 | Report-damage transition order ambiguous | **A** | Only `report_damage_rects` creates a hint; `report_damage(false)` alone never does; `report_damage(true)` clears; every submit attempt consumes |
| 5 | Baseline could measure fallback/ambiguous GPU stage | **A** | Per-sample mode/stat assertions, `uploaded_bytes`, CPU stage split, GPU composite caveat; no timestamps/public timing API |
| 6 | Smoke snapshot and verification gaps | **A** | Capture initial DisplayList before tap; add session task/tests; add preflight ignored and session tests to verification |

Open items: none. Deferred items are named in Global Constraints (OS partial present, persistent surface/tile cache, DisplayList v4, richer templates/events, non-X11 hosts/OSR, thresholds/WebView comparison).

## Self-review (writing-plans)

| Check | Result | Confirmation |
|---|---|---|
| Every spec requirement maps to a task or is named in a non-goal | Pass | Adjudications and re-review 1-6 map to Tasks 1-6; D6 non-goals are listed in Global Constraints; A1/MVP residuals untouched. |
| Every task has a test that fails first | Pass | Task 1 missing pixel/partial APIs; Task 2 missing plan/stats/state machine; Task 3 session still full raster; Task 4 missing GPU partial/persistent behavior; Task 5 missing `PARTIAL_SMOKE`; Task 6 missing benchmark module; Task 7 closes only after full matrix/evidence green. |
| Every Produces name appears in a later Consumes | Pass | Task 1 pixel/partial/Frame APIs feed Tasks 2/3/4/6; Task 2 plan/types/stats feed Tasks 4/5/6; Task 3 session partial feeds Task 5/6; Task 4 GPU stats feed Tasks 5/6; Task 5/6 evidence feeds Task 7. |
| Every command in a verification step is a real `pixi` task | Pass | `cargo test`, `cargo clippy`, `cargo run`, `check-goldens`, `test-unit`, `ci-all`, `accept-mvp` are existing tasks; only the documented memory-budget script check is direct. |
| No step decides nothing; plan does not write code | Pass | Each step fixes names, signatures, exact rules, test assertions, or evidence requirements; bodies remain for the implementer. |
| Global Constraints carry exact values | Pass | Trait freeze, state-machine transitions, PixelFrame/Frame split, leading-Clear/fallback rules, exact smoke lines, warmup/sample counts, fixture dimensions, and record-only/mode-assertion rules are copied verbatim from rulings. |
| Review Focus lines each have an owning test | Pass | Five focus items name `partial_raster.rs`/`partial_renderer.rs`, `dynamic_partial.rs`/`dynamic_events.rs`, ignored `gpu.rs`/smoke, X11 smoke/evidence log, and `benchmark_fixture.rs`. |
| Duplicate-authority risk | Pass | The plan header is authoritative for this round; plans index/long-range/status only restate it; archive happens only at closeout. |

## Outcome (2026-12-25)

- Delivered and archived as `docs/plans/_archive/track-h-d6-partial-redraw/PLAN.md`; evidence `docs/plans/_archive/track-h-d6-partial-redraw/evidence/d6.log` (includes baseline JSON and Markdown record).
- Tasks 1-7 landed: PixelFrame/partial pixel raster with byte parity and Frame PNG wrappers; shared FrameMode/RenderStats/plan_damage one-shot state machine and HeadlessRenderer fallback; DynamicSession partial pixels with transaction rollback; GpuRenderer persistent source texture/partial write_texture/lifecycle resets; fixed-X11 `PARTIAL_SMOKE`; standalone release benchmark with per-sample mode assertions; docs/modules/hmi-partial.md and gates closeout.
- Supporting fix: FontRegistry caches one Skia Typeface per face (prevented benchmark OOM from per-text-op 16MB typeface creation); partial Frame PNG encoding uses premultiplied RGBA.
- Verification: displaylist 33, render 2, hmi-render 63, hmi-host 50 default + 15 ignored; explicit adapter runs preflight 1 pass and gpu 14 pass on llvmpipe Vulkan; workspace clippy clean; check-goldens pass with D1-D5 hashes unchanged; test-unit pass; ci-all 0 red / 23 tasks; accept-mvp pass; X11 smoke exit 0 with exact six lines `INPUT_SMOKE active=2 ime_bytes=2`, `A11Y_SMOKE nodes=2`, `FONT_SMOKE font=default`, `DYNAMIC_SMOKE taps=1 patches=1`, `PARTIAL_SMOKE partial=1 empty=0 full=0`, `WINDOW_SMOKE frames=2 resized=true size=360x240`.
- Record-only baseline (release, 800x600 fixture, warmup 5, samples 30, llvmpipe Vulkan): CPU pixel partial p50 small_text 0.426 ms vs full 2.719 ms, medium_block 0.970 vs 2.569 ms, large_full 3.309 vs 2.763 ms; GPU composite small_text 1.643 vs 4.342 ms, medium_block 2.573 vs 4.660 ms, large_full 5.067 vs 4.831 ms; uploaded bytes small_text 1,920,000 -> 12,288, medium 1,920,000 -> 245,760. No threshold or WebView comparison claim; A1 unchanged.
- Explicit residual non-goals: OS-level partial window presentation, persistent Skia canvas/tile caches, DisplayList v4, compiler/event expansion, non-X11/Wayland/Windows/macOS hosts, OS IME/AT-SPI, local WebView OSR, font/CSS manifest/subsetting, WebView/CEF comparison, numeric thresholds/superiority claims, and MVP/backlog items remain deferred/blocked under existing triggers.
