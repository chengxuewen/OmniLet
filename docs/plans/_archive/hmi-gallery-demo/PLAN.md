# HMI Gallery Demo — Single-Window Web/Native Showcase Plan
> Status: ✅ delivered and archived 2026-12-28 | opened 2026-12-27 | Adjudications 1-6 ruled C/A/A/A/A/A one by one (2026-12-27); detailed Tasks 0-7, Automated Test Acceptance matrix and two sequential plan/test/acceptance review records recorded; execution gate OPENED 2026-12-27; Tasks 0-7 delivered, fixed-X11 evidence in `evidence/gallery.log`
> Goal: define the single-window gallery demo ruled by the user: one native window with a native top control bar, whole body (left menu + right content) drawn by the active stack (native HMI or embedded web), same gallery source compiled for both targets, launched directly through `./omnilet.sh gallery`, and a backend selector that only offers truly available backends.
> Attachments: none — PLAN.md only. Evidence directory `docs/plans/hmi-gallery-demo/evidence/` is created during execution and holds commands, outputs and screenshots.
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling), D51 (2026-12-23: B performance/HMI foundation, C industrial HMI/configuration wedge design-partner gated, D one runtime across OS/hosts), D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs), C11 (decision-lenses web search); D11 delivered/archived (`docs/plans/_archive/track-h-d11-scope/PLAN.md`).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D; predecessor `docs/plans/_archive/track-h-d11-scope/PLAN.md`.
> Execution gate: **OPENED** 2026-12-27 by explicit user start authorization; Tasks 0-7 executed in order.

## Context

D11 closed the input editing follow-up and D11 Adjudication 2 set a trigger-aware fallback order: HMI-Renderer consumer when a design-partner/demo trigger exists. The user declared a concrete demo trigger: inspect and demonstrate current HMI features and display effects through a gallery-style demo application. The user chose C (complete gallery prototype) and specified one application window with a native top control bar, whole-body web/native switching, a backend selector, and direct `./omnilet.sh` CLI launch.

Current baseline (measured 2026-12-27 after D11 closeout): `omnilet.sh` is a pure pixi task pass-through (`omnilet.sh:1`-`:17`); the web target emits static web packages (`index.html`, runtime, JS/CSS, manifest/sig); the HMI target emits `pages/index/index.hmi.bin` for static pages or `pages/index/index.hmi.js` for dynamic pages plus manifest/sig; `DynamicSession::load(script, viewport)` already loads a compiled dynamic HMI page script (`crates/omnilet-hmi-host/tests/input_parity.rs:58`); no generic native package viewer exists (only hardcoded `window_smoke` and `hmi_render_bench` examples); CEF windowless OSR software rendering exists in `omnilet-cef`/`omnilet-container` (`crates/omnilet-container/SDD.md:66`, `crates/omnilet-cef/src/lib.rs:319`); `CefBackend` currently exposes `painted`, `center_pixel`, `offline_served`, `is_closed` but not full frame/input/IME forwarding; HMI host presents CPU raster frames through wgpu on fixed Linux X11 (`crates/omnilet-hmi-host/src/gpu.rs:59`); existing baseline gates: workspace 334 passed + 15 ignored, hmi-render 77, hmi-host 110 default + 15 ignored, compiler 267, ci-all 0 red / 23 tasks, accept-mvp pass, memory budget 17989 <= 18000. File sizes to watch: `crates/omnilet-cef/src/lib.rs` is already 812 lines (must be brought <=800 while adding OSR APIs), `crates/omnilet-hmi-host/src/gpu.rs` is 715 lines, `compiler/src/codegen/hmi-dynamic.ts` is 797 lines (do not modify for this round).

## Adjudication record (2026-12-27, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | Demo scope: complete gallery prototype (C) | One demo app launched via `omnilet.sh`, web+native showcase, top control bar + left menu + right content, cover all current features/components/layouts/UI, mainstream project showcase style |
| 2 | Dual-end form: same-source dual-target, start from current capabilities, stage gaps (A) | Same gallery source compiles to web and native; first phase uses the shared HMI subset; visual/page capabilities are added in later ruled batches when real gaps require them |
| 3 | Host architecture: native shell + content frame compositing (A), clarified | Single native window; top control bar always native (web/native switch + backend selector); below the top bar the whole body (left menu + right content) is drawn by the active stack (native HMI frame or embedded browser offscreen frame); full body swap; input/focus released on switch; browser failure falls back to native; per-mode state independent by default unless a later ruling adds synchronization |
| 4 | Backend selector: dynamic probe, promise only truly available backends (A) | Top bar lists only probes that actually work on the current host; unavailable backends (Metal/D3D without platform host, unverified WebGL/WebGPU) are disabled with explicit reasons; web mode does not fake WebGL/WebGPU toggles; selection failure fails closed with visible fallback; real WebGL/WebGPU demos deferred until CEF OSR probe and separate content/ruling |
| 5 | CEF process/boot model: same process + early boot (A) | CEF browser process lives inside the gallery application process (no helper-process IPC); windowless OSR initialized early before the winit event loop with CEF child-process args handled by early `execute_process`; boot/create failures return mapped error and keep/fall back to Native; hard CEF crash isolation accepted as residual risk |
| 6 | Cross-mode state sync: independent retained state, no sync (A) | Native and web stacks keep their own page state across mode switches; switching preserves each side's own state independently; no host bridge/state synchronization in this round; later sync requires a new ruling |

## Ruled scope and constraints

- **Single-window layout**: native shell top bar with mode switch and backend selector; below it the entire body is either the native stack's left menu + right showcase or the web stack's left menu + right showcase. No mixed left-native/right-web body and no duplicated shell inside the web frame.
- **Same-source dual-target**: one gallery project source; compiler emits full web package and full HMI package (left menu + right content each). First phase stays inside the existing shared subset (boxes/text/buttons/single-line input, fixed-px flex, current CSS subset, interpolation, `v-if`, keyed `v-for`, reactive/ref/computed/watch, input editing, partial redraw). New visual/page capabilities require separate rulings; no DisplayList v4 or new ops in this scope unless separately adjudicated under D55.
- **Launch path**: `./omnilet.sh gallery` builds both packages from the same source and launches the single window directly; extra flags support build-only, backend listing, automated check and window smoke.
- **Backend selector honesty**: startup probes current host; native Linux presents real probed wgpu presentation backends (Vulkan and OpenGL/GLES candidates; Metal/Direct3D disabled with reason, no platform fake); Web mode shows actual browser rendering path and disabled WebGL/WebGPU note until verified; failed selection falls back visibly to the previous backend, never reports success silently.
- **Mode state boundary (Adjudication 6 A)**: native and web modes keep independent page state; switching retains each stack's own session/page if alive independently; no host bridge or cross-mode state synchronization in this round; any later sync requires a new ruling. Tests must cover state preservation on both sides across a mode round-trip and assert no hidden sync.
- **Failure policy**: browser/OSR frame or input failure keeps or returns to native mode with a visible status; unavailable backend selections are rejected fail-closed; no silent downgrade.
- **Formatting/file rules**: keep touched files <=800 lines; English-only tracked docs; no circled glyphs; D28 plan shape; memory budget <=18000 tokens; commit `Cargo.lock` with any manifest change; no new external crate versions unless already in lock file and justified; clippy `-D warnings`, no `unwrap()` outside tests.

## Detailed implementation plan (proposed, execution gate NOT opened)

### Gallery contract pins

- **Gallery source** (`examples/hmi-gallery/`): `app.json` with `pages: ["pages/index/index"]`; `pages/index/index.json` (page title), `index.html`, `index.css`, `index.ts`. Root body size `1024x712` (window `1024x768` = native top bar `56px` + body `712px`). Body is left menu (`~180px` wide) + right content (`~844px`); body contains no top control bar (the shell draws it). All pages use only the current shared HMI/Web template/CSS subset; no new compiler rules, no new DisplayList ops; both targets must compile with zero diagnostics.
- **Gallery sections (pinned 7-section catalog)**: `layout` (box tree, row/column, padding/gap, fixed boxes with fill/stroke), `text` (ASCII/CJK mixed, sizes/colors), `buttons` (tap counter, event echo, multiple buttons), `lists` (conditional panel `v-if` + keyed `v-for` add/remove), `state` (reactive state, `ref`, `computed`, `watch` visible output), `input` (single-line inputs with input/confirm/focus/blur echo, caret/selection/preedit; shortcut hints text for selection/undo/redo/word/clipboard), `updates` (dynamic counters and local/partial update display state). Left menu items switch `activeSection` via `@tap`; each section has unique visible text; state includes at least one `reactive`, `ref`, `computed` and `watch` usage.
- **Compiled packages**: `build/gallery/web` (web target; `index.html`, `pages/index/index.js`, `pages/index/index.css`, runtime, manifest/sig) and `build/gallery/hmi` (HMI target; dynamic page emits `pages/index/index.hmi.js`, no `index.hmi.bin`; manifest/sig). Generated directories stay gitignored (`build/`).
- **Single-window contract**: window 1024x768; top bar 56px always native shell; body frame 1024x712 at y=56 drawn from the active stack. Top bar has `[Native]` and `[Web]` buttons and a backend selector button `[Backend: <label>]`; clicking the backend opens a shell-drawn overlay list of probe entries (enabled ones selectable; disabled entries shown with grey state and reason text; click disabled does nothing except show reason; click outside/Esc closes). Default mode is Native. Switching modes performs a full body swap, never mixes stacks; both views stay alive so each stack's own state survives switching; states are not synchronized across modes.
- **Mode switch/focus/input contract**: top bar clicks always route to shell. Body mouse/keyboard/IME/wheel events route only to active view, with body coordinates translated by subtracting top-bar height. On any mode switch, shell releases active view focus and clears tracked modifiers/held keys (`HostInputAdapter` `Focused(false)` + preedit cancel for native; CEF `set_focus(false)`/`set_hidden(true)` for web); entering a mode sends the inverse focus/visibility. Web create/load/frame/pump failure keeps/returns Native with visible shell status reason; no silent fallback. Clipboard/word editing/keymap/IME in native mode reuse D10/D11 `HostInputAdapter` and `DynamicSession`; native `SetImeAllowed`/`SetImeCursorArea` actions map to `window.set_ime_allowed`/`set_ime_cursor_area`.
- **Native view contract**: loads `<hmi-dir>/pages/index/index.hmi.js` (fail closed with named error if missing/invalid); `DynamicSession::load` with `ViewportSize { width: 1024, height: 712 }`; `WinitInputState` translates real winit events into `HostInputEvent`; `HostInputAdapter::new()` default editing keybindings; renders full/partial RGBA body frames from session pixels; exposes test hooks for section clicks/input state/pixels. No hardcoded fixture script inside the binary.
- **Web view contract**: CEF windowless OSR only (software path per CEF-08; GPU compositing remains disabled to avoid black frames), created/loaded with `load_offline_dir(web-dir)` and bounds `1024x712`; pumped on the main thread via CEF external message pump from the winit event loop; latest OSR frame converted BGRA->RGBA for compositor; input forwarding covers mouse move/left click (including coordinates relative to body), keyboard printable/control keys and IME preedit/commit via CEF OSR host methods; CEF child-process args handled before strict CLI parsing (boot early with windowless options).
- **CEF process/boot contract (Adjudication 5 A)**: CEF browser process runs in the same gallery process (no separate helper process or frame/input IPC); CEF child-process args (`--type=` detection) are handled before strict CLI parsing, and interactive/`--check`/`--smoke` runs initialize windowless OSR early in `main` before creating the winit event loop; `--help` and `--list-backends` skip CEF boot entirely and need no CEF runtime; if boot/create fails, return a mapped error so interactive mode keeps/falls back to Native with status while `--check`/`--smoke` fail closed; a hard CEF crash taking down the window is an accepted residual risk for this demo.
- **CEF API additions** (`omnilet-cef`): new child module `src/osr.rs` (keeping `lib.rs <=800` lines; move/extract enough existing inline code/tests to hit the cap) adds public frame/input APIs: `OsrFrame { width, height, rgba }` or `osr_frame_rgba() -> Option<OsrFrame>`, mouse move/click, key send, IME preedit/commit, focus/visibility setters, and a `pump` helper; pure conversion/mapping helpers live in separate small modules/files and are unit-tested without booting CEF. CEF boot/initialize failures return a mapped `WebviewError` instead of panicking; a debug-only injected failure hook (`OMNILET_GALLERY_TEST_WEB_FAIL=1`) exercises the gallery fallback path.
- **Compositor/presenter contract**: gallery crate composes top bar and active body into one `1024x768` RGBA frame and presents via wgpu. New public raw-frame presentation path in `omnilet-hmi-host` (`GpuRenderer`/new child module, file budgets respected) uploads full/rect RGBA frames; backend selection accepts explicit `PresentBackend::{Auto, Vulkan, Gl}` (OpenGL/GLES); existing `new()`/`with_fonts()` default Auto and all existing goldens/tests stay unchanged. Shell top bar frames are built as DisplayList v3 ops and rasterized with existing HMI renderer; hit testing is pure rectangle logic.
- **Backend probe/selector contract**: probe entries are `BackendEntry { id, label, kind, enabled, reason }`. Native Linux probe candidates: `vulkan` and `gl` (label OpenGL/GLES) tested via wgpu adapter/instance availability; `metal` and `dx12` always appear disabled with platform reason; Web entries `webgl` and `webgpu` appear disabled with OSR/verification reason and current web path shown as info. Default selection is Auto resolving to the first probe-enabled backend (prefer Vulkan then GL); explicit `--backend <id>` selects only an enabled entry; runtime switch attempts to recreate presenter with target backend on the same window; on failure keep previous backend, log `GALLERY_BACKEND ... status=fallback`, and update shell status; `--list-backends` prints the table and exits 0.
- **CLI contract (`./omnilet.sh gallery`)**: add `pixi.toml` tasks `gallery = "bash scripts/run_gallery.sh"`, `gallery-build = "bash scripts/run_gallery.sh --build-only"`, `gallery-check = "bash scripts/run_gallery.sh --check"`, `gallery-smoke = "bash scripts/run_gallery.sh --smoke"`, `gallery-backends = "bash scripts/run_gallery.sh --list-backends"` (default `gallery` command is the interactive demo; task forms avoid pixi argument-forwarding ambiguity, and direct flag forms remain supported). `scripts/run_gallery.sh` supports:
  - default: compile both packages into `build/gallery/web` and `build/gallery/hmi` through the real compiler CLI, set CEF runtime `LD_LIBRARY_PATH` to include `$PWD/target/debug`, then `cargo run -p omnilet-gallery --bin omnilet-gallery -- --web-dir <repo>/build/gallery/web --hmi-dir <repo>/build/gallery/hmi`.
  - `--build-only`: compile both packages and exit 0.
  - `--no-build`: skip compilation and run existing packages.
  - `--check`, `--smoke`, `--list-backends`, `--backend <id>`: forwarded to the gallery binary (build still runs unless `--no-build`).
  - `--help`: print usage without building.
  - preflight errors: missing `pnpm`/compiler/cargo/CEF runtime produce clear nonzero failure, no silent skip.
- **Automated check/smoke outputs (pinned)**: gallery binary supports `--check` (headless/in-process: loads both packages, drives all 7 native sections + synthetic input/IME/clipboard actions, boots windowless CEF OSR and verifies painted frame + offline serving + click/key frame changes, runs backend probe) and `--smoke` (real single window under X11: opens window, verifies Native→Web→Native full body swap, all 7 sections, caret/IME actions, full-vs-partial pixels, prints ready/smoke lines, exits 0 only on success). Exact success lines:
  - interactive launch prints `GALLERY_READY mode=native size=1024x768 backend=<id>`;
  - `--check` prints `GALLERY_NATIVE sections=7 input=ok edit=ok`; `GALLERY_WEB painted=1 served=<n> click=ok key=ok`; `GALLERY_BACKENDS native_enabled=<n> webgl=disabled webgpu=disabled`; final exact `GALLERY_CHECK ok`;
  - `--smoke` opens the real single window, drives internal deterministic transitions plus a real XTEST input leg (click top-bar `[Web]`/`[Native]`, click left-menu section buttons in both modes under focus/topmost/coordinate guards, release keys/buttons before completion) and prints `GALLERY_WINDOW_SMOKE native=ok web=ok toggle=ok sections=7 caret=exact input=xtest`;
  - failures print `GALLERY_ERROR <stage> <reason>` to stderr, exit nonzero, and emit no success line.
- **Fixed-X11 gallery wrapper**: new `scripts/run_fixed_x11_gallery.sh` requires `DISPLAY` and `XAUTHORITY` from caller, unsets `XMODIFIERS` for deterministic gallery runs, sets CEF runtime env as needed, and runs `bash scripts/run_gallery.sh "$@"`; used for `--check` and `--smoke` evidence under `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 60 bash scripts/run_fixed_x11_gallery.sh --smoke`.
- **File limits/extraction**: `crates/omnilet-gallery/src/*.rs` and tests stay <=800 lines each; `crates/omnilet-cef/src/lib.rs` must drop to <=800 while adding `src/osr.rs`; `crates/omnilet-hmi-host/src/gpu.rs` stays <=800 (extract child module if needed); format only touched leaf files with `rustfmt --edition 2024 --config skip_children=true <file>` (never workspace-wide fmt); keep `Cargo.lock` in sync if dependencies change.
- **No silent scope expansion**: no new DisplayList ops/version, no new template directives/CSS outside shared subset, no real WebGL/WebGPU content, no Metal/D3D enablement, no cross-mode state sync, no multi-page routing, no changes to existing D1-D11 smoke outputs/goldens.

### Automated Test Acceptance matrix

| Requirement | Test file / test focus (failing first) | Exact command | Pass criteria |
|---|---|---|---|
| Gallery source compiles to both targets with deterministic expected artifacts | `compiler/tests/gallery-project.test.ts` (`gallery_project_dual_target_*`) | `pixi run pnpm --dir compiler exec vitest run tests/gallery-project.test.ts` | both targets rc=0; web has `index.html` + `pages/index/index.js`; HMI has `pages/index/index.hmi.js` and no `index.hmi.bin`; zero diagnostics; repeat build byte-identical; no changes to existing fixture outputs |
| 7-section gallery content: all current features/components/layouts/UI reachable and interactive | `crates/omnilet-gallery/tests/gallery_page.rs` (`gallery_sections_*`, `gallery_input_*`, `gallery_state_*`), `compiler/tests/browser/gallery.spec.ts` (`gallery web sections and input`) | `pixi run cargo test -p omnilet-gallery --test gallery_page`; `pixi run pnpm --dir compiler exec playwright test tests/browser/gallery.spec.ts` | all 7 section buttons switch visible content uniquely; layout/text/button/list/state/input/updates actions work; reactive/ref/computed/watch observably update; input/confirm/focus/blur echo updates; web browser test passes on compiled web package |
| Native window shell, top bar, body composition and mode layout | `crates/omnilet-gallery/tests/shell_layout.rs` (`shell_topbar_*`, `shell_mode_*`, `shell_hit_*`) | `pixi run cargo test -p omnilet-gallery --test shell_layout` | top bar always native 56px; body starts at y=56; mode buttons/backend overlay hit regions exact; full body swap; top bar stays fixed across modes; no mixed body; independent view state survives mode switch |
| Native package loading and input/editing parity | `crates/omnilet-gallery/tests/native_view.rs` (`native_load_*`, `native_input_*`, `native_edit_*`) | `pixi run cargo test -p omnilet-gallery --test native_view` | loads compiled `index.hmi.js`; fail-closed on missing script; tap/key/text/IME preedit+commit/confirm/focus/blur work; selection/undo/redo/word/clipboard/keymap paths work; `SetImeCursorArea` equals session caret; partial/full pixels equal; independent state preserved after mode round-trip |
| CEF OSR frame/input API and pure mappings | `crates/omnilet-cef/src/osr/tests.rs` (`osr_frame_*`, `osr_input_*`) + `crates/omnilet-gallery/tests/cef_mapping.rs` (`cef_key_*`, `cef_mouse_*`, `cef_ime_*`) | `pixi run cargo test -p omnilet-cef`; `pixi run cargo test -p omnilet-gallery --test cef_mapping` | BGRA->RGBA conversion exact/dimensions validated; mouse/key/IME mappings cover printable/control/named/named+modifiers/preedit/commit; invalid/overflow fail closed; boot failure maps to `WebviewError` (no panic path); existing CEF/container tests stay green |
| Web view embedding, mode switch and fallback | `crates/omnilet-gallery/tests/mode_switch.rs` (`mode_switch_*`, `mode_focus_release_*`, `web_fallback_*`) | `pixi run cargo test -p omnilet-gallery --test mode_switch` | focus/held keys released on every switch; body input routes only to active view with body-offset coordinates; web create/load/frame failure returns Native + visible status; injected boot failure keeps gallery runnable (interactive) and fail-closed for `--check`; no stuck modifiers/keys |
| Backend probe and selector honesty | `crates/omnilet-gallery/tests/backend_probe.rs` (`probe_*`, `selector_*`, `backend_switch_*`) + `crates/omnilet-hmi-host/src/gpu_probe.rs` unit tests | `pixi run cargo test -p omnilet-gallery --test backend_probe`; `pixi run cargo test -p omnilet-hmi-host --lib`; `./omnilet.sh gallery-backends`; for each enabled native id `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 60 bash scripts/run_fixed_x11_gallery.sh --smoke --backend <id>` | injected probe table yields exact enabled/disabled/reasons; disabled entries never switch; enabled switch updates status and keeps window/mode; failed switch keeps previous backend with fallback log; Linux real probe prints >=1 enabled native backend or explicit unavailable reasons and always disabled metal/dx12/webgl/webgpu reasons; each enabled backend real smoke exits 0; disabled `--backend metal` fails closed; existing `gpu_probe` outputs unchanged |
| CLI script contract and direct launch | `scripts/test_gallery_cli.sh`, `crates/omnilet-gallery/tests/cli_contract.rs` (`cli_*`) plus shell syntax check | `bash -n scripts/run_gallery.sh scripts/run_fixed_x11_gallery.sh`; `pixi run bash scripts/test_gallery_cli.sh` | `--help` and `gallery-backends` rc0 without building or booting CEF; `--build-only`/`gallery-build` rc0 writes both packages; missing args/tools fail closed nonzero with clear stderr; `./omnilet.sh gallery --build-only`; missing CEF runtime keeps `--help`/`--list-backends` working and makes `--check` fail closed |
| Headless automated check (`--check`) | `crates/omnilet-gallery/tests/check_mode.rs` + real run under fixed X11 | `pixi run cargo test -p omnilet-gallery --test check_mode`; `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 60 bash scripts/run_fixed_x11_gallery.sh --check` | unit check-stage assertions pass; real run rc=0; stdout contains exact pinned lines `GALLERY_NATIVE sections=7 input=ok edit=ok`, `GALLERY_WEB painted=1 served=<n> click=ok key=ok`, `GALLERY_BACKENDS native_enabled=<n> webgl=disabled webgpu=disabled`, final exact `GALLERY_CHECK ok`; no `GALLERY_ERROR` |
| Real single-window smoke (`--smoke`) and interactive launch readiness | `crates/omnilet-gallery/tests/window_smoke_contract.rs` + fixed-X11 repeated runs | `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 60 bash scripts/run_fixed_x11_gallery.sh --smoke` (3 repeats); interactive `timeout 30 bash scripts/run_fixed_x11_gallery.sh` | smoke rc=0, exact `GALLERY_WINDOW_SMOKE native=ok web=ok toggle=ok sections=7 caret=exact input=xtest`, zero `GALLERY_ERROR`, 3 repeats exact; interactive launch prints `GALLERY_READY mode=native size=1024x768 backend=<id>` before timeout and no error; |
| Visual/display effect baselines and evidence | `crates/omnilet-gallery/tests/section_render.rs` (`section_render_hashes_*`) + evidence screenshots | `pixi run cargo test -p omnilet-gallery --test section_render`; evidence script captures PNGs | deterministic RGBA hashes match pinned baseline for all 7 native sections at initial state; full-vs-partial pixels equal; tracked evidence PNG screenshots generated and inspected for top bar/left menu/right content |
| Existing D1-D11 regression and fixed-X11 IME prefix | existing suites + `window_smoke` fixed-X11 wrapper | `pixi run cargo test -p omnilet-hmi-host`; `pixi run cargo test -p omnilet-hmi-render`; `pixi run check-goldens`; `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke` | existing D1-D11 tests/goldens unchanged; hmi-render 77, hmi-host >=110 default + 15 ignored; fixed-X11 `window_smoke` remains exact 11 lines with one `IME_CANDIDATE`; gallery changes do not alter old modes' outputs |
| Workspace/full gates and evidence log | repo gates + evidence | `pixi run cargo test --workspace`; `pixi run cargo clippy --workspace --all-targets -- -D warnings`; `pixi run check-goldens`; `pixi run test-unit`; `pixi run ci-all`; `pixi run accept-mvp`; `pixi run language-gate`; `python3 scripts/check-memory-budget.py` | all rc=0; workspace tests >= baseline 334 + new gallery/CEF tests; clippy clean; ci-all 0 red / 23; accept-mvp pass; language-gate pass; memory <=18000; `docs/plans/hmi-gallery-demo/evidence/gallery.log` records commands, exact outputs, backend probe results, 3 smoke repeats, screenshots, full gates |

Baseline counts at plan revision (2026-12-27): workspace 334 passed + 15 ignored; hmi-render 77; hmi-host 110 default + 15 ignored; compiler 267; ci-all 23/23; fixed-X11 `window_smoke` 11 lines exact. Gallery work adds new crates/tests without deleting or weakening D1-D11 coverage; only superseded tests, if any, require a documented replacement.

---

### Task 0: Scaffold gallery source and workspace crate, prove dual-target build

**Files:**
- Create: `examples/hmi-gallery/app.json`, `examples/hmi-gallery/pages/index/index.json`, `index.html`, `index.css`, `index.ts` (initial complete section skeleton or minimal placeholder expanded in Task 1)
- Create: `compiler/tests/gallery-project.test.ts`
- Create: `crates/omnilet-gallery/Cargo.toml`, `crates/omnilet-gallery/src/main.rs`, `crates/omnilet-gallery/src/lib.rs` (module skeleton)
- Modify: `Cargo.lock` only if dependency manifest changes require it (existing workspace crates only; no new crate versions)

**Interfaces:** consumes compiler CLI (`--target web|hmi`), workspace member conventions; produces dual-target gallery project and workspace member whose feature graph builds under existing workspace gates.

- [ ] **Step 1: Write failing dual-target compiler test** (`gallery_project_dual_target_artifacts`, `gallery_project_build_is_deterministic`) and add minimal gallery source. Run: `pixi run pnpm --dir compiler exec vitest run tests/gallery-project.test.ts`; expected FAIL until source/targets emit expected artifacts.
- [ ] **Step 2: Create gallery source and crate skeleton**; confirm both compiler targets emit expected files, crate compiles, and workspace feature graph is green. Run: `pixi run pnpm --dir compiler exec vitest run tests/gallery-project.test.ts`; `pixi run cargo test --workspace`; `pixi run cargo clippy --workspace --all-targets -- -D warnings`; expected PASS. If workspace feature graph conflicts (PIT-26) appear, record the measured conflict and STOP for user adjudication before changing the crate/workspace placement; do not silently move the binary into another crate.
- [ ] **Step 3: Commit** `git add ...`; `git commit -m "feat(gallery): scaffold dual-target HMI gallery project"`.

### Task 1: Complete gallery sections with native/web page behavior tests and baselines

**Files:**
- Modify: `examples/hmi-gallery/pages/index/index.{html,css,ts,json}`
- Create: `crates/omnilet-gallery/tests/gallery_page.rs` (loads compiled HMI script through `DynamicSession`)
- Create: `compiler/tests/browser/gallery.spec.ts`
- Create: `crates/omnilet-gallery/tests/section_render.rs` (deterministic native section RGBA hashes)
- Create: `docs/plans/hmi-gallery-demo/evidence/` (later task writes screenshots/logs)

**Interfaces:** consumes compiler output; produces all 7 pinned sections (left menu + right content), event handlers, reactive/ref/computed/watch state, deterministic headless native renders, real Chromium web checks.

- [ ] **Step 1: Write failing tests** for 7 section buttons/unique content, list add/remove, `v-if` panel, button counter, input/confirm/focus/blur echo, reactive/ref/computed/watch visible values, and web Playwright equivalents. Run: `pixi run cargo test -p omnilet-gallery --test gallery_page`; `pixi run pnpm --dir compiler exec playwright test tests/browser/gallery.spec.ts`; expected FAIL.
- [ ] **Step 2: Implement gallery sections and handlers** in the shared subset only; generate/pin deterministic RGBA hashes for each native section. Run same commands + `pixi run cargo test -p omnilet-gallery --test section_render`; expected PASS. Verify `pixi run pnpm --dir compiler exec tsx src/cli.ts --dir examples/hmi-gallery --out build/gallery/web --app-id dev.omnilet.gallery --target web` and `--target hmi` both rc=0; inspect web/HMI output manually.
- [ ] **Step 3: Focused gates** `pixi run cargo test -p omnilet-gallery --test gallery_page --test section_render`; `pixi run pnpm --dir compiler exec vitest run tests/gallery-project.test.ts`; `pixi run pnpm --dir compiler exec playwright test tests/browser/gallery.spec.ts`; expected PASS.
- [ ] **Step 4: Commit** `git commit -m "feat(gallery): implement seven-section web and native gallery content"`.

### Task 2: Native shell, compositor/presenter and native view

**Files:**
- Create: `crates/omnilet-gallery/src/cli.rs`, `shell.rs`, `presenter.rs`, `native_view.rs`, `backend.rs`, `smoke.rs` (split files to stay <=800 lines; `lib.rs` exports modules)
- Modify: `crates/omnilet-hmi-host/src/gpu.rs` (raw RGBA present path) and/or `src/gpu_probe.rs` (backend probe API/types; extract child module if line cap threatened)
- Create: `crates/omnilet-gallery/tests/shell_layout.rs`, `crates/omnilet-gallery/tests/native_view.rs`

**Interfaces:** consumes `DynamicSession`, `HostInputAdapter`, `WinitInputState`, `FontRegistry`/rasterizer, DisplayList v3 encoding/raster, wgpu surface; produces top-bar shell state/hit testing/rendering, full-window composite frames, native package view with real input/IME/clipboard paths, backend probe table, initial `--hmi-dir` window runner.

- [ ] **Step 1: Write failing tests** for shell top-bar geometry/hit testing (mode buttons, backend overlay entries), composited frame layout (top bar + body offset), native package load fail-closed, native event routing (tap/key/text/IME preedit+commit/confirm/focus/blur), editing paths (selection/undo/redo/word/clipboard/keymap), caret action equality, backend probe table rendering/disabled reasons. Run: `pixi run cargo test -p omnilet-gallery --test shell_layout --test native_view --test backend_probe`; expected FAIL.
- [ ] **Step 2: Implement shell, presenter/compositor, native view, probe types**; keep existing `GpuRenderer` default behavior unchanged and old tests green. Run: `pixi run cargo test -p omnilet-gallery`; `pixi run cargo test -p omnilet-hmi-host`; `pixi run cargo test -p omnilet-hmi-render`; expected PASS. File check: every touched `.rs` <=800 lines.
- [ ] **Step 3: Focused clippy/test** `pixi run cargo clippy -p omnilet-gallery -p omnilet-hmi-host --all-targets -- -D warnings`; expected PASS.
- [ ] **Step 4: Commit** `git commit -m "feat(gallery): add native shell compositor and package view"`.

### Task 3: CEF OSR frame/input APIs and failure mapping

**Files:**
- Create: `crates/omnilet-cef/src/osr.rs` + `crates/omnilet-cef/src/osr/input_map.rs` (or similarly split pure modules/tests), `crates/omnilet-cef/src/osr/tests.rs`
- Modify: `crates/omnilet-cef/src/lib.rs` (extract existing inline `dispatch_guard_tests` module into `src/dispatch_guard_tests.rs` and keep `#[cfg(test)] mod dispatch_guard_tests;` so `lib.rs` lands <=800 lines after adding `mod osr`; map boot/initialize failure to `WebviewError` and honor existing `OMNILET_TEST_ENGINE_BOOT_FAIL` debug hook)
- Create: `crates/omnilet-gallery/tests/cef_mapping.rs`

**Interfaces:** consumes `cef` bindings `BrowserHost::{send_mouse_move_event, send_mouse_click_event, send_key_event, ime_set_composition, ime_commit_text, set_focus, was_hidden, was_resized}`; produces `OsrFrame` RGBA snapshot, mouse/key/IME forwarding methods, focus/visibility/pump helpers, pure mapping tests.

- [ ] **Step 1: Write failing tests** for BGRA->RGBA full-frame conversion, dimensions/empty/null handling, key/mouse/IME mapping (printable, modifiers, named keys, preedit cursor/commit, invalid map fail closed), and gallery fallback/error mapping. Run: `pixi run cargo test -p omnilet-cef`; `pixi run cargo test -p omnilet-gallery --test cef_mapping`; expected FAIL.
- [ ] **Step 2: Implement `osr.rs` APIs and boot-failure return path**; keep CEF-08 headless OSR flags unchanged; verify `lib.rs <=800`; run same tests + `pixi run cargo test -p omnilet-container`; expected PASS.
- [ ] **Step 3: Focused gates** `pixi run cargo clippy -p omnilet-cef -p omnilet-gallery --all-targets -- -D warnings`; expected PASS. Real CEF verification is via Task 6 `--check`/`--smoke` under fixed X11; `cargo test` never calls CEF boot in-process (argv crash constraint).
- [ ] **Step 4: Commit** `git commit -m "feat(cef): expose OSR frame and input forwarding APIs"`.

### Task 4: Web view embedding, mode switching, input/focus/IME routing and fallback

**Files:**
- Create: `crates/omnilet-gallery/src/web_view.rs` (CEF backend wrapper, frame pump, coordinate translation, UI event mapping), `crates/omnilet-gallery/src/mode_router.rs`
- Modify: `crates/omnilet-gallery/src/{main.rs,shell.rs,presenter.rs,native_view.rs,smoke.rs}`
- Create: `crates/omnilet-gallery/tests/mode_switch.rs`

**Interfaces:** consumes CEF OSR APIs from Task 3 + shell/native view from Task 2; produces single-window Native/Web full body switch, top-bar-always-native routing, input focus/modifier release on switch, CEF OSR pump in winit loop, fallback on web failure, debug failure hook `OMNILET_GALLERY_TEST_WEB_FAIL=1`.

- [ ] **Step 1: Write failing tests** for full-body mode swap with independent state preservation, focus/modifier/key release on every switch, body-coordinate translation, active-view-only event routing, web failure fallback to Native with status, and `--check` web stage failure paths. Run: `pixi run cargo test -p omnilet-gallery --test mode_switch`; expected FAIL.
- [ ] **Step 2: Implement web view, pump integration, routing and fallback**; ensure native-only launch remains functional when CEF unavailable. Run same test + `pixi run cargo test -p omnilet-gallery`; expected PASS.
- [ ] **Step 3: Focused clippy/test** `pixi run cargo clippy -p omnilet-gallery --all-targets -- -D warnings`; expected PASS.
- [ ] **Step 4: Commit** `git commit -m "feat(gallery): embed web view and route mode switching"`.

### Task 5: Backend probe selector, runtime switching and fallback

**Files:**
- Modify: `crates/omnilet-gallery/src/{backend.rs,shell.rs,presenter.rs,cli.rs}`; `crates/omnilet-hmi-host/src/gpu.rs` and/or `gpu_probe.rs`
- Create: `crates/omnilet-gallery/tests/backend_probe.rs`

**Interfaces:** consumes wgpu backend instances (`Backends::VULKAN`, `Backends::GL`) and presenter recreate path; produces dynamic `BackendEntry` table, top-bar overlay selector (enabled/disabled/reason), CLI `--list-backends`/`--backend`, fail-closed runtime switch.

- [ ] **Step 1: Write failing tests** for probe table build from injected results, disabled entries not selectable, runtime switch success/failure fallback, status/log lines, exact disabled reasons for metal/dx12/webgl/webgpu, and CLI backend validation. Run: `pixi run cargo test -p omnilet-gallery --test backend_probe`; expected FAIL.
- [ ] **Step 2: Implement probe/selector/switch**; keep existing `GpuRenderer` defaults/tests unchanged; run tests + `pixi run cargo test -p omnilet-hmi-host`; expected PASS.
- [ ] **Step 3: Focused gates** `pixi run cargo clippy -p omnilet-gallery -p omnilet-hmi-host --all-targets -- -D warnings`; expected PASS.
- [ ] **Step 4: Commit** `git commit -m "feat(gallery): add probed backend selector with fail-closed switching"`.

### Task 6: Direct CLI launcher, check/smoke modes, fixed-X11 evidence

**Files:**
- Create: `scripts/run_gallery.sh`, `scripts/run_fixed_x11_gallery.sh`, `scripts/test_gallery_cli.sh`
- Modify: `pixi.toml` (add `gallery`, `gallery-build`, `gallery-check`, `gallery-smoke`, `gallery-backends` tasks), `crates/omnilet-gallery/src/{cli.rs,smoke.rs,main.rs}`, create `crates/omnilet-gallery/src/xtest_smoke.rs` (uses pinned `x11-dl = "=2.21.0"` already in lock; real XTEST click leg with window-XID/absolute-coordinate/focus/topmost guards and release cleanup)
- Create: `crates/omnilet-gallery/tests/check_mode.rs`, `crates/omnilet-gallery/tests/window_smoke_contract.rs`, `crates/omnilet-gallery/tests/cli_contract.rs`
- Create: `docs/plans/hmi-gallery-demo/evidence/gallery.log` and screenshots under `evidence/screens/`

**Interfaces:** consumes all prior tasks; produces `./omnilet.sh gallery` interactive launch, `--build-only`/`--no-build`/`--help`/`--list-backends`/`--backend`/`--check`/`--smoke`, pinned output lines, fixed-X11 wrapper, evidence log.

- [ ] **Step 1: Write failing CLI/check/smoke contract tests** (`--help`, `--build-only` artifacts, bad args/tools fail closed, `--list-backends`, pinned `GALLERY_CHECK`/`GALLERY_WINDOW_SMOKE ... input=xtest` lines, XTEST guard/cleanup tests, failure produces no success line). Run: `pixi run cargo test -p omnilet-gallery --test check_mode --test window_smoke_contract --test cli_contract`; expected FAIL.
- [ ] **Step 2: Implement scripts/tasks/check/smoke modes**; `bash -n scripts/run_gallery.sh scripts/run_fixed_x11_gallery.sh`; `pixi run bash scripts/test_gallery_cli.sh`; `./omnilet.sh gallery --build-only`; expected PASS and both packages in `build/gallery/web` + `build/gallery/hmi`.
- [ ] **Step 3: Real fixed-X11 runs and evidence**:
  - `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 60 bash scripts/run_fixed_x11_gallery.sh --check` -> rc 0 with exact pinned lines and `GALLERY_CHECK ok`.
  - `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 60 bash scripts/run_fixed_x11_gallery.sh --smoke` -> repeat 3 times, each rc 0 with exact `GALLERY_WINDOW_SMOKE native=ok web=ok toggle=ok sections=7 caret=exact input=xtest`.
  - `./omnilet.sh gallery-backends` -> record enabled/disabled table; for each enabled native backend id run `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 60 bash scripts/run_fixed_x11_gallery.sh --smoke --backend <id>` -> rc 0 and exact smoke line; record disabled backend rejection (`--backend metal` nonzero, no success line).
  - Interactive readiness: `timeout 30 bash scripts/run_fixed_x11_gallery.sh` -> prints `GALLERY_READY mode=native size=1024x768 backend=<id>` and no `GALLERY_ERROR` (timeout exit is expected for interactive run).
  - Existing regression: `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke` -> exact 11 lines unchanged.
  - Capture screenshots/commands/outputs into `docs/plans/hmi-gallery-demo/evidence/gallery.log` and `evidence/screens/`; record actual backend probe table and any disabled reasons.
- [ ] **Step 4: Commit** `git commit -m "feat(gallery): add CLI launcher and fixed-X11 gallery evidence"`.

### Task 7: Living docs, full gates and archive closeout

**Files:**
- Modify: `docs/modules/hmi-host.md`, `docs/modules/hmi-input.md`, `docs/modules/hmi-compiler-target.md` (gallery references only if behavior contracts change; shared subset/goldens unchanged), `docs/modules/README.md`, `docs/plans/README.md`, `docs/plans/mvp-long-range/PLAN.md`, `.agents/memorys/status.md`, `.agents/memorys/pitfalls.md` (only if a new pitfall occurs), append `docs/plans/hmi-gallery-demo/evidence/gallery.log`
- Move: `git mv docs/plans/hmi-gallery-demo docs/plans/_archive/hmi-gallery-demo`

**Interfaces:** consumes Tasks 0-6; produces documented gallery architecture/CLI/backend contract/screenshots/evidence, synced indexes/status, archived plan, clean tree.

- [ ] **Step 1: Update living docs/status/index/plan header** with gallery page catalog, single-window shell/mode switch/backend selector/CLI contract, measured backend probe results, screenshots/evidence links, residual boundaries and new verified commands; update `status.md` within memory budget.
- [ ] **Step 2: Run full gates**: `pixi run cargo test --workspace`; `pixi run cargo clippy --workspace --all-targets -- -D warnings`; `pixi run check-goldens`; `pixi run test-unit`; `pixi run ci-all`; `pixi run accept-mvp`; `pixi run language-gate`; `python3 scripts/check-memory-budget.py`; plus Task 6 fixed-X11 commands. Expected all rc=0; workspace tests >=334 + new tests; ci-all 0 red / 23; accept-mvp pass; memory <=18000; exact pinned gallery lines and unchanged 11-line `window_smoke`.
- [ ] **Step 3: Archive, sync and commit**: `git mv docs/plans/hmi-gallery-demo docs/plans/_archive/hmi-gallery-demo`; `pixi run agent-sync`; update stale active plan paths; commit `docs(gallery): close HMI gallery demo round` with memory trailer; push and confirm clean tree.

## Review Focus

1. **Direct CLI launch is real** — `./omnilet.sh gallery` builds both packages and opens the single interactive window with no hidden manual step; `--build-only`, `--check`, `--smoke`, `--list-backends` are deterministic and fail closed.
2. **Same-source dual-target stays honest** — one gallery source, shared current subset, zero compiler diagnostics on both targets, no shell duplication, no new DisplayList ops/compiler rules, existing D1-D11 golden/smoke outputs untouched.
3. **Single-window architecture matches the ruling** — top bar always native; whole body swaps between native and web stacks; no mixed bodies; independent per-mode state; focus/held keys released on switch; web failure falls back to native visibly.
4. **CEF OSR integration is contained and verifiable** — frame conversion/input/IME forwarding APIs tested at pure-mapping level; real OSR paint/offline serving/click/key checked in `--check`; same main-thread external pump contract; CEF-08 software OSR flags preserved; lib.rs <=800 after extraction.
5. **Backend selector never lies** — only probed native backends enabled; Metal/D3D/WebGL/WebGPU disabled with explicit reasons; runtime switch failure keeps previous backend visibly; actual Linux probe results recorded in evidence.
6. **Test/acceptance coverage is executable and tier-honest** — every requirement maps to named tests/commands/pass criteria; default cargo tests never boot CEF in-process; real X11/CEF runs are separate fixed-X11 commands with pinned lines and 3-repeat evidence.
7. **File/memory/gate discipline** — all touched files <=800 lines, no workspace fmt, lockfile hygiene, memory budget <=18000, full gates and archive closeout.

## Plan/test/acceptance re-review record (2026-12-27, sequential 3-role review)

Sequential review roles: Test & Acceptance officer, Correctness/Architecture officer, Evidence & Integration officer. First pass on this detailed plan identified the following gaps and all were folded into the plan:

- **F1 CLI direct-launch acceptance was underspecified** -> pinned `scripts/run_gallery.sh` behavior, `pixi.toml` `gallery` task, `--build-only`/`--no-build`/`--help`/`--list-backends`/`--backend`/`--check`/`--smoke`, exact `GALLERY_READY`/`GALLERY_CHECK`/`GALLERY_WINDOW_SMOKE` lines, preflight fail-closed messages and a CLI contract test script.
- **F2 Web OSR and input/IME acceptance was too vague for hidden limitations** -> pinned CEF OSR software path (CEF-08), frame conversion + mouse/key/IME forwarding tests, `--check` web painted/offline/click/key evidence, real fixed-X11 `--smoke` three repeats, and explicit retention of the existing 11-line `window_smoke` regression for real IME/caret proof; clarified cargo tests never boot CEF in-process, while `--check`/`--smoke` run under the fixed-X11 wrapper.
- **F3 Gallery coverage and visual baseline were not measurable** -> pinned 7-section catalog with feature mapping, HMI `DynamicSession` and web Playwright behavior tests, deterministic per-section RGBA hash baseline plus tracked evidence PNG screenshots.
- **F4 CEF `lib.rs` is already 812 lines and boot failure currently asserts** -> added explicit file-budget extraction requirement to bring `lib.rs <=800`, new `src/osr.rs` child module with pure mapping tests, and boot/initialize failure mapped to `WebviewError` with debug failure hook for fallback tests.
- **F5 New workspace crate/feature graph and CEF process argv risk** -> Task 0 dual-target/crate/workspace spike with explicit fallback if PIT-26 feature conflict appears, lockfile discipline, and CEF child-process early boot before strict CLI parsing.
- **F6 Backend probing might report adapter availability that cannot actually present** -> split probe (adapter/instance candidate table, injectable unit tests) from attach-time backend switch with fail-closed fallback to previous backend and visible status/log; Linux actual probe table recorded in evidence.
- **F7 Mode switching edge cases (stuck keys/focus, state loss, mixed body)** -> pinned full-body swap, top-bar always native, per-mode view state retention, focus/held-key release each direction, body-coordinate translation, and explicit tests in `mode_switch.rs`.
- **F8 Missing tooling/CEF runtime paths could silently skip or hang** -> scripts preflight `pnpm`/`cargo`/CEF runtime env, fail closed with clear stderr, `bash -n` checks, and `--help` needs no build.

Verdict: **pass with no CRITICAL/HIGH/MEDIUM blocking findings** after folding. Residual LOW notes remain: actual Linux OpenGL/GLES availability is not yet measured until execution (Vulkan is expected via lavapipe); WebGL/WebGPU real support and Metal/Direct3D remain deferred per Adjudication 4 and platform host limits; same-process CEF hard crash can take down the window (accepted per Adjudication 5 A; soft boot/create failures still fall back to Native); seamless interactive manual visual inspection is supplementary to the automated pinned outputs. Execution gate remains **NOT opened** pending explicit user start authorization.

## Post-Adjudication-5 re-review record (2026-12-27, sequential 3-role re-review)

After Adjudication 5 A (same-process early-boot CEF), the same sequential roles re-reviewed the detailed plan. Findings folded:

- **F9 CLI help/list-backends versus early CEF boot and pixi argument forwarding** -> pinned CEF child-arg pre-scan before strict CLI parsing, `--help`/`--list-backends` skip CEF boot entirely (work without CEF runtime), explicit pixi tasks `gallery-build`/`gallery-check`/`gallery-smoke`/`gallery-backends` in addition to direct flag forms.
- **F10 Window smoke lacked real OS input coverage** -> added pinned XTEST input leg (`src/xtest_smoke.rs`, pinned x11-dl) clicking real top-bar mode buttons and left-menu section buttons in both modes with focus/topmost/coordinate guards and key/button release cleanup; smoke success line now ends `input=xtest`; unit tests keep mapping coverage.
- **F11 File-budget and workspace-conflict contingencies were not executable enough** -> pinned extraction of `dispatch_guard_tests` from `omnilet-cef/src/lib.rs` to reach <=800 lines and reuse existing `OMNILET_TEST_ENGINE_BOOT_FAIL` debug hook; Task 0 requires STOP + user adjudication if new-crate workspace feature graph conflicts appear instead of silently relocating the binary.
- **F12 Real backend-switch evidence relied only on unit injection** -> pinned `./omnilet.sh gallery-backends` capture plus fixed-X11 `--smoke --backend <each enabled id>` runs and disabled backend rejection evidence.

Verdict: **pass with no CRITICAL/HIGH/MEDIUM blocking findings**. Residual LOW notes unchanged: actual Linux OpenGL/GLES probe results measured during execution; WebGL/WebGPU/Metal/Direct3D deferred; same-process CEF hard crash accepted per Adjudication 5 A. Execution gate remains **NOT opened**.

## Open items (after detailed plan and review, before execution)

- Execution gate: NOT opened; no gallery/crate/script implementation for this round has started.
- Backend probe actual Linux results (Vulkan/OpenGL/GLES) to be measured in Task 5/6 and recorded in evidence.
- WebGL/WebGPU real support, web-only canvas demos, Metal/Direct3D platform hosts: explicitly deferred (Adjudication 4 A) until CEF OSR probe and separate rulings/platform ports.
- Cross-mode state synchronization: resolved by Adjudication 6 A (independent retained state, no sync); persisted gallery state remains deferred (no manifest/disk gallery state in this round).
- Detailed implementation review will update this plan if Task 0 feature-graph spike or real CEF OSR measurements change boundaries (any such change returns to user adjudication if it reopens a ruled decision).

## Next-step protocol

1. Await explicit user authorization to open the execution gate (`./omnilet.sh gallery` launch acceptance included).
2. Execute Tasks 0-7 in order with failing-first steps, exact commands and acceptance matrix; keep single plan document updated with evidence links and status.
3. Run full gates and fixed-X11 evidence (including 11-line `window_smoke` regression) before closeout; archive via `git mv` to `docs/plans/_archive/hmi-gallery-demo/` and sync indexes/status/memory.
