# HMI Canvas 2D Subset and Gallery Implementation Plan

> Status: ⏳ planned | opened 2026-12-30
> Goal: add a cross-platform Canvas 2D subset to OmniLet HMI (Web uses browser Canvas API; Native implements the same API over CPU Skia/DisplayList) with shared gallery pages, minimal animation and pointer events, a performance HUD comparing settings/modes/backends (Native/Web), and a record-only Canvas stress baseline.
> Attachments: none — PLAN.md only (evidence lands under `docs/plans/hmi-canvas/evidence/` during execution)
> Rulings: D66/D67 (CPU default, GPU trigger-gated), D68 (cross-platform Canvas 2D direction, template `canvas` tag, first subset, gallery Canvas group, full WHATWG Canvas 2D spec deferred), D69 (2026-12-30, user-adjudicated one by one: QNanoPainter benchmark walkthrough results), D70 (2026-12-30, user directive: gallery stress page includes a performance HUD showing metrics across settings/modes/Native-Web backends), D28/D33/C4/C2, always-on constraints 1-5.
> Execution gate: **NOT opened** — nothing below runs until the user says go.

## Global Constraints

- CPU `skia-safe` stays the default, reference, and fallback renderer; D67 GPU deferral and trigger are unchanged; no GPU primitive work.
- DisplayList stays append-only: add v6 canvas ops only; v1-v5 payloads remain valid and byte-compatible; old payload versions reject v6 tags.
- No new runtime dependency without a prior ruling; do not import Qt, NanoVG, or Slint code/runtime; borrow patterns only.
- Web uses browser `CanvasRenderingContext2D` for drawing; Native implements the same supported API through the HMI JS facade plus CPU Skia; no DOM/BOM shim and no fake browser globals.
- First Canvas subset exactly: paths (`moveTo/lineTo/rect/roundRect/arc/arcTo/ellipse/bezierCurveTo/quadraticCurveTo/closePath`), `fill/fillRect/stroke/strokeRect/clip/clearRect`, solid colors with alpha plus linear/radial gradients, `lineWidth/lineCap/lineJoin/miterLimit/setLineDash/getLineDash/lineDashOffset`, `save/restore/translate/rotate/scale/transform/setTransform/resetTransform`, `fillText/strokeText/measureText` with `font/textAlign/textBaseline/letterSpacing`, canvas width/height with device scale, minimal `requestAnimationFrame/cancelAnimationFrame`.
- Explicitly excluded from this plan: Box gradient, image pattern, `drawImage`, `createPattern`, mipmap, text shadow/glow, custom TTF loading, extra font weights/italics, automatic wrapping/rect text overload, AA strength/pixel-align/high-quality switches, FBO/offscreen canvas, ImageData, filters, compositing modes beyond default source-over, Path2D/OffscreenCanvas, QPainter comparison.
- Full WHATWG Canvas 2D specification remains an explicit deferred backlog item (not this plan).
- Animation is opt-in: host drives ticks only while `requestAnimationFrame` callbacks are pending; no animation callbacks means no continuous refresh and the event-driven D67 default stays intact.
- Pointer events are limited to `canvas` nodes: `@pointerenter/@pointerleave/@pointerdown/@pointermove/@pointerup` and `bind*` aliases; no hover on touch devices; existing `@tap`/input event behavior stays unchanged.
- Records: `docs/` is English-only (D33/C4); no circled-number glyphs (C2); memory budget stays <= 18000 tok hard / <= 17000 warn; active ledgers stay under `scripts/memory-rotate.py` limits.
- Code: files stay under 800 lines, no `unwrap()` outside tests, clippy `-D warnings`, no broad `cargo fmt`; use targeted `rustfmt --edition 2024 <file>` only.
- Existing gallery parity threshold `97.30%` and existing 7 functional sections/states stay at that threshold; new Canvas pages use semantic checks plus tolerant pixel comparison at `canvas_pixel_min = 95.0%` because browser and Skia AA/font rasterization differ. Pin hashes may change only for intentional page/menu changes and must be recorded.
- Performance evidence is record-only; no FPS gate or threshold is introduced here.
- Performance HUD (D70) is a read-only monitoring display in the gallery stress page, modeled on QNanoPainter's debug/settings overlay: it shows FPS, frame-time p50/p95, work-time p50/p95, render/raster times where measurable, mode/backend label (`native/hmi-cpu-skia`, `web/cef-osr`, `web/wkwebview`, `web/browser`), resolution/DPR and active stress settings (shape toggles, test count, animation toggle); it includes a HUD on/off toggle and never gates correctness.
- HUD metrics are honest per platform: FPS/frame-time measure presented-frame/rAF cadence over a rolling window; `work_ms` measures host/page frame work; render/raster timings come from Native CPU Skia timing and show `n/a` on Web where browser paint timing is unobservable. HUD updates are throttled (<=4 Hz) and only run while stress animation is active; no HUD polling when idle. No GPU metric or GPU backend switch is added (D67).
- Deterministic gallery pins cover the idle HUD placeholder only; live HUD values are validated by injected/synthetic metrics tests plus runtime smoke checks, never by pixel pins.
- Text measurement is single-source: Native `measureText` calls a synchronous JS-engine host bridge backed by the same cosmic-text/Skia metrics used by the renderer; Web delegates `measureText` to the browser native context without overriding it. No synthetic width formula is used (conflict 1 adjudication A).

## Review Focus

1. **Web and Native Canvas semantics diverge** — transform order, state/clip restore, fill rule, arcs/ellipses, gradient interpolation, and text alignment must follow the same subset rules; pinned by DisplayList v6 wire tests (Task 1), Skia golden tests (Task 5), and canvas gallery parity comparison at `canvas_pixel_min = 95.0%` (Task 8).
2. **DisplayList validation holes corrupt frames or break old payloads** — malformed paths, paints, dash arrays, unbalanced canvas state, or v6 tags in old payloads must fail with typed errors without panics; pinned by `v6_canvas_contract` tests and existing v1-v5 contract tests (Task 1).
3. **Canvas changes miss damage or stale frames** — updating canvas commands, resizing a canvas, or an animation tick must produce correct damage/full-raster parity and re-run the ready handler on size change; pinned by session damage tests and `canvas_animation` tests (Tasks 4, 6).
4. **Animation or pointer events disturb existing event-driven behavior** — no pending rAF must mean zero animation work; pointer events must not steal existing tap/input routing or break mobile/touch fallback; pinned by animation tick tests and pointer event tests (Tasks 6, 7).
5. **Unsupported Canvas APIs, HUD metrics, or gallery gates drift** — unsupported properties/methods must fail loudly in Native; HUD must report honest mode/backend metrics without perturbing idle frames or distorting stress work; mixed 16-char group/section navigation must keep existing 7 sections and thresholds intact; pinned by facade fail-closed tests (Task 3), HUD synthetic-metric and idle-placeholder tests (Task 9), updated gallery tests and parity script tests (Tasks 8-9).

---

## Adjudications (2026-12-30, user-adjudicated one by one)

1. **Colors and Brushes (C)**: implement solid colors/alpha plus standard linear/radial gradients in the first subset; Box gradient and image patterns are not included (Box gradient is non-standard; pattern lands with Images later).
2. **Paths, Caps & Joins (C)**: implement the standard Canvas 2D core path and stroke options (rect/roundRect/arc/arcTo/ellipse/bezier/quadratic, fill rules, caps/joins/miterLimit/dash) in the first subset and a Paths, Caps & Joins gallery page.
3. **States, Transitions and Clipping (A, revised)**: implement state stack, transforms, clipping, and a minimal `requestAnimationFrame`/`cancelAnimationFrame` host-driven frame loop so the gallery page can animate; no CSS/timeline animation framework.
4. **Antialiasing and Line Width (B)**: rely on default Skia antialiasing; do not add AA-strength/pixel-align/high-quality switches or an independent AA page; line width/caps/joins/dash show in the Paths page.
5. **Text: Fonts and Styles (B)**: use bundled `default` (Regular) and `default-bold` (Bold) fonts via the standard `font` property, fill/stroke text and letter spacing; defer custom TTF, extra weights/italic, and glow/shadow.
6. **Text: Alignment and Wrapping (B)**: standard `textAlign`/`textBaseline` plus `measureText`; no automatic wrapping API; the gallery page demonstrates manual line splitting with `measureText`.
7. **Images (B)**: defer `drawImage`/`createPattern`/mipmap and the Images page; keep hooks in API design without defining a resource format yet.
8. **Frame Buffers (B)**: defer offscreen canvas/FBO; record with the deferred full WHATWG backlog.
9. **Performance stress and interaction examples (A, narrowed in 10)**: include the shape stress page, pointer interaction page, and a minimal Hello Canvas gallery entry, plus a record-only Canvas stress baseline; no QPainter comparison.
10. **A scope confirmation (A)**: implement the narrowed A without reopening adjudications 4/8: add page-level pointer move/enter/leave/down/up events for the interaction example; no AA/pixel-align/FBO settings panel; QPainter comparison stays out.
11. **HUD/performance monitoring (D70, user directive)**: the stress page includes a QNanoPainter-style performance HUD/settings view showing performance across settings, modes, and backends (Native vs Web, CEF/WKWebView/browser); it is display-only (no FPS correctness gate, no GPU backend selector), throttled, idle-silent, and its live values are excluded from deterministic pixel pins.
12. **Text measurement conflict (Conflict 1, A)**: Native `measureText` uses a synchronous JS-engine host metrics bridge backed by real cosmic-text shaping; Web keeps native browser `measureText` unwrapped; the synthetic width formula and Web override are removed; text alignment/wrapping and Native rendering share the same metrics source.

## Deferred / Open Items

- Full WHATWG Canvas 2D specification (backlog; start only on a later ruling).
- Images/patterns/mipmap and associated asset packaging pipeline (Adjudication 7 B).
- OffscreenCanvas/FBO (Adjudication 8 B; also part of full-spec backlog).
- Box gradient, AA/pixel-align/high-quality switches (Adjudications 1 C / 4 B).
- Custom TTF loading, extra font weights/italics, text glow/shadow (Adjudication 5 B).
- Automatic wrapping/rect text overload (Adjudication 6 B).
- Mobile native host animation/pointer/HUD real-device validation remains unverified on this host (T4 real-device sampling pending); HUD on mobile Native falls back to default/unavailable metrics unless a host wires metrics.
- HUD settings excluded because their features are excluded: AA/pixel-align/high-quality toggles and FBO/offscreen switches are not part of the HUD or stress page.

## Test and Acceptance Matrix

Every task follows RED-first TDD: the named test must be observed failing for the stated reason before implementation and passing after. No claim of green is accepted without fresh command output saved in `final.log`; host-unavailable checks are recorded explicitly as unverified, never implied green.

| Capability / risk | Automated test(s) | Acceptance command(s) | Tier / notes |
|---|---|---|---|
| DisplayList v6 wire contract, validation, v1-v5 compatibility | `crates/omnilet-displaylist/tests/v6_canvas_contract.rs`; `compiler/src/codegen/displaylist.test.ts` (shared byte fixture) | `pixi run cargo test -p omnilet-displaylist`; `pixi run pnpm --dir compiler test -- src/codegen/displaylist.test.ts` | unit / contract; every canvas op round-trip + invalid path/paint/state rejects |
| Canvas template, ready binding, Web `<canvas>` handoff, unwrapped native `measureText` delegation | `compiler/src/canvas-tag.test.ts`; `compiler/src/hmi-dynamic.test.ts`; `compiler/src/tables.test.ts`; `compiler/runtime/web/canvas-compat.test.ts` | `pixi run pnpm --dir compiler test -- src/canvas-tag.test.ts src/hmi-dynamic.test.ts src/tables.test.ts runtime/web/canvas-compat.test.ts` | unit / fake DOM; wrapper delegates `measureText` to native mock unchanged; zero diagnostics on positive fixtures, diagnostics on negative cases |
| JS-engine host text-metrics bridge + HMI facade Canvas API, state/path/gradient/text capture, fail-closed unsupported APIs, resize re-ready | `crates/omnilet-jsengine/tests/text_metrics.rs` (rquickjs default; V8/JSC binding tests where their feature/target builds are available); `crates/omnilet-hmi-host/tests/canvas_facade.rs` | `pixi run cargo test -p omnilet-jsengine --test text_metrics`; `pixi run cargo test -p omnilet-hmi-host --test canvas_facade` | integration via `DynamicRuntime`; Native `measureText` width equals `measure_canvas_text` and rendered glyph anchor; unsupported property/method throws `CanvasSubsetError` |
| Dynamic tree canvas parsing, DisplayList offset/clip emission, canvas damage/full-raster parity | `crates/omnilet-hmi-render/tests/canvas_layout.rs`; `crates/omnilet-hmi-host/tests/canvas_damage.rs` | `pixi run cargo test -p omnilet-hmi-render --test canvas_layout`; `pixi run cargo test -p omnilet-hmi-host --test canvas_damage` | integration; damage rect equals canvas rect, partial pixels equal full |
| CPU Skia Canvas rendering, gradients, fill rules, caps/joins/dash, transform/clip restore, clearRect, text alignment/baseline | `crates/omnilet-hmi-render/tests/canvas_render.rs` + pinned `tests/golden/canvas-*.png` | `pixi run cargo test -p omnilet-hmi-render --test canvas_render`; `pixi run cargo test -p omnilet-hmi-render` | golden + pixel assertions; legacy goldens unchanged; Linux pins authoritative, macOS re-verification recorded |
| On-demand rAF host loop, `AnimationFrame` timings, idle-silent behavior | `crates/omnilet-hmi-host/tests/canvas_animation.rs` (synthetic timestamps + fake scheduler clock) | `pixi run cargo test -p omnilet-hmi-host --test canvas_animation`; `pixi run cargo test -p omnilet-gallery --test window_smoke_contract` | integration; no callbacks => `None`, zero work/damage; work/raster ms finite |
| Canvas pointer events Web/Native, payload deltas, implicit capture, touch fallback, legacy tap/input intact | `compiler/src/canvas-pointer.test.ts`; `crates/omnilet-hmi-host/tests/canvas_pointer.rs`; existing `dynamic_events`/`host_input`/`input_session` | `pixi run pnpm --dir compiler test -- src/canvas-pointer.test.ts`; `pixi run cargo test -p omnilet-hmi-host --test canvas_pointer --test dynamic_events --test host_input --test input_session` | unit/integration; directives rejected on non-canvas nodes |
| Gallery 15 sections / two groups, symbols/hashes, animation paused, pointer page, dual-target determinism, browser pages | `crates/omnilet-gallery/tests/gallery_page.rs`, `canvas_gallery.rs`, `shell_layout.rs`, `section_render.rs`; `compiler/tests/gallery-project.test.ts`; `compiler/tests/browser/gallery.spec.ts` | `pixi run cargo test -p omnilet-gallery`; `pixi run pnpm --dir compiler test -- tests/gallery-project.test.ts`; `pixi run test-ui-web` | integration + browser tier; existing 7 markers/thresholds unchanged; idle HUD placeholder pinned |
| Web/Native Canvas parity tolerance and threshold bite | `scripts/gallery_parity.py` updated (canvas sections, `canvas_pixel_min = 95.0%`); new `scripts/test_gallery_parity_canvas.py` (section list + planted-red threshold check) | `pixi run gate-gallery-parity`; `pixi run python3 scripts/test_gallery_parity_canvas.py` | cross-engine gate; existing 97.30% unchanged; browser host required (record unverified if absent) |
| HUD metrics math, formatting, throttle, no idle polling, backend labels, damage scope | `crates/omnilet-hmi-host/tests/perf_metrics.rs`; `compiler/runtime/web/perf.test.ts`; `crates/omnilet-gallery/tests/canvas_gallery.rs`; browser HUD assertion in `compiler/tests/browser/gallery.spec.ts` | `pixi run cargo test -p omnilet-hmi-host --test perf_metrics`; `pixi run pnpm --dir compiler test -- runtime/web/perf.test.ts`; `pixi run cargo test -p omnilet-gallery --test canvas_gallery`; `pixi run test-ui-web` | unit + integration; same vectors Rust/Web; HUD <=4 Hz, idle `HUD idle`/off `HUD off`, no rAF |
| Record-only benchmark evidence and repository gates | `crates/omnilet-hmi-host/tests/canvas_bench_contract.rs`; `final.log`; `accept-mvp`; `ci-all` | `pixi run cargo test -p omnilet-hmi-host --test canvas_bench_contract`; `pixi run cargo run --release -p omnilet-hmi-host --example canvas_bench -- --out /tmp/opencode/canvas-bench.json`; `pixi run ci-all`; `pixi run accept-mvp`; `pixi run test-unit`; `pixi run cargo clippy --workspace --all-targets -- -D warnings`; `pixi run language-gate`; `pixi run gate-memory-budget` | static gates + evidence; no perf pass/fail threshold |
| Unverified/platform-specific checks | Not automated on this Linux host: macOS `section_render` pins, macOS WKWebView HUD/parity, Android/iOS emulator or real-device canvas/pointer/animation/HUD, CEF OSR backend variants without display/browser | Listed explicitly in `final.log` and closeout; do not gate or hide | explicit unverified record; T4 real-device remains pending |

Overall acceptance criteria:

- All task commits have RED-then-GREEN evidence and each produces the named interface consumed by later tasks.
- Existing v1-v5 DisplayList payload tests, legacy renderer goldens, 7 functional gallery sections/states, and `97.30%` parity threshold remain valid; new Canvas thresholds are exactly `95.0%` and HUD values are never pinned.
- Every produced Canvas/HUD API is exercised by at least one test; unsupported APIs fail closed with typed/diagnostic errors.
- `ci-all` is `0 red / 24`, `test-unit` is green, `accept-mvp` passes, `language-gate` and `gate-memory-budget` pass, and `final.log` records exact commands/outputs plus explicit unverified items.
- No plan claim is complete while any listed automated check is red; any environment-blocked check requires an explicit unverified line, never a silent pass.

---

### Task 1: DisplayList v6 Canvas contract and TypeScript wire writer

**Files:**
- Modify: `crates/omnilet-displaylist/src/lib.rs`
- Create: `crates/omnilet-displaylist/tests/v6_canvas_contract.rs`
- Modify: `compiler/src/codegen/displaylist.ts`, `compiler/src/codegen/displaylist.test.ts`

**Interfaces:**
- Consumes: existing `Color`, `Rect`, `DisplayList`, `encode/decode/validate` and DisplayList v1-v5 tags 1-12.
- Produces:
  - Rust public types: `FillRule { NonZero, EvenOdd }`, `LineCap { Butt, Round, Square }`, `LineJoin { Miter, Round, Bevel }`, `TextAlign { Left, Right, Center, Start, End }`, `TextBaseline { Alphabetic, Top, Middle, Bottom, Ideographic, Hanging }`, `GradientStop { offset: f32, color: Color }`, `CanvasPaint { Solid(Color), Linear { x0, y0, x1, y1, stops: Vec<GradientStop> }, Radial { x0, y0, r0, x1, y1, r1, stops: Vec<GradientStop> } }`, `PathVerb { MoveTo { x, y }, LineTo { x, y }, QuadTo { cx, cy, x, y }, CubicTo { c1x, c1y, c2x, c2y, x, y }, Close }`.
  - `NodeRole::Canvas = 3`; `VERSION_V6 = 6`; constants `MAX_PATH_VERBS: usize = 4096`, `MAX_GRADIENT_STOPS: usize = 32`, `MAX_DASH_SEGMENTS: usize = 64`, `MAX_STROKE_WIDTH: f32 = 4096.0`.
  - `Op` variants (tags 13-21): `CanvasPushState` (13), `CanvasPopState` (14), `CanvasSetTransform { a, b, c, d, e, f }` (15), `CanvasClearRect { rect }` (16), `CanvasClipPath { rule, path: Vec<PathVerb> }` (17), `CanvasFillPath { rule, paint, path: Vec<PathVerb> }` (18), `CanvasStrokePath { paint, width, cap, join, miter_limit, dash: Vec<f32>, dash_offset, path }` (19), `CanvasFillText { x, y, paint, font_size, font, align, baseline, letter_spacing, text }` (20), `CanvasStrokeText { x, y, paint, font_size, font, align, baseline, letter_spacing, stroke_width, text }` (21).
  - New `DisplayListError` variants: `InvalidPath`, `InvalidPaint`, `InvalidCanvasState`.
  - TS mirror: `NodeRole.Canvas = 3`, `HMI_VERSION_V6 = 6`, `HmiOp` members `canvasPushState`/`canvasPopState`/`canvasSetTransform`/`canvasClearRect`/`canvasClipPath`/`canvasFillPath`/`canvasStrokePath`/`canvasFillText`/`canvasStrokeText` using the same field names in lowerCamelCase; `encodeDisplayList` selects v6 when any canvas op exists.

- [ ] **Step 1: Write failing wire tests** in `v6_canvas_contract.rs` covering: one round-trip list containing every canvas op and a gradient stop array; `NodeRole::Canvas` round-trip; `encode` emits version 6; v5 decoder rejects tags 13-21 with `UnsupportedVersion` (decode old version bytes with appended tag) and rejects unbalanced `CanvasPopState`, empty path, > `MAX_PATH_VERBS`, gradient stops outside 0..=1 or <2 stops, bad dash values, non-finite transform, invalid text/font ids.
- [ ] **Step 2: Run it and see compile failure** — `pixi run cargo test -p omnilet-displaylist --test v6_canvas_contract`; Expected: FAIL (new variants/constants missing).
- [ ] **Step 3: Implement enums, validation rules, encode/decode and TS writer** in the two source files. Validation: path 1..=4096 verbs; paint stops 2..=32 sorted offsets in 0..=1 with finite radii >= 0; stroke width in `(0, 4096]`, miter_limit in `[1, 100]`, dash 0..=64 positive finite values, finite dash_offset; text non-empty <=1024 UTF-8 bytes without NUL, valid font id, font_size in `(0, 128]`, letter_spacing finite in `[-128, 128]`, stroke_width in `(0, 128]`; canvas state depth starts 0, pop at 0 fails, final depth must be 0.
- [ ] **Step 4: Run Rust and TS tests** — `pixi run cargo test -p omnilet-displaylist` and `pixi run pnpm --dir compiler test -- src/codegen/displaylist.test.ts`; Expected: PASS. Add TS test asserting the fixed byte fixture decodes in Rust test (hard-coded hex) so both writers agree.
- [ ] **Step 5: Commit** — `git add crates/omnilet-displaylist compiler/src/codegen/displaylist.ts compiler/src/codegen/displaylist.test.ts` then `git commit -m "feat(displaylist): add v6 canvas ops contract"`.

### Task 2: Compiler `canvas` tag, ready binding, and Web `<canvas>` handoff

**Files:**
- Modify: `compiler/src/codegen/hmi-dynamic.ts`, `compiler/src/codegen/hmi.ts`, `compiler/rules/web.ts`
- Modify: `compiler/runtime/web/dom-adapter.ts`, `compiler/runtime/web/facade.ts`
- Create: `compiler/src/canvas-tag.test.ts`, `compiler/runtime/web/canvas-compat.ts`, `compiler/runtime/web/canvas-compat.test.ts`
- Modify: `compiler/src/hmi-dynamic.test.ts`, `compiler/src/tables.test.ts`, golden fixtures touched by table row changes

**Interfaces:**
- Consumes: template/tag subset (`view/text/button/input`), `TableSet` web tag table, `bindtap`/`@tap` parsing, Web DOM adapter page lifecycle.
- Produces:
  - Template `<canvas class="...">` accepted only without children/text; `width` and `height` must resolve to integer px at base and every media override (percent/fill rejected with diagnostic 216); optional `bindready`/`@ready` bare method name (at most one; non-canvas tags reject it); role string `canvas` in HMI tree output and `<canvas>` in Web output (tagMap row `canvas -> canvas`; update table count tests and golden fixtures required by the compiler golden policy).
  - Emitted HMI render JS calls `globalThis.__omniletCanvasFor(uidExpr, "handler", resolvedWidth, resolvedHeight)` when `ready` is bound, and attaches its returned value as node property `canvas`.
  - Web `dom-adapter.ts` finds `<canvas data-omnilet-canvas-ready="handler">`, sets backing `canvas.width/height = logical * window.devicePixelRatio`, wraps `canvas.getContext('2d')` via `wrapCanvasContext(ctx, { width, height, devicePixelRatio })` from `canvas-compat.ts`, and calls `page.methods[handler]({ ctx, width, height })`; `wrapCanvasContext` delegates drawing **and** `measureText` to the native browser context unchanged (no metric override; conflict 1 adjudication A).

- [ ] **Step 1: Write failing compiler/adapter tests** in `canvas-tag.test.ts` (and DOM fake in existing dom-adapter test style) plus `canvas-compat.test.ts`: accepts `<canvas class="chart" bindready="onChartReady"></canvas>` with px width/height; rejects children/text, percent/fill sizes, duplicate ready binding, ready on non-canvas; HMI emitted JS contains `__omniletCanvasFor`; Web output contains `<canvas` and ready attribute; fake Document adapter calls handler once with `{ctx,width,height}` and sets backing size for devicePixelRatio 2; fake native context's `measureText` returns a sentinel object and wrapper returns the identical native result (proves no override).
- [ ] **Step 2: Run and watch fail** — `pixi run pnpm --dir compiler test -- src/canvas-tag.test.ts`; Expected: FAIL (tag outside subset / missing adapter behavior).
- [ ] **Step 3: Implement tag mapping, validation, emitted HMI/Web hooks and Web adapter wrapper.** Keep `wrapCanvasContext` a transparent delegate for drawing and `measureText`; only dimensions/DPR and safe property forwarding are added.
- [ ] **Step 4: Run and watch pass** — same command plus `pixi run pnpm --dir compiler test -- src/hmi-dynamic.test.ts src/tables.test.ts`; Expected: PASS (update table-count expectations and golden fixtures intentionally).
- [ ] **Step 5: Commit** — `git commit -m "feat(compiler): support canvas tag and web ready handoff"`.

### Task 3: HMI JS facade Canvas 2D subset and command capture

**Files:**
- Modify: `crates/omnilet-hmi-host/src/runtime.rs` (load `runtime_canvas.js` after `runtime_facade.js`; inject metrics provider), `session.rs` (`Arc<FontRegistry>` shared with provider)
- Modify: `crates/omnilet-jsengine/src/engine.rs`, `crates/omnilet-jsengine/src/rquickjs_backend.rs`, `crates/omnilet-jsengine-v8/src/lib.rs`, `crates/omnilet-jsengine-jsc/src/lib.rs`
- Modify: `crates/omnilet-hmi-render/src/font.rs` (`CanvasTextMetrics`, `measure_canvas_text`)
- Create: `crates/omnilet-hmi-host/src/runtime_canvas.js`, `crates/omnilet-hmi-host/tests/canvas_facade.rs`, `crates/omnilet-jsengine/tests/text_metrics.rs`

**Interfaces:**
- Consumes: page facade globals (`createPage`, `page.methods`, state/render lifecycle), Task 2 emitted `__omniletCanvasFor` call and ready handler contract; Task 1 TS/JSON names for canvas ops; existing `FontRegistry`/cosmic-text shaping; existing JS-engine host callback patterns (`storageGet`/`storageSet` in rquickjs/V8/JSC).
- Produces:
  - JS-engine host metrics interface in `omnilet_jsengine`: `pub struct TextMetrics { pub width: f32, pub ascent: f32, pub descent: f32 }`; `pub trait TextMetricsProvider: Send + Sync { fn measure_text(&self, font: &str, text: &str, font_size: f32, letter_spacing: f32) -> Result<TextMetrics, String>; }`; `ScriptEngine::set_text_metrics_provider(&mut self, provider: Arc<dyn TextMetricsProvider>) -> Result<(), JsEngineError>`; each backend binds synchronous global `__omniletMeasureText(font, text, fontSize, letterSpacing)` returning JSON `{width, ascent, descent}` or throwing an Error; HMI host implements provider using `measure_canvas_text` over the shared `Arc<FontRegistry>`.
  - `omnilet_hmi_render::font::CanvasTextMetrics { width, ascent, descent }` and `measure_canvas_text(registry, font, text, font_size, letter_spacing) -> Result<CanvasTextMetrics, FontError>` (Task 5 consumes these; single source of truth for Native measure and renderer alignment).
  - `globalThis.__omniletCanvasFor(uid, handler, width, height)` returning `{ commands: CanvasOpJson[] }`; keeps one context per canvas uid; on first use or `width`/`height` change resets context state/path/commands and invokes `page.methods[handler]({ ctx, width, height })`; returns current command array snapshot on every call.
  - Supported context properties/methods with standard names: `fillStyle`/`strokeStyle` (solid CSS hex `#rgb/#rgba/#rrggbb/#rrggbbaa` or `rgb()/rgba()`, or gradient from `createLinearGradient/createRadialGradient` with `addColorStop`), `lineWidth`, `lineCap`, `lineJoin`, `miterLimit`, `lineDashOffset`, `font` (`400|700 <size>px OmniLet Sans` mapping to `default`/`default-bold`), `letterSpacing` (`"Npx"`), `textAlign`, `textBaseline`; methods `save/restore/beginPath/closePath/moveTo/lineTo/rect/roundRect/arc/arcTo/ellipse/bezierCurveTo/quadraticCurveTo/fill/fillRect/stroke/strokeRect/clip/clearRect/setLineDash/getLineDash/translate/rotate/scale/transform/setTransform/resetTransform/createLinearGradient/createRadialGradient/fillText/strokeText/measureText`. Canvas context is a Proxy that throws `CanvasSubsetError` on unknown property set/method call and unsupported values; `arc/arcTo/ellipse/roundRect/rect` expand to `MoveTo/LineTo/QuadTo/CubicTo/Close` with max 90-degree cubic segments for arcs; `fill/stroke/clip` keep current path (Canvas semantics; `beginPath` clears it); `measureText(text)` calls `__omniletMeasureText` with the current parsed font/size/letterSpacing and returns `{ width, actualBoundingBoxAscent: ascent, actualBoundingBoxDescent: descent }` (no JS formula).
  - `CanvasOpJson` exact op names: `pushState`, `popState`, `setTransform`, `clearRect`, `clipPath`, `fillPath`, `strokePath`, `fillText`, `strokeText` with fields matching Task 1 Op names in lowerCamelCase (`paint`, `path`, `rule`, `width`, `cap`, `join`, `miterLimit`, `dash`, `dashOffset`, `x`, `y`, `fontSize`, `font`, `align`, `baseline`, `letterSpacing`, `strokeWidth`, `text`).

- [ ] **Step 1: Write failing engine/facade tests** in `text_metrics.rs` and `canvas_facade.rs`: rquickjs engine with a provider binding returns host metrics through `__omniletMeasureText` and errors propagate; V8/JSC binding tests or compile checks where their feature/target builds are available; `canvas_facade.rs` using `DynamicRuntime`/inline page scripts draws filled/stroked path, gradient, transformed clip, text and measureText, asserts JSON commands/values and that `measureText` width equals `measure_canvas_text(...).width`; assert unknown property `ctx.shadowBlur = 5` and missing method call fail with `CanvasSubsetError`; assert ready handler runs once, runs again after size change, and persistent ctx redraws after a later script action.
- [ ] **Step 2: Run and watch fail** — `pixi run cargo test -p omnilet-jsengine --test text_metrics` and `pixi run cargo test -p omnilet-hmi-host --test canvas_facade`; Expected: FAIL (`TextMetricsProvider`/`__omniletMeasureText`/`__omniletCanvasFor` missing).
- [ ] **Step 3: Implement engine provider binding, `measure_canvas_text`, facade `runtime_canvas.js`, and load it in `runtime.rs`.** Keep state stack, current path, matrix and style defaults; emit `CanvasSetTransform` on transform changes; validate colors/gradients and throw on unsupported values; share `Arc<FontRegistry>` between `DynamicSession` and runtime provider; keep `runtime_canvas.js` under 800 lines (split helper files if needed).
- [ ] **Step 4: Run and watch pass** — same commands; Expected: PASS.
- [ ] **Step 5: Commit** — `git commit -m "feat(hmi): add canvas 2d js facade, host metrics bridge and command capture"`.

### Task 4: Dynamic tree canvas parsing, DisplayList emission, damage tracking

**Files:**
- Create: `crates/omnilet-hmi-render/src/canvas.rs`
- Modify: `crates/omnilet-hmi-render/src/lib.rs`, `crates/omnilet-hmi-render/src/dynamic.rs`
- Modify: `crates/omnilet-hmi-host/src/session.rs` (`node_self_changed` includes canvas)
- Modify: `crates/omnilet-gallery/src/layout_dump.rs` and `crates/omnilet-gallery/examples/layout_dump.rs` (NodeRole::Canvas arm)
- Create: `crates/omnilet-hmi-render/tests/canvas_layout.rs`, `crates/omnilet-hmi-host/tests/canvas_damage.rs`

**Interfaces:**
- Consumes: Task 1 Op variants; Task 3 `canvas` JSON command array on canvas nodes.
- Produces:
  - `DynamicNode` gains `pub canvas: Option<Vec<Op>>`; `parse_dynamic_tree` accepts node field `canvas` only on role `canvas` (role maps to `NodeRole::Canvas`); canvas nodes must be childless, textless, inputless; `canvas` omitted/empty yields blank canvas; non-canvas with `canvas` fails `InvalidTree`.
  - `canvas::parse_canvas(value: &serde_json::Value) -> Result<Vec<Op>, DynamicLayoutError>` parses exact Task 3 JSON into local-coordinate DisplayList canvas ops (finite numbers, enum strings validated).
  - `canvas::emit_canvas(ops: &[Op], origin_x: f32, origin_y: f32, clip: Rect, out: &mut Vec<Op>) -> Result<(), DynamicLayoutError>` wraps ops in `PushClip { rect: clip }` ... `PopClip` and offsets every coordinate/matrix by origin (transform matrix `a,b,c,d` unchanged, `e += origin_x`, `f += origin_y`; paths, rects, gradient/text coordinates offset).
  - `emit_node` in `dynamic.rs` emits canvas background fill/stroke (like box), then `emit_canvas` for `node.canvas`; hit region includes canvas node; `session.rs::node_self_changed` compares canvas ops so command changes produce canvas damage rects.

- [ ] **Step 1: Write failing tests** in `canvas_layout.rs`: parse a canvas node tree with all ops and verify local parse; layout at viewport (e.g., 1024x712) emits `PushNode{Canvas}`, optional background, `PushClip`, offset canvas ops, `PopClip`, `PopNode`; transform rotation e/f offset correct; invalid fields reject; canvas node with child/text rejects; non-canvas canvas field rejects.
- [ ] **Step 2: Write failing session damage test** in `canvas_damage.rs`: inline script with canvas node whose tap handler mutates canvas commands; initial frame renders; tap produces damage rect equal to canvas rect and updated raster pixels, not full-frame redraw.
- [ ] **Step 3: Run and watch fail** — `pixi run cargo test -p omnilet-hmi-render --test canvas_layout` and `pixi run cargo test -p omnilet-hmi-host --test canvas_damage`; Expected: FAIL (unknown role/field).
- [ ] **Step 4: Implement parser, emitter, role mapping, layout dump arms, session damage comparison.** Ensure DisplayList validation catches unbalanced canvas state emitted by layout.
- [ ] **Step 5: Run and watch pass** — the two commands above; Expected: PASS.
- [ ] **Step 6: Commit** — `git commit -m "feat(hmi-render): parse and emit canvas displaylist ops"`.

### Task 5: CPU Skia renderer for Canvas 2D ops and goldens

**Files:**
- Modify: `crates/omnilet-hmi-render/src/renderer.rs`
- Create: `crates/omnilet-hmi-render/tests/canvas_render.rs`
- Create: `crates/omnilet-hmi-render/tests/golden/canvas-*.png` (as pinned by test)

**Interfaces:**
- Consumes: Task 1 canvas ops, Task 4 layout emission, Task 3 `CanvasTextMetrics`/`measure_canvas_text`, existing `FontRegistry`/`shape_text_with_metrics`, Skia CPU surface pipeline and partial damage raster.
- Produces:
  - Renderer handles all canvas ops: state save/restore, set-transform matrix, path fill/stroke with `FillRule`, caps/joins/miter/dash via Skia path and dash effect, `CanvasClipPath` intersect, `CanvasClearRect` clearing to transparent within clip/transform, linear/radial gradients as clamp-tiled shaders with stop colors/alpha, text fill/stroke with `textAlign`/`textBaseline`/letter-spacing.
  - Text alignment/baseline uses Task 3 `measure_canvas_text` metrics (no separate metric source): baseline mapping alphabetic 0, top +ascent, middle `(ascent + descent) / 2 - descent` (or equivalent anchored to cosmic-text layout line origin, pinned by golden), bottom -descent; ideographic maps to bottom, hanging maps to top (documented subset mapping); `start` aligns left and `end` aligns right (LTR subset).
  - Skia renderer uses `canvas.save/restore`, matrix set, `Path::from` verbs, `Paint` shader/stroke/dash; verify exact skia-safe 0.159.0 method signatures from vendored sources before coding (no memory guessing).

- [ ] **Step 1: Write failing render tests** in `canvas_render.rs`: (a) path fill differences: nonzero vs evenodd donut yields center pixel inside/outside; (b) rounded/bezier/arc fill and cap/join/dash stroke produce expected non-background pixels at sampled coordinates; (c) linear/radial gradient endpoint/midpoint colors plus stop alpha/radius within pinned tolerance; (d) transform rotate/scale, nested save/restore, clip restore and path clip enforce expected pixels; (e) `clearRect` leaves alpha=0 pixel; (f) text align left/center/right and baselines match exact expected anchor boxes/pixel geometry derived from `measure_canvas_text` ascent/descent/width, not merely asymmetric smoke assertions; (g) deterministic double raster equals; (h) partial damage raster equals full frame on a canvas fixture; legacy renderer goldens remain unchanged.
- [ ] **Step 2: Run and watch fail** — `pixi run cargo test -p omnilet-hmi-render --test canvas_render`; Expected: FAIL (canvas ops unimplemented/renderer rejects).
- [ ] **Step 3: Implement renderer using Task 3 metrics helpers**; generated deterministic golden PNGs via the test's own raster output (write only when `RECORD_GOLDEN` policy applies, otherwise pin hashes in test like existing goldens).
- [ ] **Step 4: Run and watch pass** — same command; Expected: PASS. Run `pixi run cargo test -p omnilet-hmi-render` to confirm legacy goldens unchanged.
- [ ] **Step 5: Commit** — `git commit -m "feat(hmi-render): rasterize canvas 2d ops on cpu skia"`.

### Task 6: Minimal `requestAnimationFrame` host loop and session ticks

**Files:**
- Modify: `crates/omnilet-hmi-host/src/runtime_canvas.js`, `crates/omnilet-hmi-host/src/runtime.rs`, `crates/omnilet-hmi-host/src/session.rs`
- Modify: `crates/omnilet-gallery/src/main.rs` and `crates/omnilet-hmi-host/src/window.rs` (winit event-loop timer)
- Create: `crates/omnilet-hmi-host/tests/canvas_animation.rs`

**Interfaces:**
- Consumes: Task 3 facade globals and ready context; Task 4/5 frame/raster/damage pipeline.
- Produces:
  - Facade globals `globalThis.requestAnimationFrame(cb) -> id` (integer monotonically increasing), `globalThis.cancelAnimationFrame(id)`, `globalThis.__omniletAnimationTick(timestamp_ms: f64) -> boolean` (runs scheduled callbacks with timestamp, returns true if any callback ran, reschedules callbacks that call rAF during execution), `globalThis.__omniletHasAnimation() -> boolean`.
  - `DynamicRuntime` methods `has_pending_animation(&self) -> Result<bool, DynamicError>` and `animation_tick(&mut self, timestamp_ms: u64) -> Result<bool, DynamicError>`.
  - `DynamicSession` methods `wants_animation_frame(&self) -> Result<bool, DynamicError>` and `animation_tick(&mut self, timestamp_ms: u64) -> Result<Option<AnimationFrame>, DynamicError>`, with `pub struct AnimationFrame { pub damage_rects: Vec<DamageRect>, pub full_redraw: bool, pub work_ms: f32, pub raster_ms: f32 }`; when no callbacks are pending it returns `Ok(None)` without invoking JS/layout/raster; when callbacks run it rebuilds state/tree/frame (even if only ctx commands changed), rasterizes via full/damage path, updates `frame`/`tree`/`pixel_frame`/`damage`, and returns damage with measured total work and raster time for HUD metrics; no channel patch is pushed for canvas-only animation frames (state-changing callbacks still go through the normal patch/channel path and may also re-render canvas).
  - Gallery/window event loop schedules `ControlFlow::WaitUntil(now + 16ms)` only while `wants_animation_frame()` is true; ticks call `animation_tick(timestamp_ms)` and redraw when damage is returned; stops timer when false; a pure scheduling helper `animation_wait_duration(pending: bool) -> Option<Duration>` (16 ms when pending, None otherwise) is unit-tested with a fake clock.

- [ ] **Step 1: Write failing tests** in `canvas_animation.rs`: inline page registers rAF callback that modifies canvas transform/command each tick; `wants_animation_frame` true; fixed timestamps produce deterministic changed frames with canvas damage; `work_ms`/`raster_ms` finite and non-negative; tick with no callbacks returns None and does not alter pixels/damage; `cancelAnimationFrame` stops scheduling and helper returns None; callback that only mutates state still emits patch/pixels correctly; tick without state changes still picks up ctx redraw; callback scheduling another rAF during the same tick is honored.
- [ ] **Step 2: Run and watch fail** — `pixi run cargo test -p omnilet-hmi-host --test canvas_animation`; Expected: FAIL (rAF undefined / missing methods).
- [ ] **Step 3: Implement facade rAF, runtime/session methods, and host timer wiring.** Ensure existing `session.rs` commit paths can be reused without breaking sequence tests.
- [ ] **Step 4: Run and watch pass** — same command plus `pixi run cargo test -p omnilet-gallery --test window_smoke_contract`; Expected: PASS.
- [ ] **Step 5: Commit** — `git commit -m "feat(hmi-host): drive canvas animation frames on demand"`.

### Task 7: Canvas pointer events (enter/leave/down/move/up) and interaction page support

**Files:**
- Modify: `compiler/src/codegen/hmi-dynamic.ts`, `compiler/src/codegen/hmi.ts`
- Modify: `compiler/runtime/web/dom-adapter.ts`
- Modify: `crates/omnilet-hmi-host/src/host_input.rs`, `session.rs`, `runtime_facade.js`, `winit_input.rs`
- Create: `compiler/src/canvas-pointer.test.ts`, `crates/omnilet-hmi-host/tests/canvas_pointer.rs`

**Interfaces:**
- Consumes: Task 2 canvas template/handoff, Task 3 canvas context, existing `PendingCall`/grouped dispatch and `invoke_with_event` JSON event path.
- Produces:
  - Template directives on `canvas` nodes only: `@pointerenter/@pointerleave/@pointerdown/@pointermove/@pointerup` and `bindpointerenter/...` bare page method names (other nodes keep rejecting them).
  - Event JSON payload `{ "x": f64, "y": f64, "dx": f64, "dy": f64 }` in canvas-local logical pixels; `dx/dy` delta from previous pointer event routed to that canvas (start 0 on enter/down).
  - `HostInputEvent` gains `PointerDown { x, y }`, `PointerMove { x, y }`, `PointerUp { x, y }`; `HostInputAdapter` routes them; existing `PointerTap`/`PointerDrag`/input editing behavior unchanged.
  - `DynamicSession` methods `pointer_down(x,y)`, `pointer_move(x,y)`, `pointer_up(x,y) -> Result<InputOutcome, DynamicError>`: hit-test canvases; enter fires on entering a bound canvas, leave on leaving (when not pressed); implicit capture routes move/up to pressed canvas until release; handlers dispatch through `invoke_with_event`; state/canvas changes produce normal damage; no-op when no bound canvas under pointer.
  - Web `dom-adapter.ts` registers `pointerenter/pointerleave/pointerdown/pointermove/pointerup` on `<canvas>`; computes canvas-local x/y/dx/dy; calls `setPointerCapture` on pointerdown for drag; dispatches bound page methods with the same payload.

- [ ] **Step 1: Write failing compiler/host tests** in `canvas-pointer.test.ts` and `canvas_pointer.rs`: compiler accepts all five directives on canvas, rejects on `view`, rejects duplicate/non-bare handlers; HMI session pointer move enters/leaves canvas once, no leave while captured, down/move/up payload coordinates and deltas, implicit capture outside canvas, existing `@tap` button still fires after pointer changes, unbound canvas/no-canvas move is a no-op; touch down/move/up mapping test; Web fake DOM listener test dispatches same payload and calls `setPointerCapture`; host adapter event conversion test.
- [ ] **Step 2: Run and watch fail** — `pixi run pnpm --dir compiler test -- src/canvas-pointer.test.ts` and `pixi run cargo test -p omnilet-hmi-host --test canvas_pointer`; Expected: FAIL.
- [ ] **Step 3: Implement compiler validation/Web listeners and host/session pointer routing.** Wire winit cursor/mouse events to PointerDown/Move/Up without breaking existing tap/drag synthesis; map touch move/up to the same events.
- [ ] **Step 4: Run and watch pass** — commands above plus `pixi run cargo test -p omnilet-hmi-host --test dynamic_events --test host_input --test input_session`; Expected: PASS (legacy routing unchanged).
- [ ] **Step 5: Commit** — `git commit -m "feat(hmi): add canvas pointer events on web and native"`.

### Task 8: Gallery Canvas group pages, stress/pointer demos, pins and parity updates

**Files:**
- Modify: `examples/hmi-gallery/pages/index/index.html`, `index.ts`, `index.css`
- Create: `crates/omnilet-gallery/tests/canvas_gallery.rs`, `scripts/test_gallery_parity_canvas.py`
- Modify: `crates/omnilet-gallery/tests/gallery_page.rs`, `shell_layout.rs`, `interactive_states.rs`, `section_render.rs`
- Modify: `scripts/gallery_parity.py`, `scripts/testlab/mobile_gallery_web_regression.py` (navigation steps if applicable)
- Modify: `compiler/tests/gallery-project.test.ts`, `compiler/tests/browser/gallery.spec.ts`

**Interfaces:**
- Consumes: Tasks 2-7 (template canvas, facade/renderer, gradients, paths, transforms/clip, text align/measure, rAF, pointer events).
- Produces:
  - Two nav groups in `examples/hmi-gallery`: Functional (existing 7 pages unchanged in markers/behavior) and Canvas (8 pages: `hello`, `colors`, `paths`, `transform`, `font`, `align`, `stress`, `pointer`); default group Functional/default section `layout`; responsive CSS keeps both groups usable at 1024x712 and existing mobile breakpoints; shell/nav tests updated for group switching.
  - Page content: `hello` (gradient circle + HELLO CANVAS text), `colors` (solid/alpha, linear/radial gradient fills and strokes), `paths` (arcs/ellipses/roundRect/bezier, caps/joins/line widths/dash), `transform` (static transforms/clips + Animate toggle using rAF; paused initial frame for deterministic pins), `font` (regular/bold sizes, fill/stroke text, letter spacing), `align` (left/center/right, baseline variants, manual wrap via measureText), `stress` (ruler/circles/lines/bars/icons/flower with shape toggles, count control, animate toggle, HUD/settings strip with deterministic idle placeholder `HUD idle` while animation is off; live metrics wiring lands in Task 9), `pointer` (hover/press/drag boxes driven by pointer events).
  - `scripts/gallery_parity.py`: add group-aware canvas section selection, keep existing 7 sections/10 states at threshold `97.30%`, compare Canvas section markers semantically and pixels with `canvas_pixel_min = 95.0%`; `canvas_gallery.rs` asserts each page marker, deterministic initial frame hashes, explicit animation tick changes transform page frame, stress page idle HUD placeholder, pointer page reacts to pointer events; `section_render.rs` pins refreshed for Linux (and macOS pins refreshed only when verified on macOS host; record unverified if unavailable).

- [ ] **Step 1: Write failing gallery page tests** in `gallery_page.rs`/`canvas_gallery.rs` for 15 total sections, two groups, unique markers, canvas page deterministic hashes, animation paused default, stress idle HUD placeholder, pointer hover state change; update shell layout expectations; add `scripts/test_gallery_parity_canvas.py` asserting canvas section list, 95.0 threshold and a planted-red pixel sample failing below threshold (proves gate bites).
- [ ] **Step 2: Run and watch fail** — `pixi run cargo test -p omnilet-gallery --test gallery_page --test canvas_gallery` and `pixi run python3 scripts/test_gallery_parity_canvas.py`; Expected: FAIL (sections missing / parity script lacks canvas config).
- [ ] **Step 3: Implement gallery pages/nav/CSS, parity script updates, and browser spec checks.** Update `compiler/tests/gallery-project.test.ts` for zero-diagnostic deterministic dual-target builds with Canvas markup; update `compiler/tests/browser/gallery.spec.ts` to open canvas pages in real Chromium and assert rendered pixels/markers; refresh `section_render` pins intentionally; keep existing section markers and thresholds unchanged; record new hashes in test code.
- [ ] **Step 4: Run and watch pass** — `pixi run cargo test -p omnilet-gallery`, `pixi run pnpm --dir compiler test -- tests/gallery-project.test.ts`, `pixi run test-ui-web`, and `pixi run gate-gallery-parity` on a browser-capable host; Expected: PASS. Mobile script update is verified only if an emulator is available; otherwise record unverified.
- [ ] **Step 5: Commit** — `git commit -m "feat(gallery): add canvas pages and stress pointer demos"`.

### Task 9: Performance metrics bridge and HUD display across settings/modes/backends

**Files:**
- Create: `crates/omnilet-hmi-host/src/perf.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`, `runtime.rs`, `session.rs`, `runtime_facade.js`, `runtime_canvas.js`
- Modify: `compiler/runtime/web/facade.ts`, `compiler/runtime/web/dom-adapter.ts`, `compiler/runtime/web/canvas-compat.ts`
- Modify: `examples/hmi-gallery/pages/index/index.html`, `index.ts`, `index.css`
- Modify: `crates/omnilet-gallery/src/main.rs`, `shell.rs`, `mode_router.rs`, `web_view.rs`, `web_wkwebview.rs`
- Create: `crates/omnilet-hmi-host/tests/perf_metrics.rs`, `compiler/runtime/web/perf.test.ts`
- Modify: `crates/omnilet-gallery/tests/canvas_gallery.rs`, `scripts/gallery_parity.py` (HUD idle marker/shape), `compiler/tests/browser/gallery.spec.ts` (HUD web assertions)

**Interfaces:**
- Consumes: Task 2 Web canvas/facade handoff, Task 3/6 HMI facade/rAF, Task 6 `AnimationFrame { work_ms, raster_ms }`, Task 8 stress page settings and idle HUD placeholder, existing gallery mode/backend identity (`native` HMI, CEF OSR, WKWebView, browser).
- Produces:
  - Page-facing `getPerfMetrics(): PerfMetrics` exported from both HMI facade (`require('omnilet-hmi-runtime.js')`) and Web runtime facade (`omnilet` import / runtime bundle). `PerfMetrics` JSON shape exactly: `{ mode: "native"|"web", backend: "hmi-cpu-skia"|"cef-osr"|"wkwebview"|"browser", width: number, height: number, dpr: number, active: boolean, frames: number, fps: number|null, frameMsP50: number|null, frameMsP95: number|null, workMsP50: number|null, workMsP95: number|null, renderMsP50: number|null, renderMsP95: number|null, rasterMsP50: number|null, rasterMsP95: number|null }`.
  - Rust `omnilet_hmi_host::perf` rolling monitor: window of 120 samples, FPS from samples in trailing 1000 ms, nearest-rank p50/p95 (deterministic rounding to 2 decimals), `record(sample: PerfSample) -> ()`, `snapshot() -> PerfMetrics`; native gallery host records `frame_ms` from consecutive animation tick timestamps, `work_ms` from `AnimationFrame.work_ms`, `render_ms` = total session tick time excluding raster where available or `work_ms`, `raster_ms` from `AnimationFrame.raster_ms`; excludes HUD update work from stress metrics; resets window on mode/page/settings change or when animation stops (`active=false`, metrics null).
  - HMI runtime injection: `DynamicRuntime::set_perf_metrics(&self, json: &str) -> Result<(), DynamicError>` and `DynamicSession::set_perf_metrics(&mut self, json: &str) -> Result<(), DynamicError>` store JSON on `globalThis.__omniletPerfMetrics`; facade `getPerfMetrics()` returns parsed object or default `{ mode:"native", backend:"hmi-cpu-skia", ..., active:false, null metrics }` when unset. Native gallery host sets backend `hmi-cpu-skia` (mode `native`) and injects snapshot before each animation frame render.
  - Web runtime: `compiler/runtime/web/dom-adapter.ts` wraps page `requestAnimationFrame` timing to record `frame_ms` intervals and callback `work_ms` via `performance.now()`, reads `window.__omniletHostInfo` injected by gallery hosts (`cef-osr`/`wkwebview`) defaulting to `{ mode:"web", backend:"browser" }`, updates width/height/dpr from canvas each frame, exposes `getPerfMetrics()`; `renderMs`/`rasterMs` are `null` on Web (HUD prints `n/a`) because browser paint timing is unobservable. Metrics collection starts only while animation callbacks run and resets on mode/page/settings change or when animation stops.
  - Stress page HUD: settings strip with shape family toggles (ruler/circles/lines/bars/icons/flower), test count control, Animate toggle, HUD on/off toggle; during animation, HUD refreshes at most every 250 ms (only while HUD is enabled) and displays `FPS`, `frame p50/p95 ms`, `work p50/p95 ms`, `render p50/p95 ms` or `n/a`, `raster p50/p95 ms` or `n/a`, `mode/backend`, `width x height @ dpr`; when animation is off or HUD disabled, displays deterministic `HUD idle`/`HUD off` and schedules no rAF callbacks. HUD text/layout must not cause full-page redraw on every frame (fixed-row HUD line; only the HUD text region damages).
  - Gallery host labels: native gallery passes `mode:"native", backend:"hmi-cpu-skia"`; Web CEF OSR view injects `window.__omniletHostInfo = {mode:"web", backend:"cef-osr"}` in `web_view.rs`; WKWebView injects `{mode:"web", backend:"wkwebview"}` in `web_wkwebview.rs`; plain browser defaults to `browser`. Existing gallery Native/Web switching resets metrics and updates label.

- [ ] **Step 1: Write failing metrics tests** in `perf_metrics.rs` (Rust) and `compiler/runtime/web/perf.test.ts`: same synthetic frame samples (e.g., intervals `[16.0, 16.0, 20.0, 40.0]`) produce pinned fps/p50/p95 values on both implementations; nearest-rank p50/p95 on larger sample set; empty/idle snapshot has null metrics and `active:false`; reset clears samples; native session injection round-trips `PerfMetrics` through facade `getPerfMetrics`; Web adapter fake rAF/timestamps produces same values and exposes backend from `__omniletHostInfo`.
- [ ] **Step 2: Run and watch fail** — `pixi run cargo test -p omnilet-hmi-host --test perf_metrics` and `pixi run pnpm --dir compiler test -- runtime/web/perf.test.ts`; Expected: FAIL (missing module/exports).
- [ ] **Step 3: Implement `perf.rs`, facade injections, Web tracker, gallery mode/backend labeling and stress HUD UI.** Keep HUD formatting in shared page code (`index.ts`) so Native/Web use the same text template; throttle HUD state updates to 250 ms; ensure `HUD idle` deterministic initial frame and `HUD off` when toggled without starting rAF.
- [ ] **Step 4: Write/update HUD gallery tests** in `canvas_gallery.rs`: stress page initial HUD text is exactly `HUD idle`; injecting fixed `PerfMetrics` JSON through session updates HUD text predictably for native backend; exact shared formatting vectors for native full metrics and web `n/a` render/raster fields; HUD updates at most every 250 ms (ticks before threshold do not change HUD text), no HUD text change before first update; toggling HUD off shows `HUD off` and schedules no rAF; toggling animation stops/starts rAF pending state; HUD text change damages only HUD row (no full-frame redraw); backend label table covers native/cef-osr/wkwebview/browser; Web browser HUD assertions in `gallery.spec.ts` check label for current Web engine and `n/a` fields. Run `pixi run cargo test -p omnilet-hmi-host --test perf_metrics --test canvas_animation`, `pixi run pnpm --dir compiler test`, `pixi run cargo test -p omnilet-gallery --test canvas_gallery`, `pixi run test-ui-web`, and `pixi run gate-gallery-parity` on a browser-capable host. Expected: PASS; record unverified if browser/mobile host unavailable.
- [ ] **Step 5: Commit** — `git commit -m "feat(gallery): add perf hud for canvas stress modes and backends"`.

### Task 10: Record-only Canvas stress baseline, docs, final gates and closeout

**Files:**
- Create: `crates/omnilet-hmi-host/examples/canvas_bench.rs`, `crates/omnilet-hmi-host/tests/canvas_bench_contract.rs`
- Create: `docs/plans/hmi-canvas/evidence/canvas-stress-baseline.json`, `canvas-stress-baseline.md`, `final.log`
- Create: `docs/modules/hmi-canvas.md`; modify `docs/modules/README.md`, `docs/modules/hmi-renderer.md`, `docs/modules/hmi-compiler-target.md`, `.agents/memorys/status.md`
- Modify: `docs/plans/README.md` (state/row; archive move at closeout)

**Interfaces:**
- Consumes: Task 5 renderer, Task 1 DisplayList v6, Task 8 gallery pages, Task 9 HUD/perf metrics snapshot; existing `scene_bench` evidence style.
- Produces:
  - `canvas_bench` release example generating DisplayList v6 fixtures for ruler/circles/lines/bars/icons/flower shapes at fixed sizes/counts (e.g., 100 and 1000 shapes), timing layout/encode/rasterFull/rasterDamage p50/p95 on CPU, writing JSON with schema/profile/scope `canvas-cpu-backend` and no pass/fail thresholds; markdown summary records host/commit and explicitly states record-only, warm-cache, no GPU claim, no FPS gate.
  - Module doc `hmi-canvas.md`: supported Canvas subset API list, Web/Native mapping, measurement formula/limits, rAF/pointer semantics, HUD metrics/backends and honest limits, v6 DisplayList ops summary, deferred items including full WHATWG spec; update renderer/compiler docs and module index.
  - Closeout evidence `final.log` with command outputs: `pixi run test-unit`, `pixi run cargo test -p omnilet-displaylist -p omnilet-hmi-render -p omnilet-hmi-host -p omnilet-gallery`, `pixi run pnpm --dir compiler test`, `pixi run test-ui-web`, `pixi run cargo clippy --workspace --all-targets -- -D warnings`, `pixi run ci-all`, `pixi run gate-gallery-parity`, `pixi run python3 scripts/test_gallery_parity_canvas.py`, `pixi run language-gate`, `pixi run gate-memory-budget`, `pixi run accept-mvp`, plus explicit unverified lines for environment-blocked checks. Then update plan header Status/state, move directory to `docs/plans/_archive/hmi-canvas/` with `git mv`, update README row and status; commit with memory trailer.

- [ ] **Step 1: Write failing benchmark smoke test/example expectation** — test in `crates/omnilet-hmi-host/tests/canvas_bench_contract.rs` that `canvas_bench` fixture names/fields exist and JSON has required keys; run `pixi run cargo test -p omnilet-hmi-host --test canvas_bench_contract`; Expected: FAIL before example exists.
- [ ] **Step 2: Implement `canvas_bench` and evidence.** Run release benchmark, validate JSON shape via test, save evidence JSON + markdown summary under `docs/plans/hmi-canvas/evidence/`.
- [ ] **Step 3: Write docs and memory updates.** Add `docs/modules/hmi-canvas.md`, update related module docs/index and status.md; run `pixi run agent-sync`; verify `pixi run gate-memory-budget` stays within limits.
- [ ] **Step 4: Run full gates and save `final.log`.** Run the verification list in Produces; expected all green (existing known unverified items such as T4 real-device, `.github/workflows/ci.yml` runner, macOS/Windows runners recorded explicitly if not run). Self-review checklist: every adjudication maps to a task or deferred item; every task has a RED-first test; Produces names consumed; all `pixi run` commands exist in `pixi.toml`; tests verify review focus.
- [ ] **Step 5: Closeout commit and archive.** `git mv docs/plans/hmi-canvas docs/plans/_archive/hmi-canvas`, update README row to delivered with evidence pointers, sync status/agent-sync, commit `docs(hmi): deliver canvas 2d subset and gallery`.
