# macOS Gallery Parity Implementation Plan

> Status: ⏳ planned | opened 2026-12-28 | Adjudications 1-9 ruled by user on 2026-12-28; execution gate: **NOT opened**
> Goal: Bring `./omnilet.sh gallery` on macOS to full user-visible parity with the Ubuntu gallery: the same single window, native top bar, 7-section body, Native/Web switching, probe-driven backend/engine selectors, platform-native Web engine (WKWebView via wry) as default with CEF OSR kept as a switchable comparison engine, macOS native clipboard/Command-key/winit-IME behavior, Retina-quality rendering, and equivalent `--check` / `--smoke` / visual-parity evidence.
> Attachments: none — PLAN.md only. Evidence directory `docs/plans/mac-gallery-parity/evidence/` is created during execution.
> Rulings: D56 (2026-12-28, this round's 9-card adjudication record), D18 (Linux standard = CEF; Windows/macOS = wry), D28 (plan shape), D33/C4 (English-only docs), C2 (no circled glyphs), C11 (decision-lenses web search), D51 (B/C/D positioning), D52 card 1 (macOS lane uses native commands; `pixi.toml` stays `linux-64`), D55/Track H D1-D11, archived `docs/plans/_archive/hmi-gallery-demo/PLAN.md` (Adjudications 1-6).
> Program authority: `docs/modules/hmi-host.md` HMI gallery section; archived `hmi-gallery-demo` plan.

## Global Constraints

- Edition 2024; Linux gates stay `pixi run cargo test --workspace`, `pixi run cargo clippy --workspace --all-targets -- -D warnings`; macOS lane uses native host commands per D52 card 1 (`cargo`, `pnpm`, `python3.10`, `swift`, `bash`, plus `xcrun`/`xcodebuild` where needed).
- `pixi.toml` `platforms` stays `["linux-64"]`; no `osx-64` entry; no new pixi tasks required for macOS.
- Linux behavior and exact pinned outputs stay unchanged: fixed-X11 `--check`, `--smoke`, `--list-backends`, Chrome parity gate, D1-D11 smoke lines, existing gallery tests.
- D52 card 1 / D18: Linux standard mode and Linux gallery Web engine remain CEF; macOS default Web engine is WKWebView via wry, with CEF OSR selectable as comparison.
- Display scale: logical layout stays 1024x768 (top bar 56px, body 1024x712); macOS renders physical pixels at the window backing scale factor (Retina 2x) for all three stacks; scale=1 keeps Linux pixel hashes and outputs byte-identical; visual parity compares geometry/style/text in logical pixels and pixels after scale normalization.
- English-only tracked docs (D33/C4); no circled-number glyphs (C2); plan shape D28.
- Files touched stay <= 800 lines; extract modules when needed; format only touched leaf files with `rustfmt --edition 2024 --config skip_children=true <file>`, never workspace-wide `cargo fmt`.
- No new DisplayList ops or version (D55); no new compiler template/CSS features; no cross-mode or cross-engine state synchronization (gallery Adjudication 6 + Adjudication 4); no real WebGL/WebGPU content; no notarization/App Store distribution in this plan (local dev `.app` bundle only).
- New dependencies pinned to exact versions compatible with winit 0.30.13 / raw-window-handle 0.6 and recorded in `Cargo.lock` in the same commit; verify upstream docs/source before coding (`source-driven-development`).
- CEF on macOS must follow the official app-bundle structure: a main `.app` with `Contents/Frameworks/Chromium Embedded Framework.framework` and separate Helper app executables; the single-executable process model is not supported on macOS.
- Memory ledgers stay within the 18000-token budget; status.md changes are minimal and dated.

## Review Focus

1. **Focus and stuck input on mode/engine switch** — switching Native -> Web -> CEF -> Native must release held keys/buttons, clear modifiers/preedit, hide the WKWebView subview and CEF frame, and route later input only to the active view; test in `mode_switch` and the real smoke.
2. **WKWebView subview geometry and clipping** — the native web view must occupy exactly the 1024x712 body below the 56px top bar at every backing scale, never cover the top bar, and map clicks/keys to body coordinates; unit test rect/clip conversion and assert in `--smoke`.
3. **CEF helper/framework not found** — launching the CEF comparison from a raw cargo binary or missing helper bundle must fail closed with named `GALLERY_ERROR` and fall back or exit nonzero, never silently show a blank Web area; test both `.app` launch and raw binary.
4. **Fail-open clipboard or permissions** — if macOS pasteboard access fails, real IME input source cannot be selected/restored, or synthetic-input accessibility trust is absent, the operation must report the error / fail the smoke preflight, never pretend success; test failure mapping and preflight.
5. **False-green visual parity / Retina mismatch** — WKWebView/CEF/native comparisons must use real engine output, normalize backing scale (logical geometry/style/text, scale-normalized pixels), keep a planted-red proof, and preserve scale=1 legacy hashes; test a deliberately shifted style fails and scale=1 outputs are unchanged.
6. **Linux regression** — all Linux pixi tasks, fixed-X11 gallery outputs, CEF default engine, backend table, and scale=1 hashes remain byte-for-byte compatible; verify on Linux with `pixi run ci-all` and fixed-X11 gallery commands.

## Current baseline (measured 2026-12-28)

- `./omnilet.sh gallery` fails on macOS with `Error: unsupported-platform` because `omnilet.sh` execs `pixi run` and `pixi.toml` declares only `linux-64` (D52 card 1). `scripts/run_gallery.sh` additionally requires `target/debug/libcef.so`, sets `LD_LIBRARY_PATH`, and unsets `DBUS_SESSION_BUS_ADDRESS` (Linux assumptions).
- `omnilet-gallery` hard-depends on `omnilet-cef` and uses `CefBackend` OSR for Web mode (`crates/omnilet-gallery/src/web_view.rs`). `omnilet-cef` boots CEF in-process with early `--type=` child handling; the official macOS model requires separate Helper app executables, and no macOS bundle/boot path exists yet.
- Backend table (`crates/omnilet-gallery/src/backend.rs`) marks `metal` disabled with reason "not available on Linux host"; `PresentBackend` in `crates/omnilet-hmi-host/src/gpu.rs` has `Auto|Vulkan|Gl` only.
- `crates/omnilet-hmi-render` (skia-safe 0.159.0) and `crates/omnilet-hmi-host` (wgpu 31.0.1, winit 0.30.13) compile on this macOS x86_64 host; `pnpm --dir compiler exec tsx compiler/src/cli.ts --dir examples/hmi-gallery --out ... --target web|hmi` builds both packages with rc=0.
- `crates/omnilet-gallery` currently stops in `cef-dll-sys` CMake configuration on macOS only because PATH resolves `ninja` to an unconfigured mise shim; the CEF 154 macOS x86_64 binary distribution was downloaded under `target/debug/build/cef-dll-sys-*/out/cef_macos_x86_64` (contains `Chromium Embedded Framework.framework`, CMake rules, includes).
- Host platform integration: `omnilet-hmi-host` has `x11_clipboard` only; `smoke.rs`/`xtest_smoke.rs` are X11-specific; `--check` and `--smoke` contracts are Linux-only; `scripts/gallery_parity.py` drives Playwright Chromium as web proxy.
- Workspace `Cargo.lock` has no `wry`; crates.io latest `wry = 0.58.2` (checked 2026-12-28, Rust >= 1.92, local Rust 1.96.1). `Cargo.lock` already has `objc2` 0.5.3/0.6.5, `objc2-app-kit` 0.2.2; wry 0.58.2 source provides `with_custom_protocol`, `with_ipc_handler`, `evaluate_script*`, `set_bounds`, `set_visible`.
- Display: built-in Retina LCD, physical 3072x1920, UI 1920x1080; `gpu.rs` window surface currently configures fixed width/height without scale factor; HMI renderer rasterizes at 1x.
- macOS environment: `AXIsProcessTrusted()` measured `true` (2026-12-28); `defaults read com.apple.HIToolbox AppleEnabledInputSources` lists `com.apple.inputmethod.SCIM` / `SCIM.ITABC` Pinyin input source alongside US keyboard layout.
- `Cargo.toml` workspace has 11 crates; touch points are `omnilet-gallery`, `omnilet-hmi-host`, `omnilet-hmi-render`, `omnilet-cef`.

## Parity matrix (Ubuntu gallery target vs macOS target)

| Capability | Ubuntu (current) | macOS target |
|---|---|---|
| Launch | `./omnilet.sh gallery` via pixi | `./omnilet.sh gallery` Darwin dispatch to native `bash scripts/run_gallery.sh`, launching the `.app` bundle |
| Window / top bar | winit 1024x768, 56px native top bar, mode buttons, backend selector | same layout/controls; backend selector enables Metal |
| Native body | DynamicSession + skia-safe CPU raster + wgpu Vulkan/GL | same DynamicSession + skia-safe raster at backing scale + wgpu Metal |
| Web body default | CEF OSR (Linux standard direction per D18) | WKWebView via wry (platform-native default), same compiled web package and `omnilet://` serving |
| Web body comparison | n/a (Linux only has CEF) | CEF OSR selectable in top bar / `--web-engine cef`, same behavior as Ubuntu |
| Engine state | n/a | each engine independently loads on first entry, stays alive hidden, no cross-engine sync |
| Platform clipboard | X11 CLIPBOARD/UTF8_STRING backend | native NSPasteboard backend via `objc2-app-kit` |
| Keyboard shortcuts | Ctrl-based keybinding layer | Ctrl parity + macOS Command aliases in platform-default keymap |
| IME | winit XIM/ibus/libpinyin fixed-X11 smoke | winit macOS IME path + automated real input-method smoke via system input source switch/restore |
| Accessibility | logical DisplayList snapshot only (AT-SPI non-goal) | same logical snapshot (no NSAccessibility bridge required for parity) |
| `--list-backends` | vulkan/gl enabled if probed; metal/dx12 disabled with reason | Metal enabled by probe; platform-unavailable entries disabled with reason |
| `--check` | native 7-section/input/edit + CEF web painted/served/click/key + backends | native + web checks for WKWebView default and CEF comparison + backends |
| `--smoke` | real X11 window + XTEST synthetic input, exact success line | real macOS window + CGEvent system-level synthetic input with accessibility preflight, exact success line |
| Visual parity gate | Chromium web proxy vs native across 7 sections/10 states | real WKWebView and CEF engine output vs native, logical geometry/style/text strict + scale-normalized pixels; Linux gate unchanged |
| HiDPI | 1x logical == physical | logical 1024x768 layout; physical pixels at window backing scale across native/CEF/WKWebView; scale=1 unchanged |
| Build artifacts | Linux binary + CEF runtime in repo | macOS `.app` bundle with framework + separate Helper apps; package outputs unchanged |

## Adjudication record (2026-12-28, user-adjudicated one by one)

| # | Decision | Ruling | Key note |
|---|---|---|---|
| 1 | Web engine policy on macOS | A | Default WKWebView (platform-native), CEF OSR selectable comparison, Linux stays CEF |
| 2 | WKWebView integration library | A | wry 0.58.2 pinned in macOS target dependencies; no hand-written objc2 WebKit layer |
| 3 | CEF comparison packaging/boot on macOS | A | Always launch from `.app` with framework + 5 separate Helper apps; CEF initialized early before the event loop like Linux; CEF failure degrades visibly to WKWebView-only |
| 4 | Web engine switch state | A | Each engine independently retains its own page state; first entry loads, hidden engine stays alive; no cross-engine sync |
| 5 | macOS platform clipboard backend | A | Native NSPasteboard via `objc2-app-kit`; named-pasteboard unit tests; Linux X11 backend unchanged |
| 6 | macOS keyboard shortcut mapping | A | Keep Ctrl bindings and add Command aliases in macOS default keymap |
| 7 | macOS IME scope and proof | A | Full winit macOS IME path + automated real system input-method smoke (TIS input-source switch/restore; fail closed if input source/permission unavailable) |
| 8 | macOS `--smoke` real input method | A | CGEvent system-level synthetic input with `AXIsProcessTrusted` preflight; no Xcode UI test target; no in-process-only shortcut |
| 9 | macOS visual-parity baseline and backing-scale policy | B | Full HiDPI: all stacks render physical pixels at backing scale; logical 1024x768 layout; geometry/style/text strict logical comparison + scale-normalized pixel gate with per-engine baselines; scale=1 Linux unchanged |

## Ruled scope and constraints

- **Single window**: 1024x768 logical window, native top bar 56px always wgpu-rendered, body 1024x712; native body via Metal; web body via WKWebView native subview clipped to body or CEF OSR pixel frame composited into the body.
- **Web engine policy**: top bar selector shows available Web engines on the running host; macOS lists WKWebView (default) and CEF (comparison); Linux lists CEF only. Explicit `--web-engine <wkwebview|cef>` CLI override; unavailable engine is disabled with named reason; selection failure falls back visibly and never reports success silently.
- **Engine state (Adjudication 4)**: each engine independently loads on first entry, retains its own page state across switches, hidden instances are suspended/released from input focus; no cross-engine state synchronization; tests cover state preservation and no hidden sync.
- **CEF comparison (Adjudication 3)**: macOS gallery runs from a `.app` bundle with framework and 5 separate Helper app executables; CEF initialized early in-process before the event loop mirrors Linux Adjudication 5 A; missing/invalid bundle or boot failure degrades visibly to WKWebView-only (interactive) or fails closed (`--check`/`--smoke`); helper process handling follows official separate-helper model (not single-executable).
- **WKWebView (Adjudication 2)**: wry 0.58.2 in macOS target dependencies; custom protocol `omnilet://` serves the same compiled `build/gallery/web` with traversal guard; thin IPC shim keeps the shared web package/`omnilet-bridge.js` contract unchanged; JS probe/evaluate API for check/smoke/parity.
- **Native macOS integration (Adjudications 5-7)**: NSPasteboard clipboard backend implementing `ClipboardBackend`; platform-default keymap adds Command aliases while Ctrl bindings remain; winit macOS IME path wired with real input-method smoke using TIS switch/restore and fail-closed preflight.
- **Smoke (Adjudication 8)**: CGEvent synthetic mouse/keyboard drives the real window; `AXIsProcessTrusted` preflight fails closed with named error; input releases and focus restore on failure; same-level evidence as Ubuntu XTEST.
- **HiDPI and visual parity (Adjudication 9)**: logical layout 1024x768; backing scale factor threaded through shell/native raster/GPU surface/CEF device scale/WKWebView; scale=1 keeps Linux hashes/output byte-identical; macOS visual parity uses real engine probes/dumps and per-engine baseline with logical geometry/style/text strict plus normalized full-frame pixel comparison; planted-red proof included.
- **Failure policy**: unavailable backend/engine selection rejects fail-closed; runtime failure falls back visibly to previous good state; no silent downgrade; missing permissions or input source fail closed with named causes.
- **Non-goals** (unchanged): new DisplayList ops/version, new compiler template/CSS features, AT-SPI/NSAccessibility bridge beyond logical snapshot, real WebGL/WebGPU content, cross-mode/engine state sync, notarization/App Store distribution, Windows/macOS standard container beyond gallery reuse hooks, Linux second Web engine.

## Detailed implementation plan (draft, execution gate NOT opened)

### Task 0: macOS front door and gallery launcher

**Files:**
- Modify: `omnilet.sh`
- Modify: `scripts/run_gallery.sh`
- Modify: `scripts/test_gallery_cli.sh`
- Create: `scripts/test_gallery_macos_cli.sh`

**Interfaces:**
- Consumes: existing gallery CLI flags and task aliases (`gallery`, `gallery-build`, `gallery-check`, `gallery-smoke`, `gallery-backends`).
- Produces: Darwin dispatch in `omnilet.sh` (`uname -s == Darwin` routes gallery aliases/flags to `bash scripts/run_gallery.sh` without calling `pixi`); Linux path unchanged.

- [ ] **Step 1: Write failing shell test** `scripts/test_gallery_macos_cli.sh` asserting on macOS: `./omnilet.sh gallery --help` rc=0 without `pixi`, `./omnilet.sh gallery-build` builds packages rc=0, unknown args fail nonzero with stderr; script skips on Linux. Run: `bash scripts/test_gallery_macos_cli.sh`; expected FAIL before implementation.
- [ ] **Step 2: Implement Darwin branch** in `omnilet.sh` translating task aliases to `run_gallery.sh` flags; add macOS preflight branch in `scripts/run_gallery.sh` (require `cargo`, `pnpm`, `python3.10`; skip `libcef.so`/`LD_LIBRARY_PATH`/`DBUS_SESSION_BUS_ADDRESS` only on Darwin; keep Linux branch identical).
- [ ] **Step 3: Verify** `bash -n omnilet.sh scripts/run_gallery.sh scripts/test_gallery_macos_cli.sh`; `bash scripts/test_gallery_macos_cli.sh` PASS; Linux `pixi run bash scripts/test_gallery_cli.sh` PASS; `git diff` confirms no Linux branch behavior change.
- [ ] **Step 4: Commit** `git add omnilet.sh scripts/run_gallery.sh scripts/test_gallery_cli.sh scripts/test_gallery_macos_cli.sh`; `git commit -m "feat(gallery): add macOS native launcher dispatch"`.

### Task 1: Metal native presentation backend and probe table

**Files:**
- Modify: `crates/omnilet-hmi-host/src/gpu.rs`, `gpu_probe.rs`
- Modify: `crates/omnilet-gallery/src/backend.rs`
- Modify: `crates/omnilet-gallery/tests/backend_probe.rs`

**Interfaces:**
- Consumes: `PresentBackend` enum, `probe_backend`, gallery `BackendEntry` table.
- Produces: `PresentBackend::Metal` with `wgpu::Backends::METAL`; `probe_native_entries()` returns Metal enabled when a Metal adapter probes on macOS, platform-unavailable entries disabled with explicit reasons; Linux probe table and reasons unchanged.

- [ ] **Step 1: Write failing tests** in `crates/omnilet-hmi-host/src/gpu.rs` for `PresentBackend::Metal` backend mapping and in `crates/omnilet-gallery/tests/backend_probe.rs` for macOS probe table (Metal enabled with injected probe success/failure reason; disabled entries never select) and Linux existing assertions unchanged. Run: `cargo test -p omnilet-hmi-host --lib`; expected FAIL.
- [ ] **Step 2: Implement Metal variant** in `gpu_probe.rs`/`gpu.rs` and platform-aware gallery probe table in `backend.rs`; keep `--backend metal` fail-closed when probe disabled; update CLI accepted ids.
- [ ] **Step 3: Verify** `cargo test -p omnilet-hmi-host`; `cargo test -p omnilet-gallery --test backend_probe`; macOS `./omnilet.sh gallery-backends` shows `metal ... status=enabled`; Linux `pixi run cargo test -p omnilet-gallery --test backend_probe` and fixed-X11 `gallery --list-backends` unchanged.
- [ ] **Step 4: Commit** `git commit -m "feat(hmi-host): enable Metal backend probe on macOS"`.

### Task 2: macOS CEF OSR comparison path and `.app` bundle

**Files:**
- Modify: `crates/omnilet-cef/src/lib.rs` (and child modules if extraction needed)
- Modify: `crates/omnilet-gallery/Cargo.toml` (helper target / metadata if required)
- Create: `scripts/build_gallery_macos_app.sh` (or extend `scripts/run_gallery.sh` bundle stage)
- Modify: `Cargo.lock` only if manifest metadata/build deps change

**Interfaces:**
- Consumes: `CefBackend::boot_with`, `BootOptions`, existing OSR frame/input APIs.
- Produces: macOS `.app` bundle containing `Chromium Embedded Framework.framework` and 5 separate Helper app executables; helper executables route CEF child args per official macOS separate-subprocess model; main app initializes CEF early before winit event loop; `--web-engine cef` works on macOS; raw-binary launch or missing bundle returns named `GALLERY_ERROR web ...` and degrades/fails per scope; Linux CEF path unchanged.

- [ ] **Step 1: Write failing tests** for macOS boot-path helpers (framework/helper path resolution, raw-binary rejection reason, helper executable argument routing) in `crates/omnilet-cef`; expected FAIL.
- [ ] **Step 2: Implement macOS bundle + helper executables and boot path** following cef-rs 154 build-util layout verified from crate source and official CEF macOS layout; script builds bundle deterministically; main/helper entry points obey separate-helper requirement.
- [ ] **Step 3: Verify** `cargo test -p omnilet-cef`; bundle contains framework and 5 Helper apps; macOS `./omnilet.sh gallery --web-engine cef --check`; raw-binary CEF boot fails with named error and interactive degrades to WKWebView-only; Linux `pixi run cargo test -p omnilet-cef` and fixed-X11 CEF smoke unchanged.
- [ ] **Step 4: Commit** `git commit -m "feat(cef): support macOS OSR app bundle for gallery comparison"`.

### Task 3: WKWebView web backend via wry

**Files:**
- Modify: `crates/omnilet-gallery/Cargo.toml`, `Cargo.lock`
- Create: `crates/omnilet-gallery/src/web_wkwebview.rs`
- Modify: `crates/omnilet-gallery/src/lib.rs`, `mode_router.rs`, `main.rs`, `shell.rs`, `web_view.rs`
- Create: `crates/omnilet-gallery/tests/web_engine.rs`

**Interfaces:**
- Consumes: `WebBackendPort` trait; `omnilet://` asset serving contract; `omnilet-bridge.js` runtime bridge API; window body rect `1024x712` at y=56.
- Produces: pinned macOS-only `wry = "=0.58.2"` dependency and `WkWebViewBackend`: native WKWebView subview clipped to body, `omnilet://` custom protocol serving `web_dir` with traversal guard, IPC shim compatible with shared web package, visibility/focus on mode switch, JS probe/evaluate API for check/smoke/parity; failure returns `GalleryError::Web` and falls back visibly to Native.

- [ ] **Step 1: Write failing tests** for body-rect/clip mapping, protocol path traversal rejection, mode router engine visibility/focus transitions using a local fake harness; expected FAIL.
- [ ] **Step 2: Implement pinned wry dependency (macOS target, features verified from manifest) and `WkWebViewBackend`** per verified wry API; integrate body-only clipping, custom protocol handler, IPC shim, evaluate/probe, destroy on switch/exit.
- [ ] **Step 3: Verify** `cargo test -p omnilet-gallery --test web_engine`; real macOS run `./omnilet.sh gallery --web-engine wkwebview --check` loads and serves compiled web package (paint/served/click/key signals); Linux `pixi run cargo test -p omnilet-gallery` still compiles/uses CEF only.
- [ ] **Step 4: Commit** `git commit -m "feat(gallery): add WKWebView web backend on macOS"`.

### Task 4: Web engine selector and independent retained state

**Files:**
- Modify: `crates/omnilet-gallery/src/backend.rs`, `shell.rs`, `cli.rs`, `mode_router.rs`, `main.rs`
- Modify: `crates/omnilet-gallery/tests/shell_layout.rs`, `cli_contract.rs`, `check_mode.rs`, `mode_switch.rs`
- Create: `crates/omnilet-gallery/tests/engine_selector.rs`

**Interfaces:**
- Consumes: Task 2 CEF availability, Task 3 WKWebView backend.
- Produces: platform engine probe entries (`WKWebView` default on macOS; `CEF` default/only on Linux; CEF selectable comparison on macOS), top-bar engine selector hit regions and disabled reasons, `--web-engine <id>` CLI option with fail-closed validation, independent engine state policy (load on first entry, hidden alive, no sync) per Adjudication 4.

- [ ] **Step 1: Write failing tests** for engine list/default per platform, disabled selection rejection, CLI parsing/error, shell layout hit regions, engine state preservation across switches, and mode-router switch behavior; expected FAIL.
- [ ] **Step 2: Implement selector, CLI wiring, and engine lifecycle**; update `--help`; keep existing Linux output lines and behavior unchanged.
- [ ] **Step 3: Verify** unit/integration tests; real macOS selector switch Native <-> WKWebView <-> CEF preserving each engine's own state; Linux gallery check/smoke exact lines unchanged.
- [ ] **Step 4: Commit** `git commit -m "feat(gallery): add switchable web engine selector with retained state"`.

### Task 5: macOS native platform integration (clipboard, keymap, IME path)

**Files:**
- Create: `crates/omnilet-hmi-host/src/macos_clipboard.rs`
- Modify: `crates/omnilet-hmi-host/Cargo.toml` (macOS target `objc2-app-kit`/`objc2-foundation` deps), `Cargo.lock`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`, `clipboard.rs`, `keymap.rs`, `host_input.rs`, `winit_input.rs`
- Modify: `crates/omnilet-gallery/src/main.rs`
- Modify: existing clipboard/keymap/editor tests and `crates/omnilet-gallery/tests/native_view.rs`

**Interfaces:**
- Consumes: `ClipboardBackend` contract and `HostInputAdapter::with_clipboard_backend`; keymap chord matching; winit IME allowed/cursor-area/event path; `winit_input.rs` `super_key` modifier already captured.
- Produces: macOS NSPasteboard backend implementing `ClipboardBackend` (general pasteboard default, named pasteboard injectable for tests, `ClipboardError` mapping); macOS default keymap adds Command aliases for all default editing actions while retaining Ctrl; winit macOS IME wiring enabled in gallery; Linux X11 clipboard and existing smoke outputs unchanged.

- [ ] **Step 1: Write failing tests** for NSPasteboard read/write/failure mapping using named pasteboards, Command alias keymap resolution (incl. non-bound chords rejected), and adapter wiring; expected FAIL.
- [ ] **Step 2: Implement macOS clipboard/keymap/IME wiring** with native APIs verified against upstream docs; no x11 calls on macOS; cfg gates keep Linux behavior identical.
- [ ] **Step 3: Verify** `cargo test -p omnilet-hmi-host`; macOS gallery editor copy/cut/paste and Ctrl/Cmd shortcuts via probe/smoke; Linux `pixi run cargo test -p omnilet-hmi-host` and fixed-X11 eleventh smoke line unchanged.
- [ ] **Step 4: Commit** `git commit -m "feat(hmi-host): add macOS clipboard, keymap, and IME parity"`.

### Task 6: HiDPI scaling across native, CEF, WKWebView and shell

**Files:**
- Modify: `crates/omnilet-hmi-render/src/renderer.rs` (scale-aware raster APIs; scale=1 delegates unchanged)
- Modify: `crates/omnilet-hmi-render/src/font.rs` / dynamic session call sites as needed for scaled raster
- Modify: `crates/omnilet-hmi-host/src/gpu.rs` (window surface physical size from scale factor; presenter texture sizing)
- Modify: `crates/omnilet-gallery/src/presenter.rs`, `shell.rs`, `main.rs`, `web_wkwebview.rs`
- Modify: `crates/omnilet-cef/src/osr.rs` / `web_view.rs` (device scale factor and physical paint size)
- Create: `crates/omnilet-hmi-render/tests/scale.rs` and `crates/omnilet-gallery/tests/hidpi.rs`

**Interfaces:**
- Consumes: logical layout `DisplayList` 1024x712/1024x768; `winit::window::Window::scale_factor()`; surface physical size `logical * scale`; CEF `device_scale_factor`; wry bounds (logical points).
- Produces: scale-aware raster output `PixelFrame`/`Frame` at physical dimensions (width/height = logical * scale) with scale=1 bit-identical to current APIs; GPU window surface configured at physical pixel size with logical-preserving presentation; CEF OSR at device scale factor matching window; WKWebView placed in logical body rect and rendered natively at backing scale; gallery shell/body scaling for scale 1 and 2.

- [ ] **Step 1: Write failing tests** asserting scale=2 frame dimensions/geometry mapping, scale=1 byte-identical hash regression against existing goldens, GPU surface size mapping logical*scale, and CEF OSR device scale/frame size mapping; expected FAIL.
- [ ] **Step 2: Implement scale threading** through hmi-render raster, hmi-host GPU surface/presenter, gallery shell/native/CEF/WKWebView; scale=1 legacy paths unchanged.
- [ ] **Step 3: Verify** `cargo test -p omnilet-hmi-render`; `cargo test -p omnilet-hmi-host`; `cargo test -p omnilet-gallery`; macOS run observes 2x physical frames on Retina with logical 1024x768 layout; Linux `pixi run cargo test --workspace` and goldens unchanged.
- [ ] **Step 4: Commit** `git commit -m "feat(hmi-render): support macOS HiDPI rendering across gallery stacks"`.

### Task 7: macOS `--check` and `--smoke` parity (CGEvent + real IME)

**Files:**
- Modify: `crates/omnilet-gallery/src/smoke.rs`, `xtest_smoke.rs`, `main.rs`, `cli.rs`, `check_mode.rs` tests, `window_smoke_contract.rs`
- Create: `scripts/macos_input.swift` (or small helper binary) for CGEvent synthetic input + `AXIsProcessTrusted` preflight + TIS input-source select/restore
- Create: `scripts/run_macos_gallery_smoke.sh` (or extend `scripts/run_gallery.sh`)
- Modify: `scripts/run_gallery.sh`

**Interfaces:**
- Consumes: Task 3/4 engine selector and backends; Task 5 clipboard/keymap/IME path; Task 6 scale; exact pinned output line patterns.
- Produces: macOS `--check` covering Native 7 sections/input/edit + Web checks for default and available engines (WKWebView + CEF) + backend table; macOS `--smoke` real-window scenario Native -> WKWebView -> CEF -> Native, 7 sections, caret/IME (real SCIM input source switched via TIS and restored) /clipboard/keymap (Ctrl + Cmd), pixel/frame checks, release inputs; exact success line and named `GALLERY_ERROR` failures; Linux `--check`/`--smoke` exact lines unchanged.

- [ ] **Step 1: Write failing contract tests** for macOS check/smoke stage machine and output lines using deterministic fakes; expected FAIL.
- [ ] **Step 2: Implement macOS check/smoke stages and CGEvent/TIS input driver** per Adjudications 7/8 (preflight `AXIsProcessTrusted`, input-source availability, fail closed when missing); preserve Linux stages unchanged under cfg.
- [ ] **Step 3: Verify** macOS `./omnilet.sh gallery --check` rc=0 exact lines; `./omnilet.sh gallery --smoke` rc=0 repeated 3x exact line; missing permission/input-source fails closed with named error; Linux fixed-X11 `--check` and `--smoke` unchanged.
- [ ] **Step 4: Commit** `git commit -m "feat(gallery): add macOS check and smoke parity with OS input"`.

### Task 8: Engine-aware visual parity gate on macOS

**Files:**
- Modify: `scripts/gallery_parity.py`
- Create: `scripts/test_gallery_parity_macos.sh` or mac branch tests
- Create: `docs/plans/mac-gallery-parity/evidence/` (written during execution)

**Interfaces:**
- Consumes: gallery JS/layout probe interface from Task 3/4; compiled gallery packages; Task 6 scale normalization; existing Linux Chromium parity logic.
- Produces: macOS parity run comparing native layout/style/text (logical pixels) against real WKWebView and CEF engine dumps (7 sections + 10 states), scale-normalized full-frame pixel comparison with per-engine documented baseline/tolerance, planted-red failure proof; Linux gate behavior/report unchanged.

- [ ] **Step 1: Write failing planted-red proof** for macOS parity comparator (shifted style must fail; valid baseline passes) in tests; expected FAIL.
- [ ] **Step 2: Implement real-engine dump and scale-normalized comparator branch** per Adjudication 9; keep Linux path default byte-compatible; preserve scale=1 golden hashes.
- [ ] **Step 3: Verify** macOS `python3.10 scripts/gallery_parity.py` for WKWebView and CEF engines rc=0 with recorded report; Linux `pixi run gate-gallery-parity` unchanged.
- [ ] **Step 4: Commit** `git commit -m "test(gallery): add macOS engine-aware visual parity gate"`.

### Task 9: Evidence, docs, and closeout

**Files:**
- Modify: `docs/modules/hmi-host.md`, `docs/modules/mobile.md` (only if host/mobile cross-reference needs sync), `.agents/memorys/status.md`, `docs/plans/README.md`, `.agents/memorys/decisions.md`
- Create: `docs/plans/mac-gallery-parity/evidence/` tracked logs/screenshots/report

**Interfaces:**
- Consumes: all previous task outputs.
- Produces: tracked evidence with exact commands/results per adjudicated matrix (Ubuntu parity rows: launch, window, native Metal, WKWebView default, CEF comparison, engine state, clipboard, keymap, real IME, smoke 3x, HiDPI 2x, visual parity both engines, Linux regression); docs updated for macOS gallery behavior and limits; plan archived only after macOS evidence and Linux `pixi run ci-all` / `accept-mvp` are green.

- [ ] **Step 1: Record macOS evidence** (check, smoke 3x, engine switches, clipboard/keymap/IME real input-method results, HiDPI scale=2 screenshots/Native/WKWebView/CEF evidence, visual parity reports) under `docs/plans/mac-gallery-parity/evidence/`.
- [ ] **Step 2: Update docs and memory** (HMI host module doc gallery section, status, plan header, decision D56 already recorded); run `python3.10 scripts/language-gate.py` / gate scripts available natively.
- [ ] **Step 3: Run Linux regression gates on Linux host**: `pixi run ci-all`, `pixi run accept-mvp`, fixed-X11 gallery check/smoke 3x; record outputs.
- [ ] **Step 4: Commit and archive** `git mv docs/plans/mac-gallery-parity docs/plans/_archive/mac-gallery-parity`; update index/status; `git commit -m "docs(gallery): close macOS gallery parity round"`.

## Self-review status

- **Spec coverage**: every Ubuntu parity capability maps to Task 0-9 or is named non-goal (AT-SPI/NSAccessibility bridge, notarization/App Store, real WebGL/WebGPU, cross-mode/engine state sync, DisplayList changes, Windows/macOS standard container beyond hooks). Adjudications 1-9 all ruled 2026-12-28 and reflected above.
- **Test-first**: every task has a failing test step before implementation; exact test names finalized during implementation and recorded in the task commit.
- **Command reality**: Linux commands use existing `pixi.toml` tasks (`ci-all`, `accept-mvp`, `gate-gallery-parity`, `test-unit`, `lint`); macOS commands use native host commands per D52 card 1. New shell/Swift helper scripts are created in Tasks 0/2/7/8.
- **Open decisions**: none pending from the 2026-12-28 walk. Execution gate remains NOT opened until user approval.
