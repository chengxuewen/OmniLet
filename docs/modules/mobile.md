# Mobile embedding, C ABI, and engine matrix (Tasks 4.2-4.7)

Living module note for the mobile host layer, the frozen C ABI v1 surface, the
Android embedding path, and the R1/F2 evidence mapping. Product scope and
rulings stay in `docs/plans/mvp-roadmap/PLAN.md` and D39-D44.

## C ABI v1 (D39 card 3 + D40)

- Header: `crates/omnilet-abi/include/omnilet.h` (`OMNILET_ABI_VERSION 1`, ten
  exports: `om_abi_version`, create/destroy, attach/detach view, open,
  foreground/background, set event callback, and `om_container_post_event`).
  `om_container_post_event` carries validated StructuredChannel up-events
  (JSON) from the host view to the core; malformed JSON/schema fails closed
  with `OM_ERR_INVALID_ARG`.
- Lifecycle: create -> attach view -> open signed package -> foreground /
  background -> destroy. Events delivered to the host callback are `READY`,
  `FOREGROUND`, `BACKGROUND`, `DESTROYED`, `ERROR`, and `FRAME`; `READY`
  carries `packageRoot`, `entry`, `engine`, and optional `engineResult`.
- Engine selection is compile-time through `ScriptEngineFactory`; there is no
  runtime engine switching. `omnilet-abi` defaults to V8 (`v8` feature) and
  selects rquickjs with `--no-default-features --features lite`.
- Callback threading rule: callbacks may arrive on a core thread; platform
  glue marshals to the host main thread and does not re-enter
  `om_container_*` synchronously.

## Android embedding

- Gradle product flavors: `standard` (V8) and `lite` (rquickjs). The
  `standard` flavor was unblocked by a local V8 158.1.0 source build for
  `x86_64-linux-android` (workarounds documented in
  `docs/plans/mvp-roadmap/evidence/phase5/android-v8/source-build.md`) and its
  AVD E2E is green (`mobile-android-standard` 21/21, engine v8); no silent
  fallback to rquickjs is allowed.
- `crates/omnilet-android-jni` is thin JNI glue over the same C ABI, including
  `nativeStorageGet`/`nativeStorageSet` forwarding to the shared ABI storage
  helpers. `mobile/android` hosts a `View`-based `ContainerView` that serves
  verified package assets through the virtual app origin, extracts packages
  recursively, injects `omnilet-runtime.js` and `omnilet-bridge.js`, and
  forwards host lifecycle/input events.
- Storage: JS-engine `storageGet`/`storageSet` and WebView
  `OmniLetBridge.storageGet`/`storageSet` both route through
  `crates/omnilet-abi/src/mobile_storage.rs` on the shared `PermissionGate`
  and per-app state root (`apps/<appId>/storage/store.json`, grants and
  audit). Undeclared packages fail closed with `CAPABILITY_DENIED`; the
  Android bridge does not bypass the shared permission/sandbox lane.
- Android E2E (`pixi run test-e2e-mobile --platform android`) runs an explicit
  `lite`/rquickjs flavor on the headless AVD with a signed counter fixture,
  CDP DOM/tap assertions, Worker L1 frame, storage bridge persistence across
  background/foreground, screenshots, and logcat. Evidence:
  `docs/plans/mvp-roadmap/evidence/phase4/e2e/android/report.json` and
  `task-4.5.log`.
## iOS embedding

- `crates/omnilet-ios-glue` is the thin static-library glue over `omnilet-abi`,
  mirroring `omnilet-android-jni`; `crates/omnilet-jsengine-jsc` links Apple
  `JavaScriptCore.framework` and `omnilet-abi` selects it with
  `--no-default-features --features jsc` (D52 card 2).
- `mobile/ios/OmniLetDemo` and `mobile/android` provide a native gallery shell
  for the gallery package: host top app bar with brand, `Native` / `Web`
  segmented control and overflow info, plus a full-width app surface. The
  gallery itself owns one adaptive navigation (D65/A+D): compact top tabs,
  medium 80px navigation rail, expanded 180px sidebar, with breakpoints and
  sizes mirrored in `packages/rule-schema/layout-tokens.json` and checked by
  `scripts/gen_layout_tokens.py`. They inject a mobile viewport meta plus
  responsive CSS and support portrait + landscape rotations; Android uses
  `configChanges` to preserve WebView state across rotation and handles
  pre-API-33 asset reading.
- Mobile Native HMI phase 2 (2026-12-29): `omnilet-hmi-host` selects its
  script engine at compile time (`rquickjs` desktop/lite, `v8` Android
  standard, `jsc` iOS) through `ScriptEngineFactory`; `DynamicRuntime` and
  `DynamicSession` accept an injected factory. The dynamic HMI layout supports
  percent/fill dimensions, `flex: 1` main-axis fill, viewport width/height
  media queries, and hidden (`display: none`) nodes that stay in the session
  tree for section dispatch but are skipped by layout and drawing. The gallery
  HMI package uses the same responsive rules as the Web package (phone
  portrait/landscape and tablet).
- Android: `omnilet-android-jni` has the opt-in `hmi` feature; the build script
  supports `--with-hmi` and macOS/Linux toolchains. Gradle stages HMI assets
  via `-PomniletHmiDir`; `ImageView` (`FIT_CENTER`) displays the deterministic
  CPU frame, maps touches to frame coordinates, resizes the session on rotation,
  and keeps Native/Web switching fail-closed to Web when session or first frame
  load fails. iOS: `omnilet-ios-glue --features jsc,hmi` exports the HMI C
  functions; `scripts/build_ios_host.sh --hmi-package-dir` stages the HMI
  package; `ContainerView` uses `UIImageView` + touch mapping + `hmiResize` on
  rotation with the same fail-closed switch. Both shells keep one selected
  section and keep both page instances alive across Native/Web toggles.
- Mobile Web Input/keyboard + Native toggle + rotation regression: Android
  `scripts/testlab/mobile_gallery_web_regression.py` (pixi task
  `test-mobile-gallery-web`); iOS `OmniLetGalleryUITests` (dedicated class so
  the counter E2E class is unaffected). Evidence:
  `docs/plans/mobile-native-phase2/PLAN.md`.
- Follow-up parity pass (2026-12-29): the gallery's Web and HMI targets now
  compile the same fixed-box responsive CSS (mobile breakpoints in
  `examples/hmi-gallery/pages/index/index.css` carry rounded corners, spacing
  and explicit heights); the Android/iOS shells skip their component CSS for
  the gallery package and keep only shell reset/viewport behavior (the legacy
  injected stylesheet remains for non-gallery packages). `DisplayList` v4 adds
  `FillRoundRect`/`StrokeRoundRect` (Skia RRect, anti-aliased) and the dynamic
  HMI style carries `radius`; rounded-corner rules now live in the shared base
  CSS so desktop and mobile Web/Native use the same component shapes (desktop
  geometry unchanged; macOS `section_render` pinned hashes refreshed, Linux
  pinned hashes still need a Linux-host refresh). iOS serves the viewport meta
  inside the package HTML response (`PackageSchemeHandler.injectViewportMeta`)
  so the shared `@media` rules apply before first layout on WKWebView (the
  document-start JS meta injection alone left Web overflow/clipped on iOS).
  Compiled web HTML declares `<meta charset="utf-8">` and the iOS scheme
  handler appends `charset=utf-8` to text responses so CJK text renders
  correctly on WebKit. Mobile focused fields keep a 16px font-size so WKWebView
  does not auto-zoom the page on focus (iOS restores no zoom after keyboard
  dismiss otherwise).
  Font parity (D59, 2026-12-30): the compiler web shell declares
  `@font-face { font-family: "OmniLet Sans"; src: url("./omnilet-fonts/NotoSansCJKsc-Regular.otf") }`
  with the same OTF bytes used by the HMI `FontRegistry`, `line-height: 1.2`
  matching the HMI shaping default, `font-synthesis: none` and
  `-webkit-text-size-adjust: 100%`. Hosts serve that virtual font path without
  counting it as a package asset hit (macOS WKWebView/CEF, Android
  `assets/omnilet-fonts`, iOS `Resources/omnilet-fonts`). Mobile Native HMI
  sessions create with `load_with_scale(displayScale/density)` so iOS renders
  physical 3x frames (1206x2034, ~14-22 ms) and Android matches device density;
  touch mapping stays in logical viewport coordinates. Standalone H5 publish
  artifacts will auto-emit the shared `omnilet-fonts/` asset at the publish
  root (D60 card 1 A, implementation pending); explicit per-rule CSS
  `line-height`/`letter-spacing`/`font-weight` support is ruled for one batch
  including real weight faces (D60 card 2 B, implementation pending).
  Native input is wired through hidden native controls: Android
  `EditText` + `TextWatcher` and iOS `UITextField` delegate forward
  focus/text/backspace/confirm/blur to `DynamicSession::pointer_tap` /
  `insert_text` / `handle_key` / `blur_input`; tapping an input opens the
  system keyboard and updates the frame. Follow-up typography/gesture round delivered 2026-12-30 (D60-D63): `scripts/package_h5.sh` stages shared `omnilet-fonts/` at H5 publish root; `line-height`/`letter-spacing`/`font-weight` are parsed into milli-px style fields and rendered via DisplayList v5 `DrawTextV4` (tag 12); Regular 400 + Bold 700 OTF faces are bundled and routed on all hosts; shared base CSS adds `touch-action: manipulation` for fast tapping. iOS Web zoom is hard-locked (D63; supersedes touch-action-only D61): injected viewport meta uses `maximum-scale=1, user-scalable=no` (existing meta replaced), `ignoresViewportScaleLimits=false`, pinch recognizer disabled, zoom scale clamped to 1 and internal double-tap recognizers disabled on load/finish. Acceptance: `scripts/test_ios_gallery_zoom.sh` (`pixi run test-ios-gallery-zoom`) runs unit config checks + full `OmniLetGalleryUITests` including pinch-roundtrip red/green proof. Evidence/plan `docs/plans/_archive/mobile-typography-parity/PLAN.md`. Web input focus switch (D64, 2026-12-30): `compiler/runtime/web/dom-adapter.ts` now morphs existing DOM nodes in place (keyed by `data-key`/`data-omnilet-input-key`) instead of replacing `host.innerHTML` on every reactive flush, preserving input identity/focus/caret across blur-driven state updates; fake docs without DOM APIs keep the innerHTML fallback. Verified by JSDOM focus-switch identity test (red→green), iOS `testGalleryWebInputFocusSwitchKeepsKeyboard` (red→green), and Android `mobile_gallery_web_regression.py` 20/20 incl. second-input focus/keyboard/text. iOS tap highlight: shared base CSS and iOS legacy injected CSS now set `-webkit-tap-highlight-color: transparent` on root/controls so tapping inputs no longer flashes WebKit's default gray overlay (PIT-55).
- `mobile/ios/OmniLetDemo` embeds the SDK in a WKWebView host with
  `omnilet://appassets` custom-scheme serving, `omnilet-bridge.js` storage
  bridge, lifecycle forwarding, and debug-only E2E toolbar/probe writing
  `Library/Application Support/omnilet-e2e/events.jsonl` (D53 cards 2-4, D54).
- `apple-local` TL-3 provider and `mobile-ios` scenario run the XCUITest
  scenario on the iOS 18.3 Simulator (`iPhone 16`, Xcode 26.5). Evidence:
  `docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json` (`engine: jsc`,
  17 steps, screenshots); release-gate cross-host record:
  `docs/plans/mvp-roadmap/evidence/phase5/release-gate/apple-ios-suite.json`.
- Task 4.6 verification equivalence (D52 card 1): the archived command
  `pixi run test-e2e-mobile --platform ios` is satisfied on macOS by the native
  equivalent `python3 scripts/testlab/mobile_e2e.py --platform ios`.
- This is iOS Simulator (T3-sim) evidence; T4 real-device sampling remains
  pending/unverified and is not ticked by simulator evidence.

## Engine consistency runner and R1

- `crates/omnilet-engine-runner` provides
  `omnilet-engine-runner --engine <rquickjs|v8|jsc> --script <path>`.
  Success prints canonical JSON and exits 0; an unavailable engine prints a
  JSON `status: "blocked"` envelope with a named reason and exits 3
  (`JSC_REQUIRES_MACOS` for JSC on this host, `ENGINE_UNAVAILABLE` for an
  unknown or unbuilt engine).
- `scripts/engine_consistency.py` (pixi alias `engine-consistency`) runs
  `business_api.js` and `worker_l1.js` from
  `scripts/testlab/fixtures/engine_matrix/` through rquickjs, V8, and JSC,
  compares canonical JSON with the expected files, records per-engine results
  and diffs, and writes a JSON report with `--out`. `--planted-bad` injects a
  divergent result and exits non-zero (status `fail`) to prove the check can
  bite.
- Current host result: rquickjs and V8 match both expected fixtures; JSC is
  blocked with `JSC_REQUIRES_MACOS`, so `pixi run engine-consistency` exits 3
  with `status: "blocked"`, `r1: "open"`. R1 becomes `pass` only when all
  three engines (including JSC after Task 4.6) produce equal canonical
  outputs. Evidence: `docs/plans/mvp-roadmap/evidence/phase4/r1/r1.json` and
  `r1/planted-bad.json`.

## F2 evidence mapping

- F2 requires three green sets: permission three-tier matrix, Worker contract
  tests, and R1. `scripts/f2_mapping.py` reads the tracked evidence:
  - permissions unit: `docs/plans/mvp-roadmap/evidence/phase4/f2/permissions-unit.log`
    (`cargo test -p omnilet-container permission`, 6 tests passed)
  - permissions scenario:
    `docs/plans/mvp-roadmap/evidence/phase4/f2/permissions/report.json`
    (`testlab run --provider linux-host --scenario permissions`, 4/4 cases
    passed)
  - Worker contract:
    `docs/plans/mvp-roadmap/evidence/phase4/f2/worker.log`
    (`cargo test -p omnilet-worker`, 7 tests passed)
  - R1: `docs/plans/mvp-roadmap/evidence/phase4/r1/r1.json`
- Permissions and Worker evidence are green; D49 added a host Linux JSC C-API
  backend so R1/F2/F3 are green for engine semantics (three engines match,
  planted-bad exits 1). iOS Objective-C glue/platform evidence remains blocked
  under D44; the checker exits 0 only when its checks pass.

## Known limits

- Android standard V8 is verified on the x86_64 AVD via local source build
  (`mobile-android-standard` 21/21, engine v8); real-device T4 sampling is
  still pending, and the source-build workarounds are local, not automated.
- iOS/JSC Simulator evidence is green on the macOS host via D52-D54 (iPhone 16
  / iOS 18.3 Simulator, 17/17 at `57cc927`; `test-e2e-mobile --platform ios`
  uses `apple-local` + `mobile-ios`); real-device T4 sampling and screenshot
  evidence remain pending/unverified; host Linux JSC (D49) is engine-semantics
  evidence only.
- T4 real-device sampling is pending; AVD evidence is T3-sim reference only and
  never ticks T4.
- rquickjs Android bindgen needs host libclang18; `scripts/build_android_jni.sh`
  auto-detects `.tools/libclang/lib` or an explicit `LIBCLANG_PATH` and fails
  with `RQUICKJS_ANDROID_BUILD_FAILED` when missing.
- Worker L2 stays a contract over the dual channels with test-double
  consumers; L3 is architecture-reserved and has no public API.
