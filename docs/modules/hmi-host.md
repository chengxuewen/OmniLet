# HMI Host — Track H D3 (host surface foundation)

**Status**: D3 delivered 2026-12-25 (D55, adjudications 1-5 A; execution gate opened 2026-12-25); D4 adds font registry wiring, v3 text GPU parity, and `FONT_SMOKE` in [hmi-text.md](hmi-text.md); D5 adds runtime facade, `DynamicRuntime`, `DynamicSession`, and `DYNAMIC_SMOKE` in [hmi-dynamic.md](hmi-dynamic.md); D6 adds partial GPU upload, session partial pixels, and `PARTIAL_SMOKE` in [hmi-partial.md](hmi-partial.md); D7 adds `InputEditor`, session input APIs, `invoke_with_event`, and `EDIT_SMOKE` in [hmi-input.md](hmi-input.md); D8 adds `HostInputAdapter`, `WinitInputState`, `DynamicSession::blur_input`, and the fixed-X11 `HOST_INPUT_SMOKE` eighth line in [hmi-input.md](hmi-input.md); D9 adds real fixed-X11 ibus/libpinyin IME candidate/caret proof and the ninth `IME_SMOKE` line in [hmi-input.md](hmi-input.md); D10 adds selection/undo/redo editor+session+adapter editing closure and the tenth `EDIT_CLOSURE_SMOKE` line in [hmi-input.md](hmi-input.md); D11 adds configurable keybindings, word editing, internal/system clipboard and the eleventh `EDIT_FOLLOWUP_SMOKE` line in [hmi-input.md](hmi-input.md) | **Evidence**: D3 `docs/plans/_archive/track-h-d3-hmi-host-surface/evidence/d3.log`; D8 `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`; D9 `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`; D10 `docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log`; D11 `docs/plans/_archive/track-h-d11-scope/evidence/d11.log`

D3 lands the host-surface foundation on the fixed Linux X11 baseline: additive
lifecycle slots on the frozen renderer trait, deterministic CPU raster upload
and wgpu presentation with offscreen byte parity, a minimal winit/X11 windowed
smoke, and logical input, IME, and accessibility models. Real text shaping and
local WebView OSR remain separate later rounds.

**Renderer backend architecture (D66, 2026-12-30)**: `GpuRenderer` here is a
presenter only (CPU RGBA upload + fullscreen triangle). The adopted target
architecture is CPU reference backend (Skia CPU raster, Qt Graphics
View-inspired scene/item/dirty-viewport semantics) + optional GPU accelerator
(QML Scene Graph-inspired batching/atlas/render-thread snapshot) + a separate
embedded profile; see [hmi-backend-architecture.md](hmi-backend-architecture.md)
and `docs/plans/hmi-backend-architecture/PLAN.md` (execution gate NOT opened).
Current runtime behavior is unchanged.

## Crate and pinned dependencies

| Crate | Role | Dependencies |
|---|---|---|
| `crates/omnilet-hmi-host` | `gpu` (wgpu offscreen/window presenter), `window` (pure event state), `input` (press/release router), `ime` (bounded composition), `editor` (D7 logical focus/keyboard/IME state machine), `host_input` (D8 platform-neutral adapter), `winit_input` (D8 thin winit conversion), `accessibility` (DisplayList v2 snapshot) | `omnilet-displaylist`, `omnilet-render`, `omnilet-hmi-render`, `wgpu =31.0.1`, `winit =0.30.13` (`x11`, `rwh_06`, no default features), `pollster =1.0.3`; dev-dependency `x11-dl =2.21.0` for fixed-X11 smoke helper |

`omnilet-render` keeps zero backend dependencies and the frozen three ops
(`attach`, `submit`, `report_damage`) with unchanged signatures.

## Renderer lifecycle extension slots

Additive `#[doc(hidden)]` default methods in `crates/omnilet-render/src/lib.rs`:

- `SurfaceSize { width, height }` and `DamageRect { x, y, width, height }` value types.
- `resize(&mut self, size: SurfaceSize) -> Result<(), RenderError>` (default `Ok(())`).
- `detach(&mut self) -> Result<(), RenderError>` (default `Ok(())`, idempotent by contract).
- `device_lost(&mut self) -> Result<(), RenderError>` (default `Ok(())`).
- `report_damage_rects(&mut self, rects: &[DamageRect])` (default no-op).

`RenderError` additively gains `SurfaceLost` and `SurfaceOutdated` so hosts can
distinguish surface acquisition faults from malformed commands.

`HeadlessRenderer` overrides the slots: `resize` requires an attached surface and
dimensions in `1..=MAX_DIMENSION`, updates size, and clears the stored frame;
`detach` clears surface and frame idempotently; `device_lost` clears the frame
but keeps the attached surface so a later submit succeeds; `report_damage_rects`
replaces stored rects in order and sets `full_redraw = false`; `full_redraw =
true` in `report_damage` clears partial rects; zero-size rects are preserved.

## Deterministic CPU raster to wgpu presentation

- `omnilet_hmi_render::renderer::rasterize(&DisplayList) -> Result<Frame, RenderError>`
  is the public deterministic Skia CPU raster path; `HeadlessRenderer::submit`
  delegates to it, so D1/D2 golden PNGs stay byte-identical. D4 adds
  `rasterize_with_fonts` plus `GpuRenderer::with_fonts`/`register_font` so v3
  text uses the explicit font registry; see [hmi-text.md](hmi-text.md).
- `GpuRenderer::new()` creates the wgpu instance; adapter/device/queue are
  acquired lazily at `attach` (software adapters such as lavapipe/llvmpipe are
  accepted; missing adapter returns `AttachFailed("no wgpu adapter")`).
- Offscreen submit uploads `frame.rgba` into an `Rgba8Unorm` source texture and
  draws one fullscreen triangle with nearest sampling and no blending into an
  `Rgba8Unorm` target. Readback uses
  `bytes_per_row = align_up(4 * width, 256)` and strips row padding into an
  exact `width * height * 4` buffer. The 375x48 fixture has 1500-byte rows
  (deliberately not 256-aligned) and pins byte-identical CPU/GPU output.
- Window submit presents the same raster frame through `GpuSurface::Window`:
  `CurrentSurfaceTexture::Lost` maps to `RenderError::SurfaceLost` (clears frame
  and requires reattach); `Outdated` maps to `RenderError::SurfaceOutdated`
  (clears frame, no device loss); other acquisition failures map to
  `CommandsRejected("surface acquire failed")`. `resize` reconfigures the
  surface and clears the frame; `detach` drops the surface; `device_lost`
  requires reattach. `SurfaceLost`/`SurfaceOutdated` are mapped by the host
  window state machine as described below.

## Window event state

`omnilet-hmi-host::window` is a pure Rust state machine without winit types:

- `HostWindowEvent::{Resized { width, height }, RedrawRequested, SurfaceLost,
  SurfaceOutdated, CloseRequested}`.
- `HostAction::{Configure { width, height }, Submit { width, height },
  RecreateSurface, Exit}`.
- `WindowError::InvalidSize`; `WindowState::new` and `Resized` validate
  `1..=MAX_DIMENSION` without mutating state on rejection.
- `WindowState::handle`: `Resized` returns `[Configure, Submit]`;
  `RedrawRequested` returns `[Submit current]`; `SurfaceLost` returns
  `[RecreateSurface]`; `SurfaceOutdated` returns `[Configure current]`;
  `CloseRequested` returns `[Exit]`.
- `WindowState::handle_render_error`: `RenderError::SurfaceLost` ->
  `[RecreateSurface]`, `SurfaceOutdated` -> `[Configure current]`, other errors
  -> empty action list (caller logs/reports).

## Input, IME, and accessibility models

- `InputRouter`: `down(x, y)` records the topmost hit (or `None` for outside,
  zero-size, or non-finite points) as the armed press; `up(x, y)` activates only
  when the same id is topmost at release and then clears the press; `cancel`
  clears the press; `replace_hits` clears any armed press.
- `ImeState`: `IME_MAX_BYTES = 256`; `preedit` rejects oversized text or a cursor
  that is not a char boundary in `0..=text.len()` without mutating state;
  `commit` rejects oversized text without mutating state, otherwise clears the
  composition and returns `None` for empty input or `Some(text)`; `cancel`
  clears composition.
- D7 `editor::InputEditor` adds pre-order focus/cyclic Tab, UTF-8 scalar cursor
  keys, value/preedit limits, normalized `{ type, value }` event payloads,
  controlled reconciliation, and `DynamicSession` input transactions documented
  in [hmi-input.md](hmi-input.md).
- `accessibility::snapshot(&DisplayList) -> Result<Vec<AccessibilityNode>,
  DisplayListError>` walks ops in pre-order: `PushNode` records id/role/parent,
  paint rects are unioned into the node and all open ancestors, `DrawText` and
  `DrawTextV3` text is appended only to the top frame, v1 lists yield an empty
  vec, and extra `PopNode` or unclosed nodes return
  `DisplayListError::UnbalancedNode` without panicking.

## Windowed smoke and Linux X11 baseline

The supported D3 baseline is the fixed Linux x86_64 X11 host (Ubuntu 20.04,
glibc 2.31, X.Org 1.20.13 display `:0`), with `DISPLAY` and `XAUTHORITY` passed
at invocation and never hardcoded in source.

```bash
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 \
  bash scripts/run_fixed_x11_ime.sh window_smoke
```

The example opens a 320x240 window, attaches `GpuSurface::Window`, presents a
320x240 fixture, requests 360x240 after the first present, routes
`Resized`/`RedrawRequested` through `WindowState`, maps submit errors through
`handle_render_error`, resizes and presents a 360x240 frame, then exercises the
input/IME and accessibility models. Since D4 the fixture text node uses
`DrawTextV3` with the bundled default font and prints `FONT_SMOKE font=default`.
Measured D11 output (eleven lines; D10's ten-line output is the byte-identical
historical prefix preserved by D11, while D9's nine-line output, D8's eight-line
output, and D7's seven-line output are historical/superseded):

```text
INPUT_SMOKE active=2 ime_bytes=2
A11Y_SMOKE nodes=2
FONT_SMOKE font=default
DYNAMIC_SMOKE taps=1 patches=1
PARTIAL_SMOKE partial=1 empty=0 full=0
EDIT_SMOKE focus=3 first=abc input=4 confirm=1 ime=1
WINDOW_SMOKE frames=2 resized=true size=360x240
HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1
IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact
EDIT_CLOSURE_SMOKE select_all=3 shift=2 drag=3 undo=ok redo=ok caret=exact
EDIT_FOLLOWUP_SMOKE word=ok copy=ok cut=ok paste=ok keymap=ok caret=exact
```

D8 historical behavior kept through the eighth line: the event loop stays alive
after the first seven lines, runs a fresh session host stage, polls
`window.has_focus()`, asserts `scale_factor() == 1.0`, and spawns the guarded
XTEST helper (`crates/omnilet-hmi-host/examples/support/x11_inject.rs`) with
the window XID, absolute input-center target, and `EventLoopProxy`. It
validates XTEST/keymap/coordinates/focus/topmost target (including GNOME's
composite overlay shape) and aborts with zero XTest calls on mismatch; failures
arrive immediately via `HostSmokeEvent::Failed`, and `Completed` follows the
final key release. D9 keeps that eight-line prefix unchanged, transitions to an
independent 8 s `ImeStage`, and runs the real ibus/libpinyin XTEST sequence
(click first input, 250 ms, `n`/`i`, 800 ms, `space`), verifying every
`SetImeCursorArea` against `session.input_caret()`, the before/during candidate
screenshot diff (outside-input pixels >= 16, one `IME_CANDIDATE` stderr line),
non-ASCII commit/state, and final pixels before printing the exact ninth line.
IME failures print `WINDOW_SMOKE_ERROR ime ...` to stderr and exit nonzero
without the ninth line. D10 keeps that D9 nine-line prefix unchanged, then
transitions without exiting to a fresh 8 s `EditClosureStage` that disables
window IME (`set_ime_allowed(false)`), runs the guarded XTEST editing sequence
(`a,b,c`, Ctrl+Z, Ctrl+Y, Ctrl+A, Left, Shift+Right twice, live pointer drag
with intermediate motion steps), verifies every caret area and exact final
state/pixels, and prints the exact tenth `EDIT_CLOSURE_SMOKE` line; any
edit-closure failure prints `WINDOW_SMOKE_ERROR edit_closure ...` to stderr and
exits nonzero without the tenth line. D11 keeps that D10 ten-line prefix
unchanged, then transitions without exiting to a fresh 8 s `InputFollowupStage`
that clears the system clipboard, disables window IME, runs the guarded XTEST
word/keymap/clipboard sequence (`a,b,space,c,d`, Ctrl+Left/Right/Backspace,
Home, Ctrl+Delete, clear, retype, Ctrl+A, custom Ctrl+Shift+C copy, End,
Ctrl+V paste, Ctrl+A, Ctrl+X cut, Ctrl+V paste), verifies every caret area,
exact final state/pixels and internal+system clipboard, and prints the exact
eleventh `EDIT_FOLLOWUP_SMOKE` line; any follow-up failure prints
`WINDOW_SMOKE_ERROR input_followup ...` to stderr and exits nonzero without the
eleventh line. The wrapper supplies `XMODIFIERS=@im=ibus` and
`IBUS_ENABLE_SYNC_MODE=1`, switches to `libpinyin`, and restores the original
engine through traps. Residual shared-desktop side effects:
`focus_window()` steals desktop focus; `XWarpPointer`/XTEST move the real
pointer and emit pointer events; guard failure after `XWarpPointer` may leave
the pointer moved without a click/key; a small check-to-event race remains;
temporary engine switching and the separate Task 0 restart probe have desktop
side effects; the shared `DISPLAY=:0` smoke requires a dedicated or quiescent
X11 desktop.

## Adapter-test policy and gates

Adapter-dependent wgpu tests (`tests/preflight.rs`, `tests/gpu.rs`) carry
`#[ignore = "requires wgpu adapter (hardware or lavapipe)"]` so the default
`cargo test --workspace` and `pixi run test-unit` stay portable. Explicit runs
record adapter/backend evidence; no adapter is a recorded blocker, never a
silent skip. GPU integration tests serialize through a process-local mutex
because concurrent wgpu device initialization on llvmpipe segfaults.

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
```

Measured D11 results supersede earlier counts: displaylist 33, render 2,
hmi-render 77, hmi-host 110 default + 15 ignored (preflight 1 and GPU 14
explicit pass), compiler 267 tests, workspace 334 passed + 15 ignored, clippy
clean, `check-goldens` pass with D1-D10 golden hashes unchanged, `test-unit`
pass, `ci-all` 23/23, `accept-mvp` pass, fixed-X11 smoke exact eleven lines
with one `IME_CANDIDATE` line and zero input_followup/edit_closure errors;
evidence `docs/plans/_archive/track-h-d11-scope/evidence/d11.log`. Measured D10
results (historical, superseded by D11): displaylist 33, render 2,
hmi-render 77, hmi-host 91 default + 15 ignored (preflight 1 and GPU 14
explicit pass), compiler 267 tests, workspace tests pass, clippy clean,
`check-goldens` pass with D1-D9 golden hashes unchanged, `test-unit` pass,
`ci-all` 23/23, `accept-mvp` pass, fixed-X11 smoke exact ten lines with one
`IME_CANDIDATE` line and zero edit-closure errors; evidence
`docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log`. Measured
D9 results (historical, superseded by D10): displaylist 33, render 2,
hmi-render 72, hmi-host 78 default + 15 ignored, compiler 267 tests, workspace
tests pass, clippy clean, `check-goldens` pass with D1-D8 golden hashes
unchanged, `ci-all` 23/23, `accept-mvp` pass, fixed-X11 smoke exact nine lines
with candidate metrics; evidence
`docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`.
Measured D8 results (historical, superseded by D9): displaylist 33, render 2,
hmi-render 69, hmi-host 75 default + 15 ignored, compiler 267 tests, clippy
clean, `check-goldens` pass with D1-D7 golden hashes unchanged, `ci-all` 23/23,
`accept-mvp` pass, fixed-X11 smoke exact eight lines; evidence
`docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`.
Measured D7 results (historical, superseded by D8/D9): displaylist 33, render 2,
hmi-render 69, hmi-host 61 default + 15 ignored, compiler 267 tests in 31 files,
ci-all 23/23, accept-mvp pass, X11 smoke seven lines; D1-D6 golden hashes
unchanged. Measured D3 results (historical): displaylist 27 tests, render 2 tests, hmi-render 33 tests,
hmi-host 29 tests (21 default + 8 explicit ignored adapter tests), compiler 235
tests, clippy workspace clean, `ci-all` 23/23, `accept-mvp` pass, `gate-cargo-deny`
ok. Measured D4 results (historical): displaylist 33, render 2,
hmi-render 47, hmi-host 32 (22 default + 10 explicit ignored adapter tests),
compiler 241, clippy clean, `ci-all` 23/23, `accept-mvp` pass, `gate-cargo-deny`
ok; v1/v2 goldens `d1-headless.png` (`c65c5d52...b650b`) and `d2-text.png`
(`7e5d0762...304f10`) stay byte-identical, and D4 goldens are listed in
[hmi-text.md](hmi-text.md). Adapter measured in evidence: llvmpipe (LLVM 12.0.0)
software Vulkan; D3 evidence log is `docs/plans/_archive/track-h-d3-hmi-host-surface/evidence/d3.log`.

## Blocked / non-goals

- Real font loading, shaping, multilingual text, DisplayList v3, and bundled
  font assets landed in D4 ([hmi-text.md](hmi-text.md)); CSS font selection,
  manifest font registration, subsetting, and complex-script fixtures remain
  later rulings.
- Local WebView OSR (Linux WPE, Windows WebView2 Composition) and touch
  coordinate replay (`blocked`, separate platform-dependent slice).
- macOS gallery host parity landed 2026-12-29 (Tasks 0-19, D56-D58): Metal
  presenter surface, WKWebView default web engine plus switchable CEF OSR,
  macOS NSPasteboard clipboard, Command keymap aliases, winit IME, CGEvent/SCIM
  real `--smoke` 3x, `--check` scale=2 physical 2048x1536/2048x1424, and
  engine-aware normalized visual parity >=95% for WKWebView and CEF. Wayland
  and Windows HMI host surfaces remain unimplemented (only the fixed Linux X11
  baseline and the macOS gallery host are implemented and smoked).
- Preedit internal composition-cursor geometry, exact candidate-window
  placement assertions, direct IBus D-Bus/custom candidate windows, AT-SPI/
  screen-reader bridges, or accessibility semantics beyond the logical
  snapshot/state models (fixed-X11 real ibus/libpinyin XIM IME landed in D9).
- Native wgpu primitive rendering remains deferred as an optional GPU
  accelerator under D66 (see [hmi-backend-architecture.md](hmi-backend-architecture.md)
  and `docs/plans/hmi-backend-architecture/PLAN.md`); CPU raster upload remains
  the D3 proof and the default reference/fallback path, and GPU performance
  claims require measured evidence and a separate ruling.
- Dynamic HMI semantics landed in D5 ([hmi-dynamic.md](hmi-dynamic.md)); partial
  CPU/GPU redraw and the record-only baseline landed in D6
  ([hmi-partial.md](hmi-partial.md)); the logical input/focus/IME editor landed
  in D7 and real host input adapter/winit wiring landed in D8
  ([hmi-input.md](hmi-input.md)), and real fixed-X11 ibus/libpinyin IME,
  candidate-window screenshot proof, and caret-x geometry landed in D9
  ([hmi-input.md](hmi-input.md)), and D10 adds single-line selection, pointer
  click/live drag, per-input coalesced undo/redo, minimal editing shortcuts,
  and the tenth fixed-X11 `EDIT_CLOSURE_SMOKE` line
  ([hmi-input.md](hmi-input.md)), and D11 adds configurable keybindings, word
  movement/deletion, internal/system clipboard, and the eleventh fixed-X11
  `EDIT_FOLLOWUP_SMOKE` line ([hmi-input.md](hmi-input.md)). Preedit internal
  composition-cursor geometry, exact candidate placement, direct IBus/custom
  candidate, AT-SPI, persisted keybinding config, rich clipboard formats,
  multiline controls, CSS expansion, OS-level partial presentation, performance
  thresholds, and unruled DisplayList/compiler/golden changes remain out of
  scope; the frozen three `Renderer` ops and MVP checklist entries stay
  unchanged.

## HMI gallery demo (2026-12-28)
- `crates/omnilet-gallery` delivers the single-window showcase ruled in
  `docs/plans/_archive/hmi-gallery-demo/PLAN.md` (adjudications 1-6
  C/A/A/A/A/A): a native top control bar (56 px) with `[Native]`/`[Web]`
  buttons and a probed backend selector above a 1024x712 body drawn wholly by
  the active stack (native HMI `DynamicSession` or embedded CEF OSR web frame).
- `omnilet-hmi-host` additions: `gpu::PresentBackend::{Auto,Vulkan,Gl}`,
  raw RGBA `GpuRenderer::present_rgba`, and a winit owned-display-handle path
  for GL presenter attach; `new()`/`with_fonts()` keep Auto behavior and old
  goldens unchanged.
- Backend honesty: runtime probe enables Vulkan/OpenGL-GLES only when an
  adapter is present; Metal/Direct3D-12 and WebGL/WebGPU stay disabled with
  explicit reasons; runtime switch failure keeps the previous backend with
  `GALLERY_BACKEND ... status=fallback`; `--list-backends` prints the table.
- CLI: `./omnilet.sh gallery` builds both packages from
  `examples/hmi-gallery` and launches the window; `gallery-build`,
  `gallery-check`, `gallery-smoke`, `gallery-backends` and direct flags are
  supported. Evidence: `docs/plans/_archive/hmi-gallery-demo/evidence/gallery.log`
  plus `evidence/screens/{native,web}.png`. Web/Native visual parity is enforced by `gate-gallery-parity` (reset + border mapping + Chromium/`DynamicSession` layout comparison).
- Non-goals: real WebGL/WebGPU content, Direct3D hosts, cross-mode
  state synchronization, persisted gallery state, new DisplayList ops/version.
- macOS parity details (2026-12-29): standard macOS titlebar (fixed 1024x768
  content, non-resizable, drag/close/minimize work); native default web engine
  is WKWebView (wry `os-webview`) with CEF OSR switchable comparison; Metal
  presentation renders into a non-sRGB target view so CPU sRGB frames are not
  gamma-encoded twice; `--dump-layout` and `scripts/gallery_parity.py` compare
  native/WKWebView/CEF trees and normalized scale-2 frames;
  `scripts/accept_macos_gallery.py` is the aggregate macOS acceptance runner.
  Evidence lives in `docs/plans/_archive/mac-gallery-parity/evidence/`.
