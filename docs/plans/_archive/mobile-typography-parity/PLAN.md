# Mobile typography parity + iOS Web double-tap zoom fix Implementation Plan

> Status: ✅ delivered — 2026-12-30 (executed inline; all gates green)
> Goal: implement D60 (shared H5 font asset publish + explicit `line-height`/`letter-spacing`/`font-weight` parity) and fix iOS WKWebView double-tap zoom on controls (Adjudication 1 ruled A).
> Attachments: none — PLAN.md only
> Rulings: D59 (shared font / line-height baseline), D60 card 1 A (H5 publish artifacts auto-emit shared `omnilet-fonts/`), D60 card 2 B (all three typography props in one batch, real weight faces), D61 (Adjudication 1 A: shared base CSS `touch-action: manipulation` on root/controls), D62 (Adjudication 2 A: bundle Regular 400 + Bold 700 only; reject 500/other weights)
> Execution gate: opened 2026-12-30 by user ("confirm execution"); delivered same day.

## Global Constraints

- English-only tracked docs/source (C4/D27); one `PLAN.md` per round (D28).
- File cap 800 lines; functions under 50 lines; explicit error handling; no `unwrap()` in production paths.
- Gates: `pnpm --dir compiler test`, `pnpm --dir compiler exec tsc --noEmit`, `cargo test -p omnilet-displaylist -p omnilet-hmi-render -p omnilet-hmi-host -p omnilet-gallery -p omnilet-cef`, `cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings`, `python3 scripts/gallery_parity.py`, Android `mobile_gallery_web_regression.py`, iOS `OmniLetGalleryUITests`.
- Shared font source of truth: `crates/omnilet-hmi-render/assets/fonts/NotoSansCJKsc-Regular.otf`; Web and HMI must use the same bytes; no synthetic bold (`font-synthesis: none`).
- Runtime virtual font requests never increment package `served` counters; package manifest/signature hashes cover only package artifacts (H5 shared asset stays outside package manifest by D60 card 1 A).
- Golden HTML/manifest/signature updates only via `RECORD_GOLDEN=1` then full compiler test rerun; macOS `section_render` pins may be refreshed locally, Linux pins need a Linux host.
- Default-path invariance: when page CSS declares none of `line-height` / `letter-spacing` / `font-weight`, emitted style and DisplayList bytes stay on the existing lowest version (v3/v4), and desktop `section_render` pins must not change. Any pin change needs an explicit note in the task.
- No hand-editing generated files; edit sources then `pixi run agent-sync` where applicable.
- Bundled font files require provenance (official Noto CJK release), recorded sha256, and OFL license coverage (`LICENSE-NotoSansCJK.txt`).

## Review Focus

1. Double-tapping a Web button must not change page zoom or clip content, and must still invoke the button (the user screenshot showed count incremented and page zoomed); double-tapping an input must not zoom while still focusing/typing; pinch-to-zoom remains allowed under the recommended fix. Pinned by `testGalleryWebDoubleTapDoesNotZoom`.
2. Explicit `line-height` must align the first baseline and line box with Web at 1.0/1.2/1.5; `letter-spacing` must match glyph advances and total width at 0/1/2px; `font-weight: 700` must use a real Bold face, not synthesized glyphs. Pinned by extended `gallery_parity.py` states and HMI layout/render tests.
3. Unsupported CSS values (unknown length, out-of-range weight, fractional px letter-spacing if restricted) must fail closed with compiler diagnostics rather than silently falling back. Pinned by `hmi-dynamic.test.ts` negative diagnostics.
4. H5 publish output must contain `omnilet-fonts/NotoSansCJKsc-Regular.otf` at the publish root while `manifest.json` lists only package artifacts; removing the font produces a named `FONT_ASSET_MISSING` error from the H5 staging script. Pinned by `scripts/test_h5_font_stage.py` or compiler CLI test.

---

## iOS Web double-tap zoom bug analysis (2026-12-30)

**Observed**: In iOS Simulator Web mode, double-tapping a control (State `Reactive +1`, inputs, etc.) zooms the WKWebView page: the screenshot shows the State card enlarged and horizontally clipped, with `Reactive count: 2` (the double tap also fired the button twice). Native mode and Android Web are unaffected.

**Root cause**:
- `mobile/ios/OmniLetDemo/PackageSchemeHandler.swift` injects `width=device-width, initial-scale=1, viewport-fit=cover`; it does not restrict zoom, and WebKit treats a double tap on an element with default `touch-action: auto` as a double-tap-to-zoom gesture (WebKit blog 5610, MDN `touch-action`).
- Earlier D59/PIT-49 fixes only kept focused input `font-size >= 16px` to stop focus auto-zoom; they do not affect double-tap gesture zoom.
- Android `ContainerView.java` already calls `settings.setSupportZoom(false)`, `setBuiltInZoomControls(false)`, `setDisplayZoomControls(false)`; iOS WKWebView has no equivalent shell setting enabled, so the platforms diverge.
- WebKit behavior on iOS 10+: `touch-action: manipulation` on an element lets pan/pinch work but removes double-tap zoom for touches beginning on it (WebKit blog 5610; MDN says manipulation disables double-tap-to-zoom). Viewport `user-scalable=no`/`maximum-scale=1` is respected by WKWebView by default (`ignoresViewportScaleLimits = false`) but Safari ignores it; disabling zoom also removes pinch zoom (WebKit blog 7367).

### Adjudication 1: iOS Web double-tap zoom fix approach (ruled A, 2026-12-30, user-adjudicated one by one)

**Details**: This decides where and how the shared runtime suppresses double-tap zoom on iOS Web. The boundary is the iOS/Web touch gesture policy; it must keep the page usable (typing, tapping, scrolling) and must not regress the D59 shared style/font baseline.

**Options with Pros/Cons**:

**A. Shared CSS app-root `touch-action: manipulation` (recommended)**
- Pros: One shared CSS rule (`html, body, .omnilet-root, button, input, [role="button"]` or root-level `touch-action: manipulation`) disables double-tap zoom across the whole embedded app, including future controls; pinch-to-zoom remains available for accessibility; standard WebKit/MDN-supported; no viewport/accessibility tradeoff; applies to all Web targets, not only the iOS shell.
- Cons: Whole-page double-tap zoom is gone (intended for app-like runtime); must verify the rule is honored on root/descendant controls in iOS 18 WKWebView and does not block click dispatch; changes shared base CSS -> golden HTML refreshed.

**B. Shared CSS controls-only `touch-action: manipulation`**
- Pros: Minimal, targeted at buttons/inputs/links; preserves double-tap zoom on plain text/blank areas; same accessibility and cross-platform benefit as A.
- Cons: A double tap on a non-interactive label/blank area still zooms the page; future interactive elements must remember the rule or use a selector list; less app-like for the embedded gallery.

**C. Viewport meta `maximum-scale=1, user-scalable=no`**
- Pros: One line in `injectViewportMeta` and injected meta; WKWebView respects it by default, blocking both double-tap and pinch zoom; matches older mobile-app convention.
- Cons: Kills pinch zoom entirely (accessibility regression); Safari/iOS browser ignores `user-scalable=no` since iOS 10 so it is not a cross-browser guarantee; relies on `ignoresViewportScaleLimits` default remaining false; not recommended.

**Sources**:
- WebKit, "More Responsive Tapping on iOS" (2015): `touch-action: manipulation` removes double-tap zoom on the element while keeping pan/pinch — https://webkit.org/blog/5610/more-responsive-tapping-on-ios/ (2026-12-30 opened).
- MDN `touch-action`: `manipulation` enables panning and pinch zoom, disables double-tap to zoom — https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/touch-action (2026-12-30 opened).
- WebKit, "New Interaction Behaviors in iOS 10": `user-scalable`/`minimum-scale`/`maximum-scale` ignored by Safari; WKWebView `ignoresViewportScaleLimits` defaults false and respects content blocking — https://webkit.org/blog/7367/new-interaction-behaviors-in-ios-10 (2026-12-30 opened).
- Repo anchors: `compiler/src/codegen/html.ts:36` (shared base CSS), `mobile/ios/OmniLetDemo/PackageSchemeHandler.swift` (`injectViewportMeta`), `mobile/android/app/src/main/java/dev/omnilet/demo/ContainerView.java` (`setSupportZoom(false)` lines ~96-99).

**Impact**:
- A: add `touch-action: manipulation` to shared base CSS (and iOS legacy injected CSS if non-gallery pages must match); refresh golden HTML/manifests; add iOS XCUITest double-tap regression with screenshot evidence; no native iOS gesture code.
- B: smaller selector list in shared CSS; same golden/test work; plain content double-tap remains zoomable.
- C: edit viewport meta in PackageSchemeHandler + existing JS/DOM injection fallbacks; disables pinch zoom; add accessibility note; no shared CSS change (still need input test for focus zoom).

**Recommendation**: **A**. It fixes the reported control zoom and future controls with one shared, standard rule while keeping pinch zoom available; verify on iOS 18 WKWebView that root-level `touch-action: manipulation` suppresses double-tap zoom.

**Ruling**: A — add shared CSS `touch-action: manipulation` on the page root and interactive controls; keeps pinch zoom. Recorded in `.agents/memorys/decisions.md` D61; Task 6 below is finalized for option A.

---

## Tasks

### Task 1: H5 publish wrapper emits shared font asset automatically

**Files:**
- Create: `scripts/package_h5.sh`
- Create: `scripts/test_package_h5_font.py`
- Modify: `docs/contracts/dsl-spec.md` (H5 publish directory layout note: `omnilet-fonts/` sibling directory, not a manifest entry)
- Modify: `pixi.toml` (add `package-h5 = "bash scripts/package_h5.sh"`)

**Interfaces:**
- Consumes: `crates/omnilet-hmi-render/assets/fonts/NotoSansCJKsc-Regular.otf` (and Bold once Task 4 is ruled/applied); `compiler/src/cli.ts --target web`.
- Produces: `scripts/package_h5.sh <project-dir> <out-dir> [compiler args...]` runs the existing compiler web target into `<out-dir>` and copies every bundled font to `<out-dir>/omnilet-fonts/<filename>`; font bytes are byte-identical to the SDK asset; `manifest.json` `files` list excludes `omnilet-fonts/...`; missing font source exits 1 with `FONT_ASSET_MISSING`; default CLI (`src/cli.ts` raw invocation) behavior is unchanged so existing golden/check scripts stay byte-identical.

- [x] **Step 1: Write failing test** `scripts/test_package_h5_font.py` invoking `scripts/package_h5.sh compiler/tests/fixtures/counter <tmp> --app-id dev.omnilet.counter`: assert exit 0, `omnilet-fonts/NotoSansCJKsc-Regular.otf` matches source bytes, `manifest.json` has no `omnilet-fonts/` entry, and with `OMNILET_FONT_ASSET=/nonexistent` the script exits 1 with `FONT_ASSET_MISSING`.
- [x] **Step 2: Run it** (`python3 scripts/test_package_h5_font.py`) — expected FAIL (missing script).
- [x] **Step 3: Implement** `scripts/package_h5.sh` (POSIX bash: invoke compiler CLI with `--target web`, then `mkdir -p <out>/omnilet-fonts` and byte-copy each bundled font; support `OMNILET_FONT_ASSET` override for the missing-source test only; never write font paths into `manifest.json`), add `package-h5` pixi task and dsl-spec layout note.
- [x] **Step 4: Run it** (`python3 scripts/test_package_h5_font.py`) — expected PASS; verify `scripts/scripts-lint`/ci gate accepts the new script.
- [x] **Step 5: Commit** `feat(h5): package shared omnilet-fonts asset at publish root`.

### Task 2: CSS parser + style fields for `line-height` / `letter-spacing` / `font-weight`

**Files:**
- Modify: `compiler/src/codegen/hmi.ts`, `compiler/src/codegen/hmi-dynamic.ts`, `compiler/src/codegen/hmi-layout.ts`
- Modify: `compiler/src/hmi-dynamic.test.ts`, `compiler/src/hmi-layout.test.ts`

**Interfaces:**
- Consumes: existing `HmiCssDecl` / `ResolvedHmiStyle` / dynamic style JSON.
- Produces:
  - `lineHeight`: accepts unitless decimal `0.5..=3.0` (up to 3 decimals) or decimal `px` `1..=512`; computed px = unitless × font-size or px value; stored as `lineHeightMilli: u32` (`round(px * 1000)`, range `1000..=512000`).
  - `letterSpacing`: accepts decimal `px` `-8..=32` or decimal `em` `-0.5..=2.0`; computed px = em × font-size or px value; stored as `letterSpacingMilli: i32` (`round(px * 1000)`, range `-32000..=32000`).
  - `fontWeight`: accepts `normal` (=400), `bold` (=700), `400`, `700` only; anything else is a diagnostic (reuse style-value diagnostic code 216); emitted as integer `fontWeight`.
  - Style JSON emits fields only when the CSS declaration exists; absent properties emit no new fields.
  - This task does not touch `compiler/src/codegen/html.ts`; the matching `@font-face` declarations and golden refresh belong to Task 4.

- [x] **Step 1: Write failing tests** in `compiler/src/hmi-dynamic.test.ts` / `hmi-layout.test.ts` for valid values (`line-height: 1.5`, `line-height: 24px`, `letter-spacing: 1px`, `letter-spacing: 0.1em`, `letter-spacing: -0.5px`, `font-weight: bold`, `font-weight: 700`) and negative diagnostics (`line-height: 0`, `line-height: 4`, `letter-spacing: 33px`, `font-weight: 600`).
- [x] **Step 2: Run them** (`pnpm --dir compiler exec vitest run src/hmi-dynamic.test.ts src/hmi-layout.test.ts`) — expected FAIL.
- [x] **Step 3: Implement** the fixed-point parsing/normalization/validation and style emission; assert absent fields emit no new JSON keys.
- [x] **Step 4: Run tests + `pnpm --dir compiler exec tsc --noEmit`** — expected PASS.
- [x] **Step 5: Commit** `feat(compiler): parse line-height, letter-spacing and font-weight for HMI`.

### Task 3: DisplayList v5 text op + font shaping metrics

**Files:**
- Modify: `crates/omnilet-displaylist/src/lib.rs`, `crates/omnilet-displaylist/tests/contract.rs`
- Modify: `crates/omnilet-hmi-render/src/dynamic.rs`, `crates/omnilet-hmi-render/src/dynamic_input.rs`, `crates/omnilet-hmi-render/src/font.rs`, `crates/omnilet-hmi-render/src/renderer.rs`
- Modify: `crates/omnilet-hmi-render/tests/dynamic_layout.rs`, `dynamic_input.rs`, `renderer_v3.rs`
- Modify: `compiler/src/codegen/displaylist.ts`, `compiler/src/codegen/hmi-layout.ts`, `compiler/src/codegen/displaylist.test.ts`, `compiler/src/hmi-layout.test.ts`

**Interfaces:**
- Consumes: style JSON fields from Task 2; existing `Op::DrawTextV3` and static codegen `drawTextV3`.
- Produces: DisplayList v5 (tag 12 `DrawTextV4`) carrying `rect`, `color`, `font_size`, `font`, `line_height_milli` (u32), `letter_spacing_milli` (i32), `text`; encoder selects the lowest covering version (a list with only v3/v4 ops emits v3/v4 unchanged); `FontRegistry::shape_text` accepts line-height px / letter-spacing px and renderer positions glyphs/baselines; letter-spacing is included in line width, wrapping and damage/text rects; input text/caret in `dynamic_input.rs` uses the same metrics; old v3/v4 payloads still decode.

- [x] **Step 1: Write failing tests** in `displaylist/tests/contract.rs` (v5 encode/decode roundtrip, v4 rejects tag 12, v3/v4 default encoding unchanged), `dynamic_layout.rs` (explicit line-height/letter-spacing geometry), `renderer_v3.rs` (baseline / advance parity at 1.0/1.2/1.5 and -2/0/+2px), `dynamic_input.rs` (input text placement with explicit metrics), `compiler/src/codegen/displaylist.test.ts` (TS v5 encode mirrors Rust), `hmi-layout.test.ts` (static HMI emits v5 only when fields present).
- [x] **Step 2: Run them** (`cargo test -p omnilet-displaylist -p omnilet-hmi-render` and `pnpm --dir compiler exec vitest run src/codegen/displaylist.test.ts src/hmi-layout.test.ts`) — expected FAIL (missing op/fields).
- [x] **Step 3: Implement** DisplayList v5 op in Rust + TS, dynamic style fields, shape/render changes, versioned encode/decode; keep default output byte-identical when fields absent (no v5 op emitted).
- [x] **Step 4: Run them** — expected PASS; run `cargo test -p omnilet-hmi-host -p omnilet-gallery`.
- [x] **Step 5: Commit** `feat(render): DisplayList v5 text metrics for line-height and letter-spacing`.

### Task 4: Real weight faces + registry mapping (Adjudication 2 = A: Regular 400 + Bold 700)

**Files:**
- Create: `crates/omnilet-hmi-render/assets/fonts/NotoSansCJKsc-Bold.otf` (ruled extra face; Regular 400 already exists); record official Noto CJK release URL, version, sha256 and OFL license coverage in `crates/omnilet-hmi-render/assets/fonts/README.md` or existing license note.
- Modify: `crates/omnilet-hmi-render/src/font.rs`, `crates/omnilet-hmi-render/src/dynamic.rs`
- Modify: host font routes for every bundled face: `crates/omnilet-cef/src/lib.rs`, `crates/omnilet-gallery/src/web_wkwebview.rs`, `mobile/android/app/build.gradle.kts` + `mobile/android/app/src/main/java/dev/omnilet/demo/ContainerView.java`, `mobile/ios/OmniLetDemo/PackageSchemeHandler.swift` + `scripts/build_ios_host.sh`
- Modify: `compiler/src/codegen/html.ts` (declare one `@font-face` per bundled weight with exact `font-weight` descriptor; keep `font-synthesis: none`), refresh golden HTML/manifest/signature
- Modify: `compiler/src/hmi.ts`, `compiler/src/hmi-dynamic.test.ts` (face id mapping and missing-face diagnostic)

**Interfaces:**
- Consumes: `FontRegistry::register` multi-face support; Task 2 `fontWeight` mapping; D60 card 2 B (real weight faces, no synthetic bold).
- Produces: exactly two bundled faces — Regular 400 (`NotoSansCJKsc-Regular.otf`) and Bold 700 (`NotoSansCJKsc-Bold.otf`); registered face ids sharing family `"OmniLet Sans"`; `font-weight: 700/bold` uses Bold face in both Web (`@font-face` weight 700) and HMI; weight 500/others rejected by compiler with diagnostic; every host serves both fonts at `omnilet-fonts/<filename>` without counting a package served hit.

- [x] **Step 1: Write failing test** asserting `font-weight: 700` resolves to the Bold face id and changes shaped advance, `font-weight: 500` is rejected with diagnostic, missing-bold asset emits a named diagnostic in compiler, `@font-face` declares weights 400 and 700, and all host routes serve both files' exact bytes.
- [x] **Step 2: Run targeted compiler/Rust tests** — expected FAIL.
- [x] **Step 3: Implement** pinned weight assets + FontRegistry registration/mapping + host routes for every face + `@font-face` declarations; refresh goldens via `RECORD_GOLDEN=1`.
- [x] **Step 4: Run tests** — compiler 275+, Rust render/host/gallery/cef, iOS/Android font bytes checks.
- [x] **Step 5: Commit** `feat(render): bundle 400/700 OmniLet Sans faces`.

### Task 5: Parity states, pins, and dedicated typography fixture

**Files:**
- Create: dedicated fixture under `compiler/tests/fixtures/typography-parity/` (page + app.json + TS source exercising explicit `line-height`, `letter-spacing`, and ruled `font-weight`; do not change the gallery source/CSS)
- Modify: `scripts/gallery_parity.py` (`DUMP_TREE_JS` emits `line_height_milli`, `letter_spacing_milli`, `font_weight`; `diff_node` compares them exactly; add typography sections/states to `SECTIONS`/`STATES` and mac schema/tests)
- Modify: parity-related tests under `scripts/`/`compiler` that enumerate states; `crates/omnilet-gallery/tests/section_render.rs` stays unchanged (default path invariance; only touch if a real pin change is proven)

**Interfaces:**
- Consumes: Task 2-4 style fields, DisplayList v5 op.
- Produces: typography parity fixture with Web vs Native comparison over line-height 1.0/1.2/1.5, letter-spacing -1/0/1px, and ruled font weights; `GALLERY_PARITY ok`; default gallery states unchanged.

- [x] **Step 1: Add parity fixture + state entries and failing assertions** (dump fields `line_height_milli`, `letter_spacing_milli`, `font_weight`; exact compare; default 7 sections/10 states unchanged).
- [x] **Step 2: Run `python3 scripts/gallery_parity.py`** — watch fails on missing fields/styles.
- [x] **Step 3: Implement fixture/schema extensions**; verify no default gallery/`section_render` pin changes (if any, stop and record why).
- [x] **Step 4: Run full compiler/Rust/parity tests** — expected PASS.
- [x] **Step 5: Commit** `test(parity): typography fixture for line-height, letter-spacing and weights`.

### Task 6: iOS Web double-tap zoom fix (Adjudication 1 = A)

**Files:**
- Modify: `compiler/src/codegen/html.ts` (shared base CSS: add `touch-action: manipulation` for `html, body, button, input, a, [role="button"]`), `mobile/ios/OmniLetDemo/ContainerView.swift` (mirror the rule in legacy injected CSS for non-gallery pages)
- Modify: `mobile/ios/OmniLetDemoUITests/OmniLetE2ETests.swift`
- Create: `docs/plans/mobile-typography-parity/evidence/ios-double-tap-before.png`, `ios-double-tap-after.png`

**Interfaces:**
- Consumes: D61 / Adjudication 1 ruling A (shared CSS root/controls `touch-action: manipulation`); existing gallery Web shell selectors (`button`, `input`, `.omnilet-root`).
- Produces: shared base CSS rule `html, body, button, input, a, [role="button"] { touch-action: manipulation; }`; viewport meta unchanged (no `PackageSchemeHandler.swift` change); double-tap on a Web control keeps the control's screen frame and layout screenshot unchanged while the control action still fires; pinch zoom remains available.

- [x] **Step 1: Write failing test** `testGalleryWebDoubleTapDoesNotZoom`: in iOS Web, record State `Reactive +1` button screen frame and capture screenshot; double-tap the button; assert button frame unchanged within 1pt and layout screenshot unchanged around the section, and assert the action fired (`Reactive count` increased; do not pin the exact double-tap click count); repeat on Input field (keyboard focus works, field frame unchanged); double-tap a non-control label to confirm the root rule covers it; capture before/after screenshots. (Do not rely on `webView.frame`, which does not change under scroll-view zoom; if frame comparison is insufficient, assert a text rect inside the web view.)
- [x] **Step 2: Run test** — expected FAIL (button/screen geometry or screenshot changes under zoom).
- [x] **Step 3: Implement ruling A** — add the shared CSS rule to `compiler/src/codegen/html.ts` and mirror it in `ContainerView.swift` legacy injected CSS; refresh golden HTML/manifests via `RECORD_GOLDEN=1`; verify click dispatch still fires and pinch zoom remains enabled.
- [x] **Step 4: Run test + full `OmniLetGalleryUITests`** — expected PASS; check Android regression unaffected.
- [x] **Step 5: Commit** `fix(ios-web): prevent double-tap zoom on gallery controls`.

### Task 7: Evidence, docs, closeout sync

**Files:**
- Create: `docs/plans/mobile-typography-parity/evidence/` logs/reports (do not overwrite `docs/plans/mobile-native-phase2/evidence/` or archived evidence)
- Modify: `docs/modules/mobile.md`, `.agents/memorys/status.md`, `.agents/memorys/pitfalls.md` (new pitfall: iOS WKWebView double-tap zoom vs touch-action), `docs/plans/README.md`, `docs/plans/mobile-native-phase2/PLAN.md` pointer.

- [x] **Step 1: Record measurements** (iOS Web vs Native diff after bold/line-height; double-tap before/after screenshots; H5 font staging test output) under `docs/plans/mobile-typography-parity/evidence/`.
- [x] **Step 2: Run gates**: compiler full, tsc, Rust affected crates, mac parity, Android regression, iOS gallery UI tests; log results under `docs/plans/mobile-typography-parity/evidence/`.
- [x] **Step 3: Update docs/memory** and plan header status; the execution gate is owned by the user (opened only by explicit user go, never closed as a test step).
- [x] **Step 4: Commit** `docs(mobile): typography parity and iOS double-tap evidence`.

## Self-review

- [x] Spec requirements map: D60 card 1 A -> Task 1; D60 card 2 B -> Tasks 2-5; D61 / Adjudication 1 A -> Task 6; D62 / Adjudication 2 A -> Task 4; docs/evidence -> Task 7.
- [x] Every task has a failing test step before implementation.
- [x] Produces names consumed downstream: `lineHeightMilli`/`letterSpacingMilli`/`fontWeight` (Task 2 -> 3/4/5), `DrawTextV4` (Task 3 -> 5), ruled font face ids (Task 4 -> 5), `touch-action: manipulation` rule (D61 -> Task 6).
- [x] Commands exist in `pixi.toml`/repo scripts (`pnpm`, `cargo`, `python3 scripts/gallery_parity.py`, xcodebuild as used in existing rounds).
- [x] Open items explicitly listed: Linux `section_render` pins need Linux host refresh only if changed; H5 single-package embed flag out of scope; Medium 500 intentionally rejected until a future ruling adds it. No pending adjudication.
