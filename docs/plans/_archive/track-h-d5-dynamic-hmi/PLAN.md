# Track H D5 — Dynamic HMI Semantics, Events, and Incremental Updates Implementation Plan

> Status: ✅ delivered 2026-12-25 | opened 2026-12-25 | adjudications 1-6 and re-review 1-6 ruled 2026-12-25 (A/A/A/A/A/A each) | execution gate: OPENED 2026-12-25 by explicit user instruction | Archival: delivered and archived 2026-12-25 (`docs/plans/_archive/track-h-d5-dynamic-hmi/PLAN.md`; evidence `docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log`)
> Goal: turn the HMI static renderer into a reactive single-page surface on the fixed Linux X11 baseline: accept a controlled Vue-identical dynamic template subset, execute page TS in the existing rquickjs lite engine behind a small HMI runtime facade, move state changes through the existing key-path patch and ordered channel contract, dispatch tap events with view_seq ordering, rebuild DisplayList v3 per update while reporting damage rects, and prove web/HMI dynamic semantic parity with fail-closed runtime error handling.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops need a new version or later ruling); D15-1/D15-2/D15-3 (key-path RFC 6901 patches, latest-wins backpressure, seq/view_seq ordering); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); Adjudications 1-6 (2026-12-25, user-adjudicated one by one; A/A/A/A/A/A; see Adjudication record); Re-review findings F1-F11 and re-review adjudications 1-6 (2026-12-25, user-adjudicated one by one; A/A/A/A/A/A; see Re-review adjudication record); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D; delivered dependencies `docs/plans/_archive/track-h-displaylist-v1/PLAN.md`, `docs/plans/_archive/track-h-d2-compiler-hmi-target/PLAN.md`, `docs/plans/_archive/track-h-d3-hmi-host-surface/PLAN.md`, and `docs/plans/_archive/track-h-d4-font-shaping/PLAN.md`.
> Adjudicated decisions (2026-12-25, A/A/A/A/A/A): (1) dynamic template subset is text interpolation + v-if + v-for/:key + @tap/bindtap named methods with reactive page state, no dynamic :class/:style, components, slots, v-else, modifiers, or inline handlers; (2) page TS executes in the existing rquickjs lite engine plus a small HMI runtime facade, not a Rust expression evaluator and not the full web runtime bundle; (3) logic-to-host updates reuse `omnilet-patch` + `omnilet-channel` key-path patches and seq/view_seq ordering, host applies patches and rebuilds DisplayList v3 without a DisplayList v4; (4) events are tap-only from the host input router with ordered frame-boundary dispatch of named methods, no bubbling/modifiers/drag/input events; (5) rendering stays full-frame CPU raster/present while computing and reporting damage rects via the existing Renderer slot, no partial pixel rasterization; (6) acceptance is a fixed Linux X11 single-page web/HMI dynamic semantic parity fixture plus fail-closed runtime errors that keep the last good frame, with non-X11 platforms/navigation/performance thresholds excluded.
> Re-review decisions (2026-12-25, A/A/A/A/A/A): (1) array/list mutations normalize to a whole-array `Set` at the nearest array root, keeping omnilet-patch schemaVersion 1 unchanged; (2) `HitRegion.id` remains a frame-local u32 pre-order index (1..n) and the session maps `nodes[id - 1].uid` before creating `UpEvent.target`; (3) the HMI facade hand-writes minimal D5 semantics for reactive/ref/computed/watch with an explicit API-removal table and per-word tests; (4) web parity runs the real web target under the existing jsdom dependency and HMI exports SemNode JSON from the dynamic tree, with one shared golden asserted by both compiler vitest and Rust host tests; (5) `DynamicRuntime` returns validated patches only, while `DynamicSession` owns the single `Channel` and stages candidate state/tree/frame before an atomic commit that flushes seq only on success; (6) same-element `v-if` + `v-for` is rejected with 215 and every `v-for` requires explicit `:key`, with missing/duplicate/invalid keys failing closed.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); compiler diagnostic copy stays Chinese product data; no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate; evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12); format only touched files with `rustfmt --edition 2024 <file>`.
- Cargo manifest changes ship with `Cargo.lock`; new external crates use exact `=` versions already resolved in the workspace lock, and APIs are confirmed from fetched sources before writing code; `deny.toml` is not edited or waived; `pixi run gate-cargo-deny` must pass.
- Dynamic template subset exact boundary: text interpolation segments `{{ <expr> }}` using the existing expression whitelist; `v-if` on elements (no `v-else`/`v-else-if`); `v-for` with the existing forms (`item in expr` and `(item, index) in expr`) and a mandatory explicit `:key` whose expression uses the existing `:key` vocabulary; `@tap` and `bindtap` whose value is a bare identifier naming a page method. Same-element `v-if` + `v-for` is rejected with 215; missing or malformed `:key` or malformed `v-for` on HMI dynamic pages is rejected with 215; runtime key resolution that is undefined/empty/duplicate returns `DynamicError` fail-closed. `:class`, `:style`, `v-show`, `v-model`, components/slots/`<template>`, event modifiers, inline expressions, bubbling/capture, and any event other than tap are rejected with diagnostic 215 fail-closed.
- Static-only HMI pages keep emitting `pages/<page>/index.hmi.bin` byte-for-byte and keep existing artifact lists/goldens. Any page using a dynamic construct emits `pages/<page>/index.hmi.js` instead of `index.hmi.bin`; no HMI page emits both. `index.hmi.js` binds the HMI runtime facade through `require('omnilet-hmi-runtime.js')`, calls `createPage(config)` with the page config, and defines `globalThis.__omniletRender(stateJson)` returning the normalized dynamic tree JSON string (template expressions evaluate against the parsed state object using the existing expression whitelist and loop aliases); the injected HMI facade defines `globalThis.__omniletInvoke(methodName)`, `globalThis.__omniletStateJson()`, `globalThis.__omniletTakeDirtyJson()`, and `globalThis.__omniletRestoreState(stateJson)`.
- Normalized dynamic tree node schema: `{ uid: string, role: "box"|"text"|"button", style: { width: u32, height: u32, flexDirection: "row"|"column", padding: u32, gap: u32, fill?: "#rrggbb", stroke?: "#rrggbb", strokeWidth?: u32, textColor?: "#rrggbb", fontSize?: u32 }, text?: string, tap?: string, children: DynamicNode[] }`. `uid` is stable: template node id in decimal, followed for each enclosing loop by `/` + percent-encoded key segment (`%`, `/`, `:` escaped; key rendered as string); duplicate `uid`s or missing/undefined/empty keys fail closed. `tap` is the named handler method. Style values keep the fixed-box integer-px non-overflow subset; hex fields require canonical lowercase `#rrggbb`; dynamic layout rejects fractional/non-positive sizes, overflow, invalid strokes, unknown roles/fonts, and non-finite values fail-closed.
- Runtime execution uses `omnilet-jsengine` (`rquickjs = "=0.15.0"` lite backend) with no DOM/BOM globals; the HMI facade hand-writes the D5 minimal semantics of `reactive`, `ref`, `computed`, `watch`, and `createPage` (same signatures as `omnilet.d.ts`): `reactive` deep-proxies plain objects/arrays and collects dirty paths; `ref` exposes `.value`; `computed` is lazy, cached, read-only and invalidates on dependency change; `watch(() => source, (newValue, oldValue) => ...)` fires once per event tick after the handler returns; template expressions read page `state` fields and unwrap any ref/computed values exposed there. Unsupported facade APIs/options (`watchEffect`, shallow/readonly variants, deep/immediate/scheduler options, extra arguments) are listed in the D5 API-removal table and throw/fail explicitly, never silently ignored. Host calls page methods through `__omniletInvoke`; handler or script errors fail closed without crashing the host.
- Update protocol uses `omnilet-patch` (`schemaVersion = 1`, RFC 6901 paths, `Op::Set`/`Op::Delete`, `validate`, `apply_patch`, latest-wins `merge`) and `omnilet-channel` (`Channel`, `DownFrame`, `UpEvent { view_seq, kind: EventKind::Tap, target: String }`, monotonic `seq`, event drain sorted by `view_seq`). Array/list mutations normalize to `Op::Set { path: <nearest array root>, value: full new array }`; object property writes keep individual pointer paths. `DynamicRuntime` returns validated `Patch` values only (no channel/flush ownership); `DynamicSession` owns the single `Channel` and commits patches only after candidate validation, so a failed update burns no seq. View state advances only after its patch frame is applied (`view_seq` anti-ghost rule); handler dispatch happens only after the event's `view_seq` is applied.
- Hit identity: `DynamicFrame.nodes` is in display-list pre-order; node index `i` (0-based) gets `PushNode` id `i + 1` and `HitRegion.id = i + 1`. `DynamicSession` maps a `HitRegion.id` returned by existing `hit_test`/`InputRouter` to `nodes[id - 1].uid` at tap enqueue time; id `0` or out-of-range returns `DynamicError`. `UpEvent.target` is always the stable string `uid`; existing `HitRegion`/`InputRouter` u32 types stay unchanged.
- Rendering keeps DisplayList v3 unchanged (no DisplayList v4, no `DrawTextV3` changes); dynamic layout emits v3 ops deterministically (white `Clear` first, pre-order `PushNode` ids `1..n`, `FillRect`/`StrokeRect`, `DrawTextV3` with `font: "default"`). `RenderedNode { uid: String, rect: DamageRect }` uses existing `DamageRect { x: i32, y: i32, width: u32, height: u32 }` (layout integer pixels; no float-to-int rounding); each update rebuilds and submits the full DisplayList and frame; damage rects are the union of old/new rects of changed `uid` nodes plus removed nodes, empty/clamped-out rects dropped, overlapping/touching rects merged deterministically and sorted by `(x, y, width, height)`, then reported via `Renderer::report_damage_rects`; `full_redraw` is false for normal updates. Partial pixel rasterization is out of scope.
- Fail-closed runtime transaction: script/handler exception, invalid/unsupported patch version/path, array/index violation, missing/duplicate `uid`, event target with no binding, invalid/non-finite dynamic tree, layout overflow, or missing font returns typed `DynamicError`. `DynamicSession` stages candidate state (`apply_patch` on a clone), candidate tree, candidate layout/frame, and candidate damage rects; only after all validation succeeds does it push the patch to `Channel`, flush one `DownFrame` (next seq), and atomically replace committed state/frame/damage/last_applied_seq. On any failure it discards the candidate, restores the JS runtime state via `__omniletRestoreState` to the last good state JSON, leaves committed state/frame/damage and `Channel` seq untouched, never panics, and reports the error. No error path may render a partial/corrupt frame.
- Fixed Linux X11 baseline remains the only D5 host target (Ubuntu 20.04 x86_64, `DISPLAY=:0`, `XAUTHORITY=/run/user/1000/gdm/Xauthority` passed explicitly in commands, never hardcoded in source). Adapter-dependent wgpu tests remain `#[ignore = "requires wgpu adapter (hardware or lavapipe)"]` and must run explicitly; no adapter/display means record blocked, never fake a pass.
- D5 does not add dynamic `:class`/`:style`, `v-else`, components/slots, multiple pages/navigation/page stack, full app lifecycle, input/drag/hover/IME events, event bubbling/modifiers/inline handlers, OS IME/AT-SPI, local WebView OSR, Wayland/Windows/macOS surfaces, DisplayList v4, partial pixel raster, CSS fonts/manifest fonts/subsetting, native GPU primitives, or performance thresholds/claims. MVP checklist entries, T4 real-device sampling, screenshot pixel check, Windows runner/`ci.yml`, and backlog items stay unchanged.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- Keep `.agents/memorys/status.md` under `gate-memory-budget` (18000 tokens); compress replaced text if needed.

## Review Focus

1. **Dynamic template subset leaks unsupported syntax or breaks static bytes** — only interpolation/v-if/v-for with mandatory explicit :key + @tap/bindtap are accepted; same-element v-if+v-for, keyless/malformed key, `:class`/`:style`/v-else/modifiers/inline handlers fail with 215; static-only HMI golden packages and `index.hmi.bin` bytes stay byte-identical; pinned by `compiler/src/hmi-dynamic.test.ts` and existing HMI golden tests.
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
- Create: `docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log`

**Interfaces:**
- Consumes: existing workspace crates `omnilet-jsengine`, `omnilet-patch`, `omnilet-channel`, `omnilet-displaylist`, `omnilet-hmi-render`, `omnilet-render`.
- Produces: pinned HMI host dependency entries (internal path crates plus exact workspace-lock `serde_json` version) in `Cargo.toml`/`Cargo.lock`; evidence log recording fetched-source API names for `ScriptEngine`/`RQuickJsFactory`/`RQuickJsEngine` eval/globals, `omnilet_patch::{Patch, Op, apply_patch, PATCH_SCHEMA_VERSION}`, `omnilet_channel::{Channel, Downstream, Upstream, DownFrame, UpEvent, EventKind}`, and current static golden hashes captured by `sha256sum` of D1-D4 golden files for regression protection.

- [ ] **Step 1: Write the failing preflight test**

Create `tests/dynamic_preflight.rs` that captures the planned API surface: `RQuickJsFactory::new().create(storage_tx)` producing a `Box<dyn ScriptEngine>` with an `eval` + `eval_to_string` roundtrip with a JSON string, `omnilet_patch::Patch::new` validate/apply/merge roundtrip, and `omnilet_channel::Channel` push/flush + UpEvent drain sorted by `view_seq`. Assert the script cannot see `window`/`document`.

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
git add crates/omnilet-hmi-host Cargo.lock docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log
git commit -m "feat(hmi): preflight dynamic runtime dependencies"
```

---

### Task 1: Compiler dynamic template subset and HMI JS emission

**Files:**
- Modify: `compiler/src/codegen/hmi.ts`
- Modify: `compiler/src/compileProject.ts`
- Create: `compiler/src/codegen/hmi-dynamic.ts`
- Create: `compiler/src/hmi-dynamic.test.ts`
- Modify: `compiler/src/hmi-target.test.ts`, `compiler/src/hmi-layout.test.ts`

**Interfaces:**
- Consumes: existing `webTables` directive/event/expression tables, `buildTemplateAst`, `rewrite`/`parseHmiCss` strict style resolution, `emitModuleJs`/type-strip pipeline, `encodeDisplayList` untouched.
- Produces:
  - Dynamic HMI acceptance for interpolation segments, `v-if`, `v-for` with mandatory explicit `:key`, and `@tap`/`bindtap` bare method names; same-element `v-if`+`v-for`, missing/malformed `:key`, and unsupported dynamic constructs fail with diagnostic 215.
  - For static-only pages: existing `index.hmi.bin` path and bytes unchanged.
  - For dynamic pages: `pages/<page>/index.hmi.js` artifact containing the page config/type-stripped logic with facade require `omnilet-hmi-runtime.js`, `createPage(config)`, and generated `globalThis.__omniletRender = function(stateJson) { ... }` returning normalized tree JSON (same schema as Global Constraints; keys evaluated via existing expression whitelist and emitted `uid` using the documented percent-encoded key segment scheme).
  - Deterministic JS output (sorted keys / stable generated variable names) and diagnostics on invalid handlers/expressions/loops/conditions/keys.

- [ ] **Step 1: Write failing compiler dynamic tests**

In `compiler/src/hmi-dynamic.test.ts` cover:
- dynamic fixture HTML with `{{ count }}`, `v-if`, `v-for` + `:key`, `<button @tap="inc">` compiles to `pages/index/index.hmi.js` (not `index.hmi.bin`) with deterministic bytes and expected manifest artifact list;
- `bindtap` alias and interpolation mixed with literal text compile;
- same-element `v-if` + `v-for`, missing `:key`, malformed `:key`, invalid/duplicate/empty-key runtime cases, unsupported `:class`, `:style`, `v-else`, `v-show`, components/`<template>`, event modifiers, inline handler expressions, and other events fail with 215/runtime `DynamicError` and write nothing on compile errors;
- dynamic expression outside whitelist fails with existing expression diagnostic;
- static fixture still emits exactly `index.hmi.bin` with unchanged golden bytes.

Run: `pixi run pnpm --dir compiler exec vitest run src/hmi-dynamic.test.ts`
Expected: FAIL — dynamic constructs still rejected by `checkOriginalTemplate`/`buildHmiNode`, and `compileProject` still emits only `index.hmi.bin`.

- [ ] **Step 2: Run it and watch it fail**

Confirmed by Step 1 compile/assertion failures.

- [ ] **Step 3: Implement dynamic acceptance and JS emission**

Replace the blanket dynamic rejection in `hmi.ts` with subset validation and dynamic IR capture; add `hmi-dynamic.ts` to build the normalized tree render function and page JS emission; update `compileProject` HMI branch to choose static `index.hmi.bin` vs dynamic `index.hmi.js` artifacts per page (no page emits both), keeping manifest/envelope/signature rules unchanged. Reuse the existing expression whitelist/grammar from `compiler/src/expr.ts`/`compiler/runtime/web/expr-evaluator.ts` for expression validation/evaluation parity. Keep diagnostic 215 code; update its message/hint copy to name the rejected dynamic form without touching codes 215-219 meanings outside the dynamic subset.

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
- Create: `crates/omnilet-hmi-host/src/runtime.rs`
- Create: `crates/omnilet-hmi-host/src/runtime_facade.js` (embedded via `include_str!`)
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Create: `crates/omnilet-hmi-host/tests/dynamic_runtime.rs`

**Interfaces:**
- Consumes: Task 0 engine/patch deps; Task 1 emitted `index.hmi.js` contract (`__omniletRender`, `__omniletInvoke`, `__omniletStateJson`, `__omniletTakeDirtyJson`, `__omniletRestoreState`); `omnilet_displaylist::is_valid_font_id`/`DEFAULT_FONT_ID` for later tree validation.
- Produces:
  - Embedded HMI runtime facade JS implementing the D5 minimal semantics of `reactive`, `ref`, `computed`, `watch`, `createPage` (same signatures as `compiler/src/codegen/dts.ts`) with no DOM/BOM usage; `createPage` captures `state`, `methods`, minimal `onLoad`/`onUnload`; reactive deep Proxy tracks set/delete/nested/array mutations, unwraps ref/computed values exposed in state, caches/invalidate computed getters, runs `watch(() => source, cb)` callbacks once per event tick after handler returns; array mutations normalize to whole-array Set at nearest array root; exposes `globalThis.__omniletInvoke(name)` (calls method, returns JSON string or throws), `globalThis.__omniletStateJson()`, `globalThis.__omniletTakeDirtyJson()`, and `globalThis.__omniletRestoreState(stateJson)` (restores page state object in place to last good snapshot). API-removal table in docs lists unsupported facade APIs/options and runtime/compile failures for them.
  - Rust `DynamicRuntime` with:
    - `pub fn new(script: &str) -> Result<Self, DynamicError>`
    - `pub fn load(&mut self) -> Result<(), DynamicError>` (eval facade + page script, call page `onLoad`)
    - `pub fn state_json(&self) -> Result<String, DynamicError>`
    - `pub fn render_tree_json(&self, state_json: &str) -> Result<String, DynamicError>` (call `__omniletRender(state_json)`)
    - `pub fn take_patch(&mut self) -> Result<Option<omnilet_patch::Patch>, DynamicError>` (read dirty paths + new state, build validated set/delete `Patch` using whole-array Set for arrays; returns only the patch and never touches Channel/seq)
    - `pub fn restore_state_json(&mut self, state_json: &str) -> Result<(), DynamicError>` (call `__omniletRestoreState` after a failed candidate; used by session rollback)
    - `pub fn invoke(&mut self, target: &str, name: &str, view_seq: u64) -> Result<(), DynamicError>` (validate event target/method binding shape and view_seq matches committed last applied seq; call facade)
  - Typed `DynamicError` variants for script/eval/handler failures, invalid state JSON/dirty paths, invalid/unsupported patch, unknown method/target, view_seq violation; all fail closed without panicking.

- [ ] **Step 1: Write failing runtime facade/bridge tests**

`crates/omnilet-hmi-host/tests/dynamic_runtime.rs` covers:
- facade boots in rquickjs with `typeof window === "undefined"` and exposes all facade words; `reactive` deep object/array mutation records JSON Pointer paths and normalizes array push/pop/splice/delete to whole-array Set at nearest array root; nested/delete paths work;
- `ref` `.value`, `computed` lazy/cached/read-only behavior and recomputation after dependency change, `watch(() => source, cb)` new/old values once per tick, unsupported options/API throw;
- a small emitted-shape page script registering `state = reactive({count: 0, list: [{id: 1}]})`, method `inc`, and `__omniletRender` works end-to-end: initial state JSON -> invoke `inc` -> validated Patch schemaVersion 1 (no Channel/seq in runtime) -> apply patch to host doc -> state advanced -> render_tree_json produces expected dynamic tree; list append/remove produces whole-array Set at `/list`;
- repeated writes to same path coalesce; delete path works; invalid patch version/path rejected fail-closed; unknown method and stale `view_seq` return errors and do not mutate committed state; `restore_state_json` restores last good state after a failed candidate;
- JS exception in method returns `DynamicError` and leaves last good state intact after restore.

Run: `pixi run cargo test -p omnilet-hmi-host --test dynamic_runtime`
Expected: FAIL — runtime module/facade do not exist.

- [ ] **Step 2: Run it and watch it fail**

Confirmed by Step 1 compile errors.

- [ ] **Step 3: Implement facade JS and Rust bridge**

Implement `runtime_facade.js` and `runtime.rs` using the Task 0 confirmed `ScriptEngine` API; never use `unwrap()` in production; propagate JS string/JSON errors as typed errors; keep facade and page globals isolated from host; document exact `require('omnilet-hmi-runtime.js')` behavior for the host-injected require shim. `DynamicRuntime` does not depend on or own `omnilet-channel`; only Task 4 session touches the channel.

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
- Create: `crates/omnilet-hmi-render/tests/golden/d5-dynamic-frame.png`

**Interfaces:**
- Consumes: Task 1 normalized tree schema (template roles/styles/text/uid/tap), existing `omnilet-displaylist` v3 ops, role constants, `DEFAULT_FONT_ID`, `HitRegion`, taffy layout patterns.
- Produces:
  - Public dynamic tree types in `omnilet_hmi_render::dynamic`: `DynamicNode { uid: String, role, style: DynamicStyle, text: Option<String>, tap: Option<String>, children: Vec<DynamicNode> }`, `DynamicStyle { width: u32, height: u32, flex_direction: FlexDirection, padding: u32, gap: u32, fill: Option<String>, stroke: Option<String>, stroke_width: Option<u32>, text_color: Option<String>, font_size: Option<u32> }`, `RenderedNode { uid: String, rect: DamageRect }`, `DynamicFrame { list: DisplayList, hits: Vec<HitRegion>, nodes: Vec<RenderedNode> }`, `DynamicLayoutError`.
  - `pub fn layout_dynamic(root: &DynamicNode, viewport: ViewportSize) -> Result<DynamicFrame, DynamicLayoutError>` where `ViewportSize { width: u32, height: u32 }`: mirrors compiler fixed-box integer-px row/column padding/gap layout; validates positive integer sizes, non-negative spacing, canonical lowercase hex fills/strokes/text colors, stroke width in 1..=min(width,height), integer font size 1..=128, role text/box/button, unique `uid`s; rejects overflow/invalid values fail-closed; emits deterministic DisplayList v3 (`Clear` white, pre-order `PushNode` ids `1..n` where node index `i` has id `i+1`, `FillRect`/`StrokeRect`, `DrawTextV3` default font) and `HitRegion { id: i+1, rect }` for each rendered node so `nodes[id - 1].uid` is the stable event identity.
  - `pub fn damage_rects(prev: &[RenderedNode], next: &[RenderedNode], width: u32, height: u32) -> Vec<DamageRect>`: union old+new integer `rect`s per changed/removed/added `uid`, clamp x/y to `[0, width/height]` and width/height to remaining extents, drop empty rects, merge overlapping/touching rects deterministically, sort by `(x, y, width, height)`, return empty when nothing changed.

- [ ] **Step 1: Write failing dynamic layout/damage tests**

`crates/omnilet-hmi-render/tests/dynamic_layout.rs` covers:
- row/column dynamic tree with padding/gap matches literal expected integer geometry and v3 ops (including text node + `DrawTextV3` default font + hit rects);
- conditional/list-shaped trees with keys produce deterministic ops and stable uids; `nodes[id-1].uid` matches each hit id 1..n;
- fractional/negative/zero sizes, overflow, invalid stroke/color, unknown role, duplicate uid, font-size out of range, non-finite values fail with `DynamicLayoutError`;
- damage rects: changed text rect yields old+new union; added/removed nodes included; unchanged nodes yield empty; overlapping/touching rects merged, clamped to surface, empty-at-edge dropped, deterministic order;
- golden PNG `tests/golden/d5-dynamic-frame.png` for the dynamic fixture frame matches `renderer::rasterize` output and repeats byte-identically, with sha256 recorded in `evidence/d5.log`.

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
- Create: `crates/omnilet-hmi-host/src/session.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Create: `crates/omnilet-hmi-host/tests/dynamic_events.rs`, `crates/omnilet-hmi-host/tests/dynamic_session.rs`
- Modify: `crates/omnilet-hmi-host/examples/window_smoke.rs`

**Interfaces:**
- Consumes: Task 2 `DynamicRuntime` + facade (`take_patch`, `render_tree_json`, `restore_state_json`), Task 3 `layout_dynamic` + `damage_rects`, `omnilet-hmi-host::input::InputRouter`, `omnilet_hmi_render::font::FontRegistry`, `rasterize_with_fonts`, existing `PushNode`/node roles, `Renderer::report_damage_rects`.
- Produces:
  - `DynamicSession` owning `DynamicRuntime`, committed tree/frame/hits/state JSON/damage rects, the single `omnilet_channel::Channel`, `FontRegistry`, and `last_applied_seq`. Public API includes load script + initial render, `tap_at(x, y) -> Result<TapOutcome, DynamicError>`, `apply_event(target: &str) -> Result<FrameOutcome, DynamicError>`, `frame()/frame_rgba()/damage_rects()/display_list()` accessors, `replace_fonts(FontRegistry)`.
  - Hit mapping: `InputRouter::down/up` receives current `DynamicFrame.hits` (`HitRegion.id` u32); on tap, validate `id` in `1..=nodes.len()`, resolve `target = nodes[id - 1].uid` immediately while current frame is bound, and enqueue `UpEvent { view_seq: last_applied_seq, kind: EventKind::Tap, target }`; id `0` or out-of-range returns `DynamicError`. The event queue stores only stable string `uid`.
  - Transactional update flow: drain one event at a time sorted by `view_seq`, verify `view_seq <= last_applied_seq` and target binding still exists; call `DynamicRuntime::invoke`; take `Patch` (arrays already whole-array Set) -> stage candidate host state via `apply_patch` on a clone -> `render_tree_json(candidate_state_json)` -> parse/normalize `DynamicNode` -> `layout_dynamic` candidate frame + hit regions -> validate fonts via `rasterize_with_fonts` candidate frame -> compute candidate `damage_rects` against committed nodes; only after all validation passes push patch to `Channel`, flush one `DownFrame` (next seq), commit candidate state/tree/frame/hits/damage and set `last_applied_seq = frame.seq`; report `report_damage_rects` and return outcome. Any failure discards candidate, calls `restore_state_json(committed_state_json)`, leaves committed state/tree/frame/hits/damage unchanged, never pushes to `Channel` (no seq burned), returns typed error.
  - `window_smoke` embeds a minimal dynamic page script/runtime fixture and performs one synthetic tap through the session on the fixed X11 host, printing exact lines in this order: `INPUT_SMOKE active=2 ime_bytes=2`, `A11Y_SMOKE nodes=2`, `FONT_SMOKE font=default`, `DYNAMIC_SMOKE taps=1 patches=1`, `WINDOW_SMOKE frames=2 resized=true size=360x240` before exiting.

- [ ] **Step 1: Write failing session/event tests**

`tests/dynamic_events.rs` covers:
- initial frame renders dynamic counter page; tap inside button hit rect -> handler mutates state -> patch seq=1 -> new DisplayList/frame shows updated text; tap outside hit rect does nothing; two taps -> seq=1,2 in order; hit id 0/out-of-range returns `DynamicError`; list reorder/removal maps current hit id to current stable uid before enqueue;
- stale/mismatched `view_seq` event is rejected/held until applied state, no handler call; unknown target, unbound method, malformed patch, script exception return typed `DynamicError` and preserve previous committed frame/damage rects; failure at candidate patch apply/layout/font/raster stages restores JS state and burns no seq (`Channel` next successful update gets the next contiguous seq);
- array push/pop/splice/delete event updates produce whole-array Set patches and render updated list; duplicate/missing key updates fail closed preserving last good frame;
- damage rects cover only changed text/node areas and full_redraw stays false on normal update.

`tests/dynamic_session.rs` covers:
- session with a compiled/emitted dynamic tree and FontRegistry renders deterministically, updates CPU frame and reports damage after event;
- fail-closed cases (layout overflow from list growth, invalid tree JSON, missing font, renderer/raster failure) keep last good frame/state/damage and error out; committed seq remains gap-free;
- GPU offscreen parity test in `tests/gpu.rs` (ignored adapter test) for a dynamic frame DisplayList matches `rasterize_with_fonts`.

Run: `pixi run cargo test -p omnilet-hmi-host --test dynamic_events --test dynamic_session`
Expected: FAIL — session module missing.

- [ ] **Step 2: Run it and watch it fail**

Confirmed by Step 1 failures.

- [ ] **Step 3: Implement session orchestration and smoke integration**

Implement `DynamicSession` as the sole `Channel` owner: event queue ordering, hit-id-to-uid mapping, two-phase candidate validation/commit with JS state restore on failure, damage rect reporting, and smoke integration. Do not alter DisplayList v3 or Renderer trait signatures; reuse `report_damage_rects` and existing GPU/offscreen paths.

- [ ] **Step 4: Run tests and X11 smoke on the fixed host**

Run:
```bash
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: tests PASS; smoke exits 0 and prints exactly this order: `INPUT_SMOKE active=2 ime_bytes=2`, `A11Y_SMOKE nodes=2`, `FONT_SMOKE font=default`, `DYNAMIC_SMOKE taps=1 patches=1`, `WINDOW_SMOKE frames=2 resized=true size=360x240`. If display/adapter unavailable, record blocked and do not claim pass.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-host docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log
git commit -m "feat(hmi): add dynamic session events and X11 smoke proof"
```

---

### Task 5: Web/HMI dynamic semantic parity fixture and golden

**Files:**
- Create: `compiler/tests/fixtures/dynamic-hmi-card/app.json`
- Create: `compiler/tests/fixtures/dynamic-hmi-card/pages/index/index.{html,css,json,ts}` (HMI fixed-box CSS + interpolation/v-if/v-for/:key/@tap; list interaction covers push/remove)
- Create: `compiler/src/hmi-dynamic-parity.test.ts`
- Create: `compiler/tests/golden-output/d5-dynamic-parity.json`
- Create: `crates/omnilet-hmi-host/tests/dynamic_parity.rs`
- Do not modify `scripts/check_goldens.py` or `compiler/src/golden-whitelist.test.ts` (they stay web counter baseline guards; the new parity vitest and Rust test pin the new golden directly).

**Interfaces:**
- Consumes: Task 1 compiler dynamic output, Task 2 runtime facade, Task 3 dynamic layout, Task 4 `DynamicSession`; existing `SemNode`/`SemStyle` shape from `compiler/src/hmi-semantic.ts:11-15`; existing jsdom `30.1.3` dependency in `compiler/package.json` and DOM adapter testing patterns (`compiler/src/dom-adapter.test.ts`).
- Produces:
  - Canonical semantic snapshot JSON for each state (initial, after tap 1, after tap 2, after list add/remove) with `SemNode { role, text?, style?: { fill?, stroke?, color?, fontSize? }, children }` trees; web target is compiled with `target: 'web'`, its real `index.js` + `omnilet-runtime.js` runs in jsdom inside `compiler/src/hmi-dynamic-parity.test.ts` and records the same interaction snapshots; HMI side in `crates/omnilet-hmi-host/tests/dynamic_parity.rs` runs `DynamicSession` through the same taps and converts the committed dynamic tree to the identical `SemNode` JSON via a new `dynamic_tree_to_sem_json` helper (textColor -> color, fill/stroke/fontSize preserved; uid/tap omitted); both tests assert byte/semantic equality against `compiler/tests/golden-output/d5-dynamic-parity.json`.
  - Golden guard: `compiler/src/hmi-dynamic-parity.test.ts` writes/asserts the checked-in golden under a deterministic record env var (scrubbed in normal test env) and fails on any byte/JSON drift; Rust `dynamic_parity.rs` reads the same golden file relative to workspace and compares its output; golden file sha256 recorded in `evidence/d5.log`.
  - Negative/error parity tests: unsupported dynamic syntax returns 215 with zero artifacts; handler exception / overflow / bad patch / duplicate key fail closed and preserve previous snapshot; static HMI package artifacts/golden hashes unchanged.

- [ ] **Step 1: Write failing parity tests**

Add `compiler/src/hmi-dynamic-parity.test.ts` and `crates/omnilet-hmi-host/tests/dynamic_parity.rs` asserting the fixture produces expected snapshots before interaction, after one tap, after a second tap, and after a list push/remove; assert web and HMI snapshots equal for every state; assert unsupported syntax and runtime fail-closed cases.

Run:
```bash
pixi run pnpm --dir compiler exec vitest run src/hmi-dynamic-parity.test.ts
pixi run cargo test -p omnilet-hmi-host --test dynamic_parity
```
Expected: FAIL — fixture/golden/parity harness do not exist.

- [ ] **Step 2: Run them and watch them fail**

Confirmed by compile/missing fixture errors.

- [ ] **Step 3: Implement fixture, harness, and golden recording**

Create the fixture and jsdom web driver; create Rust `dynamic_tree_to_sem_json` and `dynamic_parity.rs`; record `compiler/tests/golden-output/d5-dynamic-parity.json` deterministically; ensure compiled HMI dynamic artifact is `index.hmi.js`; record golden sha256 and regeneration command in `evidence/d5.log`; do not touch web-only `check_goldens.py`/whitelist baseline.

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
git add compiler crates/omnilet-hmi-host docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log
git commit -m "test(hmi): add web-hmi dynamic semantic parity fixture"
```

---

### Task 6: Module docs, evidence log, and closeout

**Files:**
- Create: `docs/modules/hmi-dynamic.md`
- Modify: `docs/modules/README.md`, `docs/modules/hmi-renderer.md`, `docs/modules/hmi-host.md`, `docs/modules/hmi-compiler-target.md`, `docs/modules/hmi-text.md`
- Modify: `docs/contracts/dsl-spec.md` §3.1 dynamic subset and diagnostic 215 scope
- Modify: `docs/plans/_archive/track-h-d5-dynamic-hmi/PLAN.md` (header/evidence links/outcome)
- Modify: `docs/plans/README.md`, `docs/plans/mvp-long-range/PLAN.md` (Task D5 status), `.agents/memorys/status.md`
- Append: `docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log`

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

Write `docs/modules/hmi-dynamic.md` covering dynamic template subset and diagnostics (including same-element `v-if`+`v-for` rejection and mandatory `:key`/uid rules), HMI JS artifact/facade contract (including the D5 API-removal table for unsupported facade APIs/options), rquickjs runtime + fail-closed error policy and JS state restore, patch/channel seq/view_seq flow + array whole-array normalization + candidate commit transaction, dynamic layout/DisplayList v3/damage rect contract and hit-id-to-uid mapping, jsdom web/HMI semantic parity fixture + golden guard, fixed Linux X11 smoke, commands, and explicit non-goals (use final archived evidence path `docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log`). Update module index, DSL spec §3.1 dynamic subset/215 wording and API-removal table, long-range Task D5 status, and `.agents/memorys/status.md` concisely within memory budget (17,881/18,000 headroom: compress superseded status text as needed while keeping D1-D5 state).

- [ ] **Step 3: Archive and verify gates**

Update the plan header to delivered and move it with `git mv docs/plans/_archive/track-h-d5-dynamic-hmi docs/plans/_archive/track-h-d5-dynamic-hmi`; update `docs/plans/README.md` row and every module/plan link to the archive path. Run `pixi run agent-sync`, `pixi run ci-all` (must be 0 red / 23 check tasks), `pixi run accept-mvp` (pass), and verify `git status --short` clean after commit.

- [ ] **Step 4: Final commit**

```bash
git add crates/omnilet-displaylist crates/omnilet-hmi-render crates/omnilet-hmi-host compiler docs/modules docs/contracts docs/plans .agents/memorys/status.md Cargo.lock
git commit -m "docs(hmi): close Track H D5 dynamic HMI round"
```

---

## Non-goals (D5 adjudications 1-6)

- Dynamic `:class`/`:style`, `v-else`/`v-else-if`, `v-show`, `v-model`, components/slots/`<template>`, same-element `v-if`+`v-for`, keyless `v-for`, multiple pages/navigation/page stack, full app lifecycle, and any template/event syntax outside the adjudicated subset; unsupported forms fail with 215.
- Facade APIs/options outside the D5 minimal semantics: `watchEffect`, shallow/readonly variants, deep/immediate/scheduler options, extra facade arguments; they are listed in the D5 API-removal table and fail explicitly, never silently ignored.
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

Open items (explicit): dynamic `:class`/`:style`, `v-else`, components/slots, multiple pages/navigation, drag/hover/input/IME events, bubbling/modifiers/inline handlers, partial pixel rasterization/dirty-rect redraw performance, DisplayList v4, real OS IME/AT-SPI, local WebView OSR, non-X11 host surfaces, CSS font selection/manifest font registration/subsetting, facade APIs/options outside the D5 API-removal table, and MVP/backlog items remain deferred/blocked under their existing triggers.

## Re-review adjudication record (2026-12-25, user-adjudicated one by one)

Panel re-review (2026-12-25, sequential 4-role: Correctness, Evidence, Contract/API, Consistency/Verification) produced 11 findings (1 CRITICAL / 4 HIGH / 5 MEDIUM / 1 LOW, 0 conflicts). The 6 design decisions below were walked one by one and all ruled A; findings F1-F11 were folded into this plan (F1 card 1, F2 card 2, F3 card 3, F4 card 4, F6+F10 card 5, F8 card 6; F5/F7/F9/F11 resolved in Tasks 1-6 text).

| # | Decision | Key note |
|---|---|---|
| 1 | A | Array/list mutations normalize to whole-array `Op::Set` at the nearest array root; omnilet-patch schemaVersion 1 unchanged; object paths remain per-path. |
| 2 | A | `HitRegion.id` remains frame-local u32 pre-order index (1..n); session maps `nodes[id - 1].uid` at tap enqueue; `UpEvent.target` is stable string uid; existing InputRouter/HitRegion unchanged. |
| 3 | A | HMI facade hand-writes minimal D5 semantics for reactive/ref/computed/watch with per-word tests and API-removal table; no self-invented extra APIs, no full Vue reactivity bundle. |
| 4 | A | Web parity uses jsdom running compiled web target; HMI exports SemNode JSON directly from dynamic tree via `dynamic_tree_to_sem_json`; one shared golden asserted by compiler vitest and Rust host tests; check_goldens stays web-only. |
| 5 | A | `DynamicRuntime` returns validated patches only; `DynamicSession` owns single Channel and does candidate-state/tree/frame validation before atomic commit; Channel flush/seq only on success, failure restores JS state and burns no seq. |
| 6 | A | Same-element `v-if`+`v-for` rejected with 215; every `v-for` requires explicit `:key`; missing/malformed key compile 215; runtime undefined/empty/duplicate key fails closed; stable uid uses template id + percent-encoded key segments. |

## Self-review

- Every D5 adjudication maps to Global Constraints and Tasks 0-6: subset/215 (Task 1), rquickjs facade/fail-closed (Task 2/4), patch/channel/seq/view_seq (Task 2/4), tap events (Task 4), full-frame v3 + damage rects (Task 3/4), fixed Linux X11 parity + fail-closed closeout (Task 5/6).
- Every re-review adjudication and finding maps to updated Global Constraints/Tasks: array normalization + facade semantics/API-removal (Task 2), hit-id mapping + transactional candidate commit/no burned seq + exact smoke order (Task 4), exact layout/damage types + mandatory golden (Task 3), jsdom parity/dynamic-tree snapshot/shared golden guard (Task 5), same-element/key/uid rules (Task 1), unresolved choice wording removed across Tasks 0-5.
- Every task has a RED step before its code step (Tasks 0-5; Task 6 is closeout verification).
- Every Produces name is consumed later: compiler dynamic JS by runtime/session/parity; runtime facade/bridge by session/events; dynamic layout/damage by session/parity; session by smoke/parity; docs/evidence by closeout.
- Verification commands are real `pixi`/`cargo`/`pnpm` commands already used by the repo (`cargo test`, `cargo clippy`, `pnpm --dir compiler`, `check-goldens`, `test-unit`, `ci-all`, `accept-mvp`, `gate-cargo-deny`, X11 smoke).
- No TBD steps; `DynamicRuntime`/`layout_dynamic` names/signatures, required golden path, `window_smoke` target and output order, jsdom web driver, golden guard, HitRegion id mapping, array normalization, facade semantics, and transaction rules are fixed explicitly; measured values (golden hashes, counts, adapter probe) are recorded by explicit evidence steps. Static D1-D4 golden bytes remain a regression constraint.

## Outcome (2026-12-25)

- Delivered and archived as `docs/plans/_archive/track-h-d5-dynamic-hmi/PLAN.md`; evidence `docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log`.
- Tasks 0-6 landed: dependency/API preflight; compiler dynamic subset + deterministic `index.hmi.js`; embedded rquickjs HMI facade + `DynamicRuntime` patch bridge; dynamic layout/DisplayList v3/damage rects + golden; `DynamicSession` tap events, transactional candidate commit, and X11 `DYNAMIC_SMOKE`; web/HMI jsdom parity fixture + shared golden; module/contract docs and gates.
- Verification: displaylist 33, render 2, hmi-render 52, hmi-host 44 default (+11 ignored adapter tests; GPU ignored 10 pass), compiler 250 tests in 28 files, `check-goldens` pass, `test-unit` pass, workspace clippy clean, `ci-all` 23/23, `accept-mvp` pass, X11 smoke exit 0 with exact lines `INPUT_SMOKE active=2 ime_bytes=2`, `A11Y_SMOKE nodes=2`, `FONT_SMOKE font=default`, `DYNAMIC_SMOKE taps=1 patches=1`, `WINDOW_SMOKE frames=2 resized=true size=360x240`.
- New goldens: `crates/omnilet-hmi-render/tests/golden/d5-dynamic-frame.png` sha256 `4a215eeb8ce71b2edac6cc2b276fa493ed74c46fc68cc7942fa135bf41abbe8f`; `compiler/tests/golden-output/d5-dynamic-parity.json` sha256 `67d3fa0886a221b1180e86262f39c1780475dd21afc293894f765e948ad6e009`.
- Explicit residual non-goals: dynamic `:class`/`:style`, `v-else`, components/slots, navigation, drag/hover/input/IME events, bubbling/modifiers/inline handlers, partial pixel rasterization/performance thresholds, DisplayList v4, non-X11 hosts/OSR, OS IME/AT-SPI, CSS/manifest fonts/subsetting, facade APIs/options outside the D5 API-removal table, and MVP/backlog items remain deferred/blocked under their existing triggers.
