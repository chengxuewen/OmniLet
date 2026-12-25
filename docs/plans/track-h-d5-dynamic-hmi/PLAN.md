# Track H D5 — Dynamic HMI Semantics, Events, and Incremental Updates Implementation Plan

> Status: ⏳ planned | opened 2026-12-25 | adjudications 1-6 ruled 2026-12-25 (A/A/A/A/A/A) | execution gate: **NOT opened** — nothing below runs until the user says go.
> Goal: turn the HMI static renderer into a reactive single-page surface on the fixed Linux X11 baseline: accept a controlled Vue-identical dynamic template subset, execute page TS in the existing rquickjs lite engine behind a small HMI runtime facade, move state changes through the existing key-path patch and ordered channel contract, dispatch tap events with view_seq ordering, rebuild DisplayList v3 per update while reporting damage rects, and prove web/HMI dynamic semantic parity with fail-closed runtime error handling.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops need a new version or later ruling); D15-1/D15-2/D15-3 (key-path RFC 6901 patches, latest-wins backpressure, seq/view_seq ordering); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); Adjudications 1-6 (2026-12-25, user-adjudicated one by one; A/A/A/A/A/A; see Adjudication record); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D; delivered dependencies `docs/plans/_archive/track-h-displaylist-v1/PLAN.md`, `docs/plans/_archive/track-h-d2-compiler-hmi-target/PLAN.md`, `docs/plans/_archive/track-h-d3-hmi-host-surface/PLAN.md`, and `docs/plans/_archive/track-h-d4-font-shaping/PLAN.md`.
> Adjudicated decisions (2026-12-25, A/A/A/A/A/A): (1) dynamic template subset is text interpolation + v-if + v-for/:key + @tap/bindtap named methods with reactive page state, no dynamic :class/:style, components, slots, v-else, modifiers, or inline handlers; (2) page TS executes in the existing rquickjs lite engine plus a small HMI runtime facade, not a Rust expression evaluator and not the full web runtime bundle; (3) logic-to-host updates reuse `omnilet-patch` + `omnilet-channel` key-path patches and seq/view_seq ordering, host applies patches and rebuilds DisplayList v3 without a DisplayList v4; (4) events are tap-only from the host input router with ordered frame-boundary dispatch of named methods, no bubbling/modifiers/drag/input events; (5) rendering stays full-frame CPU raster/present while computing and reporting damage rects via the existing Renderer slot, no partial pixel rasterization; (6) acceptance is a fixed Linux X11 single-page web/HMI dynamic semantic parity fixture plus fail-closed runtime errors that keep the last good frame, with non-X11 platforms/navigation/performance thresholds excluded.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); compiler diagnostic copy stays Chinese product data; no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate; evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12); format only touched files with `rustfmt --edition 2024 <file>`.
- Cargo manifest changes ship with `Cargo.lock`; new external crates use exact `=` versions already resolved in the workspace lock, and APIs are confirmed from fetched sources before writing code; `deny.toml` is not edited or waived; `pixi run gate-cargo-deny` must pass.
- Dynamic template subset exact boundary: text interpolation segments `{{ <expr> }}` using the existing expression whitelist; `v-if` on elements (no `v-else`/`v-else-if`); `v-for` with the existing forms (`item in expr` and `(item, index) in expr`) plus `:key`; `@tap` and `bindtap` whose value is a bare identifier naming a page method. `:class`, `:style`, `v-show`, `v-model`, components/slots/`<template>`, event modifiers, inline expressions, bubbling/capture, and any event other than tap are rejected with diagnostic 215 fail-closed.
- Static-only HMI pages keep emitting `pages/<page>/index.hmi.bin` byte-for-byte and keep existing artifact lists/goldens. Any page using a dynamic construct emits `pages/<page>/index.hmi.js` instead of `index.hmi.bin`; no HMI page emits both. `index.hmi.js` binds the HMI runtime facade through `require('omnilet-hmi-runtime.js')`, calls `createPage(config)` with the page config, and defines `globalThis.__omniletRender(stateJson)` returning the normalized dynamic tree JSON string; the injected HMI facade defines `globalThis.__omniletInvoke(methodName)` and `globalThis.__omniletStateJson()` for the host.
- Normalized dynamic tree node schema: `{ uid: string, role: "box"|"text"|"button", style: { width, height, flexDirection, padding, gap, fill?, stroke?, strokeWidth?, textColor?, fontSize? }, text?: string, tap?: string, children: [...] }`. `uid` is the compiler-assigned stable node identity (template node id plus loop-key/index suffix when inside a loop); `tap` is the named handler method. Style values keep the existing fixed-box integer-px non-overflow subset; dynamic layout rejects fractional/non-positive sizes, overflow, invalid strokes, unknown roles/fonts, and non-finite values fail-closed.
- Runtime execution uses `omnilet-jsengine` (`rquickjs = "=0.15.0"` lite backend) with no DOM/BOM globals; the HMI facade provides `reactive`, `ref`, `computed`, `watch`, and `createPage` from the DSL facade word list. Host calls page methods through `__omniletInvoke`; handler or script errors fail closed without crashing the host.
- Update protocol uses `omnilet-patch` (`schemaVersion = 1`, RFC 6901 paths, `Op::Set`/`Op::Delete`, `validate`, `apply_patch`, latest-wins `merge`) and `omnilet-channel` (`Channel`, `DownFrame`, `UpEvent { view_seq, kind: EventKind::Tap, target }`, monotonic `seq`, event drain sorted by `view_seq`). View state advances only after its patch frame is applied (`view_seq` anti-ghost rule); handler dispatch happens only after the event's `view_seq` is applied.
- Rendering keeps DisplayList v3 unchanged (no DisplayList v4, no `DrawTextV3` changes); dynamic layout emits v3 ops deterministically (white `Clear` first, pre-order `PushNode` ids `1..n`, `FillRect`/`StrokeRect`, `DrawTextV3` with `font: "default"`). Each update rebuilds and submits the full DisplayList and frame; damage rects are the union of old/new rects of changed `uid` nodes plus removed nodes, merged deterministically and reported via `Renderer::report_damage_rects`; `full_redraw` is false for normal updates. Partial pixel rasterization is out of scope.
- Fail-closed runtime policy: script/handler exception, invalid or unsupported patch version/path, event target with no binding, invalid/non-finite dynamic tree, layout overflow, or missing font returns a typed `DynamicError`; host keeps the last good state/frame/damage rects unchanged, never panics, and reports the error. No error path may render a partial/corrupt frame.
- Fixed Linux X11 baseline remains the only D5 host target (Ubuntu 20.04 x86_64, `DISPLAY=:0`, `XAUTHORITY=/run/user/1000/gdm/Xauthority` passed explicitly in commands, never hardcoded in source). Adapter-dependent wgpu tests remain `#[ignore = "requires wgpu adapter (hardware or lavapipe)"]` and must run explicitly; no adapter/display means record blocked, never fake a pass.
- D5 does not add dynamic `:class`/`:style`, `v-else`, components/slots, multiple pages/navigation/page stack, full app lifecycle, input/drag/hover/IME events, event bubbling/modifiers/inline handlers, OS IME/AT-SPI, local WebView OSR, Wayland/Windows/macOS surfaces, DisplayList v4, partial pixel raster, CSS fonts/manifest fonts/subsetting, native GPU primitives, or performance thresholds/claims. MVP checklist entries, T4 real-device sampling, screenshot pixel check, Windows runner/`ci.yml`, and backlog items stay unchanged.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- Keep `.agents/memorys/status.md` under `gate-memory-budget` (18000 tokens); compress replaced text if needed.

## Review Focus

1. **Dynamic template subset leaks unsupported syntax or breaks static bytes** — only interpolation/v-if/v-for/:key/@tap/bindtap are accepted; `:class`/`:style`/v-else/modifiers/inline handlers fail with 215; static-only HMI golden packages and `index.hmi.bin` bytes stay byte-identical; pinned by `compiler/src/hmi-dynamic.test.ts` and existing HMI golden tests.
2. **Page JS escapes the sandbox or HMI facade diverges from DSL semantics** — `index.hmi.js` runs without DOM/BOM, binds only the facade words and bare methods, handler errors fail closed, state changes arrive as RFC 6901 key-path patches with latest-wins merge; pinned by `crates/omnilet-hmi-host/tests/dynamic_runtime.rs` and JS facade unit tests.
3. **Patch/event ordering breaks anti-ghost semantics or errors corrupt the frame** — downlink seq is monotonic, `view_seq` gates tap dispatch, duplicate/unknown targets and malformed patches return errors, and last good state/frame remains intact; pinned by `crates/omnilet-hmi-host/tests/dynamic_events.rs`.
4. **Dynamic layout diverges from compiler fixed-box layout or damage rects are wrong** — interpolation/condition/list frames match the compiler layout oracle for integer geometry, every render emits valid v3 ops with default font, damage rects cover exactly old/new changed `uid` rects and are deterministically merged; pinned by `crates/omnilet-hmi-render/tests/dynamic_layout.rs` and `crates/omnilet-hmi-host/tests/dynamic_session.rs`.
5. **Web/HMI dynamic semantic parity or fixed-host evidence drifts** — web and HMI compiled packages run the same dynamic fixture through the same interaction sequence and produce equal semantic tree snapshots for each state; X11 smoke prints the dynamic proof line and offline/GPU CPU parity holds; pinned by `compiler/src/hmi-dynamic-parity.test.ts`, `crates/omnilet-hmi-host/tests/dynamic_parity.rs`, and `examples/window_smoke.rs`.

---

### Task 0: Dependency, rquickjs/patch/channel API preflight

**Files:**
- Modify: `crates/omnilet-hmi-host/Cargo.toml`
- Modify: `Cargo.lock`
- Create: `crates/omnilet-hmi-host/tests/dynamic_preflight.rs`
- Create: `docs/plans/track-h-d5-dynamic-hmi/evidence/d5.log`

**Interfaces:**
- Consumes: existing workspace crates `omnilet-jsengine`, `omnilet-patch`, `omnilet-channel`, `omnilet-displaylist`, `omnilet-hmi-render`, `omnilet-render`.
- Produces: pinned HMI host dependency entries (internal path crates plus exact workspace-lock `serde_json` version) in `Cargo.toml`/`Cargo.lock`; evidence log recording fetched-source API names for `ScriptEngine`/`RQuickJsEngine` eval/globals, `omnilet_patch::{Patch, Op, apply_patch, PATCH_SCHEMA_VERSION}`, `omnilet_channel::{Channel, Downstream, Upstream, DownFrame, UpEvent, EventKind}`, and current static golden hashes for regression protection.

- [ ] **Step 1: Write the failing preflight test**

Create `tests/dynamic_preflight.rs` that captures the planned API surface: a `RQuickJsEngine::new` (or factory) eval + eval_to_string roundtrip with a JSON string, `omnilet_patch::Patch::new` validate/apply/merge roundtrip, and `omnilet_channel::Channel` push/flush + UpEvent drain sorted by `view_seq`. Assert the script cannot see `window`/`document`.

Run: `pixi run cargo test -p omnilet-hmi-host --test dynamic_preflight`
Expected: FAIL — `omnilet-hmi-host` does not depend on the patch/channel/engine crates yet (or compile errors naming missing imports).

- [ ] **Step 2: Add dependencies and confirm APIs from fetched sources**

Add `omnilet-jsengine`, `omnilet-patch`, `omnilet-channel` path dependencies and the exact existing `serde_json` lock version to `crates/omnilet-hmi-host/Cargo.toml`; run `pixi run cargo fetch` and inspect the fetched crate sources for the exact signatures before finalizing the preflight test. Record versions and signatures in `evidence/d5.log`. Do not add new registry versions or edit `deny.toml`.

- [ ] **Step 3: Pass preflight and dependency gates**

Run:
```bash
pixi run cargo test -p omnilet-hmi-host --test dynamic_preflight
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
pixi run gate-cargo-deny
```
Expected: all exit 0; if a dependency license/ban or API mismatch fails, record the exact error as blocked instead of weakening policy.

- [ ] **Step 4: Commit preflight**

```bash
git add crates/omnilet-hmi-host Cargo.lock docs/plans/track-h-d5-dynamic-hmi/evidence/d5.log
git commit -m "feat(hmi): preflight dynamic runtime dependencies"
```

---

### Task 1: Compiler dynamic template subset and HMI JS emission

**Files:**
- Modify: `compiler/src/codegen/hmi.ts`
- Modify: `compiler/src/compileProject.ts`
- Create: `compiler/src/codegen/hmi-dynamic.ts`
- Create: `compiler/src/hmi-dynamic.test.ts`
- Modify: `compiler/src/hmi-target.test.ts`, `compiler/src/hmi-layout.test.ts` (static assertions only where needed)

**Interfaces:**
- Consumes: existing `webTables` directive/event/expression tables, `buildTemplateAst`, `rewrite`/`parseHmiCss` strict style resolution, `emitModuleJs`/type-strip pipeline, `encodeDisplayList` untouched.
- Produces:
  - Dynamic HMI acceptance for interpolation segments, `v-if`, `v-for`/`:key`, and `@tap`/`bindtap` bare method names; unsupported dynamic constructs remain diagnostic 215.
  - For static-only pages: existing `index.hmi.bin` path and bytes unchanged.
  - For dynamic pages: `pages/<page>/index.hmi.js` artifact containing the page config/type-stripped logic with facade require `omnilet-hmi-runtime.js`, `createPage(config)`, and generated `globalThis.__omniletRender = function(stateJson) { ... }` returning normalized tree JSON (same schema as Global Constraints).
  - Deterministic JS output (sorted keys / stable generated variable names) and diagnostics on invalid handlers/expressions/loops/condition usage.

- [ ] **Step 1: Write failing compiler dynamic tests**

In `compiler/src/hmi-dynamic.test.ts` cover:
- dynamic fixture HTML with `{{ count }}`, `v-if`, `v-for` + `:key`, `<button @tap="inc">` compiles to `pages/index/index.hmi.js` (not `index.hmi.bin`) with deterministic bytes and expected manifest artifact list;
- `bindtap` alias and interpolation mixed with literal text compile;
- unsupported `:class`, `:style`, `v-else`, `v-show`, components/`<template>`, event modifiers, inline handler expressions, other events fail with 215 and write nothing;
- dynamic expression outside whitelist fails with existing expression diagnostic;
- static fixture still emits exactly `index.hmi.bin` with unchanged golden bytes.

Run: `pixi run pnpm --dir compiler exec vitest run src/hmi-dynamic.test.ts`
Expected: FAIL — dynamic constructs still rejected by `checkOriginalTemplate`/`buildHmiNode`, and `compileProject` still emits only `index.hmi.bin`.

- [ ] **Step 2: Run it and watch it fail**

Confirmed by Step 1 compile/assertion failures.

- [ ] **Step 3: Implement dynamic acceptance and JS emission**

Replace the blanket dynamic rejection in `hmi.ts` with subset validation and dynamic IR capture; add `hmi-dynamic.ts` to build the normalized tree render function and page JS emission; update `compileProject` HMI branch to choose static `index.hmi.bin` vs dynamic `index.hmi.js` artifacts per page (no page emits both), keeping manifest/envelope/signature rules unchanged. Update diagnostic 215 copy only if needed without touching codes 215-219 meanings outside the dynamic subset.

- [ ] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run pnpm --dir compiler exec vitest run src/hmi-dynamic.test.ts
pixi run pnpm --dir compiler test
pixi run check-goldens
```
Expected: PASS — new dynamic tests green, all existing compiler tests and static golden checks unchanged.

- [ ] **Step 5: Commit**

```bash
git add compiler
git commit -m "feat(compiler): accept dynamic HMI subset and emit page script"
```

---

### Task 2: HMI JS runtime facade and patch/channel bridge

**Files:**
- Create: `crates/omnilet-hmi-host/src/runtime.rs` (or `src/dynamic/runtime.rs` plus `mod.rs`; keep under 800 lines by module split)
- Create: `crates/omnilet-hmi-host/src/runtime_facade.js` (embedded via `include_str!`)
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Create: `crates/omnilet-hmi-host/tests/dynamic_runtime.rs`

**Interfaces:**
- Consumes: Task 0 engine/patch/channel deps; Task 1 emitted `index.hmi.js` contract (`__omniletRender`, `__omniletInvoke`, `__omniletStateJson`); `omnilet_displaylist::is_valid_font_id`/`DEFAULT_FONT_ID` for later tree validation.
- Produces:
  - Embedded HMI runtime facade JS implementing `reactive`, `ref`, `computed`, `watch`, `createPage` with no DOM/BOM usage; `createPage` captures `state`, `methods`, minimal `onLoad`/`onUnload`; reactive writes record dirty RFC 6901 paths in last-write order; exposes `globalThis.__omniletInvoke(name)` (calls method, returns JSON string or throws), `globalThis.__omniletStateJson()`, and `globalThis.__omniletTakeDirtyJson()`.
  - Rust `DynamicRuntime` (name may be finalized in Task 0 evidence) with:
    - `pub fn new(script: &str) -> Result<Self, DynamicError>`
    - `pub fn load(&mut self) -> Result<(), DynamicError>` (eval facade + page script, call page `onLoad`)
    - `pub fn state_json(&self) -> Result<String, DynamicError>`
    - `pub fn take_patch(&mut self) -> Result<Option<omnilet_patch::Patch>, DynamicError>` (read dirty paths + new state, build validated set/delete `Patch`, push through `omnilet_channel::Channel`, flush to ordered `DownFrame`)
    - `pub fn apply_down_frame(&mut self, frame: &DownFrame) -> Result<(), DynamicError>` (apply patch to host state JSON via `apply_patch`, advance `last_applied_seq`)
    - `pub fn invoke(&mut self, target: &str, name: &str, view_seq: u64) -> Result<(), DynamicError>` (validate event target and method binding; reject `view_seq` not matching last applied seq; call facade)
  - Typed `DynamicError` variants for script/eval/handler failures, invalid state JSON, invalid/unsupported patch, unknown method/target, view_seq violation; all fail closed without panicking.

- [ ] **Step 1: Write failing runtime facade/bridge tests**

`crates/omnilet-hmi-host/tests/dynamic_runtime.rs` covers:
- facade boots in rquickjs with `typeof window === "undefined"` and exposes all facade words; `reactive` object mutation records JSON Pointer paths, `ref`/`computed`/`watch` basic behavior;
- a small emitted-shape page script registering `state = reactive({count: 0, list: []})`, method `inc`, and `__omniletRender` works end-to-end: initial state JSON, invoke `inc`, dirty paths -> validated Patch schemaVersion 1 -> Channel flush seq=1 -> apply patch to host doc -> state advanced;
- repeated writes to same path coalesce to one latest-wins op; delete path works; invalid patch version/path is rejected fail-closed; unknown method and stale `view_seq` return errors and do not mutate state;
- JS exception in method returns `DynamicError` and leaves last good state intact.

Run: `pixi run cargo test -p omnilet-hmi-host --test dynamic_runtime`
Expected: FAIL — runtime module/facade do not exist.

- [ ] **Step 2: Run it and watch it fail**

Confirmed by Step 1 compile errors.

- [ ] **Step 3: Implement facade JS and Rust bridge**

Implement `runtime_facade.js` and `runtime.rs` using the Task 0 confirmed `ScriptEngine` API; never use `unwrap()` in production; propagate JS string/JSON errors as typed errors; keep facade and page globals isolated from host; document exact `require('omnilet-hmi-runtime.js')` behavior for the host-injected require shim.

- [ ] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run cargo test -p omnilet-hmi-host --test dynamic_runtime
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
```
Expected: PASS, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-host
git commit -m "feat(hmi): add rquickjs HMI runtime facade and patch bridge"
```

---

### Task 3: Dynamic tree layout, DisplayList v3 emission, and damage rects

**Files:**
- Create: `crates/omnilet-hmi-render/src/dynamic.rs`
- Modify: `crates/omnilet-hmi-render/src/lib.rs`
- Create: `crates/omnilet-hmi-render/tests/dynamic_layout.rs`
- Create: `crates/omnilet-hmi-render/tests/golden/d5-dynamic-frame.png` (if golden adds proof value)

**Interfaces:**
- Consumes: Task 1 normalized tree schema (template roles/styles/text/uid/tap), existing `omnilet-displaylist` v3 ops, role constants, `DEFAULT_FONT_ID`, `HitRegion`, taffy layout patterns.
- Produces:
  - Public dynamic tree types in `omnilet_hmi_render::dynamic`: `DynamicNode { uid, role, style, text, tap, children }`, `DynamicStyle`, `RenderedNode { uid, rect }`, `DynamicFrame { list: DisplayList, hits: Vec<HitRegion>, nodes: Vec<RenderedNode> }`, `DynamicLayoutError`.
  - `pub fn layout_dynamic(root: &DynamicNode, viewport: (u32, u32)) -> Result<DynamicFrame, DynamicLayoutError>` (or signature matched to viewport constraints used by compiler): mirrors compiler fixed-box integer-px row/column padding/gap layout; validates positive integer sizes, non-negative spacing, valid strokes, integer font size 1..=128, role text/box/button; rejects overflow/invalid values fail-closed; emits deterministic DisplayList v3 (`Clear` white, pre-order `PushNode` ids 1..n, `FillRect`/`StrokeRect`, `DrawTextV3` default font) and hit regions keyed by `uid`.
  - `pub fn damage_rects(prev: &[RenderedNode], next: &[RenderedNode], width: u32, height: u32) -> Vec<DamageRect>`: union old+new rects per changed/removed/added `uid`, clamp to surface, merge overlapping/touching rects deterministically, sort by `(x,y,width,height)`, return empty when nothing changed.

- [ ] **Step 1: Write failing dynamic layout/damage tests**

`crates/omnilet-hmi-render/tests/dynamic_layout.rs` covers:
- row/column dynamic tree with padding/gap matches literal expected integer geometry and v3 ops (including text node + `DrawTextV3` default font + hit rects);
- conditional/list-shaped trees with keys produce deterministic ops and stable uids;
- fractional/negative/zero sizes, overflow, invalid stroke, unknown role, font-size out of range, non-finite values fail with `DynamicLayoutError`;
- damage rects: changed text rect yields old+new union; added/removed nodes included; unchanged nodes yield empty; overlapping rects merged, clamped to surface, deterministic order;
- optional golden PNG for the dynamic frame matches `renderer::rasterize` output and repeats byte-identically.

Run: `pixi run cargo test -p omnilet-hmi-render --test dynamic_layout`
Expected: FAIL — `dynamic` module missing.

- [ ] **Step 2: Run it and watch it fail**

Confirmed by Step 1 compile failure.

- [ ] **Step 3: Implement dynamic layout and damage calculation**

Reuse existing taffy layout patterns and displaylist v3 writer helpers; keep DisplayList v3 validation intact and do not add v4 ops; ensure error cases are deterministic and no `unwrap()` in production.

- [ ] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings
```
Expected: PASS, all existing D1-D4 tests/goldens unchanged, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-render
git commit -m "feat(hmi): add dynamic tree layout and damage rect calculation"
```

---

### Task 4: Host dynamic session, tap dispatch, fail-closed state, and X11 smoke

**Files:**
- Create: `crates/omnilet-hmi-host/src/session.rs` (or `src/dynamic/session.rs`)
- Modify: `crates/omnilet-hmi-host/src/lib.rs`, `crates/omnilet-hmi-host/src/gpu.rs` if needed for frame/submit wiring
- Create: `crates/omnilet-hmi-host/tests/dynamic_events.rs`, `crates/omnilet-hmi-host/tests/dynamic_session.rs`
- Modify: `crates/omnilet-hmi-host/examples/window_smoke.rs` (or add `examples/dynamic_smoke.rs` if existing smoke stays D3; pick one and record)

**Interfaces:**
- Consumes: Task 2 `DynamicRuntime` + facade, Task 3 `layout_dynamic` + `damage_rects`, `omnilet-hmi-host::input::InputRouter`, `omnilet_hmi_render::font::FontRegistry`, `rasterize_with_fonts`, existing `PushNode`/node roles, `Renderer::report_damage_rects`.
- Produces:
  - `DynamicSession` owning `DynamicRuntime`, current tree/frame/hits/last good frame/state, `Channel`/UpEvent queue, `FontRegistry`, and seq/view_seq counters. Public API includes load script + initial render, `tap_at(x, y) -> Result<TapOutcome, DynamicError>`, `apply_event(target: &str) -> Result<FrameOutcome, DynamicError>`, `frame()/frame_rgba()/damage_rects()/display_list()` accessors, `replace_fonts(FontRegistry)`.
  - Flow: `InputRouter::down/up` on current hit regions identifies the tapped node `uid`; enqueue `UpEvent { view_seq: last_applied_seq, kind: EventKind::Tap, target: uid }`; drain per frame sorted by `view_seq`; only dispatch when `view_seq` equals/less than last applied seq; invoke bound named method from current tree node `tap`; take dirty patch -> Channel flush (seq+1, latest-wins) -> apply DownFrame to host state -> call `__omniletRender(path/state)` -> parse/normalize tree -> `layout_dynamic` -> new frame -> compute `damage_rects` -> report to renderer/return outcome. Any failure keeps previous good tree/frame/state/damage rects untouched and returns typed error.
  - `window_smoke` (or `dynamic_smoke`) embeds a minimal dynamic page script/runtime fixture and performs one synthetic tap through the session on the fixed X11 host, printing existing INPUT/A11Y/FONT/WINDOW lines plus `DYNAMIC_SMOKE taps=1 patches=1` before exit; existing smoke output lines stay unchanged when dynamic step is disabled/not run.

- [ ] **Step 1: Write failing session/event tests**

`tests/dynamic_events.rs` covers:
- initial frame renders dynamic counter page; tap inside button hit rect -> handler mutates state -> patch seq=1 -> new DisplayList/frame shows updated text; tap outside hit rect does nothing; two taps -> seq=1,2 in order;
- stale/mismatched `view_seq` event is rejected/held until applied state, no handler call; unknown target, unbound method, malformed patch, script exception return typed `DynamicError` and preserve previous frame/damage rects;
- damage rects cover only changed text/node areas and full_redraw stays false on normal update.

`tests/dynamic_session.rs` covers:
- session with a compiled/Emitted dynamic tree and FontRegistry renders deterministically, updates CPU frame and reports damage after event;
- fail-closed cases (layout overflow from list growth, invalid tree JSON, missing font) keep last good frame and error out;
- optional GPU offscreen parity test in `tests/gpu.rs` (ignored adapter test) for a dynamic frame DisplayList matches `rasterize_with_fonts`.

Run: `pixi run cargo test -p omnilet-hmi-host --test dynamic_events --test dynamic_session`
Expected: FAIL — session module missing.

- [ ] **Step 2: Run it and watch it fail**

Confirmed by Step 1 failures.

- [ ] **Step 3: Implement session orchestration and smoke integration**

Implement `DynamicSession`, event queue ordering, fail-closed transaction (only commit new state/frame on full success), damage rect reporting, and smoke integration. Do not alter DisplayList v3 or Renderer trait signatures; reuse `report_damage_rects` and existing GPU/offscreen paths.

- [ ] **Step 4: Run tests and X11 smoke on the fixed host**

Run:
```bash
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: tests PASS; smoke exits 0 and prints `INPUT_SMOKE active=2 ime_bytes=2`, `A11Y_SMOKE nodes=2`, `FONT_SMOKE font=default`, `DYNAMIC_SMOKE taps=1 patches=1`, `WINDOW_SMOKE frames=2 resized=true size=360x240` (order: dynamic line before/after existing lines as implemented and recorded). If display/adapter unavailable, record blocked and do not claim pass.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-host docs/plans/track-h-d5-dynamic-hmi/evidence/d5.log
git commit -m "feat(hmi): add dynamic session events and X11 smoke proof"
```

---

### Task 5: Web/HMI dynamic semantic parity fixture and golden

**Files:**
- Create: `compiler/tests/fixtures/dynamic-hmi-card/app.json`
- Create: `compiler/tests/fixtures/dynamic-hmi-card/pages/index/index.{html,css,json,ts}` (HMI fixed-box CSS + interpolation/v-if/v-for/:key/@tap)
- Create: `compiler/src/hmi-dynamic-parity.test.ts`
- Create: `compiler/tests/golden-output/d5-dynamic-parity.json` (semantic snapshots per interaction state)
- Create: `crates/omnilet-hmi-host/tests/dynamic_parity.rs`
- Modify: `compiler/src/golden-whitelist.test.ts` / `scripts/check_goldens.py` only if required to guard the new parity baseline (record rationale)

**Interfaces:**
- Consumes: Task 1 compiler dynamic output, Task 2 runtime facade, Task 3 dynamic layout, Task 4 `DynamicSession`; existing `SemNode`/`SemStyle` semantic snapshot functions `snapshotWebPackage`/`snapshotHmiBinary` where applicable.
- Produces:
  - Dynamic fixture with a counter/list/condition/button that compiles to both web and HMI packages; web target runtime (jsdom or existing web runtime harness) executes the same tap sequence and records semantic tree snapshots; HMI dynamic session executes the same taps through rquickjs + patches + dynamic layout and records the same semantic snapshots; checked-in golden JSON lists each state's semantic tree (roles, nesting, text, color/fontSize styles).
  - Negative/error parity tests: unsupported dynamic syntax returns 215 with zero artifacts; handler exception / overflow / bad patch fail closed and preserve previous snapshot; static HMI package artifacts/golden hashes unchanged.

- [ ] **Step 1: Write failing parity tests**

Add `compiler/src/hmi-dynamic-parity.test.ts` and `crates/omnilet-hmi-host/tests/dynamic_parity.rs` asserting the fixture produces expected snapshots before interaction, after one tap, and after a second tap; assert web and HMI snapshots equal for every state; assert unsupported syntax and runtime fail-closed cases.

Run:
```bash
pixi run pnpm --dir compiler exec vitest run src/hmi-dynamic-parity.test.ts
pixi run cargo test -p omnilet-hmi-host --test dynamic_parity
```
Expected: FAIL — fixture/golden/parity harness do not exist.

- [ ] **Step 2: Run them and watch them fail**

Confirmed by compile/missing fixture errors.

- [ ] **Step 3: Implement fixture, harness, and golden recording**

Create the fixture and parity harness; record the golden JSON via deterministic test/record path (document how to regenerate in evidence); ensure compiled HMI dynamic artifact is `index.hmi.js`; update golden whitelist/guard only where the repo convention requires it, recording the reason in `evidence/d5.log`.

- [ ] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run pnpm --dir compiler test
pixi run cargo test -p omnilet-hmi-host
pixi run check-goldens
```
Expected: PASS — parity tests green, all existing compiler tests/goldens unchanged.

- [ ] **Step 5: Commit**

```bash
git add compiler crates/omnilet-hmi-host docs/plans/track-h-d5-dynamic-hmi/evidence/d5.log
git commit -m "test(hmi): add web-hmi dynamic semantic parity fixture"
```

---

### Task 6: Module docs, evidence log, and closeout

**Files:**
- Create: `docs/modules/hmi-dynamic.md`
- Modify: `docs/modules/README.md`, `docs/modules/hmi-renderer.md`, `docs/modules/hmi-host.md`, `docs/modules/hmi-compiler-target.md`, `docs/modules/hmi-text.md`
- Modify: `docs/contracts/dsl-spec.md` §3.1 dynamic subset and diagnostic 215 scope
- Modify: `docs/plans/track-h-d5-dynamic-hmi/PLAN.md` (header/evidence links/outcome)
- Modify: `docs/plans/README.md`, `docs/plans/mvp-long-range/PLAN.md` (Task D5 status), `.agents/memorys/status.md`
- Append: `docs/plans/track-h-d5-dynamic-hmi/evidence/d5.log`

**Interfaces:**
- Consumes: Tasks 0-5 artifacts, tests, golden hashes, patch/event ordering evidence, X11 smoke output, runtime facade error policy.
- Produces: living module doc for D5; tracked evidence log with measured counts, adapter/display, golden hashes, dynamic smoke line, gates; updated contract/module/long-range/status docs; plan archived under `docs/plans/_archive/track-h-d5-dynamic-hmi/`.

- [ ] **Step 1: Run the full verification set and record actual output**

Run:
```bash
pixi run cargo test -p omnilet-displaylist
pixi run cargo test -p omnilet-render
pixi run cargo test -p omnilet-hmi-render
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-host --test preflight -- --ignored
pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run pnpm --dir compiler test
pixi run check-goldens
pixi run test-unit
pixi run ci-all
pixi run accept-mvp
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: all exit 0; record command outputs, tool versions, adapter/backend, X11 smoke lines including `DYNAMIC_SMOKE taps=1 patches=1`, unchanged D1-D4 golden hashes, new D5 golden hashes, and runtime error/ordering evidence in `evidence/d5.log`. If any required command or explicit ignored test fails, stop and record exact failure; do not archive as delivered.

- [ ] **Step 2: Write module doc and sync living docs**

Write `docs/modules/hmi-dynamic.md` covering dynamic template subset and diagnostics, HMI JS artifact/facade contract, rquickjs runtime + fail-closed error policy, patch/channel seq/view_seq flow, dynamic layout/DisplayList v3/damage rect contract, web/HMI parity fixture, fixed Linux X11 smoke, commands, and explicit non-goals (use final archived evidence path `docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log`). Update module index, DSL spec §3.1 dynamic subset/215 wording, long-range Task D5 status, and `.agents/memorys/status.md` concisely within memory budget.

- [ ] **Step 3: Archive and verify gates**

Update the plan header to delivered and move it with `git mv docs/plans/track-h-d5-dynamic-hmi docs/plans/_archive/track-h-d5-dynamic-hmi`; update `docs/plans/README.md` row and every module/plan link to the archive path. Run `pixi run agent-sync`, `pixi run ci-all` (must be 0 red / 23 check tasks), `pixi run accept-mvp` (pass), and verify `git status --short` clean after commit.

- [ ] **Step 4: Final commit**

```bash
git add crates/omnilet-displaylist crates/omnilet-hmi-render crates/omnilet-hmi-host compiler docs/modules docs/contracts docs/plans .agents/memorys/status.md Cargo.lock
git commit -m "docs(hmi): close Track H D5 dynamic HMI round"
```

---

## Non-goals (D5 adjudications 1-6)

- Dynamic `:class`/`:style`, `v-else`/`v-else-if`, `v-show`, `v-model`, components/slots/`<template>`, multiple pages/navigation/page stack, full app lifecycle, and any template/event syntax outside the adjudicated subset; unsupported forms fail with 215.
- Event bubbling/capture, event modifiers (`stop`/`prevent`/`self`/`once`), inline handler expressions, drag/press/hover/input/IME events, text-editing nodes, focus management, or system input method integration.
- Full web runtime bundle in HMI, DOM/BOM shims, or replacing the lite rquickjs engine; arbitrary JS module/network access, workers, or bridge capability expansion beyond the existing storage facade.
- New DisplayList v4 renderer patch commands, stateful/retained pixel renderer, partial dirty-rect CPU rasterization, partial GPU texture upload, or performance threshold/benchmark claims.
- Wayland/Windows/macOS surfaces, local WebView OSR (WPE/WebView2 Composition), real OS IME/AT-SPI, native wgpu primitives/Skia GPU, CSS fonts/manifest font registration/subsetting, or complex-script fixture expansion.
- MVP checklist changes, T4 real-device sampling, screenshot pixel check, Windows runner/`ci.yml` verification, or backlog G3/G5/G7/P1-P3 items.

## Adjudication record (2026-12-25, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | A | Dynamic template subset = text interpolation + v-if + v-for/:key + @tap/bindtap named methods with reactive page state; no dynamic :class/:style, components, slots, v-else, modifiers, or inline handlers. |
| 2 | A | Execute page TS in the existing rquickjs lite engine plus a small HMI runtime facade, not a Rust expression evaluator and not the full web runtime bundle. |
| 3 | A | Reuse `omnilet-patch` + `omnilet-channel` key-path patches and seq/view_seq ordering; host applies patches and rebuilds DisplayList v3 with no DisplayList v4. |
| 4 | A | Tap-only final events from host InputRouter, ordered frame-boundary dispatch of named methods; no bubbling/modifiers/drag/input events. |
| 5 | A | Full-frame DisplayList v3 raster/present plus damage rect reporting via the existing Renderer slot; no partial pixel rasterization in D5. |
| 6 | A | Fixed Linux X11 single-page web/HMI dynamic semantic parity fixture + fail-closed errors keeping last good frame; non-X11/navigation/performance thresholds excluded. |

Open items (explicit): dynamic `:class`/`:style`, `v-else`, components/slots, multiple pages/navigation, drag/hover/input/IME events, bubbling/modifiers/inline handlers, partial pixel rasterization/dirty-rect redraw performance, DisplayList v4, real OS IME/AT-SPI, local WebView OSR, non-X11 host surfaces, CSS font selection/manifest font registration/subsetting, and MVP/backlog items remain deferred/blocked under their existing triggers.

## Self-review

- Every D5 adjudication maps to Global Constraints and Tasks 0-6: subset/215 (Task 1), rquickjs facade/fail-closed (Task 2/4), patch/channel/seq/view_seq (Task 2/4), tap events (Task 4), full-frame v3 + damage rects (Task 3/4), fixed Linux X11 parity + fail-closed closeout (Task 5/6).
- Every task has a RED step before its code step (Tasks 0-5; Task 6 is closeout verification).
- Every Produces name is consumed later: compiler dynamic JS by runtime/session/parity; runtime facade/bridge by session/events; dynamic layout/damage by session/parity; session by smoke/parity; docs/evidence by closeout.
- Verification commands are real `pixi`/`cargo`/`pnpm` commands already used by the repo (`cargo test`, `cargo clippy`, `pnpm --dir compiler`, `check-goldens`, `test-unit`, `ci-all`, `accept-mvp`, `gate-cargo-deny`, X11 smoke).
- No TBD steps; measured values (golden hashes, counts, adapter probe) are recorded by explicit evidence steps. Static D1-D4 golden bytes remain a regression constraint.
