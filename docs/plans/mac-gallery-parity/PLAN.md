# macOS Gallery Parity Implementation Plan

> Status: ⏳ planned | opened 2026-12-28 | Adjudication walk in progress (items 1-8 pending user rulings); execution gate: **NOT opened**
> Goal: Bring `./omnilet.sh gallery` on macOS to full user-visible parity with the Ubuntu gallery: the same single window, native top bar, 7-section body, Native/Web switching, probe-driven backend/engine selectors, platform-native Web engine (WKWebView) as default with CEF OSR kept as a switchable comparison engine, macOS native clipboard/keymap/IME behavior, and equivalent `--check` / `--smoke` / visual-parity evidence.
> Attachments: none — PLAN.md only. Evidence directory `docs/plans/mac-gallery-parity/evidence/` is created during execution.
> Rulings: D18 (Linux standard = CEF; Windows/macOS = wry), D28 (plan shape), D33/C4 (English-only docs), C2 (no circled glyphs), C11 (decision-lenses web search), D51 (B/C/D positioning), D52 card 1 (macOS lane uses native commands; `pixi.toml` stays `linux-64`), D55/Track H D1-D11, archived `docs/plans/_archive/hmi-gallery-demo/PLAN.md` (Adjudications 1-6). A new decisions entry is recorded after this walk.
> Program authority: `docs/modules/hmi-host.md` HMI gallery section; archived `hmi-gallery-demo` plan.

## Global Constraints

- Edition 2024; Rust workspace gates stay `pixi run cargo test --workspace`, `pixi run cargo clippy --workspace --all-targets -- -D warnings` on Linux; macOS lane uses native host commands per D52 card 1 (`cargo`, `pnpm`, `python3.10`, `xcodebuild`, `xcrun`, `bash`).
- `pixi.toml` `platforms` stays `["linux-64"]`; no `osx-64` entry; no new pixi tasks are required for macOS.
- Linux behavior and exact pinned outputs stay unchanged: fixed-X11 `--check`, `--smoke`, `--list-backends`, Chrome parity gate, D1-D11 smoke lines, existing gallery tests.
- D52 card 1 / D18: Linux standard mode and Linux gallery Web engine remain CEF; macOS standard host direction is wry/WKWebView.
- English-only tracked docs (D33/C4); no circled-number glyphs (C2); plan shape D28.
- Files touched stay <= 800 lines; extract modules when needed; format only touched leaf files with `rustfmt --edition 2024 --config skip_children=true <file>`, never workspace-wide `cargo fmt`.
- No new DisplayList ops or version (D55); no new compiler template/CSS features; no cross-mode state sync (gallery Adjudication 6); no real WebGL/WebGPU content; no notarization/App Store distribution in this plan (local dev bundle only).
- New dependencies must be pinned to exact versions already compatible with winit 0.30.13 / raw-window-handle 0.6 and recorded in `Cargo.lock` in the same commit; verify upstream docs/source before coding (`source-driven-development`).
- Memory ledgers stay within the 18000-token budget; status.md changes are minimal and dated.

## Review Focus

1. **Focus and stuck input on mode/engine switch** — switching Native -> Web -> CEF -> Native must release held keys/buttons, clear modifiers/preedit, hide the WKWebView subview and CEF frame, and route later input only to the active view; test in `mode_switch` and the real smoke.
2. **WKWebView subview geometry and clipping** — the native web view must occupy exactly the 1024x712 body below the 56px top bar at every backing scale, never cover the top bar, and map clicks/keys to body coordinates; unit test rect/clip conversion and assert in `--smoke`.
3. **CEF helper/framework not found** — launching the CEF comparison from a raw cargo binary or missing helper bundle must fail closed with `GALLERY_ERROR` and fall back or exit nonzero, never silently show a blank Web area; test both `.app` launch and raw binary.
4. **Fail-open clipboard / permissions** — if macOS pasteboard access fails or synthetic-input permission is absent, the operation must report the error/fail the smoke preflight, never pretend paste worked; test failure mapping and preflight.
5. **False-green visual parity** — WKWebView/CEF/native comparisons must normalize backing scale and per-engine font baseline, compare real engine output (not only Playwright proxy), and keep a planted-red proof; test a deliberately shifted style fails.
6. **Linux regression** — all Linux pixi tasks, fixed-X11 gallery outputs, CEF default engine, and backend table remain byte-for-byte compatible; verify on Linux with `pixi run ci-all` and fixed-X11 gallery commands.

## Current baseline (measured 2026-12-28)

- `./omnilet.sh gallery` fails on macOS with `Error: unsupported-platform` because `omnilet.sh` execs `pixi run` and `pixi.toml` declares only `linux-64` (D52 card 1). `scripts/run_gallery.sh` additionally requires `target/debug/libcef.so`, sets `LD_LIBRARY_PATH`, and unsets `DBUS_SESSION_BUS_ADDRESS` (Linux assumptions).
- `omnilet-gallery` hard-depends on `omnilet-cef` and uses `CefBackend` OSR for Web mode (`crates/omnilet-gallery/src/web_view.rs`). `omnilet-cef` boots CEF in-process with early `--type=` child handling; no macOS boot/packaging path exists yet.
- Backend table (`crates/omnilet-gallery/src/backend.rs`) marks `metal` disabled with reason "not available on Linux host"; `PresentBackend` in `crates/omnilet-hmi-host/src/gpu.rs` has `Auto|Vulkan|Gl` only.
- `crates/omnilet-hmi-render` (skia-safe 0.159.0) and `crates/omnilet-hmi-host` (wgpu 31.0.1, winit 0.30.13) compile on this macOS x86_64 host; `pnpm --dir compiler exec tsx compiler/src/cli.ts --dir examples/hmi-gallery --out ... --target web|hmi` builds both packages with rc=0.
- `crates/omnilet-gallery` currently stops in `cef-dll-sys` CMake configuration on macOS only because PATH resolves `ninja` to an unconfigured mise shim; the CEF 154 macOS x86_64 binary distribution was downloaded under `target/debug/build/cef-dll-sys-*/out/cef_macos_x86_64` (contains `Chromium Embedded Framework.framework`, CMake rules, includes).
- Host platform integration: `omnilet-hmi-host` has `x11_clipboard` only; `smoke.rs`/`xtest_smoke.rs` are X11-specific; `--check` and `--smoke` contracts are Linux-only; `scripts/gallery_parity.py` drives Playwright Chromium as web proxy.
- Workspace does not contain `wry` in `Cargo.lock`; crates.io latest is `wry = 0.58.2` (checked 2026-12-28). Existing Cargo.lock already contains `objc2` 0.5.3/0.6.5 and `objc2-app-kit` 0.2.2 via winit.
- `Cargo.toml` workspace has 11 crates; `omnilet-gallery`, `omnilet-hmi-host`, `omnilet-hmi-render` are the touch points.

## Parity matrix (Ubuntu gallery target vs macOS target)

| Capability | Ubuntu (current) | macOS target |
|---|---|---|
| Launch | `./omnilet.sh gallery` via pixi | `./omnilet.sh gallery` Darwin dispatch to native `bash scripts/run_gallery.sh` |
| Window / top bar | winit 1024x768, 56px native top bar, mode buttons, backend selector | same layout and controls; backend selector enables Metal |
| Native body | DynamicSession + skia-safe CPU raster + wgpu Vulkan/GL | same DynamicSession + skia-safe raster + wgpu Metal |
| Web body default | CEF OSR (Windows/Linux standard direction per D18) | WKWebView via wry (platform-native default), same compiled web package and `omnilet://` serving |
| Web body comparison | n/a (Linux only has CEF) | CEF OSR selectable in top bar / `--web-engine cef`, same behavior as Ubuntu |
| Platform clipboard | X11 CLIPBOARD/UTF8_STRING backend | native NSPasteboard backend (pending Adjudication 4) |
| Keyboard shortcuts | Ctrl-based keybinding layer | Ctrl parity + macOS platform aliases per Adjudication 5 |
| IME | winit XIM/ibus/libpinyin fixed-X11 smoke | winit macOS IME path; proof scope per Adjudication 6 |
| Accessibility | logical DisplayList snapshot only (AT-SPI non-goal) | same logical snapshot (no NSAccessibility bridge required for parity) |
| `--list-backends` | vulkan/gl enabled if probed; metal/dx12 disabled with reason | Metal enabled by probe; platform-unavailable entries disabled with reason |
| `--check` | native 7-section/input/edit + CEF web painted/served/click/key + backends | native + web checks for WKWebView default and CEF comparison + backends |
| `--smoke` | real X11 window + XTEST synthetic input, exact success line | real macOS window + OS-level synthetic input method per Adjudication 7; exact success line |
| Visual parity gate | Chromium web proxy vs native across 7 sections/10 states | real engine output for WKWebView and CEF vs native, scale/engine baselines per Adjudication 8; Linux gate unchanged |
| Build artifacts | Linux binary + CEF runtime in repo | macOS `.app` bundle (helper apps + CEF framework for comparison); `pnpm` package outputs unchanged |

## Adjudication queue (2026-12-28; one at a time)

| # | Decision | Status | Key note |
|---|---|---|---|
| 1 | Web engine policy on macOS: WKWebView default + CEF switchable comparison; Linux stays CEF | ⏳ pending formal ruling | User direction in chat 2026-12-28; diagram shown; needs recorded ruling |
| 2 | WKWebView integration library: wry 0.58.2 (D18) vs hand-written objc2 WebKit bindings | ⏳ pending | Recommended wry; dependency adds to Cargo.lock |
| 3 | CEF comparison packaging/boot and engine-switch state on macOS | ⏳ pending | `.app` bundle/helpers/framework; runtime boot timing; switch reload vs state preserve |
| 4 | macOS platform clipboard backend | ⏳ pending | NSPasteboard via objc2 vs pbcopy/pbpaste subprocess |
| 5 | macOS keyboard shortcut mapping | ⏳ pending | Exact Ctrl parity vs Cmd alias added on macOS |
| 6 | macOS IME scope and proof | ⏳ pending | winit IME path; automated vs manual real-input-method evidence |
| 7 | macOS `--smoke` real input method | ⏳ pending | CGEvent synthetic input with accessibility preflight vs XCUITest vs in-process events |
| 8 | macOS visual-parity baseline and backing-scale policy | ⏳ pending | Retina scale normalization, per-engine font/engine baseline, real-engine layout probes, evidence matrix |

## Draft scope and constraints (pending adjudications 1-8)

- **Single window**: 1024x768 logical window, native top bar 56px always wgpu-rendered, body 1024x712; native body via Metal; web body via WKWebView native subview clipped to body or CEF OSR pixel frame composited into the body.
- **Web engine selector**: top bar selector shows available Web engines on the running host; macOS lists WKWebView (default) and CEF (comparison); Linux lists CEF only. Explicit `--web-engine <wkwebview|cef>` CLI override; unavailable engine is disabled with named reason; selection failure falls back visibly and never reports success silently.
- **Same web package**: both engines serve the same compiled `build/gallery/web` over `omnilet://` with traversal protection; existing page code and `omnilet-bridge.js` contract stay unchanged; engine-specific bridge/protocol adapters are thin.
- **Mode/engine state**: Native and Web keep independent state as in gallery Adjudication 6; engine switch policy decided in Adjudication 3.
- **Native macOS integration**: clipboard via `ClipboardBackend` platform implementation; keymap aliases per ruling; winit IME attention/cursor-area path; no new DisplayList/editor semantics.
- **Verification**: macOS evidence recorded under `docs/plans/mac-gallery-parity/evidence/`; Linux gates re-run on Linux host after implementation; T4-style physical-platform caveats labelled explicitly, never inferred from simulator/proxy runs.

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

- [ ] **Step 1: Write failing shell test** `scripts/test_gallery_macos_cli.sh` asserting on macOS: `./omnilet.sh gallery --help` rc=0 without invoking `pixi`, `./omnilet.sh gallery-build` builds packages rc=0, unknown args fail nonzero with stderr; on Linux the script skips. Run: `bash scripts/test_gallery_macos_cli.sh`; expected FAIL before implementation.
- [ ] **Step 2: Implement Darwin branch** in `omnilet.sh` translating task aliases to `run_gallery.sh` flags; add macOS preflight branch in `scripts/run_gallery.sh` (require `cargo`, `pnpm`, `python3.10`, skip `libcef.so`/`LD_LIBRARY_PATH`/`DBUS_SESSION_BUS_ADDRESS` only on Darwin; keep Linux branch identical).
- [ ] **Step 3: Verify** `bash -n omnilet.sh scripts/run_gallery.sh scripts/test_gallery_macos_cli.sh`; `bash scripts/test_gallery_macos_cli.sh` PASS; Linux `pixi run bash scripts/test_gallery_cli.sh` PASS; `git diff` confirms no Linux branch behavior change.
- [ ] **Step 4: Commit** `git add omnilet.sh scripts/run_gallery.sh scripts/test_gallery_cli.sh scripts/test_gallery_macos_cli.sh`; `git commit -m "feat(gallery): add macOS native launcher dispatch"`.

### Task 1: Metal native presentation backend and probe table

**Files:**
- Modify: `crates/omnilet-hmi-host/src/gpu.rs`
- Modify: `crates/omnilet-hmi-host/src/gpu_probe.rs`
- Modify: `crates/omnilet-gallery/src/backend.rs`
- Modify: `crates/omnilet-gallery/tests/backend_probe.rs`

**Interfaces:**
- Consumes: `PresentBackend` enum, `probe_backend`, gallery `BackendEntry` table.
- Produces: `PresentBackend::Metal` with `wgpu::Backends::METAL`; `probe_native_entries()` returns Metal enabled when a Metal adapter probes on macOS, platform-unavailable entries disabled with explicit reasons; Linux probe table and reasons unchanged.

- [ ] **Step 1: Write failing tests** in `crates/omnilet-hmi-host/src/gpu.rs` for `PresentBackend::Metal` backend mapping and in `crates/omnilet-gallery/tests/backend_probe.rs` for macOS probe table (Metal enabled with injected probe success/failure reason; disabled entries never select) and Linux existing assertions unchanged. Run: `cargo test -p omnilet-hmi-host --lib`; expected FAIL.
- [ ] **Step 2: Implement Metal variant** in `gpu_probe.rs`/`gpu.rs` and platform-aware gallery probe table in `backend.rs`; keep `--backend metal` fail-closed when probe disabled; update CLI accepted ids.
- [ ] **Step 3: Verify** `cargo test -p omnilet-hmi-host`; `cargo test -p omnilet-gallery --test backend_probe`; macOS `./omnilet.sh gallery-backends` shows `metal ... status=enabled`; Linux `pixi run cargo test -p omnilet-gallery --test backend_probe` and fixed-X11 `gallery --list-backends` unchanged.
- [ ] **Step 4: Commit** `git add crates/omnilet-hmi-host crates/omnilet-gallery`; `git commit -m "feat(hmi-host): enable Metal backend probe on macOS"`.

### Task 2: macOS CEF OSR comparison path and `.app` bundle

**Files:**
- Modify: `crates/omnilet-cef/src/lib.rs` (and child modules if extraction needed)
- Modify: `crates/omnilet-gallery/Cargo.toml` (helper target / metadata if required)
- Create: `scripts/build_gallery_macos_app.sh` (or extend `scripts/run_gallery.sh` with bundle stage; exact choice recorded in Adjudication 3)
- Modify: `Cargo.lock` (only if manifest metadata/build deps change)

**Interfaces:**
- Consumes: `CefBackend::boot_with`, `BootOptions`, existing OSR frame/input APIs and `--type=` early child handling.
- Produces: macOS CEF launch from a valid `.app` bundle containing `Chromium Embedded Framework.framework` and Helper apps; `--web-engine cef` works on macOS; missing bundle or failed boot returns named `GALLERY_ERROR web ...` and falls back or exits per Adjudication 3/4 policy; Linux CEF path unchanged.

- [ ] **Step 1: Write failing tests** for macOS boot-path helpers (framework/helper path resolution, raw-binary rejection reason) in `crates/omnilet-cef`; expected FAIL.
- [ ] **Step 2: Implement macOS CEF boot/bundle path** following cef-rs 154 build-util layout verified from crate source; ensure helper executable handles CEF child args; build bundle deterministically.
- [ ] **Step 3: Verify** `cargo test -p omnilet-cef`; macOS bundle exists with framework + Helper apps; `./omnilet.sh gallery --web-engine cef --list-backends` and `--check --web-engine cef`; raw-binary boot fails with named error; Linux `pixi run cargo test -p omnilet-cef` and fixed-X11 CEF smoke unchanged.
- [ ] **Step 4: Commit** `git commit -m "feat(cef): support macOS OSR app bundle for gallery comparison"`.

### Task 3: WKWebView web backend via wry

**Files:**
- Modify: `crates/omnilet-gallery/Cargo.toml`, `Cargo.lock` (pin `wry` exact version per Adjudication 2)
- Create: `crates/omnilet-gallery/src/web_wkwebview.rs`
- Modify: `crates/omnilet-gallery/src/lib.rs`, `mode_router.rs`, `main.rs`, `shell.rs`, `web_view.rs`
- Create: `crates/omnilet-gallery/tests/web_engine.rs`

**Interfaces:**
- Consumes: `WebBackendPort` trait in `mode_router.rs`; `omnilet://` asset serving contract; `omnilet-bridge.js` runtime bridge API; window body rect `1024x712` at y=56.
- Produces: `WkWebViewBackend` implementing Web mode on macOS: native WKWebView subview clipped to body, `omnilet://` custom protocol serving `web_dir` with traversal guard, bridge IPC compatible with the shared web package, visibility/focus on mode switch, JS probe/evaluate API for check/smoke/parity; failure returns `GalleryError::Web` and falls back visibly to Native.

- [ ] **Step 1: Write failing tests** for body-rect/resize/clip mapping, protocol path traversal rejection, and mode router engine visibility/focus transitions using a local fake/native harness; expected FAIL.
- [ ] **Step 2: Implement pinned wry dependency and `WkWebViewBackend`** per verified wry API; integrate body-only clipping, custom protocol handler, IPC bridge adapter, evaluate/probe, and destroy on switch/exit.
- [ ] **Step 3: Verify** `cargo test -p omnilet-gallery --test web_engine`; real macOS run `./omnilet.sh gallery --web-engine wkwebview --check` loads and serves the compiled web package (paint/served/click/key signals); `--smoke` interaction; Linux `pixi run cargo test -p omnilet-gallery` still compiles/uses CEF only.
- [ ] **Step 4: Commit** `git commit -m "feat(gallery): add WKWebView web backend on macOS"`.

### Task 4: Web engine selector (top bar, CLI, state policy)

**Files:**
- Modify: `crates/omnilet-gallery/src/backend.rs`, `shell.rs`, `cli.rs`, `mode_router.rs`, `main.rs`
- Modify: `crates/omnilet-gallery/tests/shell_layout.rs`, `cli_contract.rs`, `check_mode.rs`, `mode_switch.rs`
- Create: `crates/omnilet-gallery/tests/engine_selector.rs`

**Interfaces:**
- Consumes: Task 2 CEF availability, Task 3 WKWebView backend.
- Produces: platform engine probe entries (`WKWebView` default on macOS; `CEF` default/only on Linux; CEF selectable comparison on macOS), top-bar engine selector hit regions and disabled reasons, `--web-engine <id>` CLI option with fail-closed validation, deterministic engine switch behavior per Adjudication 3.

- [ ] **Step 1: Write failing tests** for engine list/default per platform, disabled selection rejection, CLI parsing/error, shell layout hit regions, and mode-router switch behavior; expected FAIL.
- [ ] **Step 2: Implement selector and CLI wiring**; update `--help`; keep existing Linux output lines and behavior unchanged.
- [ ] **Step 3: Verify** unit/integration tests; real macOS selector switch WKWebView <-> CEF <-> Native; Linux gallery check/smoke exact lines unchanged.
- [ ] **Step 4: Commit** `git commit -m "feat(gallery): add switchable web engine selector"`.

### Task 5: macOS native platform integration (clipboard, keymap, IME wiring)

**Files:**
- Create: `crates/omnilet-hmi-host/src/macos_clipboard.rs` (name per Adjudication 4)
- Modify: `crates/omnilet-hmi-host/src/lib.rs`, `clipboard.rs`, `keymap.rs`, `host_input.rs`, `winit_input.rs`
- Modify: `crates/omnilet-gallery/src/main.rs` (wire platform clipboard/keymap/IME)
- Modify: `crates/omnilet-hmi-host/tests/...` existing clipboard/keymap/editor tests

**Interfaces:**
- Consumes: `ClipboardBackend` contract and `HostInputAdapter::with_clipboard_backend`; keymap chord matching; winit IME allowed/cursor-area calls.
- Produces: macOS clipboard backend implementing `ClipboardBackend`; keybinding behavior per Adjudication 5; winit IME wiring on macOS; Linux X11 clipboard and existing smoke outputs unchanged.

- [ ] **Step 1: Write failing tests** for clipboard unavailable/error mapping, keymap aliases per ruling (including non-bound chord rejection), and adapter wiring; expected FAIL.
- [ ] **Step 2: Implement macOS clipboard/keymap/IME wiring** with native APIs verified against upstream docs; no x11 calls on macOS.
- [ ] **Step 3: Verify** `cargo test -p omnilet-hmi-host`; macOS gallery editor copy/cut/paste and shortcut flow via probe/smoke; Linux `pixi run cargo test -p omnilet-hmi-host` and fixed-X11 eleventh smoke line unchanged.
- [ ] **Step 4: Commit** `git commit -m "feat(hmi-host): add macOS clipboard and input parity"`.

### Task 6: macOS `--check` and `--smoke` parity

**Files:**
- Modify: `crates/omnilet-gallery/src/smoke.rs`, `xtest_smoke.rs`, `main.rs`, `cli.rs`, `check_mode.rs` tests, `window_smoke_contract.rs`
- Create: `scripts/run_macos_gallery_smoke.sh` (or gallery smoke driver chosen in Adjudication 7)
- Modify: `scripts/run_gallery.sh`

**Interfaces:**
- Consumes: Task 3/4 engine selector and backends; Task 5 platform input/clipboard; exact pinned output line patterns.
- Produces: macOS `--check` covering Native 7 sections/input/edit + Web checks for default and available engines + backend table; macOS `--smoke` real-window scenario (Native -> WKWebView -> CEF -> Native, 7 sections, caret/IME/clipboard, pixel/frame checks, release inputs) with exact success line and named `GALLERY_ERROR` failures; Linux `--check`/`--smoke` exact lines unchanged.

- [ ] **Step 1: Write failing contract tests** for macOS check/smoke stage machine and output lines using deterministic fakes; expected FAIL.
- [ ] **Step 2: Implement macOS check/smoke stages and input driver** per Adjudication 7 (preflight accessibility permission fails closed when required); preserve Linux stages unchanged under cfg.
- [ ] **Step 3: Verify** macOS `./omnilet.sh gallery --check` rc=0 exact lines; `./omnilet.sh gallery --smoke` rc=0 repeated 3x exact line; missing permission/bundle fails closed; Linux fixed-X11 `--check` and `--smoke` unchanged.
- [ ] **Step 4: Commit** `git commit -m "feat(gallery): add macOS check and smoke parity"`.

### Task 7: Engine-aware visual parity gate on macOS

**Files:**
- Modify: `scripts/gallery_parity.py`
- Create: `scripts/test_gallery_parity_macos.sh` or mac branch tests
- Create: `docs/plans/mac-gallery-parity/evidence/` (written during execution)

**Interfaces:**
- Consumes: gallery JS/layout probe interface from Task 3/4; compiled gallery packages; existing Linux Chromium parity logic.
- Produces: macOS parity run comparing native layout/style/text against real WKWebView and CEF engine dumps (7 sections + 10 states), scale-normalized, with per-engine documented baseline/masks; planted-red failure proof; Linux gate behavior/report unchanged.

- [ ] **Step 1: Write failing planted-red proof** for macOS parity comparator (shifted style must fail; valid baseline passes) in tests; expected FAIL.
- [ ] **Step 2: Implement real-engine dump and comparator branch** per Adjudication 8; keep Linux path default byte-compatible.
- [ ] **Step 3: Verify** macOS `python3.10 scripts/gallery_parity.py` for WKWebView and CEF engines rc=0 with recorded report; Linux `pixi run gate-gallery-parity` unchanged.
- [ ] **Step 4: Commit** `git commit -m "test(gallery): add macOS engine-aware visual parity gate"`.

### Task 8: Evidence, docs, and closeout

**Files:**
- Modify: `docs/modules/hmi-host.md`, `docs/modules/mobile.md` (only if host/mobile cross-reference needs sync), `.agents/memorys/status.md`, `docs/plans/README.md`, `.agents/memorys/decisions.md`
- Create: `docs/plans/mac-gallery-parity/evidence/` tracked logs/screenshots/report

**Interfaces:**
- Consumes: all previous task outputs.
- Produces: tracked evidence with exact commands/results per adjudicated matrix; docs updated for macOS gallery behavior and limits; Linux gate rerun evidence recorded by the Linux host; plan archived only after both macOS evidence and Linux `pixi run ci-all` / `accept-mvp` are green.

- [ ] **Step 1: Record macOS evidence** (check, smoke 3x, engine switches, visual parity reports, clipboard/keymap/IME outcomes, screenshots of Native/WKWebView/CEF) under `docs/plans/mac-gallery-parity/evidence/`.
- [ ] **Step 2: Update docs and memory** (HMI host module doc gallery section, status, decisions write-back for adjudications, plan header); run `pixi run language-gate` / `pixi run gate-prose` equivalents on Linux or native scripts where available.
- [ ] **Step 3: Run Linux regression gates on Linux host**: `pixi run ci-all`, `pixi run accept-mvp`, fixed-X11 gallery check/smoke 3x; record outputs.
- [ ] **Step 4: Commit and archive** `git mv docs/plans/mac-gallery-parity docs/plans/_archive/mac-gallery-parity`; update index/status; `git commit -m "docs(gallery): close macOS gallery parity round"`.

## Self-review status

- **Spec coverage**: every Ubuntu parity capability maps to Task 0-8 or is named non-goal (AT-SPI/NSAccessibility bridge, notarization/App Store, real WebGL/WebGPU, cross-mode state sync, DisplayList changes). Pending adjudications 1-8 must be ruled and this section re-checked before the execution gate opens.
- **Test-first**: every task has a failing test step before implementation; exact test names are finalized during implementation and recorded in the task commit.
- **Command reality**: Linux commands use existing `pixi.toml` tasks (`ci-all`, `accept-mvp`, `gate-gallery-parity`, `test-unit`, `lint`); macOS commands use native host commands per D52 card 1. New shell test scripts are created in Tasks 0/6/7.
- **Open decisions**: Adjudications 1-8 listed above; Adjudications 3, 5-8 change task details and must be resolved before the plan header moves to approved/opened.
