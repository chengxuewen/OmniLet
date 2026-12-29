# macOS Gallery Parity Implementation Plan

> Status: ✅ delivered 2026-12-29 (macOS host; Linux regression gates green on Ubuntu host 2026-12-29) | opened 2026-12-28 | adjudications D56 (1-9), D57 (1-6), D58 (1-2) ruled 2026-12-28; execution gate OPENED 2026-12-28
> Goal: Bring `./omnilet.sh gallery` on macOS to full user-visible parity with the Ubuntu gallery: the same single window, native top bar, 7-section body, Native/Web switching, probe-driven backend/engine selectors, platform-native Web engine (WKWebView via wry) as default with CEF OSR kept as a switchable comparison engine, macOS native clipboard/Command-key/winit-IME behavior, Retina-quality rendering, and equivalent `--check` / `--smoke` / visual-parity evidence.
> Attachments: evidence directory `docs/plans/_archive/mac-gallery-parity/evidence/` (acceptance report, logs, parity report, scale-2 frames).
> Rulings: D56 (2026-12-28, 9-card design walk), D57 (2026-12-28, 6-card post-review repair walk), D58 (2026-12-28, 2-card second re-review corrections), D18 (Linux standard = CEF; Windows/macOS = wry), D28 (plan shape), D33/C4 (English-only docs), C2 (no circled glyphs), C11 (decision-lenses web search), D51, D52 card 1 (macOS native commands; `pixi.toml` stays `linux-64`), D55/Track H D1-D11, archived `docs/plans/_archive/hmi-gallery-demo/PLAN.md` (Adjudications 1-6).
> Program authority: `docs/modules/hmi-host.md` HMI gallery section; archived `hmi-gallery-demo` plan.

## Global Constraints

- Edition 2024; Linux gates stay `pixi run cargo test --workspace`, `pixi run cargo clippy --workspace --all-targets -- -D warnings`; macOS lane uses native host commands per D52 card 1 (`cargo`, `pnpm`, `python3.10`, `swift`/`swiftc`, `bash`).
- `pixi.toml` `platforms` stays `["linux-64"]`; no `osx-64` entry; no new pixi tasks required for macOS.
- Linux behavior and exact pinned outputs stay unchanged: fixed-X11 `--check`, `--smoke`, `--list-backends`, Chrome parity gate, D1-D11 smoke lines, existing gallery tests.
- Display scale: logical layout stays 1024x768 (top bar 56px, body 1024x712); macOS renders physical pixels at the window backing scale factor for all three stacks; scale=1 keeps Linux pixel hashes and outputs byte-identical; visual parity compares geometry/style/text in logical pixels and pixels after deterministic scale normalization.
- CEF on macOS follows the official app-bundle layout: main `.app` under `build/gallery/OmniLet Gallery.app` with `Contents/Frameworks/Chromium Embedded Framework.framework` and 5 separate Helper app executables; single-executable model is not used on macOS; all gallery runs on macOS execute from the `.app` bundle (never raw cargo binary).
- English-only tracked docs (D33/C4); no circled-number glyphs (C2); plan shape D28.
- Files touched stay <= 800 lines; extract modules before adding code (named extraction targets below); format only touched leaf files with `rustfmt --edition 2024 --config skip_children=true <file>`, never workspace-wide `cargo fmt`.
- No new DisplayList ops or version (D55); no new compiler template/CSS features; no cross-mode or cross-engine state synchronization; no real WebGL/WebGPU content; no notarization/App Store distribution (local dev `.app` only).
- New dependencies pinned to exact versions compatible with winit 0.30.13 / raw-window-handle 0.6 and recorded in `Cargo.lock` in the same commit; verify upstream docs/source before coding.
- Each task is one reviewable commit: write the named failing test first, show it fail, implement minimally, show it pass, run the listed Linux regression command unchanged, commit. Tasks aim for <= 3 files and <= 5 steps; hard cap is 5 files / 5 steps, and tasks over 5 files are split (earlier Task 4/5 were split into Tasks 4/5 helper/bundler + boot/probe and Tasks 6/7 WebBackendPort/CEF adapter + wry WKWebView; earlier Task 11 was split into Tasks 13/14 GPU surface/presenter + shell composition).
- Acceptance is automated and consolidated: the Automated Test Acceptance matrix defines every parity row's tests/commands/pass criteria, and `python3.10 scripts/accept_macos_gallery.py` is the single macOS acceptance runner (final line `GALLERY_MACOS_ACCEPTANCE ok scale=<n>`); Linux gates stay `pixi run ci-all` / `pixi run accept-mvp`. Real scope is this x86_64 macOS Retina 2x host; 1x non-Retina real display, arm64 and other OS/Xcode versions are declared unverified environment limits unless available, never implied by unit tests.
- Memory ledgers stay within the 18000-token budget; status.md changes are minimal and dated.

## Review Focus

1. **Focus and stuck input on mode/engine switch** — switching Native -> WKWebView -> CEF -> Native releases held keys/buttons, clears modifiers/preedit, hides the WKWebView subview and CEF frame, and routes later input only to the active view; covered by `mode_switch`, `engine_selector`, and the real smoke.
2. **WKWebView subview geometry and clipping** — native web view occupies exactly the 1024x712 body below the 56px top bar at scale 1 and 2, never covers the top bar, maps clicks/keys to body coordinates; unit test rect/clip conversion and assert in `--smoke`.
3. **CEF helper/framework not found** — raw cargo binary, missing framework/helper app, or failed boot must fail closed with a pinned `GALLERY_ERROR` token and degrade/fail per policy; tested both in unit tests and with the app bundle absent/fault-injected.
4. **Fail-open clipboard or permissions** — pasteboard failures, missing `AXIsProcessTrusted`, missing input source, or helper failures must report pinned error tokens and exit nonzero; never pretend success.
5. **False-green visual parity / Retina mismatch** — real engine output, strict logical geometry/style/text (<=1px, exact style fields), >=95% normalized pixel equality, planted-red proof, scale=1 legacy hashes preserved; test deliberately shifted style fails and scale=1 outputs unchanged.
6. **Linux regression** — all Linux pixi tasks, fixed-X11 gallery outputs, CEF default engine, backend table, and scale=1 hashes stay byte-for-byte compatible; verify on Linux with `pixi run ci-all` and fixed-X11 gallery commands.

## Current baseline (measured 2026-12-28)

- `./omnilet.sh gallery` fails on macOS with `Error: unsupported-platform` because `omnilet.sh` execs `pixi run` and `pixi.toml` declares only `linux-64` (D52 card 1). `scripts/run_gallery.sh` additionally requires `target/debug/libcef.so`, sets `LD_LIBRARY_PATH`, unsets `DBUS_SESSION_BUS_ADDRESS`, and its arg parser (`:64-74`) rejects unknown flags such as `--web-engine`.
- `omnilet-gallery` hard-depends on `omnilet-cef` (`crates/omnilet-gallery/Cargo.toml:11`) and uses `CefBackend` OSR for Web mode (`crates/omnilet-gallery/src/web_view.rs`). `crates/omnilet-gallery/src/mode_router.rs:11-18` `WebBackendPort` is frame-only (`load/pump/frame_rgba/set_active/handle_input/served_hits`).
- `cargo check -p omnilet-gallery` on macOS currently stops in `cef-dll-sys` CMake configuration because PATH resolves `ninja` to an unconfigured mise shim; the CEF 154 macOS x86_64 distribution (358 MB with `Chromium Embedded Framework.framework`) was already downloaded under `target/debug/build/cef-dll-sys-*/out/cef_macos_x86_64`. A real ninja is not installed yet; `/usr/local/bin/brew` and `/usr/local/bin/cmake` exist.
- Backend table (`crates/omnilet-gallery/src/backend.rs`) marks `metal` disabled with "not available on Linux host"; `PresentBackend` (`crates/omnilet-hmi-host/src/gpu.rs:47-68`) has `Auto|Vulkan|Gl` only. `gpu.rs` is 798 lines; `smoke.rs` 758; `omnilet-cef/lib.rs` 764; `renderer.rs` 623.
- `crates/omnilet-hmi-render` (skia-safe 0.159.0) and `crates/omnilet-hmi-host` (wgpu 31.0.1, winit 0.30.13) compile on this macOS x86_64 host; `pnpm --dir compiler exec tsx compiler/src/cli.ts --dir examples/hmi-gallery --out ... --target web|hmi` builds both packages with rc=0.
- Web bridge facts: gallery web package contains `omnilet-runtime.js`; runtime storage requires both `window.omnilet.storage` and `window.cefQuery` (`compiler/runtime/web/storage.ts:30-47`), otherwise falls back to `localStorage`; CEF injects `BOOTSTRAP_JS` (`crates/omnilet-cef/src/bridge.rs:248-262`) implementing `window.omnilet.storage` via `window.cefQuery`; there is no `omnilet-bridge.js` in the gallery package. CEF `eval` exists at `crates/omnilet-cef/src/lib.rs:697`; wry 0.58.2 exposes `window.ipc.postMessage` (`wry-0.58.2/src/lib.rs:648,1178`) and macOS custom protocol URL `omnilet://<path>` (`wry-0.58.2/src/lib.rs:637`).
- `Cargo.lock` has no `wry`; crates.io `wry = 0.58.2` (Rust >= 1.92; local Rust 1.96.1). `Cargo.lock` has `objc2` 0.5.3/0.6.5, `objc2-app-kit` 0.2.2, `objc2-web-kit` via wry target deps.
- Display: built-in Retina LCD, physical 3072x1920, UI 1920x1080; `crates/omnilet-hmi-render/src/renderer.rs:328-348` rasterizes at logical size; `crates/omnilet-hmi-host/src/session.rs` partial redraw/PixelFrame uses logical width/height; `crates/omnilet-hmi-host/src/gpu.rs:558-595` configures window surface from fixed passed size.
- macOS environment: `AXIsProcessTrusted()` measured `true` (2026-12-28 via `swift -e`); `defaults read com.apple.HIToolbox AppleEnabledInputSources` lists `com.apple.inputmethod.SCIM` / `SCIM.ITABC` Pinyin input source alongside US keyboard layout; current source is `com.apple.keylayout.US`.
- Existing gallery tests: `crates/omnilet-gallery/tests/window_smoke_contract.rs:2` imports `xtest_smoke` (X11-only); `omnilet-gallery/src/shell.rs` top bar constants `NATIVE_BUTTON = (12,8,100,40)`, `WEB_BUTTON = (120,8,100,40)`, `BACKEND_BUTTON = (228,8,220,40)`.

## Parity matrix (Ubuntu gallery target vs macOS target)

| Capability | Ubuntu (current) | macOS target |
|---|---|---|
| Launch | `./omnilet.sh gallery` via pixi | `./omnilet.sh gallery` Darwin dispatch to native `bash scripts/run_gallery.sh`, launching `build/gallery/OmniLet Gallery.app` |
| Window / top bar | winit 1024x768, 56px native top bar, mode buttons, backend selector | same layout/controls plus engine selector at `(456,8,220,40)`; backend selector enables Metal |
| Native body | DynamicSession + skia-safe CPU raster + wgpu Vulkan/GL | same DynamicSession + skia-safe raster at backing scale + wgpu Metal |
| Web body default | CEF OSR | WKWebView via wry 0.58.2 (native subview clipped to body) |
| Web body comparison | n/a | CEF OSR selectable, early boot from `.app`, same behavior as Ubuntu |
| Storage bridge | CEF `BOOTSTRAP_JS` (`window.cefQuery`) | wry injected shim providing `window.cefQuery` + `window.omnilet.storage` over `window.ipc.postMessage`, same protocol semantics |
| Engine state | n/a | each engine loads on first entry, stays alive hidden, retains own state, no cross-engine sync |
| Platform clipboard | X11 CLIPBOARD/UTF8_STRING backend | native NSPasteboard backend via `objc2-app-kit` |
| Keyboard shortcuts | Ctrl-based keybinding layer | Ctrl parity + macOS Command aliases in platform-default keymap |
| IME | winit XIM/ibus/libpinyin fixed-X11 smoke | winit macOS NSTextInputClient path + automated real SCIM Pinyin smoke via TIS switch/restore |
| Accessibility | logical DisplayList snapshot only | same logical snapshot (no NSAccessibility bridge required) |
| `--list-backends` | vulkan/gl probed; metal/dx12 disabled with reason | mac backend lines: metal enabled by probe; vulkan/gl/dx12 disabled with exact reasons; plus mac-only `WEB_ENGINE` lines |
| `--check` | exact Linux lines | mac exact lines per engine + backends + `GALLERY_CHECK ok scale=<n>`; fail closed on unavailable engine/permission/source |
| `--smoke` | real X11 window + XTEST, exact line | real macOS window + CGEvent + AX trust preflight + real IME; exact line includes engine/IME/clipboard/keymap/scale |
| Visual parity gate | Chromium proxy vs native, 7 sections/10 states, <=1px & >=95% | real WKWebView + CEF dumps/frames vs native, same strict structure rules + >=95% scale-normalized pixels + planted-red |
| HiDPI | 1x logical == physical | logical 1024x768 layout; physical pixels at backing scale across native/CEF/Web; `scale=<n>` recorded |
| Build artifacts | Linux binary + CEF runtime in repo | `.app` bundle with framework + 5 Helper apps + compiled input helper; Linux path unchanged |

## Adjudication record — design walk (2026-12-28, user-adjudicated one by one)

| # | Decision | Ruling | Key note |
|---|---|---|---|
| 1 | Web engine policy on macOS | A | Default WKWebView (platform-native), CEF OSR selectable comparison, Linux stays CEF |
| 2 | WKWebView integration library | A | wry 0.58.2 pinned in macOS target dependencies; no hand-written objc2 WebKit layer |
| 3 | CEF comparison packaging/boot on macOS | A | Always launch from `.app` with framework + 5 separate Helper apps; CEF initialized early before the event loop like Linux; failure degrades visibly or fails closed in check/smoke |
| 4 | Web engine switch state | A | Each engine independently retains its own page state; first entry loads, hidden engine stays alive; no cross-engine sync |
| 5 | macOS platform clipboard backend | A | Native NSPasteboard via `objc2-app-kit`; named-pasteboard unit tests; Linux X11 backend unchanged |
| 6 | macOS keyboard shortcut mapping | A | Keep Ctrl bindings and add Command aliases in macOS default keymap |
| 7 | macOS IME scope and proof | A | Full winit macOS IME path + automated real system input-method smoke (TIS switch/restore; fail closed) |
| 8 | macOS `--smoke` real input method | A | CGEvent system-level synthetic input with `AXIsProcessTrusted` preflight; no Xcode UI test target |
| 9 | macOS visual-parity baseline and backing-scale policy | B | Full HiDPI across stacks; logical 1024x768 layout; strict logical comparison + scale-normalized >=95% pixel gate; scale=1 Linux unchanged |

## Adjudication record — post-review repairs (2026-12-28, user-adjudicated one by one; D57)

| # | Decision (from review findings H1-H8, M1-M4, L1-L2, R1-R4) | Ruling | Key note |
|---|---|---|---|
| R1 | Task sequencing / macOS build prerequisites | A | Add upfront macOS build & interface skeleton task; CEF compile/bundle split from full OSR run; no task verifies with commands from later tasks |
| R2 | Web backend contract, storage bridge, selector UI | A | Capability-aware `WebBackendPort`; wry shim for `window.cefQuery` + `window.omnilet.storage`; pinned top-bar engine selector geometry |
| R3 | HiDPI implementation boundary | A | Logical coordinates in session/input, physical pixels in raster/present; explicit scale APIs, extraction targets, `scale=<n>` in outputs |
| R4 | macOS check/smoke output contract and helper protocol | A | Pin exact success/error strings, fail-closed policy, Swift input-helper protocol; real IME asserts preedit/commit/caret, candidate panel screenshot evidence |
| R5 | Visual parity acceptance thresholds and real-engine sampling | A | Reuse Linux rules: <=1px geometry, exact style fields, >=95% pixels normalized to logical 1024x712, planted-red proof; real engine dumps + WKWebView snapshot |
| R6 | Plan hygiene: task split, bundler pin, exact test steps, doc sync | A | Split clipboard/keymap/IME tasks; pin `scripts/build_gallery_macos_app.sh` + helper target; every test step names file/test/assertions; sync stale docs in Task 19 |

## Ruled scope and constraints

- **Window/layout**: 1024x768 logical window; top bar 56px wgpu-rendered: `[Native]` `NATIVE_BUTTON (12,8,100,40)`, `[Web]` `WEB_BUTTON (120,8,100,40)`, `[Backend: <label>]` `BACKEND_BUTTON (228,8,220,40)`, `[Engine: <label>]` `ENGINE_BUTTON (456,8,220,40)`; engine overlay panel x=456, y=56, width=420, height=`16 + entries*44`, rows at `ENGINE_OVERLAY_ENTRY_X=464`, `OVERLAY_START_Y=64`, `OVERLAY_ENTRY_WIDTH=404`, `OVERLAY_ENTRY_HEIGHT=40`; opening one overlay closes the other; disabled entries never select and display their reason; layout applies at scale 1 and 2 (physical coordinates = logical * scale).
- **Web backend contract (`WebBackendPort`)**: add `presentation(&self) -> WebPresentation` (`Frame` or `NativeView`), `set_body_bounds(&mut self, bounds: UiRect) -> Result<(), GalleryError>`, `focus(&mut self, focused: bool) -> Result<(), GalleryError>` (or explicit set_active + focus), `probe_state(&mut self) -> Result<WebProbe, GalleryError>`, and `snapshot_rgba(&mut self) -> Result<CapturedFrame, GalleryError>` (physical width/height + RGBA; async native snapshots pumped to completion); keep `load/pump/frame_rgba/set_active/handle_input/served_hits`; CEF `Frame` path returns frames as before, WKWebView `NativeView` hides/positions its NSView and returns snapshot for checks/parity; `frame_rgba` may return None for never-frame engines.
- **Web engine policy/state**: macOS lists `wkwebview` (label `WKWebView`, default) and `cef` (label `CEF OSR`, comparison); Linux lists only `cef` (default). `--web-engine <wkwebview|cef>` overrides initial engine; invalid id fails with `GALLERY_ERROR cli invalid web engine: <id>` exit 2; each engine loads on first activation, hidden alive on switch, no state sync, focus/input released on switch.
- **Storage bridge shim (wry)**: injected before page load: `window.ipc.postMessage` carries JSON messages `{ "op": "storageGet"|"storageSet", "id": <n>, "key": <string>, "value": <string> }` (exact Rust handler names may be adjusted, must be tested); JS shim provides `window.cefQuery({request,onSuccess,onFailure})` implementing the existing `{m:"omnilet.storage.get"|"omnilet.storage.set", a:...}` wire, plus `window.omnilet.storage.get(key,onSuccess)` / `set(key,value)` facade with JSON-stringified values matching CEF `BOOTSTRAP_JS`; failures invoke `onFailure(code, message)`; Rust handler validates keys and returns stored value or failure; `--web-probe` exercises set `gallery-probe=ok` then get `gallery-probe` and asserts `ok`.
- **CEF macOS bundle**: `scripts/build_gallery_macos_app.sh` builds `target/debug/omnilet-gallery` + helper target `omnilet-gallery-helper` and assembles `build/gallery/OmniLet Gallery.app/Contents/MacOS/OmniLet Gallery`, `Contents/Frameworks/Chromium Embedded Framework.framework`, and 5 Helper apps (`OmniLet Gallery Helper.app`, `OmniLet Gallery Helper (GPU).app`, `(Renderer)`, `(Plugin)`, `(Alerts)`) each with Info.plist + executable; helper `main` calls `omnilet_cef::run_macos_helper()` which calls CEF `execute_process`; main app calls CEF initialize early before winit event loop; launching the raw cargo binary for CEF fails with `GALLERY_ERROR web_engine CEF_BUNDLE_MISSING`; missing ninja or failed bundle build fails with `GALLERY_ERROR preflight MACOS_NINJA_UNAVAILABLE` or `GALLERY_ERROR bundle MACOS_BUNDLE_BUILD_FAILED`; locally ad-hoc codesign if CEF sandbox/entitlements require it (measure in Task 1/4 and record; if a real signing fork appears, return for user adjudication).
- **macOS registry/backend lines**: backend API ids on mac: `vulkan`/`gl` disabled reason `not available on macOS host`, `metal` probed enabled (reason adapter info), `dx12` disabled `not available on macOS host`, `webgl`/`webgpu` unchanged reasons; Linux table unchanged; mac `--list-backends` additionally prints `WEB_ENGINE id=<id> label=<label> status=enabled|disabled default=<0|1> [reason=<reason>]` lines in order wkwebview then cef.
- **Exact macOS output strings** (Linux lines unchanged):
  - interactive ready: `GALLERY_READY mode=native size=1024x768 scale=<n> backend=<id>`
  - web probe: `GALLERY_WEB_PROBE engine=<id> loaded=1 served=<n> bridge=ok scale=<n>`
  - check lines in order: `GALLERY_NATIVE sections=7 input=ok edit=ok`; `GALLERY_DISPLAY logical=1024x768 scale=<n> physical=<W>x<H> topbar=<T>` (physical = logical * scale; topbar = 56 * scale; e.g. scale=2 -> `physical=2048x1536 topbar=112`); `GALLERY_WEB engine=wkwebview painted=1 served=<n> click=ok key=ok`; `GALLERY_WEB engine=cef painted=1 served=<n> click=ok key=ok`; `GALLERY_BACKENDS native_enabled=<n> webgl=disabled webgpu=disabled`; `GALLERY_CHECK ok scale=<n>`; check fails `GALLERY_ERROR render SCALE_DIMENSION_MISMATCH` if native body frame (1024x712 * scale), CEF OSR frame, or WKWebView snapshot dimensions differ from physical scale.
  - smoke line: `GALLERY_WINDOW_SMOKE native=ok web=ok cef=ok toggle=ok sections=7 caret=exact edit=ok state=ok ime=ok clipboard=ok keymap=ok input=cgevent scale=<n>`
  - failure lines `GALLERY_ERROR <stage> <reason>` with pinned tokens: `preflight MACOS_NINJA_UNAVAILABLE`, `preflight MACOS_INPUT_HELPER_BUILD_FAILED`, `bundle MACOS_BUNDLE_BUILD_FAILED`, `web_engine CEF_BUNDLE_MISSING`, `web_engine CEF_BOOT_FAILED`, `web_engine WKWEBVIEW_UNAVAILABLE`, `web_engine UNAVAILABLE`, `input AX_TRUSTED_MISSING`, `ime INPUT_SOURCE_MISSING`, `ime HELPER_FAILED`, `smoke WINDOW_NOT_FOUND`, `smoke RELEASE_INPUT_FAILED`, `smoke EDIT_ASSERTION_FAILED`, `smoke STATE_ASSERTION_FAILED`, `smoke IME_ASSERTION_FAILED`, `smoke CLIPBOARD_ASSERTION_FAILED`, `smoke KEYMAP_ASSERTION_FAILED`, `render SCALE_DIMENSION_MISMATCH`, `acceptance <STAGE>`.
  - `<n>` scale formatted as canonical decimal without trailing zeros (`1`, `2`, `1.5`); mac `--check`/`--smoke` fail closed if any required engine (WKWebView + CEF), helper, AX trust, or SCIM input source is unavailable; interactive mode with CEF failure degrades to WKWebView-only and marks cef entry disabled with `CEF_BOOT_FAILED` reason. Debug-only fault hook `OMNILET_TEST_CEF_BOOT_FAIL=1` forces CEF boot failure deterministically: `--web-probe cef`/`--check`/`--smoke` fail closed with `GALLERY_ERROR web_engine CEF_BOOT_FAILED`; interactive/`--list-backends` in that mode print `WEB_ENGINE id=cef label=CEF\ OSR status=disabled reason=CEF_BOOT_FAILED` and continue with WKWebView/native.
  - **Smoke real assertions beyond toggling**: `state=ok` means each Web engine starts fresh on first entry, state changed in WKWebView (e.g. button increment / input echo via helper clicks and JS probe) is retained after switching WKWebView -> CEF -> WKWebView, CEF's independent state is not synced from WKWebView, and both are retained after Native round-trip; `edit=ok` means real helper chords drive select-all, copy, cut, paste, word-left/right, undo, redo in the native input and probe text/caret match (same closure as Linux D10/D11); `clipboard=ok` means system NSPasteboard text equals copied text and paste restores it; `keymap=ok` means both Ctrl and Command aliases perform the action and an unbound chord is swallowed; `ime=ok` is the real SCIM preedit/commit/caret assertion above.
- **macOS clipboard/keymap/IME**: NSPasteboard backend (`MacClipboardBackend`, general pasteboard default, `with_pasteboard_name` for tests) implements `ClipboardBackend`; Command aliases added to platform default editing keymap while Ctrl bindings remain; winit IME events wired through gallery native input; `scripts/macos_input.swift` (compiled by `scripts/build_macos_input.sh` to `build/gallery/macos_input`) protocol: `status` -> JSON `{"axTrusted":bool,"inputSource":"<id>","sources":["..."]}`; `click <x> <y>`; `key <name>` (`a-z`, `space`, `return`, `tab`, `escape`); `chord <ctrl|cmd|shift> <key>`; `ime-select <source-id>`; `ime-restore`; `text <utf8>`; all stdout JSON, nonzero exit with JSON `{"error":"<code>"}` where codes include `AX_TRUSTED_MISSING`, `INPUT_SOURCE_MISSING`, `EVENT_POST_FAILED`; helper restores original input source on `ime-restore`/exit; smoke invokes helper from env `OMNILET_MACOS_INPUT_HELPER` defaulting to `build/gallery/macos_input`, allowing fake-helper fault-injection tests.
- **Real IME smoke assertions**: select `com.apple.inputmethod.SCIM.ITABC`, click native input section, type `n i`, poll gallery probe until `preedit` non-empty and caret position within preedit bounds, press `space`, assert commit text is non-empty CJK (`commit.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))`) and caret advanced by committed char count, restore original source in cleanup; candidate window screenshot saved as evidence when screen capture is permitted (recorded unverified if not); no hard assertion on candidate window existence.
- **HiDPI contract**: renderer gains `rasterize_pixels_with_fonts_scaled(list, fonts, scale) -> Result<PixelFrame, RenderError>` and `rasterize_with_fonts_scaled(list, fonts, scale) -> Result<Frame, RenderError>`; scale must be finite and >0; physical dimension `(logical as f64 * scale as f64).round() as u32`; scale=1.0 delegates to existing functions (byte-identical hashes); `DynamicSession::load_with_scale(script, viewport, scale)` keeps viewport/damage/caret/IME cursor logical and converts damage rects to physical at raster boundary; `Shell::render_frame_scaled(fonts, scale)` renders shell at physical size; `GpuSurface::Window`/presenter configure surface from `window.inner_size()` physical pixels and upload physical frames; CEF `BootOptions`/backend sets OSR device scale factor and physical paint size matching scale (verified against CEF 154 bindings; `CefWindowInfo.device_scale_factor`); WKWebView bounds stay logical; outputs print `scale=<n>`.
- **Visual parity on macOS**: `scripts/gallery_parity.py` on macOS runs engines `wkwebview` then `cef`; uses real engine layout dumps via gallery `--dump-layout <engine> <out.json>` (same JSON node schema as Linux dump: role/text/rect/text_rect/background/border_color/border_width/outline_width/outline_color/text_color/font_size/children) and real frames (`native` scaled raster, CEF OSR frame, `WKWebView takeSnapshot` via `WebViewExtMacOS::webview()`); structure compare uses existing `diff_node` rules exactly; pixels normalized to logical 1024x712 via deterministic box average for scale 2 (scale=1 unchanged), exact RGB equality >= 95% for every section and state with caret masks as Linux; report outputs `GALLERY_PARITY engine=<id> pixel_min=<x.xx>% state_pixel_min=<x.xx>%` and final `GALLERY_PARITY ok`; report JSON records engine, measured scale, native/engine physical frame dimensions, pixel mins, masks and passed flag; planted-red test shifts a style by 8px and expects structural + pixel failure; results JSON under evidence; Linux default path unchanged. **Threshold policy**: the first real macOS measurement is recorded; any section/state below 95% must be fixed via style/font/engine alignment or an explicit documented mask reviewed before acceptance; silently lowering the 95% threshold or widening masks without a new decision is forbidden. Candidate-window screenshot is best-effort visual evidence, not a hard assertion. **Platform scope**: real verification targets this x86_64 macOS Retina 2x host; scale=1 real non-Retina display, arm64 macOS and other macOS/Xcode versions are declared unverified environment limits unless available during Task 19, never implied by unit tests.
- **Non-goals** (unchanged): new DisplayList ops/version, new compiler features, AT-SPI/NSAccessibility bridge beyond logical snapshot, real WebGL/WebGPU, cross-mode/engine state sync, notarization/App Store, Windows/macOS standard container beyond hooks, Linux second Web engine.

## Automated Test Acceptance matrix (2026-12-28)

Every Ubuntu parity row maps to named automated tests and one aggregate runner; Linux commands stay unchanged. `macOS` commands use native tools (D52 card 1). Aggregate acceptance: `python3.10 scripts/accept_macos_gallery.py` (new, Task 19) runs the suites below, validates exact output lines/thresholds, writes `docs/plans/mac-gallery-parity/evidence/acceptance-report.json`, prints `GALLERY_MACOS_ACCEPTANCE ok scale=<n>` only on full pass, and fails `GALLERY_ERROR acceptance <STAGE>` otherwise.

| # | Requirement / parity row | Automated test file / test focus | Exact command | Pass criteria / evidence |
|---|---|---|---|---|
| 1 | Launcher, task aliases, `--web-engine` script forwarding, Darwin preflight | `scripts/test_gallery_macos_cli.sh` / `scripts/test_gallery_cli.sh` | `bash scripts/test_gallery_macos_cli.sh`; Linux `pixi run bash scripts/test_gallery_cli.sh` | mac helper/task/flag assertions pass; unknown/missing flag fails with pinned messages; Linux output unchanged |
| 2 | CEF macOS build preflight + compile compatibility | `scripts/test_gallery_macos_cli.sh` fake-ninja case; `crates/omnilet-cef` tests | `bash scripts/test_gallery_macos_cli.sh`; `cargo check -p omnilet-gallery`; `cargo test -p omnilet-cef`; Linux `pixi run cargo test -p omnilet-cef` | fake ninja emits `GALLERY_ERROR preflight MACOS_NINJA_UNAVAILABLE`; real ninja compiles; CEF tests green |
| 3 | CLI options + platform cfg skeleton | `crates/omnilet-gallery/tests/cli_contract.rs` (`cli_parses_web_engine_wkwebview_and_cef`, `cli_rejects_unknown_web_engine`, `cli_parses_web_probe_and_dump_layout`); `window_smoke_contract.rs` | `cargo test -p omnilet-gallery --test cli_contract --test window_smoke_contract`; Linux same via `pixi run` | exact error `GALLERY_ERROR cli invalid web engine: <id>`; mac tests compile/run; Linux unchanged |
| 4 | Metal backend probe table | `crates/omnilet-hmi-host/src/gpu.rs` unit tests; `crates/omnilet-gallery/tests/backend_probe.rs` (`macos_probe_table_*`, `linux_probe_table_unchanged`) | `cargo test -p omnilet-hmi-host`; `cargo test -p omnilet-gallery --test backend_probe`; `./omnilet.sh gallery-backends` | mac prints `metal ... status=enabled`; Linux table/reasons unchanged |
| 5 | CEF `.app` bundle, helpers, early boot, raw-binary rejection, probe, `CEF_BOOT_FAILED` degradation | `crates/omnilet-cef` unit tests (`macos_bundle_paths_require_framework_and_helpers`, `raw_binary_cef_boot_rejects_missing_bundle`); `scripts/test_gallery_macos_cli.sh` bundle case; `--web-probe cef`; fault hook `OMNILET_TEST_CEF_BOOT_FAIL=1` | `cargo test -p omnilet-cef`; `bash scripts/build_gallery_macos_app.sh`; `./omnilet.sh gallery --web-probe cef --web-dir build/gallery/web --hmi-dir build/gallery/hmi`; `OMNILET_TEST_CEF_BOOT_FAIL=1 ./omnilet.sh gallery --web-probe cef ...`; `OMNILET_TEST_CEF_BOOT_FAIL=1 ./omnilet.sh gallery-backends` | bundle contains framework + 5 Helpers; probe exact line `GALLERY_WEB_PROBE engine=cef loaded=1 served=<n> bridge=ok scale=<n>`; raw binary fails `CEF_BUNDLE_MISSING`; fault gives `CEF_BOOT_FAILED` and `WEB_ENGINE id=cef ... status=disabled reason=CEF_BOOT_FAILED` |
| 6 | WKWebView backend (wry), protocol traversal, storage shim, body clip, probe | `crates/omnilet-gallery/tests/web_engine.rs` (`web_backend_port_capability_and_body_rect`, `wkwebview_protocol_rejects_traversal`, `wkwebview_bridge_shim_maps_storage_get_set`, `wkwebview_body_clip_never_covers_topbar`) | `cargo test -p omnilet-gallery --test web_engine`; `./omnilet.sh gallery --web-probe wkwebview --web-dir build/gallery/web --hmi-dir build/gallery/hmi`; Linux `pixi run cargo test -p omnilet-gallery` | tests pass; probe exact line `GALLERY_WEB_PROBE engine=wkwebview loaded=1 served=<n> bridge=ok scale=<n>`; Linux CEF path unchanged |
| 7 | Engine selector geometry, defaults, disabled reasons, independent retained state, focus release | `crates/omnilet-gallery/tests/shell_layout.rs` (`engine_button_rect_is_456_8_220_40`, `engine_overlay_rows_match_pinned_geometry`, `overlays_are_mutually_exclusive`); `engine_selector.rs` (`engine_default_is_wkwebview_on_macos_cef_on_linux`, `disabled_engine_click_keeps_previous_engine_and_status_reason`, `engine_state_retained_across_switch_no_sync`, `engine_switch_releases_focus_and_input`) | `cargo test -p omnilet-gallery --test engine_selector --test shell_layout`; real state assertion in `--smoke` (`state=ok`) | fake + real smoke state retention/no-sync pass; Linux layout/switch outputs unchanged |
| 8 | macOS clipboard NSPasteboard backend | `crates/omnilet-hmi-host/tests/macos_clipboard.rs` (`macos_clipboard_roundtrip_named_pasteboard`, `macos_clipboard_missing_text_fails_closed`, `macos_clipboard_backend_selected_on_macos`); smoke `clipboard=ok` | `cargo test -p omnilet-hmi-host --test macos_clipboard`; `--smoke` assertion; Linux `pixi run cargo test -p omnilet-hmi-host` | named pasteboard roundtrip, missing text error mapping; real NSPasteboard equals copied text; Linux unchanged |
| 9 | macOS Command keymap aliases + Ctrl parity | `crates/omnilet-hmi-host/src/keymap.rs` tests (`macos_default_keymap_binds_command_aliases`, `macos_default_keymap_keeps_ctrl_bindings`, `linux_default_keymap_has_no_command_aliases`, `unbound_command_chord_returns_none`); smoke `keymap=ok` | `cargo test -p omnilet-hmi-host`; `--smoke` assertion | all 10 actions bound for Cmd + Ctrl; Linux default unchanged; real chords pass |
| 10 | macOS input helper protocol + winit IME mapping | `scripts/test_gallery_macos_cli.sh` helper status case; `crates/omnilet-hmi-host` tests (`winit_ime_preedit_cursor_and_commit_map_to_host_events`, `winit_ime_disabled_cancels_preedit`) | `bash scripts/build_macos_input.sh`; `./build/gallery/macos_input status`; `cargo test -p omnilet-hmi-host winit_ime` | helper JSON keys/rc0 on AX-true host, error codes on denied; winit IME mapping tests pass |
| 11 | HiDPI scale 1 byte identity + scale 2 renderer/session/GPU/shell/CEF | `crates/omnilet-hmi-render/tests/scale.rs` (`scale_one_matches_existing_raster_byte_identical`, `scale_two_dimensions_are_logical_times_two`, `scale_two_rejects_zero_negative_nonfinite`); `crates/omnilet-gallery/tests/hidpi.rs` (`gpu_surface_physical_size_is_logical_times_scale`, `shell_scale_two_frame_is_2048x1536`, `presenter_compose_scale_two_keeps_topbar_height_physical_112`, `ready_line_includes_scale`); `crates/omnilet-gallery/tests/osr_scale.rs` (`osr_device_scale_defaults_to_one`, `osr_frame_physical_dimensions_scale_two`, `osr_invalid_scale_rejected`); session tests (`session_scale_two_damage_rect_maps_to_physical_pixels`, `session_scale_two_logical_caret_and_ime_area_unchanged`) | `cargo test -p omnilet-hmi-render`; `cargo test -p omnilet-hmi-host`; `cargo test -p omnilet-gallery --test hidpi --test osr_scale`; Linux `pixi run check-goldens` + workspace tests | scale=1 hashes byte-identical; scale=2 sizes/damage/IME cursor correct; real `--check` prints `GALLERY_DISPLAY logical=1024x768 scale=2 physical=2048x1536 topbar=112`; mismatch fails `SCALE_DIMENSION_MISMATCH` |
| 12 | `--check` exact per-engine lines + fail-closed policy | `crates/omnilet-gallery/tests/check_mode.rs` (`macos_check_lines_are_exact_in_order`, `macos_check_fails_closed_when_cef_unavailable`, `macos_check_fails_closed_on_wkwebview_unavailable`, `linux_check_lines_unchanged`) | `cargo test -p omnilet-gallery --test check_mode`; `./omnilet.sh gallery --check`; fault `OMNILET_TEST_CEF_BOOT_FAIL=1 ./omnilet.sh gallery --check`; Linux fixed-X11 `--check` | exact ordered mac lines incl `GALLERY_DISPLAY` + `GALLERY_CHECK ok scale=<n>`; faults exit nonzero with pinned `GALLERY_ERROR`; Linux 4 exact lines unchanged |
| 13 | `--smoke` real window, toggle, 7 sections, state, edit closure, IME, clipboard, keymap, failure cleanup | `crates/omnilet-gallery/tests/window_smoke_contract.rs` (`macos_smoke_success_line_is_exact`, `smoke_fails_closed_without_ax_trust`, `smoke_fails_closed_without_scim_source`, `smoke_fails_closed_with_cef_boot_fault`, `smoke_releases_inputs_on_failure`, `smoke_engine_state_independent_and_retained`, `smoke_edit_closure_sequence_assertions`, `smoke_assertion_failure_tokens_are_exact`) | `cargo test -p omnilet-gallery --test window_smoke_contract`; `./omnilet.sh gallery --smoke` repeated 3x; fake-helper failure runs via `OMNILET_MACOS_INPUT_HELPER`; Linux fixed-X11 `--smoke` 3x | mac exact line `GALLERY_WINDOW_SMOKE native=ok web=ok cef=ok toggle=ok sections=7 caret=exact edit=ok state=ok ime=ok clipboard=ok keymap=ok input=cgevent scale=<n>` 3x; failures emit pinned tokens (`WINDOW_NOT_FOUND`, `RELEASE_INPUT_FAILED`, `EDIT_ASSERTION_FAILED`, `STATE_ASSERTION_FAILED`, `IME_ASSERTION_FAILED`, `CLIPBOARD_ASSERTION_FAILED`, `KEYMAP_ASSERTION_FAILED`) and release inputs; Linux exact line unchanged 3x |
| 14 | Real-engine visual parity + planted-red + threshold policy | `scripts/test_gallery_parity_macos.py` (`test_shifted_style_fails_structure_and_pixels`, `test_scale_two_box_average_downscale_is_deterministic`, `test_macos_parity_report_schema`); real `gallery_parity.py` | `python3.10 -m unittest scripts/test_gallery_parity_macos.py`; `python3.10 scripts/gallery_parity.py`; Linux `pixi run gate-gallery-parity` | unit tests pass; mac prints engine lines both >=95% + `GALLERY_PARITY ok`; report JSON records frames/scale/masks/pixel mins; planted-red fails; Linux gate unchanged |
| 15 | Aggregate macOS acceptance + evidence bundle | `scripts/test_accept_macos_gallery.py` (line/exit validator tests); `scripts/accept_macos_gallery.py` runs all matrix rows 1-15, 17 commands in order | `python3.10 -m unittest scripts/test_accept_macos_gallery.py`; `python3.10 scripts/accept_macos_gallery.py` | writes `evidence/acceptance-report.json`; prints `GALLERY_MACOS_ACCEPTANCE ok scale=<n>` only when all stages green; injected failure exits nonzero with `GALLERY_ERROR acceptance <STAGE>` |
| 16 | Linux regression gates | existing pixi tasks + fixed-X11 script | Linux host: `pixi run ci-all`; `pixi run accept-mvp`; fixed-X11 `--check` and `--smoke` 3x | ci-all green (no new red), accept-mvp pass, exact Linux lines unchanged; logs in evidence |
| 17 | Docs/memory/generated gates | language-gate, memory budget, numbering, citations, ruling-evidence, memory-ledger | `python3.10 scripts/language-gate.py`; `python3.10 scripts/check-memory-budget.py`; `python3.10 scripts/check-numbering.py`; `python3.10 scripts/gate-citations.py`; `python3.10 scripts/gate-ruling-evidence.py`; `python3.10 scripts/gate-memory-ledger.py` | all rc0; status/README/plan headers synced; stale mobile.md Known limits fixed |

Platform-scope declaration: this matrix is real-verified on x86_64 macOS 26.5 / iPhone-host-independent MacBook Retina 2x; scale=1 real non-Retina display, arm64 macOS and other OS/Xcode versions are declared unverified environment limits unless available during Task 19, never implied by unit tests.

## Detailed implementation plan (execution gate NOT opened)

### Task 0: macOS launcher and `--web-engine` forwarding

**Files:**
- Modify: `omnilet.sh`
- Modify: `scripts/run_gallery.sh`
- Create: `scripts/test_gallery_macos_cli.sh`
- Modify: `scripts/test_gallery_cli.sh`

**Interfaces:**
- Consumes: existing gallery flags/tasks.
- Produces: Darwin dispatch in `omnilet.sh` for `gallery`, `gallery-build`, `gallery-check`, `gallery-smoke`, `gallery-backends`; `scripts/run_gallery.sh` parses `--web-engine <wkwebview|cef>` into forwarded binary args, updates `--help` usage; missing value dies `missing value for --web-engine`; unknown arg still `unknown argument: <arg>`; direct flag forms update `usage()`.

- [x] **Step 1: Write failing test** `scripts/test_gallery_macos_cli.sh`: on Darwin asserts `./omnilet.sh gallery --help` rc0 and contains `--web-engine`, `bash scripts/run_gallery.sh --help` contains `--web-engine`, `bash scripts/run_gallery.sh --web-engine` exits nonzero with `missing value for --web-engine`, `bash scripts/run_gallery.sh --web-engine bogus --help` forwards/invalid handled (help short-circuits before validation unless implemented), `./omnilet.sh gallery-build` rc0 creates `build/gallery/web/index.html` and `build/gallery/hmi/pages/index/index.hmi.js`; script skips on Linux. Run `bash scripts/test_gallery_macos_cli.sh`; expected FAIL on missing `--web-engine`.
- [x] **Step 2: Implement** Darwin dispatch in `omnilet.sh` (map task aliases to `run_gallery.sh` flags: `gallery-build` -> `--build-only`, `gallery-check` -> `--check`, `gallery-smoke` -> `--smoke`, `gallery-backends` -> `--list-backends`); add `--web-engine` branch to `scripts/run_gallery.sh` argument loop and usage text; add Darwin preflight (require `cargo`, `pnpm`, `python3.10`; skip `libcef.so`/`LD_LIBRARY_PATH`/`DBUS_SESSION_BUS_ADDRESS` on Darwin; Linux branch byte-identical).
- [x] **Step 3: Verify** `bash -n omnilet.sh scripts/run_gallery.sh scripts/test_gallery_macos_cli.sh scripts/test_gallery_cli.sh`; `bash scripts/test_gallery_macos_cli.sh` PASS; Linux `pixi run bash scripts/test_gallery_cli.sh` PASS.
- [x] **Step 4: Commit** `git add omnilet.sh scripts/run_gallery.sh scripts/test_gallery_cli.sh scripts/test_gallery_macos_cli.sh`; `git commit -m "feat(gallery): add macOS native launcher and web-engine flag forwarding"`.

### Task 1: macOS CEF build preflight and compile compatibility

**Files:**
- Modify: `scripts/run_gallery.sh`
- Modify: `scripts/test_gallery_macos_cli.sh`
- Modify: `crates/omnilet-cef/src/lib.rs` (extract `crates/omnilet-cef/src/macos.rs` if >800 lines)
- Modify: `Cargo.lock` only if manifest changes

**Interfaces:**
- Consumes: CEF crate 154 mac distribution already fetched by `cef-dll-sys`.
- Produces: Darwin build preflight resolves working ninja (`NINJA` env override or `ninja --version` rc0; require success and fail `GALLERY_ERROR preflight MACOS_NINJA_UNAVAILABLE` when missing/broken); `cargo check -p omnilet-gallery` and `cargo test -p omnilet-cef` build on macOS; any mac compile fixes stay behind `cfg(target_os = "macos")`; Linux untouched.

- [x] **Step 1: Write failing shell test** in `scripts/test_gallery_macos_cli.sh`: exact command `PATH="<fake-shim-dir>:$PATH" NINJA= bash scripts/run_gallery.sh --list-backends` (fake `ninja` exits nonzero; no `NINJA` override) must exit nonzero with stderr containing `GALLERY_ERROR preflight MACOS_NINJA_UNAVAILABLE` before cargo runs; expected FAIL currently. Record measured machine setup (`brew install ninja` or mise global ninja; verify `ninja --version` works; PATH ordering avoids mise shim) in task commit message/evidence.
- [x] **Step 2: Measure and fix**. Install/point a real ninja (`NINJA=/usr/local/bin/ninja` or PATH prepend), run `cargo check -p omnilet-gallery`; fix any `omnilet-cef` macOS compile errors inside `crates/omnilet-cef/src/macos.rs`/`lib.rs` preserving Linux code paths.
- [x] **Step 3: Verify** `bash -n` + `bash scripts/test_gallery_macos_cli.sh` PASS with fake-ninja fault and real ninja; `cargo check -p omnilet-gallery` PASS on macOS; `cargo test -p omnilet-cef` PASS on macOS; Linux `pixi run cargo test -p omnilet-cef` unchanged.
- [x] **Step 4: Commit** `git commit -m "fix(cef): preflight ninja and compile CEF on macOS"`.

### Task 2: Gallery CLI `--web-engine` and platform cfg skeleton

**Files:**
- Modify: `crates/omnilet-gallery/src/cli.rs`
- Modify: `crates/omnilet-gallery/tests/cli_contract.rs`
- Modify: `crates/omnilet-gallery/src/lib.rs`
- Modify: `crates/omnilet-gallery/tests/window_smoke_contract.rs`
- Modify: `crates/omnilet-gallery/src/smoke.rs` (cfg-gate X11-only imports/functions; no behavior change on Linux)

**Interfaces:**
- Consumes: Task 0 script flag.
- Produces: `GalleryCli { web_engine: Option<String>, ... }`; `--web-engine <wkwebview|cef>` accepted; invalid value error `GALLERY_ERROR cli invalid web engine: <id>` exit 2; `--web-probe <wkwebview|cef>` flag parsed (used starting Task 5 for CEF and Task 7 for WKWebView); `--dump-layout <id> <path>` flag parsed (used Task 18); Linux-only modules `xtest_smoke`, X11 smoke stages cfg-gated so `cargo test -p omnilet-gallery` compiles/runs non-X11 tests on macOS.

- [x] **Step 1: Write failing tests** in `crates/omnilet-gallery/tests/cli_contract.rs`: `cli_parses_web_engine_wkwebview_and_cef`, `cli_rejects_unknown_web_engine` (exact error string/exit 2), `cli_parses_web_probe_and_dump_layout`; and in `window_smoke_contract.rs` keep Linux assertions gated `#[cfg(target_os = "linux")]` while adding a compile-only mac case. Run `cargo test -p omnilet-gallery --test cli_contract --test window_smoke_contract`; expected FAIL.
- [x] **Step 2: Implement** cli fields/validation and cfg gating; update `lib.rs` exports; ensure Linux behavior/defaults unchanged.
- [x] **Step 3: Verify** `cargo test -p omnilet-gallery --test cli_contract --test window_smoke_contract` PASS on macOS; Linux `pixi run cargo test -p omnilet-gallery --test cli_contract --test window_smoke_contract` PASS with unchanged Linux exact strings.
- [x] **Step 4: Commit** `git commit -m "feat(gallery): add web engine CLI options and mac compile skeleton"`.

### Task 3: Metal native presentation backend and macOS probe table (with gpu_surface extraction)

**Files:**
- Create: `crates/omnilet-hmi-host/src/gpu_surface.rs` (extract surface config/upload helpers from `gpu.rs` so `gpu.rs` stays <=800 lines)
- Modify: `crates/omnilet-hmi-host/src/gpu.rs`
- Modify: `crates/omnilet-hmi-host/src/gpu_probe.rs`
- Modify: `crates/omnilet-gallery/src/backend.rs`
- Modify: `crates/omnilet-gallery/tests/backend_probe.rs`

**Interfaces:**
- Consumes: `PresentBackend`, gallery `BackendEntry` table.
- Produces: `PresentBackend::Metal` mapping to `wgpu::Backends::METAL`; mac `probe_native_entries()` returns `vulkan`/`gl` disabled reason `not available on macOS host`, `metal` enabled via adapter probe (`<adapter name> (<backend>)`) or disabled `no adapter: <error>`, `dx12` disabled `not available on macOS host`, `webgl`/`webgpu` unchanged; Linux table unchanged.

- [x] **Step 1: Write failing tests** in `gpu.rs`/`backend_probe.rs`: `metal_backend_maps_to_wgpu_metal`, `macos_probe_table_enables_metal_when_adapter_probes`, `macos_probe_table_disables_metal_with_reason_on_error`, `linux_probe_table_unchanged` (`#[cfg(target_os="linux")]`). Run `cargo test -p omnilet-hmi-host --lib`; expected FAIL.
- [x] **Step 2: Implement** `gpu_surface.rs` extraction, Metal variant and platform cfg probe table; keep explicit `--backend metal` fail-closed when probe disabled.
- [x] **Step 3: Verify** `cargo test -p omnilet-hmi-host`; `cargo test -p omnilet-gallery --test backend_probe`; real `.app` `./omnilet.sh gallery-backends` metal-enabled assertion runs in Task 5 after the bundle exists; Linux `pixi run cargo test -p omnilet-gallery --test backend_probe` unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(hmi-host): enable Metal backend probe on macOS"`.

### Task 4: macOS CEF helper target and `.app` bundler

**Files:**
- Create: `crates/omnilet-cef/src/macos.rs` (helper entry)
- Modify: `crates/omnilet-cef/src/lib.rs` (export `run_macos_helper`)
- Create: `crates/omnilet-gallery/src/bin/omnilet-gallery-helper.rs`
- Modify: `crates/omnilet-gallery/Cargo.toml` (`[package.metadata.cef] bundle.helper_name = "omnilet-gallery-helper"`)
- Create: `scripts/build_gallery_macos_app.sh`

**Interfaces:**
- Consumes: `cef` 154 helper execution entry (`execute_process`).
- Produces: `omnilet_cef::run_macos_helper() -> !` calling CEF helper entry per official separate-executable model; `omnilet-gallery-helper` binary calling it; `scripts/build_gallery_macos_app.sh` deterministic bundle at `build/gallery/OmniLet Gallery.app` with `Contents/MacOS/OmniLet Gallery`, `Contents/Frameworks/Chromium Embedded Framework.framework`, and 5 Helper apps (`OmniLet Gallery Helper.app`, `(GPU)`, `(Renderer)`, `(Plugin)`, `(Alerts)`) each with Info.plist + executable; bundle failure returns `GALLERY_ERROR bundle MACOS_BUNDLE_BUILD_FAILED`.

- [x] **Step 1: Write failing tests**: `crates/omnilet-cef` unit test `macos_bundle_paths_require_framework_and_helpers`; shell test bundle existence/deterministic path + framework/5 helpers in `scripts/test_gallery_macos_cli.sh`; run `cargo test -p omnilet-cef`; expected FAIL.
- [x] **Step 2: Implement** helper entry/target/metadata and bundler script (framework copy + 5 helper bundles + Info.plist; ad-hoc `codesign --force --deep -s -` if sandbox/entitlements verification requires; record measured result).
- [x] **Step 3: Verify** `cargo test -p omnilet-cef`; `bash scripts/build_gallery_macos_app.sh` rc0; bundle contains framework + 5 Helper `.app`s; Linux `pixi run cargo test -p omnilet-cef` unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(cef): add macOS helper target and app bundler"`.

### Task 5: macOS CEF boot, raw-binary guard, CEF web probe, and boot-failure fault hook

**Files:**
- Modify: `crates/omnilet-cef/src/macos.rs` (boot path/raw-binary guard)
- Modify: `crates/omnilet-cef/src/lib.rs`
- Modify: `crates/omnilet-gallery/src/web_view.rs` (CEF `--web-probe` path + raw-binary bundle check)
- Modify: `scripts/run_gallery.sh` (Darwin: build bundle then exec `build/gallery/OmniLet Gallery.app/Contents/MacOS/OmniLet Gallery`; `--help` skips build)
- Modify: `scripts/test_gallery_macos_cli.sh` (probe/fault cases)

**Interfaces:**
- Consumes: Task 4 bundle/helper; `CefBackend::boot_with`/`execute_process`/`eval` (`crates/omnilet-cef/src/lib.rs:504-540,697`), OSR frame/input APIs.
- Produces: raw cargo binary CEF launch returns `GALLERY_ERROR web_engine CEF_BUNDLE_MISSING`; `--web-probe cef` loads compiled web package via OSR, runs storage roundtrip, prints exact `GALLERY_WEB_PROBE engine=cef loaded=1 served=<n> bridge=ok scale=<n>`; interactive boot failure records `CEF_BOOT_FAILED` reason and degrades to WKWebView-only (selector entry disabled); debug-only env hook `OMNILET_TEST_CEF_BOOT_FAIL=1` forces deterministic boot failure so probe/check/smoke exit nonzero with `GALLERY_ERROR web_engine CEF_BOOT_FAILED`, and interactive/`--list-backends` print `WEB_ENGINE id=cef label=CEF\ OSR status=disabled reason=CEF_BOOT_FAILED`; real `.app` `./omnilet.sh gallery-backends` prints `BACKEND id=metal ... status=enabled` (closes Task 3 real verification).

- [x] **Step 1: Write failing tests**: `crates/omnilet-cef` unit tests `raw_binary_cef_boot_rejects_missing_bundle`, `boot_failure_fault_hook_maps_to_cef_boot_failed`; shell tests probe/fault/list-backends in `scripts/test_gallery_macos_cli.sh`; expected FAIL.
- [x] **Step 2: Implement** mac boot path, raw-binary guard, fault hook behind `#[cfg(debug_assertions)]`, CEF probe/bundle check/fallback reason, `--list-backends` `WEB_ENGINE` disabled line, run_gallery Darwin bundle launch.
- [x] **Step 3: Verify** `cargo test -p omnilet-cef`; macOS `./omnilet.sh gallery --web-probe cef --web-dir build/gallery/web --hmi-dir build/gallery/hmi` exact probe line rc0; `./omnilet.sh gallery-backends` prints `BACKEND id=metal ... status=enabled` and `WEB_ENGINE` lines; raw `target/debug/omnilet-gallery --web-probe cef ...` fails `GALLERY_ERROR web_engine CEF_BUNDLE_MISSING`; `OMNILET_TEST_CEF_BOOT_FAIL=1 ./omnilet.sh gallery --web-probe cef ...` fails `GALLERY_ERROR web_engine CEF_BOOT_FAILED`; `OMNILET_TEST_CEF_BOOT_FAIL=1 ./omnilet.sh gallery-backends` contains `WEB_ENGINE id=cef ... status=disabled reason=CEF_BOOT_FAILED`; Linux `pixi run cargo test -p omnilet-cef` and fixed-X11 CEF smoke unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(cef): add macOS boot, probe, and fault hook"`.

### Task 6: Capability-aware `WebBackendPort` and CEF adapter

**Files:**
- Modify: `crates/omnilet-gallery/src/mode_router.rs`
- Modify: `crates/omnilet-gallery/src/web_view.rs` (CEF adapter)
- Modify: `crates/omnilet-gallery/src/lib.rs`
- Create: `crates/omnilet-gallery/tests/web_engine.rs`

**Interfaces:**
- Consumes: existing `WebBackendPort` frame methods, CEF OSR backend.
- Produces: `WebPresentation::{Frame, NativeView}`; trait adds `presentation`, `set_body_bounds(UiRect)`, `focus(bool)`, `probe_state() -> Result<WebProbe, GalleryError>`, `snapshot_rgba() -> Result<CapturedFrame, GalleryError>`; CEF adapter reports `Frame`, keeps OSR frame/input behavior and returns `GalleryError::Web` on failures; fake engines in tests exercise both presentations and body rect/focus transitions.

- [x] **Step 1: Write failing tests** in `tests/web_engine.rs`: `web_backend_port_capability_and_body_rect` (fake Frame/NativeView engines, body bounds and focus transitions), `cef_adapter_reports_frame_presentation_and_keeps_osr_behavior`; expected FAIL.
- [x] **Step 2: Implement** trait extension + CEF adapter; keep Linux/CEF behavior unchanged.
- [x] **Step 3: Verify** `cargo test -p omnilet-gallery --test web_engine`; Linux `pixi run cargo test -p omnilet-gallery --test mode_switch` unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(gallery): add capability-aware web backend port"`.

### Task 7: WKWebView backend via wry with storage bridge shim and probe

**Files:**
- Modify: `crates/omnilet-gallery/Cargo.toml` (macOS target `wry = { version = "=0.58.2", default-features = false, features = ["os-webview"] }` — `os-webview` is required for WKWebView; omit Linux-only `x11`; verified against wry 0.58.2 manifest), `Cargo.lock`
- Create: `crates/omnilet-gallery/src/web_wkwebview.rs`
- Modify: `crates/omnilet-gallery/src/lib.rs`, `crates/omnilet-gallery/src/main.rs` (`--web-probe wkwebview`)
- Modify: `crates/omnilet-gallery/tests/web_engine.rs` (WK tests)

**Interfaces:**
- Consumes: Task 6 `WebBackendPort` methods; `omnilet://` serving path `omnilet://app/index.html`; wry 0.58.2 APIs.
- Produces: `WkWebViewBackend` starting on macOS: native WKWebView subview bounds logical body `UiRect { x: 0, y: 56, width: 1024, height: 712 }` (wry top-left logical coords, verified from wry source), custom protocol `omnilet` serving `web_dir` with traversal guard (reject `..`, absolute escapes, NUL), injected init script shim mapping `window.cefQuery`/`window.omnilet.storage` to `window.ipc.postMessage` JSON requests; Rust IPC handler storage get/set; JS probe/state/layout dump/evaluate callback; `--web-probe wkwebview` prints exact `GALLERY_WEB_PROBE engine=wkwebview loaded=1 served=<n> bridge=ok scale=<n>`.

- [x] **Step 1: Write failing tests** in `tests/web_engine.rs`: `wkwebview_protocol_rejects_traversal` (`omnilet://app/../secret` denied), `wkwebview_bridge_shim_maps_storage_get_set` (request JSON to Rust handler, response/error mapping), `wkwebview_body_clip_never_covers_topbar`, `wkwebview_probe_line_is_exact`; expected FAIL.
- [x] **Step 2: Implement** `WkWebViewBackend` (wry pinned with `os-webview`, mac-only dep and cfg), protocol/handler, init script shim, probe/snapshot/evaluate, body rect/visibility/focus; wire `--web-probe wkwebview`.
- [x] **Step 3: Verify** `cargo test -p omnilet-gallery --test web_engine`; macOS `./omnilet.sh gallery --web-probe wkwebview --web-dir build/gallery/web --hmi-dir build/gallery/hmi` exact line rc0; Linux `pixi run cargo test -p omnilet-gallery` compiles/uses CEF only; `pixi run cargo test -p omnilet-gallery --test mode_switch` unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(gallery): add WKWebView backend with storage bridge shim"`.

### Task 8: Web engine selector UI and independent retained state

**Files:**
- Modify: `crates/omnilet-gallery/src/shell.rs`
- Modify: `crates/omnilet-gallery/src/mode_router.rs`
- Modify: `crates/omnilet-gallery/src/backend.rs`
- Modify: `crates/omnilet-gallery/tests/shell_layout.rs`
- Create: `crates/omnilet-gallery/tests/engine_selector.rs`

**Interfaces:**
- Consumes: Task 5/7 engines; `WebBackendPort`.
- Produces: `WebEngineEntry { id, label, enabled, reason }`; platform probe: mac `[wkwebview(enabled,default), cef(enabled unless boot failed reason CEF_BOOT_FAILED)]`, Linux `[cef(enabled,default)]`; shell constants `ENGINE_BUTTON=UiRect::new(456,8,220,40)`, `ENGINE_OVERLAY_PANEL_X=456`, `ENGINE_OVERLAY_ENTRY_X=464`, overlay rows same as backend overlay; `ShellHit::EngineButton`, `ShellHit::EngineEntry(usize)`; overlays mutually exclusive; disabled click leaves active engine and sets status reason; each engine created lazily on first activation, hidden alive on deactivation, independent state, no sync, input/focus released on switch.

- [x] **Step 1: Write failing tests**: in `engine_selector.rs`: `engine_default_is_wkwebview_on_macos_cef_on_linux`, `disabled_engine_click_keeps_previous_engine_and_status_reason`, `engine_state_retained_across_switch_no_sync`, `engine_switch_releases_focus_and_input`, `web_probe_engine_entries_match_platform`; in `shell_layout.rs`: `engine_button_rect_is_456_8_220_40`, `engine_overlay_rows_match_pinned_geometry`, `overlays_are_mutually_exclusive`. Expected FAIL.
- [x] **Step 2: Implement** entries/selection/shell hit-test & rendering/overlays/state lifecycle.
- [x] **Step 3: Verify** `cargo test -p omnilet-gallery --test engine_selector --test shell_layout`; macOS `./omnilet.sh gallery --web-probe wkwebview --web-dir build/gallery/web --hmi-dir build/gallery/hmi` and `--web-probe cef` both exact lines rc0 (real window switching/state retention is verified in Task 17 smoke `state=ok`); Linux `pixi run cargo test -p omnilet-gallery --test shell_layout --test mode_switch` exact lines unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(gallery): add switchable engine selector with retained state"`.

### Task 9: macOS native clipboard backend (NSPasteboard)

**Files:**
- Create: `crates/omnilet-hmi-host/src/macos_clipboard.rs`
- Modify: `crates/omnilet-hmi-host/Cargo.toml` (macOS target `objc2-app-kit`/`objc2-foundation` pinned to locked-compatible versions), `Cargo.lock`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`, `crates/omnilet-hmi-host/src/clipboard.rs`
- Create: `crates/omnilet-hmi-host/tests/macos_clipboard.rs`

**Interfaces:**
- Consumes: `ClipboardBackend` contract, `HostClipboard`.
- Produces: `MacClipboardBackend::new()` (general pasteboard), `MacClipboardBackend::with_pasteboard_name(name: &str)` test constructor; read missing/non-UTF8 -> `ClipboardError::Unavailable("macos pasteboard has no text")`; write clears and sets public UTF-8 type; errors map to `ClipboardError`; Linux x11 backend unchanged.

- [x] **Step 1: Write failing tests** (`#[cfg(target_os="macos")]`): `macos_clipboard_roundtrip_named_pasteboard` (write/read unique name), `macos_clipboard_missing_text_fails_closed` (empty named pasteboard -> Unavailable error), `macos_clipboard_backend_selected_on_macos` (adapter wiring helper). Run `cargo test -p omnilet-hmi-host --test macos_clipboard`; expected FAIL.
- [x] **Step 2: Implement** NSPasteboard backend using objc2 APIs verified against docs; cfg-gate lib exports/mac target deps; keep Linux unchanged.
- [x] **Step 3: Verify** `cargo test -p omnilet-hmi-host --test macos_clipboard` PASS on macOS; Linux `pixi run cargo test -p omnilet-hmi-host` and fixed-X11 `EDIT_FOLLOWUP_SMOKE` line unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(hmi-host): add macOS NSPasteboard clipboard backend"`.

### Task 10: macOS Command keymap aliases

**Files:**
- Modify: `crates/omnilet-hmi-host/src/keymap.rs`
- Modify: `crates/omnilet-hmi-host/src/host_input.rs` (platform default selection hook)
- Modify: `crates/omnilet-gallery/src/native_view.rs` (use platform default keymap)
- Modify: `crates/omnilet-gallery/tests/native_view.rs` (mac/linux default expectations)

**Interfaces:**
- Consumes: existing `KeyChord`, `KeybindingSet::default_editing`, `HostInputAdapter`.
- Produces: `KeymapPlatform { Linux, Macos }`; `KeybindingSet::default_editing_for(platform)`; `default_editing()` delegates Linux (existing behavior unchanged); Macos adds Command (`super_key: true`) aliases for SelectAll/Undo/Redo/Copy/Cut/Paste/WordLeft/WordRight/DeleteWordLeft/DeleteWordRight while retaining all Ctrl bindings; unbound chords return None (swallowed, no panic).

- [x] **Step 1: Write failing tests** in `keymap.rs`/`native_view.rs`: `macos_default_keymap_binds_command_aliases` (all 10 actions resolve), `macos_default_keymap_keeps_ctrl_bindings`, `linux_default_keymap_has_no_command_aliases`, `unbound_command_chord_returns_none`; expected FAIL.
- [x] **Step 2: Implement** platform-aware defaults and adapter wiring on mac.
- [x] **Step 3: Verify** `cargo test -p omnilet-hmi-host`; `cargo test -p omnilet-gallery --test native_view`; Linux `pixi run cargo test -p omnilet-hmi-host` and fixed-X11 eleventh line unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(hmi-host): add macOS Command keymap aliases"`.

### Task 11: macOS input helper and winit IME path

**Files:**
- Create: `scripts/macos_input.swift`
- Create: `scripts/build_macos_input.sh`
- Modify: `scripts/test_gallery_macos_cli.sh` (helper build/status assertions)
- Modify: `crates/omnilet-hmi-host/src/winit_input.rs` (IME preedit/commit/cursor mapping fixes if measured gaps; add tests)

**Interfaces:**
- Consumes: ApplicationServices CGEvent/AXIsProcessTrusted, Carbon TIS APIs, winit `Ime` events.
- Produces: `scripts/build_macos_input.sh` compiles `scripts/macos_input.swift` to `build/gallery/macos_input` and fails `GALLERY_ERROR preflight MACOS_INPUT_HELPER_BUILD_FAILED`; helper protocol per Ruled scope (status/click/key/chord/ime-select/ime-restore/text JSON); winit_input maps IME preedit (text, optional cursor range), commit, enabled/disabled events to `HostImeEvent` with pinned unit tests.

- [x] **Step 1: Write failing tests**: shell test compiles helper and checks `build/gallery/macos_input status` returns JSON with keys `axTrusted`, `inputSource`, `sources` and rc0; Rust unit tests `winit_ime_preedit_cursor_and_commit_map_to_host_events`, `winit_ime_disabled_cancels_preedit` (if missing behavior, fail first). Run `bash scripts/test_gallery_macos_cli.sh`; `cargo test -p omnilet-hmi-host winit_ime`; expected FAIL.
- [x] **Step 2: Implement** Swift helper with TIS select/restore and CGEvent posting, AX preflight (`status` reports false; event commands exit 3 with `{"error":"AX_TRUSTED_MISSING"}`), JSON errors; compile script; fix winit_input mapping gaps.
- [x] **Step 3: Verify** `bash scripts/build_macos_input.sh` rc0; `./build/gallery/macos_input status` shows `axTrusted:true` and an enabled `com.apple.inputmethod.SCIM.ITABC` source on this machine; `cargo test -p omnilet-hmi-host winit_ime` PASS; Linux unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(macos): add input helper and winit IME mapping"`.

### Task 12: HiDPI — scale-aware renderer and session

**Files:**
- Modify: `crates/omnilet-hmi-render/src/renderer.rs`
- Modify: `crates/omnilet-hmi-host/src/session.rs`
- Create: `crates/omnilet-hmi-render/tests/scale.rs`

**Interfaces:**
- Consumes: `DisplayList`, `FontRegistry`, `DynamicSession`, `PixelFrame`.
- Produces: `rasterize_pixels_with_fonts_scaled(list, fonts, scale)` and `rasterize_with_fonts_scaled(list, fonts, scale)` with scale finite >0, physical dimension round(logical*scale), scale=1.0 delegating byte-identically; `DynamicSession::load_with_scale(script, viewport, scale)` keeps logical viewport/hit-test/editor/caret/IME cursor and stores physical pixel frames/damage conversion; existing `load` delegates scale=1.0.

- [x] **Step 1: Write failing tests** `crates/omnilet-hmi-render/tests/scale.rs`: `scale_one_matches_existing_raster_byte_identical` (compare against `rasterize_with_fonts` sha/files), `scale_two_dimensions_are_logical_times_two`, `scale_two_rejects_zero_negative_nonfinite`; session tests `session_scale_two_damage_rect_maps_to_physical_pixels`, `session_scale_two_logical_caret_and_ime_area_unchanged`. Expected FAIL.
- [x] **Step 2: Implement** scaled raster path (Skia canvas scale transform, logical ops unchanged) and session scale threading; keep scale=1 legacy exact.
- [x] **Step 3: Verify** `cargo test -p omnilet-hmi-render`; `cargo test -p omnilet-hmi-host`; Linux goldens unchanged via `pixi run check-goldens` / `pixi run cargo test -p omnilet-hmi-render`.
- [x] **Step 4: Commit** `git commit -m "feat(hmi-render): add scale-aware raster and session pixels"`.

### Task 13: HiDPI — GPU surface physical sizing and presenter

**Files:**
- Modify: `crates/omnilet-hmi-host/src/gpu_surface.rs` (created in Task 3)
- Modify: `crates/omnilet-hmi-host/src/gpu.rs`
- Modify: `crates/omnilet-gallery/src/presenter.rs`
- Create: `crates/omnilet-gallery/tests/hidpi.rs`

**Interfaces:**
- Consumes: Task 12 scaled rasters; winit `Window::scale_factor()`/`inner_size()`.
- Produces: `GpuSurface::Window { window, logical_width, logical_height, scale_factor }` (physical width/height = logical * scale; surface config from `window.inner_size()` physical pixels); `GalleryPresenter::attach_window(window, backend, display, scale)` accepts physical frames and reports physical composition; scale=1 behavior unchanged.

- [x] **Step 1: Write failing tests** `crates/omnilet-gallery/tests/hidpi.rs`: `gpu_surface_physical_size_is_logical_times_scale`, `presenter_compose_scale_two_keeps_topbar_height_physical_112`; expected FAIL.
- [x] **Step 2: Implement** physical surface sizing and presenter scale parameter; no shell/main change yet.
- [x] **Step 3: Verify** `cargo test -p omnilet-hmi-host`; `cargo test -p omnilet-gallery --test hidpi`; Linux existing tests/outputs unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(hmi-host): size GPU surface and presenter by backing scale"`.

### Task 14: HiDPI — shell composition and ready-line scale

**Files:**
- Modify: `crates/omnilet-gallery/src/shell.rs`
- Modify: `crates/omnilet-gallery/src/main.rs`
- Modify: `crates/omnilet-gallery/tests/hidpi.rs`

**Interfaces:**
- Consumes: Task 12 `rasterize_with_fonts_scaled`; Task 13 presenter scale.
- Produces: `Shell::render_frame_scaled(&self, fonts, scale) -> Result<Vec<u8>, String>` (physical width/height; top bar physical height 56*scale), `render_frame` delegates scale=1; `GALLERY_READY` prints `scale=<n>` via canonical decimal formatter; main passes `window.scale_factor()` to presenter/shell.

- [x] **Step 1: Write failing tests** in `crates/omnilet-gallery/tests/hidpi.rs`: `shell_scale_two_frame_is_2048x1536`, `ready_line_includes_scale`; expected FAIL.
- [x] **Step 2: Implement** scaled shell render, canonical scale formatting helper, main wiring.
- [x] **Step 3: Verify** `cargo test -p omnilet-gallery --test hidpi --test shell_layout`; Linux existing tests/outputs unchanged; mac real run later verifies Retina 2x frame dimensions.
- [x] **Step 4: Commit** `git commit -m "feat(gallery): compose physical frames at backing scale"`.

### Task 15: HiDPI — CEF OSR device scale and web probe scale

**Files:**
- Modify: `crates/omnilet-cef/src/osr.rs`
- Modify: `crates/omnilet-cef/src/lib.rs` (boot/open APIs)
- Modify: `crates/omnilet-gallery/src/web_view.rs`
- Create: `crates/omnilet-gallery/tests/osr_scale.rs`

**Interfaces:**
- Consumes: CEF 154 `CefWindowInfo.device_scale_factor` binding, OSR `OsrFrame`.
- Produces: `BootOptions { device_scale_factor: f32, .. }` (default 1.0) honored when creating the windowless browser; OSR paint buffer/bounds physical at `logical * scale`; existing frame conversion accepts physical dimensions; gallery passes window scale; `--web-probe` and ready lines print actual `scale=<n>`.

- [x] **Step 1: Write failing tests** `crates/omnilet-gallery/tests/osr_scale.rs`: `osr_device_scale_defaults_to_one`, `osr_frame_physical_dimensions_scale_two`, `osr_invalid_scale_rejected`; expected FAIL.
- [x] **Step 2: Implement** device-scale plumbing verified against CEF bindings (no guessed API), gallery wiring.
- [x] **Step 3: Verify** `cargo test -p omnilet-cef`; `cargo test -p omnilet-gallery --test osr_scale`; macOS `./omnilet.sh gallery --web-probe cef ...` line contains `scale=2` on Retina; Linux `pixi run cargo test -p omnilet-cef` and fixed-X11 CEF smoke unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(cef): support HiDPI device scale in OSR"`.

### Task 16: macOS `--check` stages and pinned output contract

**Files:**
- Create: `crates/omnilet-gallery/src/smoke_macos.rs` (extract mac stages from `smoke.rs` to stay <=800 lines)
- Modify: `crates/omnilet-gallery/src/smoke.rs`, `crates/omnilet-gallery/src/main.rs`
- Modify: `crates/omnilet-gallery/tests/check_mode.rs`

**Interfaces:**
- Consumes: engine selector/backends/probes/scale.
- Produces: macOS `--check` emits exact ordered lines from Ruled scope (`GALLERY_NATIVE ...`, `GALLERY_DISPLAY logical=1024x768 scale=<n> physical=<W>x<H> topbar=<T>`, per-engine `GALLERY_WEB ...`, `GALLERY_BACKENDS ...`, `GALLERY_CHECK ok scale=<n>`); fails closed with pinned tokens when engine unavailable/boot failure or when native body frame (1024x712*scale), CEF OSR frame, or WKWebView snapshot physical dimensions differ (`GALLERY_ERROR render SCALE_DIMENSION_MISMATCH`); Linux `run_check` and output lines unchanged.

- [x] **Step 1: Write failing tests** `check_mode.rs`: `macos_check_lines_are_exact_in_order` (fake engines with fixed served counts and physical frames 2048x1424 at scale 2), `macos_check_display_line_scale_two_is_2048x1536_topbar_112`, `macos_check_fails_closed_when_cef_unavailable` -> exit nonzero + `GALLERY_ERROR web_engine CEF_BUNDLE_MISSING`, `macos_check_fails_closed_on_wkwebview_unavailable`, `macos_check_fails_closed_on_frame_dimension_mismatch` -> `GALLERY_ERROR render SCALE_DIMENSION_MISMATCH`, `linux_check_lines_unchanged`. Expected FAIL.
- [x] **Step 2: Implement** mac check stages, display/dimension verification, exact formatting; cfg-separate Linux path.
- [x] **Step 3: Verify** `cargo test -p omnilet-gallery --test check_mode`; macOS `./omnilet.sh gallery --check` rc0 with exact lines including `GALLERY_DISPLAY ... scale=2 physical=2048x1536 topbar=112`; `OMNILET_TEST_CEF_BOOT_FAIL=1 ./omnilet.sh gallery --check` fails closed with `GALLERY_ERROR web_engine CEF_BOOT_FAILED`; Linux fixed-X11 `--check` exact 4 lines unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(gallery): add macOS check stages and output contract"`.

### Task 17: macOS `--smoke` with CGEvent and real IME

**Files:**
- Modify: `crates/omnilet-gallery/src/smoke_macos.rs`
- Modify: `crates/omnilet-gallery/src/main.rs`
- Modify: `crates/omnilet-gallery/tests/window_smoke_contract.rs`
- Modify: `scripts/run_gallery.sh` (Darwin smoke prebuilds `build/gallery/macos_input` via Task 11 script and sets `OMNILET_MACOS_INPUT_HELPER` default)

**Interfaces:**
- Consumes: Task 11 helper protocol, Task 16 mac stages, Task 8 selector/state.
- Produces: `./omnilet.sh gallery --smoke` real `.app` window scenario Native -> WKWebView -> CEF -> Native; 7 sections clicked via helper `click` at window-relative positions (helper resolves frontmost window bounds via CGWindowList/AX; fail `GALLERY_ERROR smoke WINDOW_NOT_FOUND` if absent); preflight `helper status` requires `axTrusted:true` else `GALLERY_ERROR input AX_TRUSTED_MISSING`; real IME stage selects `com.apple.inputmethod.SCIM.ITABC`, types `n i`, waits preedit non-empty + caret exact, presses space, requires CJK commit + caret advance, restores input source in all exits and missing source -> `GALLERY_ERROR ime INPUT_SOURCE_MISSING`; clipboard set/get via helper chord cmd+c/v and direct pasteboard assertion; Ctrl and Cmd keymap chord checks; real native edit closure: helper chords select-all/copy/cut/paste/word-left/word-right/undo/redo with probe text/caret assertions; real engine state retention: WKWebView changes page state (buttons increment + input echo), switch to CEF and assert CEF starts at its own state and does not receive WKWebView state, change CEF, switch back and assert WKWebView state retained, then Native round-trip and both retained; success exact `GALLERY_WINDOW_SMOKE native=ok web=ok cef=ok toggle=ok sections=7 caret=exact edit=ok state=ok ime=ok clipboard=ok keymap=ok input=cgevent scale=<n>`; releases keys/buttons on failure; candidate screenshot evidence best-effort recorded.

- [x] **Step 1: Write failing tests** in `window_smoke_contract.rs`/unit fakes: `macos_smoke_success_line_is_exact`, `smoke_fails_closed_without_ax_trust` (fake helper status `axTrusted:false` -> `GALLERY_ERROR input AX_TRUSTED_MISSING`), `smoke_fails_closed_without_scim_source` (fake helper sources missing -> `GALLERY_ERROR ime INPUT_SOURCE_MISSING`), `smoke_fails_closed_with_cef_boot_fault` (fault hook -> `GALLERY_ERROR web_engine CEF_BOOT_FAILED`), `smoke_releases_inputs_on_failure`, `smoke_engine_state_independent_and_retained` (fake engines WKWebView/CEF state tracker; failed assertion -> `GALLERY_ERROR smoke STATE_ASSERTION_FAILED`), `smoke_edit_closure_sequence_assertions` (edit closure probe expectations; failed assertion -> `GALLERY_ERROR smoke EDIT_ASSERTION_FAILED`), `smoke_assertion_failure_tokens_are_exact` (`IME_ASSERTION_FAILED`, `CLIPBOARD_ASSERTION_FAILED`, `KEYMAP_ASSERTION_FAILED`). Expected FAIL.
- [x] **Step 2: Implement** smoke stages, helper integration (env override for fake helper in tests), engine state retention/no-sync assertions, edit closure/clipboard/keymap/IME assertions and cleanup.
- [x] **Step 3: Verify** `cargo test -p omnilet-gallery --test window_smoke_contract`; macOS `./omnilet.sh gallery --smoke` rc0 exact success line repeated 3 times, fake-helper failure tests pass, `OMNILET_TEST_CEF_BOOT_FAIL=1 ./omnilet.sh gallery --smoke` fails with `GALLERY_ERROR web_engine CEF_BOOT_FAILED`; Linux fixed-X11 `--smoke` exact line repeated 3 times unchanged.
- [x] **Step 4: Commit** `git commit -m "feat(gallery): add macOS CGEvent smoke with real IME"`.

### Task 18: macOS engine-aware visual parity gate

**Files:**
- Modify: `scripts/gallery_parity.py`
- Create: `scripts/test_gallery_parity_macos.py`
- Modify: `crates/omnilet-gallery/src/web_wkwebview.rs` (real snapshot/layout dump support)
- Modify: `crates/omnilet-gallery/src/main.rs` (`--dump-layout <id> <path>`)

**Interfaces:**
- Consumes: Task 7 probe/snapshot + JS evaluate; Task 13/14/15 scale frames; existing `gallery_parity.py` `diff_node`/`pixel_equal_percent`.
- Produces: mac path runs `wkwebview` and `cef` engines in order; asks gallery for layout dump JSON via `--dump-layout` and frames via snapshot/probe; compares with `diff_node` exact rules and >=95% normalized pixel equality after box-average downscale for scale 2; prints `GALLERY_PARITY engine=<id> pixel_min=<x.xx>% state_pixel_min=<x.xx>%` and final `GALLERY_PARITY ok`; report JSON records `engine`, `scale_measured`, `native_frame` and `engine_frame` physical dimensions, `pixel_min`, `state_pixel_min`, masks, passes; planted-red test shifts style 8px and must fail; writes JSON report to `docs/plans/mac-gallery-parity/evidence/visual-parity-macos.json`; first real measurement below 95% fails and must be fixed by style/font/engine alignment or an explicitly reviewed mask (never silent threshold reduction); Linux default path unchanged (`Playwright Chromium`, existing output).

- [x] **Step 1: Write failing tests** `scripts/test_gallery_parity_macos.py`: `test_shifted_style_fails_structure_and_pixels` (planted-red comparator fixture), `test_scale_two_box_average_downscale_is_deterministic`, `test_macos_parity_report_schema` (requires engine/scale_measured/native_frame/engine_frame/pixel_min/state_pixel_min/masks/passed keys and physical dimensions matching scale), `test_below_95_percent_is_rejected_without_mask_policy`; expected FAIL.
- [x] **Step 2: Implement** mac dumps/snapshot transport and comparator branch with pinned thresholds, physical dimension checks, report fields and threshold policy; keep Linux branch unchanged.
- [x] **Step 3: Verify** `python3.10 -m unittest scripts/test_gallery_parity_macos.py` PASS; macOS `python3.10 scripts/gallery_parity.py` rc0 prints engine lines with both engines >=95%, report JSON records `scale_measured=2` and frame dimensions `2048x1424` (native/CEF/WKWebView normalized evidence), writes evidence JSON; any engine below 95% fails with `GALLERY_ERROR parity ...`; Linux `pixi run gate-gallery-parity` unchanged.
- [x] **Step 4: Commit** `git commit -m "test(gallery): add macOS engine-aware visual parity gate"`.

### Task 19: Aggregate macOS acceptance runner, evidence, docs, and closeout

**Files:**
- Create: `scripts/accept_macos_gallery.py`
- Create: `scripts/test_accept_macos_gallery.py`
- Modify: `docs/modules/hmi-host.md`, `docs/modules/mobile.md` (sync stale Known limits), `.agents/memorys/status.md`, `docs/plans/README.md`
- Create: `docs/plans/mac-gallery-parity/evidence/` tracked logs/reports/screenshots

**Interfaces:**
- Consumes: all tasks, Automated Test Acceptance matrix.
- Produces: `scripts/accept_macos_gallery.py` runs every Automated Test Acceptance matrix row on macOS in order: `bash -n omnilet.sh scripts/run_gallery.sh scripts/build_gallery_macos_app.sh scripts/build_macos_input.sh scripts/test_gallery_macos_cli.sh`; `bash scripts/test_gallery_macos_cli.sh`; `cargo test -p omnilet-cef`; `cargo test -p omnilet-hmi-render`; `cargo test -p omnilet-hmi-host`; `cargo test -p omnilet-gallery`; `bash scripts/build_gallery_macos_app.sh`; `bash scripts/build_macos_input.sh`; `./build/gallery/macos_input status` (assert `axTrusted:true` + SCIM source); `./omnilet.sh gallery --list-backends` (metal enabled, `WEB_ENGINE id=wkwebview ... default=1`, `WEB_ENGINE id=cef ... enabled`); `./omnilet.sh gallery --web-probe wkwebview ...` and `--web-probe cef ...` exact lines; `./omnilet.sh gallery --check` exact ordered lines + `GALLERY_DISPLAY` physical dimensions; `./omnilet.sh gallery --smoke` 3x exact success line; `python3.10 -m unittest scripts/test_gallery_parity_macos.py`; `python3.10 scripts/gallery_parity.py` both engines >=95% + evidence JSON; fault injections `OMNILET_TEST_CEF_BOOT_FAIL=1` on `--web-probe cef`/`--check`/`--smoke`/`--list-backends` (fail-closed or degradation lines); fake-helper failure cases are covered by `cargo test -p omnilet-gallery --test window_smoke_contract`; `python3.10 -m unittest scripts/test_accept_macos_gallery.py`; doc/memory gates (`language-gate`, `check-memory-budget`, `check-numbering`, `gate-citations`, `gate-ruling-evidence`, `gate-memory-ledger`). Writes `docs/plans/mac-gallery-parity/evidence/acceptance-report.json`; prints exact final line `GALLERY_MACOS_ACCEPTANCE ok scale=<n>` only when all stages pass, otherwise exits nonzero with `GALLERY_ERROR acceptance <STAGE>`; records platform scope (`x86_64`, macOS version, scale actual) and declares unverified environment limits (1x non-Retina real display, arm64, other OS versions).

- [x] **Step 1: Write failing tests** `scripts/test_accept_macos_gallery.py`: `test_validator_accepts_exact_linux_and_mac_lines` (fixture strings for both platforms), `test_validator_rejects_missing_or_reordered_mac_lines`, `test_display_line_scale_dimensions_checked` (`scale=2 physical=2048x1536 topbar=112`, mismatch `SCALE_DIMENSION_MISMATCH`), `test_failure_line_validation_and_acceptance_stage_names`, `test_acceptance_report_schema` (stage list/status/scale/unverified declarations). Run `python3.10 -m unittest scripts/test_accept_macos_gallery.py`; expected FAIL.
- [x] **Step 2: Implement** `scripts/accept_macos_gallery.py` as the single macOS acceptance entry point with the above checks/fault injections/evidence output and platform-scope declarations; no Linux path change.
- [x] **Step 3: Verify** `python3.10 -m unittest scripts/test_accept_macos_gallery.py` PASS; `python3.10 scripts/accept_macos_gallery.py` rc0 writes `evidence/acceptance-report.json` and prints exact `GALLERY_MACOS_ACCEPTANCE ok scale=<n>`; injected-failure fixtures produce `GALLERY_ERROR acceptance <STAGE>`.
- [x] **Step 4: Record evidence/sync docs** under `docs/plans/mac-gallery-parity/evidence/` (acceptance report + all command logs, probes, check/smoke 3x lines, parity report with planted-red output, HiDPI scale-2 frames/screenshots, candidate-window best-effort note, environment-limit declaration); sync `hmi-host.md`, `mobile.md` stale Known limits, status, plan header, README; run `python3.10 scripts/language-gate.py`, `python3.10 scripts/check-memory-budget.py`, `python3.10 scripts/check-numbering.py`, `python3.10 scripts/gate-citations.py`, `python3.10 scripts/gate-ruling-evidence.py`, `python3.10 scripts/gate-memory-ledger.py`.
- [x] **Step 5: Verify Linux regression + commit/archive** (Linux regression green on Ubuntu host 2026-12-29): `pixi run ci-all` 0 red / 24 check tasks, `pixi run accept-mvp` pass, fixed-X11 gallery `--check` and 3x `--smoke` exact lines, `gate-gallery-parity` green; fixed Linux smoke regression from macOS sRGB change (`SURFACE_VIEW_FORMATS` on llvmpipe) by guarding non-sRGB surface views behind adapter downlevel capability (test `srgb_surface_keeps_default_view_without_surface_view_formats`); evidence `evidence/linux-regression.log`; plan already archived, index/status synchronized.

## Self-review status

- **Spec coverage**: every Ubuntu parity capability maps to Task 0-19 and a row in the Automated Test Acceptance matrix, or is named non-goal (AT-SPI/NSAccessibility bridge, notarization/App Store, real WebGL/WebGPU, cross-mode/engine state sync, DisplayList changes, Windows/macOS standard container beyond hooks). Adjudications D56 1-9, D57 review 1-6 and D58 post-review corrections 1-2 are all reflected above; acceptance gaps closed: consolidated matrix, single aggregate runner covering every matrix row, real state retention/no-sync and edit-closure assertions, Retina physical-dimension assertions, CEF degradation fault injection, threshold policy, platform-scope declaration, smoke failure tokens, wry `os-webview` feature correction, task split with hard 5-file cap, and Task 3 verification moved off the raw binary.
- **Test-first**: every task names exact failing tests/assertions/commands before implementation; Tasks 0-19 each name concrete files and exact interfaces.
- **Command reality**: Linux commands use existing `pixi.toml` tasks (`ci-all`, `accept-mvp`, `gate-gallery-parity`, `test-unit`, `lint`, `check-goldens`); macOS commands use native host commands per D52 card 1 and scripts created in Tasks 0/1/4/11/19.
- **Ordering**: Tasks 0-2 deliver build preflight + flag forwarding + compile skeleton; Task 3 Metal probe verified by cargo tests only (real `.app` list-backends in Task 5); Tasks 4-7 deliver CEF helper/bundler/boot/probe and the capability-aware WebBackendPort + wry WKWebView; Tasks 5/7 verify via `--web-probe` (available from Task 2), not via later `--check`/`--smoke`; Tasks 16/17 deliver full check/smoke last; no task references a command produced later.
- **File caps**: Task 3 extracts `gpu_surface.rs`; Task 16 creates `smoke_macos.rs`; Task 2 cfg-gates X11-only modules before mac tests run; Tasks 4/5/7/13/14 split so no task exceeds 5 files/5 steps.
- **Open decisions**: none; execution gate remains NOT opened until user approval.
