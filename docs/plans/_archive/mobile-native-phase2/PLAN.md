# Mobile Native HMI phase 2

**Status**: ✅ delivered/archived 2026-12-30 — implementation complete 2026-12-29; closeout gates covered by Linux full gate (`ci-all 0 red/24`, `test-unit` cargo 425 passed + 15 ignored, accept-mvp pass; evidence `docs/plans/_archive/linux-full-gate/evidence/linux-full-gate.log`). Follow-up parity/typography/responsive rounds D59-D65 archived separately. Unverified/carried: counter E2E rerun, Android standard V8+hmi build/device validation, T4 real-device sampling; historical mobile evidence logs/screenshots referenced below are not present in git.
**Spike evidence**: `docs/plans/_archive/mobile-native-spike/PLAN.md`
**Goal**: real Native | Web switching on iOS and Android, with responsive HMI layout and parity coverage.

## Adjudication results (2026-12-29, user-adjudicated one by one; all A)

| # | Decision | Ruling |
|---|---|---|
| 1 | Engine mapping | A: platform mapping via `ScriptEngineFactory` injection (Android lite rquickjs / standard V8 / iOS JSC) |
| 2 | Responsive HMI layout | A: same page gets fluid sizing + breakpoints in HMI layout rules |
| 3 | Mobile HMI host + presentation | A: CPU RGBA frame to ImageView/UIImageView + touch mapping; GPU deferred |
| 4 | Native/Web state retention | A: shell owns selected section, both pages stay alive, per-engine data retained, no cross-engine mirroring |
| 5 | Build gating + NDK | A: `hmi` stays opt-in; build script gains `--with-hmi` + host detection; repo NDK pin is already r27 |

No open/deferred cards.

## Decision cards (recommendation first)

### Card 1 — Engine mapping
- **A (recommended)**: platform mapping through the existing `ScriptEngineFactory` contract: Android `lite` = rquickjs, Android `standard` = V8, iOS = JSC. `DynamicRuntime` takes an injected factory instead of hardcoding `RQuickJsFactory`; no new engine port.
- **B**: force rquickjs everywhere, enabling `rquickjs-sys/bindgen` for iOS. More bindgen/NDK maintenance, duplicates the working JSC path.
- **C**: V8 everywhere. Largest binary/toolchain cost on iOS/Android lite; contradicts the existing lite/standard split.
- **Why A**: `omnilet-jsengine` already exposes `ScriptEngineFactory`; `omnilet-jsengine-jsc` builds for `x86_64-apple-ios`; the spike's only iOS failure is the hardcoded rquickjs factory in `omnilet-hmi-host/src/runtime.rs`.
- **Sources**: spike `ios-hmi-host-build.log`; `crates/omnilet-abi/src/lib.rs` engine selection; web search 2026-12-29 `iOS embedded JavaScript engine JavaScriptCore vs QuickJS React Native Hermes native mobile 2026 recommendation`, opened https://rnrescue.dev/blog/hermes-vs-jsc-react-native and https://www.72technologies.com/blog/hermes-vs-jsc-react-native-2026-2 (mainstream practice keeps a platform-native engine where one already exists).

### Card 2 — Responsive HMI layout
- **A (recommended)**: add a mobile HMI layout mode in the HMI compiler/layout rules: fluid sizing (auto/percent/flex) + width/height breakpoints, driven by `ViewportSize`, preserving the same page script and section tap methods. Keep the 1024x712 desktop layout as one breakpoint.
- **B**: only scale the fixed 1024x712 frame (spike behavior). Cheap, but phone text is unreadable and touch targets are tiny.
- **C**: separate mobile HMI package/source. Cleanest pixels, but duplicates gallery source and breaks "same source, two targets".
- **Why A**: existing HMI CSS is fixed px (`1024px x 712px` root); taffy already lays out from `ViewportSize`, so adding breakpoint/fluid rules is the smallest shared change.
- **Sources**: web search 2026-12-29 `responsive UI layout engine Rust taffy media queries breakpoints mobile native vs separate layouts best practice`, opened https://www.parallelhq.com/blog/responsive-design and https://dev.to/flovetstack/5-best-practices-for-responsive-ui-design-5c8 (breakpoints at phone/tablet/desktop, fluid layout, avoid proliferation).

### Card 3 — Mobile HMI host + presentation
- **A (recommended)**: first cut uses CPU RGBA frame → `ImageView`/`UIImageView` with center-inside scaling and touch coordinate mapping; expose shared HMI session functions from a mobile-safe crate/feature; Android behind `hmi` feature, iOS glue gets an `hmi` feature using JSC. Keep C ABI v1 unchanged; HMI host is a separate surface.
- **B**: GPU surface (Vulkan/Metal/wgpu) on mobile now. Better for animation/large screens; adds platform surface plumbing before layout/parity are settled.
- **C**: embed a native engine view per platform (SwiftUI/Compose). Highest polish, most platform code.
- **Why A**: spike measured 8-16 ms debug frame render and proved ImageView display + touch hit; extend to iOS with same frame contract, revisit GPU after responsive layout and parity tests.
- **Sources**: web search 2026-12-29 `Android custom renderer ImageView Bitmap vs SurfaceView native HMI touch input coordinate mapping best practice`, opened https://source.android.com/docs/core/graphics and https://stackoverflow.com/questions/24198359/difference-between-surfaceview-and-imageview (ImageView/View fits first renderer; SurfaceView for continuous heavy drawing later).

### Card 4 — Native/Web state retention
- **A (recommended)**: keep WebView/WKWebView alive; track one `selectedSection` in the shell; on Native entry, create/reuse one HMI session and replay the selected section method; on Web return, click the matching web section button; direct HMI menu touch updates the shell selected pill. Rebuild/relayout the HMI frame on rotation from the current viewport.
- **B**: recreate page/session on every switch. Simpler but loses scroll/input state and causes visible flash.
- **Why A**: matches current Android spike behavior, fixes the observed direct-touch pill drift, and keeps state symmetric across platform shells.

### Card 5 — Build gating + NDK
- **A (recommended)**: keep the Android `hmi` cargo feature opt-in during Phase 2; extend `scripts/build_android_jni.sh` with `--with-hmi` and Linux/macOS host detection using the repo-pinned NDK r27 (`scripts/testlab/provisioning/android_versions.env:5`); default lite/standard builds stay free of skia.
- **B**: make skia/HMI mandatory in default JNI. Makes counter E2E APK/size and NDK pin churn immediately.
- **Why A**: default non-hmi JNI builds without skia (verified 54.61s in the spike with NDK 25; `--with-hmi` links with the repo-pinned r27 linker).

## Visual/input parity follow-up adjudications (2026-12-29, user-adjudicated one by one; all A)

| # | Decision | Ruling |
|---|---|---|
| 1 | Native mobile input approach | A: hidden native input controls (Android EditText / iOS UITextField) + input bridge to existing `DynamicSession` `pointer_tap`/`insert_text`/`handle_key`/IME APIs; system keyboard |
| 2 | Unified style source scope | A: one shared style source for all platforms (desktop + mobile, Web + HMI), not mobile-only; shell keeps only reset/platform chrome; HMI layout capabilities expanded as shared CSS requires |
| 3 | Rounded corners across platforms | A: add radius support to `DynamicStyle`/DisplayList/Skia renderer and put radius rules in shared CSS for all viewports/platforms; update pinned hashes/goldens |
| 4 | Typography/DPI fidelity depth | A: shared CSS restricted to a fixed-box subset HMI can express exactly; explicit heights/no reliance on auto/wrap/line-height; platform fonts retained; density rasterization and full text layout deferred to a trigger-based follow-up |

No open/deferred cards. Implementation landed 2026-12-29:
hidden native inputs + bridge (Android EditText / iOS UITextField), shared
fixed-box responsive gallery CSS used by Web and HMI (shell component CSS
skipped for gallery; legacy fallback kept for other packages), DisplayList v4
rounded rectangles + `DynamicStyle.radius` + shared-CSS mobile rounded rules
(desktop base baseline preserved), and explicit-heights platform-font subset
(no auto/wrap/line-height, no density rasterization). Evidence added below.

## Review follow-up (2026-12-29)

- User ruling A on the only review item needing adjudication: keep a compile-time guard rejecting `standard + hmi` until Task 1 engine factory injection lands; only `lite + hmi` is valid in the meantime.
- Adopted review suggestions (already applied to the spike baseline where code-level): fix `x11_clipboard` desktop gating so hmi-host examples build under default features; make Native/Web switch fail closed to Web with an alert when session creation or first frame fails; recapture direct-touch evidence log; split the gallery UI test into its own `OmniLetGalleryUITests` class; add a `shortcut:` marker for per-frame Bitmap allocation; make the Android regression script poll for launch instead of a fixed sleep; correct Card 5 body to match the adjudicated build gating and repo NDK pin.

## Workstreams / tasks (after ruling)

1. **Engine factory injection** — done: `DynamicRuntime::with_factory` and
   `DynamicSession::load_with_factory`; `omnilet-hmi-host` compile-time engine
   features (`rquickjs`/`jsc`/`v8`, mutually exclusive); Android `standard +
   hmi` maps to V8 and `lite + hmi` to rquickjs; temporary guard removed;
   injected-factory unit test added. Android standard+V8 HMI device build not
   run on this host (no V8 Android prebuilt here).
2. **Mobile host surface** — done: Android JNI create/resize/render/tap/tap
   section/selected section; `scripts/build_android_jni.sh --with-hmi` plus
   macOS/Linux host detection; iOS glue `hmi` feature + C exports;
   `build_ios_host.sh --hmi-package-dir`; Swift `UIImageView` host with
   `hmiResize` on rotation.
3. **Responsive HMI layout** — done: HMI compiler/runtime support for
   percent/fill dimensions, `flex: 1`, width/height media queries, and hidden
   (`display: none`) nodes that remain in the session tree; same CSS rules
   emitted by Web CSS codegen; gallery responsive CSS covers phone portrait,
   phone landscape, and tablet. `percentage + flex fill` layout test added.
4. **Native/Web state retention** — done: one shell-owned `selectedSection`,
   both pages kept alive, Native entry replays section, rotation resizes
   session, direct Native menu touch syncs the shell pill, Web return restores
   the selected section and page input state.
5. **Parity/regression** — done for Android phone TEST, Android Small_Tablet,
   and iOS Simulator: `mobile_gallery_web_regression.py` (pixi task
   `test-mobile-gallery-web`) and `OmniLetGalleryUITests` (Web regression +
   Native switch/state test). Screenshots/logs in `evidence/`. Counter E2E and
   full `ci-all` not rerun in this round.
6. **Performance follow-up** — recorded: Android debug frames 0-16 ms at
   320x482 / 640x214 / 796x476; per-frame Bitmap allocation marked with
   `shortcut:` in `ContainerView`; reuse/recycle or GPU presentation before
   real-device performance acceptance.
7. **Docs/memory** — `docs/modules/mobile.md`, `docs/plans/README.md`,
   `.agents/memorys/status.md`, and `pitfalls.md` updated; plan archived
   2026-12-30 after Linux full-gate closeout.

## Acceptance targets

- Android lite + iOS Simulator: Native renders gallery in phone portrait, phone
  landscape, tablet; 7 sections selectable from shell and direct touch;
  Native | Web toggle preserves selected section and input state across rotations.
- Web regression scripts remain green for both platforms; default non-hmi
  Android build still compiles and counter E2E unchanged.
- `cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings` and the
  dedicated gallery XCUITests stay green.
- Evidence: historical mobile logs/screenshots listed below were not committed
  with the round (the `evidence/` directory is absent from git); closeout Linux
  gate evidence is `docs/plans/_archive/linux-full-gate/evidence/linux-full-gate.log`.

## Verification summary (2026-12-29)

- Compiler: `pnpm --dir compiler test` 32 files / 275 tests passed; `npx tsc --noEmit` passed.
- Rust: `cargo test -p omnilet-hmi-render -p omnilet-hmi-host -p omnilet-gallery` all 67 test binaries green (including pinned `section_render` hashes unchanged and new percent/flex/hidden layout test); `cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings` passed; `cargo check -p omnilet-ios-glue --no-default-features --features jsc,hmi --target x86_64-apple-ios` passed.
- Android phone (`emulator-5554`, 320x640 mdpi) and Small_Tablet (`emulator-5556`, 1920x1200 320dpi): `mobile_gallery_web_regression.py` 14/14 steps pass on both (Input keyboard, rotation, Native toggle, Native section tap, Native rotation, Web return state `abc` preserved); reports at `evidence/android-phone-regression/report.json` and `evidence/android-tablet-regression/report.json`; Native screenshots/logs in `evidence/`.
- iOS Simulator (iPhone 16 Pro iOS 18.0): `OmniLetGalleryUITests` 2/2 tests pass (`testGalleryMobileWebRegression` + `testGalleryNativeSwitchAndStateRetention`); log `evidence/ios-gallery-tests.log`, Native portrait/landscape screenshots `evidence/ios-native-*.png`.
- Not run/unverified: counter E2E rerun, full `pixi run ci-all`, Android standard V8+hmi build/device, T4 real devices.

### Follow-up parity verification (2026-12-29)

- Shared CSS Web/Native layout: Android phone Web vs Native Layout screenshots
  (`evidence/android-phone-web-layout.png` vs `android-phone-native-layout.png`)
  now match in geometry, spacing and rounded corners; Native input screenshot
  `evidence/android-phone-native-input.png` shows keyboard, `Echo: input=abc`,
  `Counts: 3/0/1/0`.
- Android phone TEST and Small_Tablet: `mobile_gallery_web_regression.py`
  17/17 steps pass (added Native keyboard show, Native text update, Native
  keyboard dismiss), reports updated under `evidence/android-{phone,tablet}-regression/`.
- iOS Simulator: `OmniLetGalleryUITests` 3/3 pass (Web regression, Native
  switch/state, Native input); screenshots `evidence/ios-native-*.png`; Web
  layout after viewport-meta-in-scheme-handler fix at `evidence/ios-web-layout.png`.
- Desktop/Web visual unification: border-radius/fill/stroke base rules now live
  in the shared CSS for desktop and mobile alike; restarting desktop gallery
  uses the same rounded card/button/input shapes while keeping desktop
  geometry. macOS `section_render` pinned hashes refreshed; Linux pinned hashes
  still need one refresh on a Linux host.
- iOS Simulator keyboard: `ConnectHardwareKeyboard` per-device preference was
  on; turned off and rebooted simulator; `testGalleryNativeInput` screenshot
  confirms the system keyboard is presented on focus.
- iOS Web input focus zoom: WebKit auto-zooms when the focused field's computed
  font-size is below 16px; mobile `.field` was 14px/12px. Raised mobile field
  font-size to 16px (short-height height 32px). New
  `testGalleryMobileWebInputFocusDoesNotZoom` passes with screenshots
  `evidence/ios-web-input-focused.png` and `evidence/ios-web-input-restored.png`
  proving unchanged layout on focus and after dismiss; Android APK rebuilt and
  relaunched on the TEST emulator with the same CSS.
- Compiler: 32 files / 275 tests pass; Rust: 75 test binaries green
  (`cargo test -p omnilet-displaylist -p omnilet-hmi-render -p omnilet-hmi-host
  -p omnilet-gallery` including new round-rect test and pinned section hashes);
  `cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings` pass;
  iOS glue `jsc,hmi` check pass; Android no-hmi stub check pass.

### Cross-platform comprehensive comparison (2026-12-29)

- macOS: `python3 scripts/gallery_parity.py` passes (`GALLERY_PARITY ok`) for
  both `wkwebview` and `cef` over 7 sections and 10 states (pixel_min 97.30%
  WKWebView / 97.40% CEF; state_pixel_min 98.43% / 98.52%); fixed a CEF dump
  stale-eval race in `crates/omnilet-gallery/src/layout_dump.rs` (`PIT-51`).
- iOS Web CJK bug: Web Text rendered mojibake because compiled HTML had no
  `<meta charset="utf-8">` and `PackageSchemeHandler` sent `text/html` with no
  charset; fixed in `compiler/src/codegen/html.ts` + scheme handler headers
  (`PIT-50`), golden HTML/manifest refreshed. Regressions
  `testGalleryWebChineseTextRenders`; evidence `evidence/ios-web-text-charset.png`.
- iOS full comparison: all 7 sections Web vs Native screenshots captured;
  Web layout matches Native geometry; remaining glyph/metric differences are the
  adjudicated platform-fonts + deferred density-rasterization boundary (Native
  1x logical frame upscaled on a 3x device). `testGalleryNativeInteractions`
  exercises Buttons/Lists/State/Updates actions in Web (asserted state text) and
  Native (coordinate taps, screenshots `evidence/ios-native-{buttons,lists,state,updates}.png`).
- Android: `mobile_gallery_web_regression.py` 17/17 steps pass on TEST phone
  after rebuild; ad-hoc section/interaction comparison (7 sections Web vs Native
  plus Buttons/Lists/State/Updates actions) passed with matching states and
  screenshots `evidence/android-native-{buttons,lists,state,updates}.png`.
- Final mobile verification: iOS Simulator `OmniLetGalleryUITests` 6/6 tests
  pass (191s; Web regression, Native switch/state, input zoom, Web CJK,
  Native input, Native interactions; log `evidence/ios-gallery-tests.log`);
  Android phone `mobile_gallery_web_regression.py` 17/17 steps pass
  (`evidence/android-phone-regression/report.json`).
- Font/style/size exact-parity follow-up (2026-12-30, user ruled Option A):
  - Web `@font-face` now loads the same Noto OTF bytes as HMI from a runtime
    virtual path `./omnilet-fonts/NotoSansCJKsc-Regular.otf`; macOS
    WKWebView/CEF (`resolve_virtual` / `virtual_font`), Android staged asset
    (`assets/omnilet-fonts`, ignored by aapt when prefixed with underscore) and
    iOS `Resources/omnilet-fonts` serve it without incrementing package
    served-hit counts. `line-height` unified to 1.2 (Web was 1.3, HMI 1.2),
    `font-synthesis: none`, `-webkit-text-size-adjust: 100%`.
  - Mobile Native sessions pass device scale (`UIScreen.main.scale` /
    `density`) to `DynamicSession::load_with_scale`; `hmiWidth/Height` return
    physical frame pixels while touch mapping uses logical viewport sizes.
    iOS Native frames are 1206x2034 at 3x with measured 14-22 ms raster time.
  - Verification: iOS Web vs Native Text screenshot diff dropped from 4.74%
    changed / 2.79% big pixels to 1.74% / 1.10% (mean delta 1.48); Layout
    1.64% / 0.72%; line wraps now identical (Layout caption, Input shortcuts).
    Android Text 5.52% changed / 3.71% big (was 6.28% / 4.67%), Buttons 2.73%
    vs 3.67%; Android `document.fonts` check true with face status `loaded`.
    macOS parity gate green: WKWebView pixel_min 98.19% / state 98.71% (was
    97.30% / 98.43%), CEF 97.24% / 98.43%. Compiler 275 tests, Rust
    `omnilet-cef` 18 + `omnilet-hmi-host` 19 + gallery tests green; Android
    regression 17/17; iOS 6/6 gallery XCUITests. Evidence
    `evidence/ios-font-parity-*.png`, `android-font-parity-text-{web,native}.png`.
- Remaining differences: standalone H5 distribution must host the font path
  itself (platform runtimes serve it automatically) — D60 card 1 (A) rules
  that H5 publish artifacts auto-emit the shared `omnilet-fonts/` asset at the
  publish root (implementation pending); explicit per-rule CSS
  `line-height`/`font-weight`/`letter-spacing` are not parsed by HMI yet
  (current gallery uses the shared 1.2/400 default) — D60 card 2 (B) rules
  all three in one batch including real weight faces (implementation pending;
  bundled weight set still open); antialias residue across CoreText/WKWebView,
  Chromium/CEF and HMI Skia remains ~1-2% pixels; Linux `section_render` pinned
  hashes still need a Linux-host refresh.

### Font H5 packaging + typography adjudications (2026-12-30, user-adjudicated one by one)

| # | Decision | Ruling | Key note |
|---|---|---|---|
| 1 | Standalone H5 font delivery | A | SDK/H5 publish artifacts auto-include one shared `omnilet-fonts/` directory at the publish root; per-package embedding stays an optional future flag |
| 2 | Explicit `line-height` / `letter-spacing` / `font-weight` | B | Implement all three in one batch with real weight font faces (no synthetic bold), DisplayList text op v5, and parity tests |

Open items: exact bundled weight set to confirm before adding font binaries
(proposal Regular 400 + Bold 700, Medium 500 optional); per-package embed flag
out of scope this round; both cards implementation pending.
Implementation write-back: `.agents/memorys/decisions.md` D60.
Implementation plan delivered 2026-12-30: `docs/plans/_archive/mobile-typography-parity/PLAN.md` (D60-D62 + iOS Web double-tap zoom fix).
