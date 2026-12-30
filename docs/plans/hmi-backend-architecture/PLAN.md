# HMI Renderer Backend Architecture Implementation Plan

> Status: ⏳ planned | opened 2026-12-30
> Goal: implement the D66 three-layer renderer backend architecture in gated phases: CPU reference scene/index/dirty-viewport foundation first, optional GPU accelerator only after a measured probe, and embedded/MCU profiles only under their own concrete triggers.
> Attachments: evidence/shaping-cache-baseline.json + evidence/shaping-cache-baseline.md (CPU shaping-cache prerequisite evidence; Phase 1 evidence lives in `_archive/hmi-cpu-scene-index/evidence/`)
> Rulings: D66 (2026-12-30, user ruling A: CPU reference modeled on Qt Graphics View concepts, optional GPU accelerator modeled on QML Scene Graph concepts, embedded/MCU profile modeled on Slint concepts); D67 (2026-12-30, user ruling: CPU target scenario accepted; Phase 2 GPU primitive work deferred/trigger-gated); D3/D18/D51/D55 (engine/renderer baseline); D28/D33/C4/C2 (plan shape, English-only, no circled glyphs); always-on constraints 1-5.
> Execution gate: **NOT opened** — nothing below runs until the user says go. Phase 2 and later phases have their own gates below.

## Global Constraints

- CPU reference backend (`skia-safe` CPU raster) stays default, reference oracle, and fallback; no GPU backend may become mandatory for correctness or boot.
- DisplayList stays backend-neutral; no version bump or application-visible semantic change without a new ruling.
- Borrow architecture patterns only: do not add Qt or Slint runtime/framework dependencies or copy their code.
- No new dependencies without a prior ruling; Qt/Slint are reference documents, not linked libraries.
- All commands go through `pixi run` (D11); every task ends with a reviewable commit and its evidence.
- Tracked docs/comments are English-only (D33/C4); no circled-number glyphs (C2).
- Never weaken a gate; memory budget stays <= 18000 tok hard / <= 17000 warn, active ledgers stay under `scripts/memory-rotate.py` limits.
- Files stay under 800 lines, no `unwrap()` outside tests, clippy `-D warnings`, no broad `cargo fmt`.
- Fixed-X11 gallery exact outputs and `gate-gallery-parity` thresholds must stay unchanged.
- Existing D6 baseline is record-only: CPU full 2.7 ms / small partial 0.4 ms (800x600, 130 ops, 64 text cells, llvmpipe); no new performance threshold is invented before a dedicated ruling.
- Hardware/software adapter truth: llvmpipe/lavapipe/SwiftShader count as software adapters, never as hardware GPU evidence.
- MCU (STM32-class) is not a compile flag on this engine: it requires a separate profile plan with a concrete board, RAM/Flash budget, display and UI/JS scope ruling.

## Review Focus

1. **Spatial index changes hit-test order or misses edge items** — topmost-z semantics and half-open rect boundaries must stay identical to linear `hit_test`; pinned by indexed-vs-linear property tests on overlapping, boundary, zero-size and non-finite inputs in Task 1.
2. **Dirty viewport accumulation misses changed pixels or regresses exact goldens** — `content_damage`/`input_damage_rects` plus scene-item bounding boxes must cover every changed pixel and preserve `section_render` pins; pinned by gallery pin tests and damage/full-raster parity tests in Task 2.
3. **GPU accelerator silently replaces or breaks the CPU path** — `auto|cpu|gpu` selection must fall back observably on missing adapter/software adapter/device loss and preserve CPU output; pinned by forced-fallback red/green tests and CPU/GPU parity report in Tasks 3-4.
4. **GPU probe claims performance on llvmpipe or a mismatched fixture** — measurements must record adapter kind, resolution, item/text counts and full vs partial damage; pinned by the probe evidence schema/validator in Task 4.
5. **Embedded/MCU scope leaks into the desktop engine** — no `no_std`/tiny-renderer/compiled-UI code lands before a separate board/resource/scope ruling; pinned by a scope check in the phase gate and explicit blocked status in Task 5.

---

## Phase 1: CPU reference scene/index foundation (gate NOT opened)

Executable detailed plan for this phase: `docs/plans/_archive/hmi-cpu-scene-index/PLAN.md` (delivered/archived 2026-12-30; Tasks 1-3 executed with record-only evidence `_archive/hmi-cpu-scene-index/evidence/cpu-scene-baseline.json`); the task summaries below remain roadmap intent superseded by that delivered plan.

### Task 1: Indexed hit testing over scene hit regions (culling deferred to future phase)

**Files:**
- Modify: `crates/omnilet-hmi-render/src/input.rs` (add thresholded spatial index over `HitRegion`s; keep linear path for small scenes)
- Modify: `crates/omnilet-hmi-render/src/layout.rs` only if hit-region metadata needs bounds (avoid DisplayList format change)
- Test: in-module tests plus `crates/omnilet-hmi-gallery` hit tests if needed

**Deliverables:**
- Thresholded grid index (or equivalent) over hit regions preserving topmost last-emitted order and half-open rect semantics; linear fallback below threshold.
- Indexed `hit_test`/`inject_pointer` path sharing behavior with existing linear implementation.
- Tests for z-order overlap, shared edges, zero-size, non-finite coordinates, dense grids and large-region sets.

**Verification:**
- `pixi run cargo test -p omnilet-hmi-render` and targeted gallery hit tests pass.
- Randomized indexed-vs-linear equivalence test passes over >= 2,000 rects.
- `pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings` passes.

**Exit:** indexed path matches linear behavior; small-scene threshold avoids overhead; no DisplayList/schema change.

### Task 2: Scene dirty-viewport checks and item-scale benchmark fixture

**Files:**
- Modify: `crates/omnilet-hmi-host/src/session.rs` (dirty bounding-box accumulation/coverage assertions; reuse existing damage APIs)
- Create: benchmark example/fixture under `crates/omnilet-hmi-host/examples/` for 100/1k/10k items and text-heavy scenes with full vs partial damage scenarios
- Test: in-module damage coverage tests; gallery `section_render` pins remain unchanged

**Deliverables:**
- Tests proving damage rectangles cover every changed item bounding box and full-raster vs damage-raster parity for nested/overlapping items, transitions, scrolling-like state changes and input updates.
- Record-only benchmark output (JSON + markdown evidence under `docs/plans/hmi-backend-architecture/evidence/`) measuring layout, shaping, DisplayList build, CPU raster, upload and present stages with adapter/resolution/item/text metadata.
- Explicit threshold decision point: no pass/fail perf gate until user rules; report CPU scaling and whether spatial index hit-testing is effective; viewport/render culling is deferred to a future phase.

**Verification:**
- `pixi run cargo test -p omnilet-hmi-host -p omnilet-hmi-render` passes.
- `pixi run cargo test -p omnilet-gallery --test section_render` pins unchanged (two consecutive runs).
- `pixi run ci-all` remains 0 red / 24.

**Exit:** damage coverage/parity proven; 1k/10k baseline evidence tracked; no threshold invented.

---

## Phase 2: Optional GPU accelerator probe (separate gate NOT opened)

**Status (2026-12-30, D66/D67): deferred / trigger-gated.** Phase 1 (`hmi-cpu-scene-index`) is delivered/archived. The CPU shaping cache landed (evidence `evidence/shaping-cache-baseline.*`; warm 10000/1000 raw rasterFull p50 70.3 ms -> 5.5 ms, shape lookup 62.8 ms -> 0.3 ms). Phase 2 GPU primitive work (Tasks 3-5) does not start now; re-open only when a real target requires 1080p/2K large-area high-frequency redraw or measured p95 exceeds the frame budget on target hardware. The minimal backend selection/capability/fallback contract (Task 3) remains a separately gated task when needed; embedded Linux and MCU remain separate deferred gates.

### Task 3: Backend selection, capability probe and observable CPU fallback

**Files:**
- Modify: `crates/omnilet-hmi-host/src/gpu.rs` and/or new backend capability module
- Test: in-module backend-selection tests; existing GPU tests remain gated/ignored as before

**Deliverables:**
- Explicit backend selection contract (`auto | cpu | gpu`; exact configuration name decided in this task's design note and recorded before implementation).
- Probe result exposes adapter kind (hardware vs software llvmpipe/lavapipe/SwiftShader), surface availability and fallback reason; no silent fallback.
- Forced CPU/auto/gpu tests include missing-adapter, software-adapter and simulated device/surface loss; default stays CPU when no hardware adapter is proven.

**Verification:**
- `pixi run cargo test -p omnilet-hmi-host` passes on this host and with GPU feature off (CPU-only build).
- Probe diagnostics show exact backend/fallback reason in check output.
- `pixi run ci-all` remains green.

**Exit:** selection/fallback contract proven; no GPU primitive renderer claimed yet.

### Task 4: wgpu primitive-renderer probe with CPU parity evidence

**Files:**
- Create: feature-gated probe module/example in `crates/omnilet-hmi-host` (single-threaded wgpu first; no render-thread requirement yet)
- Test: CPU/GPU fixture parity and fallback tests; evidence under `docs/plans/hmi-backend-architecture/evidence/`

**Deliverables:**
- Probe renders representative Gallery fixtures (solid rects, rounded rects, clips, text via glyph atlas) through wgpu; geometry/material batching design follows QML Scene Graph concepts.
- Report compares CPU vs GPU pixel differences per fixture, frame timings (record-only), upload/geometry bytes, adapter metadata and failure/fallback cases; includes llvmpipe software-adapter honesty.
- No production default switch and no new thresholds; append-only DisplayList only if a missing primitive truly blocks (would require a separate ruling).

**Verification:**
- Targeted probe tests pass with GPU feature enabled on available adapter and with CPU-only build.
- Fallback-on-device-loss test passes and CPU output remains byte-identical to pinned CPU baseline.
- Workspace gates remain green.

**Exit:** probe evidence answers wgpu primitive vs skia-safe GPU route; next step is a user ruling, not an automatic rollout.

### Task 5: GPU route decision record and embedded/MCU gate notes

**Files:**
- Modify: `docs/modules/hmi-backend-architecture.md`, `.agents/memorys/decisions.md`, `docs/plans/README.md`, `.agents/memorys/status.md`

**Deliverables:**
- Adjudication record choosing wgpu primitive vs skia-safe GPU (or defer) based on Task 4 evidence; threshold/ruling update if performance gates are desired.
- Explicit blocked/trigger notes: embedded Linux no-GPU presentation (framebuffer/DRM/KMS) opens only when a target host/display is named; MCU profile opens only after a board/RAM/display/UI-scope ruling (STM32-class target named), with its own plan and no impact on desktop runtime.
- Closeout updates header/index/status; evidence linked.

**Verification:**
- `pixi run ci-all` 0 red / 24; memory budget within caps; docs language/prose/citations gates pass.

**Exit:** GPU decision and embedded/MCU triggers recorded; no unreviewed GPU or MCU implementation lands.

---

## Deferred gates (not tasks until triggers exist)

- **Embedded Linux no-GPU tier**: CPU raster + framebuffer/DRM/KMS (or LinuxKMS-style) presentation adapter; trigger = named embedded Linux host/display without GPU.
- **MCU tiny profile (STM32-class)**: Slint-inspired `no_std` software renderer, line-buffer/full-framebuffer, compiled static UI descriptors, bounded memory; trigger = named MCU board + RAM/Flash/display + UI/JS scope ruling; separate plan/crate.
