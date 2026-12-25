# Track H D3 — HMI Host Surface Foundation Implementation Plan

> Status: ✅ delivered 2026-12-25 | opened 2026-12-25 | adjudications 1-5 ruled 2026-12-25 (A/A/A/A/A) | execution gate: **OPENED** by explicit user start instruction to execute track-h-d3-hmi-host-surface, 2026-12-25; Tasks 0-6 delivered: displaylist 27 tests, render 2 tests, hmi-render 33 tests, hmi-host 29 tests (21 default + 8 explicit ignored adapter tests on llvmpipe Vulkan; X11 smoke 360x240 + INPUT/A11Y lines), compiler 235 tests, clippy workspace clean, test-unit green, ci-all 23/23, accept-mvp pass; goldens unchanged; evidence `evidence/d3.log`; archived.
> Goal: prove the Track H HMI host-surface foundation on the fixed Linux X11 host: additive `Renderer` lifecycle extension slots, deterministic CPU raster upload plus wgpu presentation with offscreen pixel parity, a minimal winit/X11 windowed smoke, and host input/IME/accessibility basics, while leaving real text shaping and local WebView OSR to later slices.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened with Task D1 only; D2 next round; new DisplayList ops need a new version or later ruling; text shaping/wgpu/lifecycle slots remain D3/later); Adjudications 1-5 (2026-12-25, user-adjudicated one by one, all A; see Adjudication record); anchors D3 (dual mode / wgpu HMI mode + OSR), D12-add4 (frozen-contract extension-slot discipline), D28 (plan shape), D33/C4 (English-only), D51 (B/C/D positioning). Round-planning instruction: user, 2026-12-25.
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D Task D3 (depends on delivered D1 and D2 plans in `docs/plans/_archive/`).
> Adjudicated decisions (2026-12-25, all A): (1) scope D3 to the host-surface slice on the fixed Linux X11 host and make real text shaping/fonts and local WebView OSR separate later rounds requiring a new ruling; (2) add `Renderer` lifecycle slots as additive `#[doc(hidden)]` default methods with the frozen three ops unchanged; (3) present frames through a wgpu fullscreen pass over deterministic Skia CPU raster bytes, requiring byte-identical offscreen readback; (4) host input/IME/accessibility basics are pure Rust models plus a winit X11 window smoke, with real OS IME/AT-SPI integration not claimed; (5) the fixed-host baseline is Linux X11 only; Wayland/Windows/macOS surfaces, WPE OSR, and WebView2 Composition are explicitly blocked/non-goals.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate (always-on constraint 2); evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12); format only touched files with `rustfmt --edition 2024 <file>`.
- Cargo manifest changes ship with `Cargo.lock`; new crates are pinned with `=` exact versions resolved from the registry, and APIs are confirmed from the fetched crate sources before writing code (source-driven-development); `deny.toml` is not edited or waived; `pixi run gate-cargo-deny` must pass.
- DisplayList v1/v2 encode/decode bytes, compiler artifacts, and the D1/D2 golden PNGs remain unchanged; no DisplayList v3 or compiler change lands in D3.
- Frozen `Renderer` three ops (`attach`, `submit`, `report_damage`) keep their exact signatures; lifecycle additions are default-method extension slots marked `#[doc(hidden)] ext-slot` (D12-add4 precedent), and `omnilet-render` / `omnilet-displaylist` stay free of wgpu/winit/skia types.
- `omnilet-hmi-host` is the new home for wgpu/winit host-surface code; `omnilet-hmi-render` remains the headless CPU renderer and exposes its deterministic raster output for the host path; presentation uploads those bytes rather than reimplementing drawing.
- Offscreen GPU readback must equal the CPU `Frame.rgba` bytes exactly for the test fixtures; anti-alias is off, no blending, nearest sampling, and an `Rgba8Unorm` render target; software adapters (for example lavapipe) are accepted for tests.
- Adapter-dependent wgpu tests (`tests/preflight.rs`, `tests/gpu.rs`) are marked `#[ignore = "requires wgpu adapter (hardware or lavapipe)"]` so the default `cargo test --workspace` and `pixi run test-unit` stay portable without a Vulkan device; Task 0 and Task 6 explicitly run them with `-- --ignored` and record adapter/backend evidence. No silent skip: if the fixed host has no adapter, stop and record blocked in `evidence/d3.log`.
- The fixed Linux x86_64 host is the supported D3 baseline; X11 display `DISPLAY=:0` with `XAUTHORITY=/run/user/1000/gdm/Xauthority` was confirmed available at planning time (2026-12-25). These env vars are passed explicitly in smoke commands, never hardcoded in code; if the display or a wgpu adapter is unavailable at execution, stop and record blocked instead of faking a pass.
- Host input/IME/accessibility are logical models over existing hit regions and DisplayList v2 ops; no OS IME, AT-SPI, screen-reader bridge, or cross-platform surface integration is claimed.
- Text remains DisplayList v2 printable ASCII with the built-in 5x7 fallback; real font loading/shaping/multilingual text and local WebView OSR (WPE/WebView2) are separate later rounds requiring a new ruling; D3 adds no font or webview dependency.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- T4 real-device sampling stays pending/unverified; D3 changes no MVP checklist entry or `accept-mvp` manifest status.

## Review Focus

1. **Renderer extension slots break the frozen contract or existing implementations** — the three frozen ops keep their signatures, existing stub/headless implementors compile unchanged through default slots, and headless lifecycle state rejects invalid resize/detach/submit ordering with typed errors; pinned by `crates/omnilet-render/tests/extension_slots.rs` and `crates/omnilet-hmi-render/tests/lifecycle.rs`.
2. **GPU presentation drifts from the deterministic CPU frame or silently skips** — offscreen wgpu readback must equal `rasterize()` RGBA bytes byte-for-byte on the fixture; missing adapter/device is an explicit error, never a silent skip; pinned by `crates/omnilet-hmi-host/tests/gpu.rs`.
3. **Lifecycle state leaks stale frames or ignores surface loss** — resize clears the old frame and rejects wrong-dimension submits, detach forbids submit until reattach, `device_lost` requires reattach, and window events plus `RenderError::{SurfaceLost, SurfaceOutdated}` map to configure/submit/recreate/exit deterministically; pinned by `crates/omnilet-hmi-host/tests/gpu.rs` and `crates/omnilet-hmi-host/tests/window.rs`, with X11 smoke evidence in `evidence/d3.log`.
4. **Host input or IME misroutes and mutates out-of-bounds state** — pointer release activates only the same topmost region pressed, outside/non-finite points never hit, hit replacement clears armed press, and IME preedit/commit enforce the byte limit without losing prior state on rejection; pinned by `crates/omnilet-hmi-host/tests/input_ime.rs`.
5. **Accessibility snapshot lies about content or scope is overclaimed** — nodes preserve push/pop pre-order, roles, parents, direct text, and subtree-union rects from real DisplayList v2 ops; v1 lists yield an empty snapshot; docs record shaping, OSR, OS IME/AT-SPI, and non-X11 surfaces as blocked/non-goals rather than claiming them; pinned by `crates/omnilet-hmi-host/tests/accessibility.rs` and the module doc in Task 6.

---

### Task 0: Dependency and host-capability preflight

**Files:**
- Create: `crates/omnilet-hmi-host/Cargo.toml`
- Create: `crates/omnilet-hmi-host/src/lib.rs`
- Create: `crates/omnilet-hmi-host/src/gpu.rs` (probe only)
- Create: `crates/omnilet-hmi-host/tests/preflight.rs`
- Create: `docs/plans/track-h-d3-hmi-host-surface/evidence/d3.log`

**Interfaces:**
- Consumes: nothing (third-party crates only).
- Produces:
  - exact pinned `wgpu`, `winit` (X11 + raw-window-handle 0.6 features confirmed from fetched sources), and `pollster` entries in `crates/omnilet-hmi-host/Cargo.toml` and `Cargo.lock`; path dependencies on `omnilet-displaylist`, `omnilet-render`, and `omnilet-hmi-render`;
  - `pub fn probe_offscreen() -> Result<ProbeInfo, String>` and `pub struct ProbeInfo { pub adapter_name: String, pub backend: String, pub clear_pixel: [u8; 4] }` in `src/gpu.rs`: request a wgpu adapter (fallback/software allowed), create device/queue, clear a 1x1 `Rgba8Unorm` target to `[255, 0, 0, 255]`, read it back, and return the adapter name/backend/pixel;
  - a compile-time `window_handle_types_satisfy_renderer_send_bounds` probe confirming `Arc<winit::window::Window>: Send` and `wgpu::Surface<'static>: Send`, so the `Renderer: Send` bound in `crates/omnilet-render/src/lib.rs:34` is not discovered too late in Task 3; if it fails, stop and report blocked instead of widening the frozen trait unilaterally;
  - a preflight section in `evidence/d3.log` with exact versions, source URLs, confirmed API signatures, adapter/backend/name, X11 display probe output, and build/clippy/deny results.

- [x] **Step 1: Write the failing dependency probe test**

```rust
#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn dependency_probe_selects_wgpu_adapter_and_reads_clear_pixel() {
    let info = omnilet_hmi_host::gpu::probe_offscreen().expect("wgpu offscreen probe");
    assert!(!info.adapter_name.is_empty());
    assert_eq!(info.clear_pixel, [255, 0, 0, 255]);
}

#[test]
fn window_handle_types_satisfy_renderer_send_bounds() {
    fn assert_send<T: Send>() {}
    assert_send::<std::sync::Arc<winit::window::Window>>();
    assert_send::<wgpu::Surface<'static>>();
}
```

Run: `pixi run cargo test -p omnilet-hmi-host --test preflight window_handle_types_satisfy_renderer_send_bounds`
Expected: FAIL — package `omnilet-hmi-host` and its dependencies do not exist yet.
Run: `pixi run cargo test -p omnilet-hmi-host --test preflight dependency_probe -- --ignored`
Expected: FAIL — `probe_offscreen` does not exist yet.

Rules: resolve exact crate versions from the configured registry, pin them with `=`, commit `Cargo.lock`, and read the fetched wgpu/winit sources before finalizing API names; record whether the adapter is hardware or software. If no adapter, no Send-compatible window surface type, or no license-compatible dependency resolution exists, stop and report the exact error as blocked instead of editing `deny.toml` or changing the plan unilaterally.

- [x] **Step 2: Pin dependencies and verify APIs from fetched sources**

Create the crate with the pinned dependencies, run the probe tests to fetch sources, and confirm the adapter/device/readback, `Arc<winit::window::Window>`/`wgpu::Surface<'static>` types, and winit application-handler API names from the fetched crate sources (source-driven-development). Record versions and source URLs in `evidence/d3.log`.

- [x] **Step 3: Implement `probe_offscreen` and pass the dependency gates**

Implement the 1x1 clear-and-readback probe in `src/gpu.rs` using the confirmed APIs.

Run:
```bash
pixi run cargo test -p omnilet-hmi-host --test preflight
pixi run cargo test -p omnilet-hmi-host --test preflight dependency_probe -- --ignored
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
pixi run gate-cargo-deny
```
Expected: all exit 0; record exact outputs and adapter/backend details in `evidence/d3.log`. If build or license/ban policy fails, stop and report blocked; do not proceed to Task 1.

- [x] **Step 4: Probe the fixed-host X11 display and record it**

Run `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority xdpyinfo` and record the result in `evidence/d3.log`. If X11 is unavailable, record windowed smoke as blocked in the evidence and stop before Task 3 unless the user re-scopes.

- [x] **Step 5: Commit preflight**

```bash
git add crates/omnilet-hmi-host Cargo.lock docs/plans/track-h-d3-hmi-host-surface/evidence/d3.log
git commit -m "feat(hmi): preflight pinned wgpu and winit host dependencies"
```

---

### Task 1: Renderer lifecycle extension slots

**Files:**
- Modify: `crates/omnilet-render/src/lib.rs`
- Modify: `crates/omnilet-hmi-render/src/renderer.rs`
- Create: `crates/omnilet-render/tests/extension_slots.rs`
- Create: `crates/omnilet-hmi-render/tests/lifecycle.rs`

**Interfaces:**
- Consumes: existing frozen `Renderer::{attach, submit, report_damage}`, `DamageReport`, `SurfaceHandle`, `RenderCommands`, `RenderError`; existing `HeadlessRenderer`.
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct SurfaceSize { pub width: u32, pub height: u32 }`
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct DamageRect { pub x: i32, pub y: i32, pub width: u32, pub height: u32 }`
  - `Renderer` gains four `#[doc(hidden)] ext-slot` default methods:
    - `fn resize(&mut self, size: SurfaceSize) -> Result<(), RenderError> { let _ = size; Ok(()) }`
    - `fn detach(&mut self) -> Result<(), RenderError> { Ok(()) }`
    - `fn device_lost(&mut self) -> Result<(), RenderError> { Ok(()) }`
    - `fn report_damage_rects(&mut self, rects: &[DamageRect]) { let _ = rects; }`
  - `RenderError` gains additive variants `SurfaceLost` and `SurfaceOutdated` (existing `AttachFailed`/`CommandsRejected` and the three frozen `Renderer` method signatures stay unchanged); renderers use them to let a host distinguish surface acquisition failure from a malformed command stream.
  - `HeadlessRenderer` overrides: `resize` errors with `AttachFailed("attach before resize")` if detached or `AttachFailed("invalid surface size")` outside `1..=MAX_DIMENSION`, updates the surface size, clears the stored frame, and validates nothing else at resize time; `detach` clears surface and frame and is idempotent; `device_lost` clears the stored frame while keeping the attached surface so the next submit succeeds; `report_damage_rects` replaces the stored rect list with the given slice in order, sets `full_redraw = false`, and `pub fn damage_rects(&self) -> &[DamageRect]` exposes it; `report_damage(DamageReport { full_redraw })` still sets `full_redraw`, and when `full_redraw` is true it clears stored partial rects (full redraw supersedes partial damage); zero-size rects are preserved as reported, not silently filtered.

- [x] **Step 1: Write failing extension-slot and lifecycle tests**

```rust
struct MinimalRenderer;
impl Renderer for MinimalRenderer {
    fn attach(&mut self, _surface: SurfaceHandle) -> Result<(), RenderError> { Ok(()) }
    fn submit(&mut self, _commands: RenderCommands<'_>) -> Result<(), RenderError> { Ok(()) }
    fn report_damage(&mut self, _damage: DamageReport) {}
}

#[test]
fn frozen_three_ops_unchanged_and_default_slots_are_optional() {
    let mut r: Box<dyn Renderer> = Box::new(MinimalRenderer);
    r.attach(SurfaceHandle(Box::new(()))).expect("attach");
    r.submit(RenderCommands { payload: &[] }).expect("submit");
    r.report_damage(DamageReport { full_redraw: false });
    r.resize(SurfaceSize { width: 8, height: 8 }).expect("default resize");
    r.detach().expect("default detach");
    r.device_lost().expect("default device_lost");
    r.report_damage_rects(&[DamageRect { x: 0, y: 0, width: 2, height: 2 }]);
}
```

Also add headless lifecycle tests: `resize_before_attach_fails`, `resize_rejects_invalid_dimensions`, `resize_clears_frame_and_rejects_old_dimensions` (submit a 16x16 list, resize to 24x16, assert `frame()` is None, old 16x16 submit is `CommandsRejected`, and 24x16 submit succeeds), `detach_blocks_submit_until_reattach`, `device_lost_clears_frame_but_allows_next_submit`, `damage_rects_are_replaced_in_order_and_clear_full_redraw`, `full_redraw_clears_partial_rects`, `zero_size_damage_rects_are_preserved`, `surface_error_variants_are_additive`, and `report_damage_full_redraw_is_unchanged`.

- [x] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-render extension_slots` and `pixi run cargo test -p omnilet-hmi-render lifecycle`
Expected: FAIL — new types/methods do not exist yet.

- [x] **Step 3: Implement the extension slots and headless lifecycle overrides**

Add the types and default methods with `#[doc(hidden)] ext-slot` comments in `omnilet-render`; keep the three frozen ops untouched. Implement the overrides in `HeadlessRenderer` without changing `attach`/`submit`/`report_damage` behavior for existing callers.

- [x] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run cargo test -p omnilet-render
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy -p omnilet-render -p omnilet-hmi-render --all-targets -- -D warnings
```
Expected: PASS — all existing plus new tests green, clippy clean.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-render crates/omnilet-hmi-render
git commit -m "feat(render): add additive lifecycle extension slots"
```

---

### Task 2: Deterministic CPU raster API and wgpu offscreen presenter

**Files:**
- Modify: `crates/omnilet-hmi-render/src/renderer.rs`
- Modify: `crates/omnilet-hmi-host/src/gpu.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Create: `crates/omnilet-hmi-host/tests/gpu.rs`

**Interfaces:**
- Consumes: Task 0 pinned wgpu/pollster and `probe_offscreen`; Task 1 `SurfaceSize`, `DamageRect`, `Renderer` extension slots; existing `HeadlessRenderer`, `Frame`, `decode`, `MAX_DIMENSION`.
- Produces:
  - `pub fn omnilet_hmi_render::renderer::rasterize(list: &DisplayList) -> Result<Frame, RenderError>`: the existing deterministic Skia CPU raster path made public; `HeadlessRenderer::submit` delegates to it so D1/D2 goldens remain byte-identical;
  - `pub enum GpuSurface { Offscreen { width: u32, height: u32 } }` in `omnilet-hmi-host::gpu` (Task 3 adds the window variant);
  - `pub struct GpuRenderer` with `pub fn new() -> Result<Self, RenderError>` (creates the wgpu instance; adapter/device/queue are requested during `attach` so a window target can pass its compatible surface; software fallback accepted; missing adapter returns `AttachFailed("no wgpu adapter")`) and `pub fn frame_rgba(&self) -> Option<&[u8]>`;
  - `impl Renderer for GpuRenderer`: `attach` downcasts `GpuSurface::Offscreen`, rejects invalid dimensions/already attached, requests adapter/device/queue, stores target; `submit` decodes, requires matching dimensions, calls `rasterize`, uploads RGBA bytes to an `Rgba8Unorm` texture, draws one fullscreen quad with nearest sampling into an `Rgba8Unorm` offscreen target, copies the target to a readback buffer with `bytes_per_row = align_up(4 * width, 256)` (wgpu copy alignment, confirmed from fetched source in Task 0), strips the padding rows into `frame_rgba`, and ensures the stored `Vec` is exactly `width * height * 4` bytes; `resize` validates/updates target and clears frame; `detach` clears target/frame and is idempotent; `device_lost` clears frame/device resources and marks `reattach_required`, making `submit` return `AttachFailed("device lost; reattach required")` until a new `attach` recreates resources; window-target acquisition errors map `wgpu` lost -> `RenderError::SurfaceLost` (clear frame and require reattach) and outdated -> `RenderError::SurfaceOutdated` (clear frame, no device loss) in Task 3, while other acquisition errors map to `CommandsRejected("surface acquire failed")`; `report_damage`/`report_damage_rects` store flags/rects with `full_redraw()` / `damage_rects()` getters and follow the Task 1 replacement/clearing semantics.

- [x] **Step 1: Write failing CPU/GPU parity and lifecycle tests**

Use a `375 x 48` fixture list (whose 4-byte-row size is 1500 bytes, deliberately not a multiple of 256) covering `Clear`, `FillRect`, `StrokeRect`, `PushNode`/`PopNode`, and `DrawText` so the padded readback path is exercised. All tests in `tests/gpu.rs` carry `#[ignore = "requires wgpu adapter (hardware or lavapipe)"]`.

```rust
#[test]
#[ignore = "requires wgpu adapter (hardware or lavapipe)"]
fn gpu_offscreen_matches_cpu_raster_byte_for_byte() {
    let list = fixture_list();
    let expected = omnilet_hmi_render::renderer::rasterize(&list).expect("cpu frame");
    let bytes = omnilet_displaylist::encode(&list).expect("encode");
    let mut renderer = GpuRenderer::new().expect("wgpu instance");
    renderer
        .attach(SurfaceHandle(Box::new(GpuSurface::Offscreen {
            width: list.width,
            height: list.height,
        })))
        .expect("attach offscreen");
    renderer
        .submit(RenderCommands { payload: &bytes })
        .expect("submit");
    assert_eq!(
        renderer.frame_rgba().expect("gpu readback"),
        expected.rgba.as_slice()
    );
}
```

Also add: `gpu_offscreen_rejects_wrong_dimensions_and_malformed_payload`, `gpu_offscreen_resize_clears_frame_and_accepts_new_size`, `gpu_offscreen_detach_blocks_submit_until_reattach`, `gpu_offscreen_device_lost_requires_reattach`, `gpu_offscreen_records_damage_rects`, and `gpu_offscreen_strips_row_padding_for_375_width`.

- [x] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-hmi-host --test gpu gpu_ -- --ignored`
Expected: FAIL — `GpuRenderer`, `rasterize`, and `GpuSurface` do not exist yet.

- [x] **Step 3: Implement the shared raster API and `GpuRenderer` offscreen path**

Expose `rasterize` in `omnilet-hmi-render` and delegate `HeadlessRenderer::submit` to it without altering output. Implement `GpuRenderer` in `src/gpu.rs` with the confirmed wgpu 31 APIs from Task 0, keeping the shader/pipeline minimal (one fullscreen triangle/quad, one texture bind group, no blending/anti-alias/color conversion) and stripping 256-byte-aligned readback row padding into the exact CPU-sized RGBA buffer.

- [x] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run cargo test -p omnilet-hmi-render
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored
pixi run cargo clippy -p omnilet-hmi-render -p omnilet-hmi-host --all-targets -- -D warnings
```
Expected: PASS — non-ignored tests green; the explicit `--ignored` GPU suite passes when an adapter is available (if not, record blocked in `evidence/d3.log` and stop); GPU offscreen readback equals CPU bytes, lifecycle tests green, clippy clean.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-render crates/omnilet-hmi-host
git commit -m "feat(hmi): present deterministic CPU frames through wgpu offscreen"
```

---

### Task 3: Windowed X11 host surface, event state, and smoke example

**Files:**
- Modify: `crates/omnilet-hmi-host/src/gpu.rs`
- Create: `crates/omnilet-hmi-host/src/window.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Create: `crates/omnilet-hmi-host/tests/window.rs`
- Create: `crates/omnilet-hmi-host/examples/window_smoke.rs`

**Interfaces:**
- Consumes: Task 2 `GpuRenderer`, `GpuSurface::Offscreen`; Task 0 pinned winit; `SurfaceSize`, `Renderer` slots; `omnilet_displaylist::{decode, encode}`.
- Produces:
  - `GpuSurface` gains `Window { window: std::sync::Arc<winit::window::Window>, width: u32, height: u32 }`; `attach` creates/validates the wgpu surface and configures it; `submit` presents the rasterized frame to the window surface and maps acquisition results to `RenderError::SurfaceLost` / `RenderError::SurfaceOutdated` as specified in Task 2; `resize` reconfigures the surface at the new size and clears frame; `detach` drops the surface; `device_lost` requires reattach as in Task 2.
  - `window.rs` pure event state:
    - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum HostWindowEvent { Resized { width: u32, height: u32 }, RedrawRequested, SurfaceLost, SurfaceOutdated, CloseRequested }`
    - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum HostAction { Configure { width: u32, height: u32 }, Submit { width: u32, height: u32 }, RecreateSurface, Exit }`
    - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum WindowError { InvalidSize }`
    - `pub struct WindowState` with `pub fn new(width: u32, height: u32) -> Result<Self, WindowError>` and `pub fn handle(&mut self, event: HostWindowEvent) -> Result<Vec<HostAction>, WindowError>`: `Resized` validates `1..=MAX_DIMENSION`, updates size, returns `[Configure { width, height }, Submit { width, height }]`; `RedrawRequested` returns `[Submit { current }]`; `SurfaceLost` returns `[RecreateSurface]`; `SurfaceOutdated` returns `[Configure { current }]`; `CloseRequested` returns `[Exit]`.
    - `pub fn handle_render_error(&mut self, error: &omnilet_render::RenderError) -> Vec<HostAction>`: `SurfaceLost` maps to `[RecreateSurface]`, `SurfaceOutdated` maps to `[Configure { current }]`, other errors map to an empty action list (caller logs/reports the failure); the window smoke calls this on `submit` errors so the surface fault path is executed rather than dead state.
  - `examples/window_smoke.rs`: runs on X11 with the passed `DISPLAY`/`XAUTHORITY`, opens a 320x240 winit window, attaches `GpuSurface::Window`, submits a 320x240 fixture, requests 360x240 after the first present, routes `Resized`/`RedrawRequested` through `WindowState`, catches `submit` errors through `handle_render_error`, re-encodes the fixture list with the new dimensions, resizes the renderer, submits the new frame, exits after two presented frames, and prints `WINDOW_SMOKE frames=2 resized=true size=360x240`.

- [x] **Step 1: Write failing window-state tests**

```rust
#[test]
fn resize_configures_and_submits_new_size() {
    let mut state = WindowState::new(320, 240).expect("state");
    assert_eq!(
        state.handle(HostWindowEvent::Resized { width: 360, height: 240 }).unwrap(),
        vec![
            HostAction::Configure { width: 360, height: 240 },
            HostAction::Submit { width: 360, height: 240 },
        ]
    );
    assert_eq!(
        state.handle(HostWindowEvent::RedrawRequested).unwrap(),
        vec![HostAction::Submit { width: 360, height: 240 }]
    );
}

#[test]
fn invalid_resize_is_rejected_without_mutating_state() {
    let mut state = WindowState::new(320, 240).expect("state");
    assert_eq!(
        state.handle(HostWindowEvent::Resized { width: 0, height: 240 }),
        Err(WindowError::InvalidSize)
    );
    assert_eq!(
        state.handle(HostWindowEvent::RedrawRequested).unwrap(),
        vec![HostAction::Submit { width: 320, height: 240 }]
    );
}
```

Also add: `surface_loss_recreates_and_outdated_reconfigures`, `handle_render_error_maps_surface_lost_and_outdated` (asserting `RenderError::SurfaceLost -> RecreateSurface`, `RenderError::SurfaceOutdated -> Configure { current }`, and other errors -> empty), `close_requested_emits_exit`, and `new_rejects_zero_or_oversized_dimensions`.

- [x] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-hmi-host --test window`
Expected: FAIL — `window` module does not exist yet.

- [x] **Step 3: Implement the window surface target, `WindowState`, and the smoke example**

Add the `GpuSurface::Window` arm and surface configure/present path using the APIs confirmed in Task 0, including `RenderError::{SurfaceLost, SurfaceOutdated}` mapping; implement the pure state machine with `handle_render_error`; write the smoke example that owns the winit event loop, windows, renderer, fixture list updates, and submit-error mapping.

- [x] **Step 4: Run tests and the X11 smoke on the fixed host**

Run:
```bash
pixi run cargo test -p omnilet-hmi-host
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: tests PASS; smoke prints `WINDOW_SMOKE frames=2 resized=true size=360x240` and exits 0. If the smoke fails because of a host display/surface limitation, record the exact error as blocked in `evidence/d3.log` and do not mark it passed.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-host
git commit -m "feat(hmi): add windowed X11 host surface smoke"
```

---

### Task 4: Host input router and IME state

**Files:**
- Create: `crates/omnilet-hmi-host/src/input.rs`
- Create: `crates/omnilet-hmi-host/src/ime.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Modify: `crates/omnilet-hmi-host/examples/window_smoke.rs`
- Create: `crates/omnilet-hmi-host/tests/input_ime.rs`

**Interfaces:**
- Consumes: `omnilet_hmi_render::layout::HitRegion`, `omnilet_hmi_render::input::hit_test`.
- Produces:
  - `input.rs`: `pub struct InputRouter { /* hits, pressed */ }` with `pub fn new(hits: Vec<HitRegion>) -> Self`, `pub fn replace_hits(&mut self, hits: Vec<HitRegion>)` (clears any armed press), `pub fn down(&mut self, x: f32, y: f32) -> Option<u32>` (records the topmost hit as armed), `pub fn up(&mut self, x: f32, y: f32) -> Option<u32>` (returns the activated id only when an armed press exists and the same id is topmost at release, then clears the press), `pub fn cancel(&mut self)`, and `pub fn pressed(&self) -> Option<u32>`;
  - `ime.rs`: `pub const IME_MAX_BYTES: usize = 256`, `#[derive(Debug, Clone, PartialEq, Eq)] pub struct ImeComposition { pub text: String, pub cursor: Option<usize> }`, `#[derive(Debug, Clone, PartialEq, Eq)] pub enum ImeError { TooLong { max_bytes: usize }, InvalidCursor }`, `pub struct ImeState` with `pub fn new() -> Self`, `pub fn preedit(&mut self, text: &str, cursor: Option<usize>) -> Result<(), ImeError>` (rejects `> IME_MAX_BYTES` bytes or a cursor that is not a char boundary within `0..=text.len()` without mutating state), `pub fn commit(&mut self, text: &str) -> Result<Option<String>, ImeError>` (rejects too-long text without mutating state; clears composition; returns `None` for an empty commit and `Some(text.to_owned())` otherwise), `pub fn cancel(&mut self)`, and `pub fn composition(&self) -> Option<&ImeComposition>`.

- [x] **Step 1: Write failing input and IME tests**

```rust
#[test]
fn activation_requires_down_and_up_on_the_same_topmost_region() {
    let hits = vec![
        omnilet_hmi_render::layout::HitRegion {
            id: 1,
            rect: omnilet_displaylist::Rect { x: 0.0, y: 0.0, width: 40.0, height: 20.0 },
        },
        omnilet_hmi_render::layout::HitRegion {
            id: 2,
            rect: omnilet_displaylist::Rect { x: 10.0, y: 0.0, width: 40.0, height: 20.0 },
        },
    ];
    let mut router = InputRouter::new(hits);
    assert_eq!(router.down(15.0, 5.0), Some(2));
    assert_eq!(router.up(15.0, 5.0), Some(2));
    assert_eq!(router.down(15.0, 5.0), Some(2));
    assert_eq!(router.up(5.0, 5.0), None);
    assert_eq!(router.pressed(), None);
}

#[test]
fn ime_preedit_commit_is_bounded_and_clears_state() {
    let mut ime = ImeState::new();
    ime.preedit("ni", Some(2)).expect("preedit");
    assert_eq!(ime.composition().unwrap().text, "ni");
    assert_eq!(
        ime.commit("\u{4f60}\u{597d}").expect("commit"),
        Some("\u{4f60}\u{597d}".to_owned())
    );
    assert!(ime.composition().is_none());
    let too_long = "a".repeat(257);
    assert_eq!(ime.commit(&too_long), Err(ImeError::TooLong { max_bytes: 256 }));
}
```

Also add: `down_outside_or_non_finite_returns_none`, `replace_hits_clears_armed_press`, `cancel_clears_press_and_composition`, `preedit_rejects_invalid_cursor_and_retains_state`, `commit_without_preedit_returns_text_and_clears_composition`, and `empty_commit_returns_none`.

- [x] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-hmi-host --test input_ime`
Expected: FAIL — `input` and `ime` modules do not exist yet.

- [x] **Step 3: Implement the input router and IME state, and wire synthetic events into the window smoke**

Reuse `hit_test` for hit resolution; keep the router and IME logic free of winit types so they are pure and testable. Extend `examples/window_smoke.rs` (after its two rendered frames) to feed one synthetic pointer down/up through `InputRouter` over a fixture `HitRegion { id: 2, rect: (0,0,40,20) }` at `(15.0, 5.0)` and one `ImeState::commit("hi")`, printing `INPUT_SMOKE active=2 ime_bytes=2` so the smoke exercises the host input path rather than only the renderer.

- [x] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run cargo test -p omnilet-hmi-host
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: PASS — router/IME tests green, clippy clean; smoke exits 0 and prints `WINDOW_SMOKE frames=2 resized=true size=360x240` and `INPUT_SMOKE active=2 ime_bytes=2`; if the display is unavailable, record the smoke as blocked in `evidence/d3.log` and do not claim it passed.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-host
git commit -m "feat(hmi): add host input router and IME state"
```

---

### Task 5: Accessibility snapshot from DisplayList v2

**Files:**
- Create: `crates/omnilet-hmi-host/src/accessibility.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Modify: `crates/omnilet-hmi-host/examples/window_smoke.rs`
- Create: `crates/omnilet-hmi-host/tests/accessibility.rs`

**Interfaces:**
- Consumes: `omnilet_displaylist::{DisplayList, DisplayListError, Op, NodeRole, Rect}`.
- Produces:
  - `#[derive(Debug, Clone, PartialEq)] pub struct AccessibilityNode { pub id: u32, pub role: NodeRole, pub rect: Rect, pub text: Option<String>, pub parent: Option<u32> }`
  - `pub fn snapshot(list: &DisplayList) -> Result<Vec<AccessibilityNode>, DisplayListError>`: walks ops in pre-order; each `PushNode` opens a frame with `id`, `role`, and `parent = current top id`; each `FillRect`/`StrokeRect`/`DrawText` rect is unioned into the frames of the node and all its open ancestors (a node with no paint in its subtree gets a zero rect); `DrawText` text is appended in order only to the node directly on top of the stack; each `PopNode` closes the top frame; an extra `PopNode` or non-empty stack at the end returns `Err(DisplayListError::UnbalancedNode)` without panicking; v1 lists yield `Ok(vec![])`; output order is push order.
  - `examples/window_smoke.rs` calls `snapshot` on its fixture list after the render frames and prints `A11Y_SMOKE nodes=<count>` (asserting the count matches the fixture's node count) so the accessibility walker is exercised in the host smoke path.

- [x] **Step 1: Write failing accessibility snapshot tests**

```rust
#[test]
fn snapshot_preserves_roles_parents_text_and_subtree_bounds() {
    let list = DisplayList {
        width: 80,
        height: 40,
        ops: vec![
            Op::PushNode { id: 1, role: NodeRole::Box },
            Op::FillRect {
                rect: Rect { x: 0.0, y: 0.0, width: 80.0, height: 40.0 },
                color: omnilet_displaylist::Color { r: 255, g: 255, b: 255, a: 255 },
            },
            Op::PushNode { id: 2, role: NodeRole::Text },
            Op::DrawText {
                rect: Rect { x: 4.0, y: 4.0, width: 32.0, height: 12.0 },
                color: omnilet_displaylist::Color { r: 0, g: 0, b: 0, a: 255 },
                font_size: 12.0,
                text: "L".into(),
            },
            Op::PopNode,
            Op::PopNode,
        ],
    };
    let nodes = accessibility::snapshot(&list).expect("snapshot");
    assert_eq!(nodes.len(), 2);
    assert_eq!(nodes[0].id, 1);
    assert_eq!(nodes[0].role, NodeRole::Box);
    assert_eq!(nodes[0].parent, None);
    assert_eq!(nodes[0].text, None);
    assert_eq!(nodes[1].id, 2);
    assert_eq!(nodes[1].role, NodeRole::Text);
    assert_eq!(nodes[1].parent, Some(1));
    assert_eq!(nodes[1].text.as_deref(), Some("L"));
    assert_eq!(nodes[1].rect, Rect { x: 4.0, y: 4.0, width: 32.0, height: 12.0 });
}
```

Also add: `v1_list_yields_empty_snapshot`, `nested_node_bounds_are_the_union_of_paint_in_subtree`, `direct_text_is_not_attached_to_parent_frames`, `multiple_direct_draw_text_ops_concatenate_in_order`, and `unbalanced_ops_return_err_without_panicking` (extra `PopNode`, unclosed `PushNode`).

- [x] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-hmi-host --test accessibility`
Expected: FAIL — `accessibility` module does not exist yet.

- [x] **Step 3: Implement the snapshot walker and wire it into the window smoke**

Use a stack of frames; update all open frames' bounds on each paint op; append direct text only to the top frame; return `DisplayListError::UnbalancedNode` for extra pops or leftover frames; keep production code free of `unwrap()`. Extend `examples/window_smoke.rs` to call `snapshot` on its fixture and print `A11Y_SMOKE nodes=<count>`.

- [x] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run cargo test -p omnilet-hmi-host
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
```
Expected: PASS — snapshot tests green, example compiles via clippy all-targets, clippy clean.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-host
git commit -m "feat(hmi): add accessibility snapshot over DisplayList v2"
```

---

### Task 6: Module doc, evidence log, and closeout

**Files:**
- Create: `docs/modules/hmi-host.md`
- Modify: `docs/modules/README.md`
- Modify: `docs/modules/hmi-renderer.md`
- Create: `docs/plans/track-h-d3-hmi-host-surface/evidence/d3.log`
- Modify: `docs/plans/track-h-d3-hmi-host-surface/PLAN.md`
- Modify: `docs/plans/README.md`
- Modify: `docs/plans/mvp-long-range/PLAN.md` (Task D3 outcome)
- Modify: `.agents/memorys/status.md`

**Interfaces:**
- Consumes: Tasks 0-5 crate artifacts, tests, window smoke evidence, D28/D55 closeout rules.
- Produces: living module doc for `omnilet-hmi-host` and the extension slots; tracked `evidence/d3.log` with actual outputs, adapter/display info, tool versions, and unchanged D1/D2 golden hashes; updated plan header/index/long-range/status; plan archived.

- [x] **Step 1: Run the full verification set and record actual output**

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
Expected: all exit 0; record command outputs, tool versions, wgpu adapter/backend, X11 display probe, smoke lines (`WINDOW_SMOKE frames=2 resized=true size=360x240`, `INPUT_SMOKE active=2 ime_bytes=2`, `A11Y_SMOKE nodes=<count>`), and unchanged golden hashes (`d1-headless.png`, `d2-text.png`, `hmi-static-card-dev/pages/index/index.hmi.bin`, `semantic-nested-dev/pages/index/index.hmi.bin`) in `evidence/d3.log`. If any required command or explicit adapter/window test fails, stop and record the exact failure; do not archive as delivered.

- [x] **Step 2: Write the module doc and sync living docs**

Write `docs/modules/hmi-host.md` covering the new crate, extension-slot semantics, `RenderError` surface-fault mapping, wgpu upload/present path with padded readback, window event state, input/IME/accessibility models, supported Linux X11 baseline, adapter-test policy, commands, and explicit blocked/non-goal list. Use the final archived evidence path `docs/plans/_archive/track-h-d3-hmi-host-surface/evidence/d3.log` in the module doc. Update `docs/modules/README.md`, `docs/modules/hmi-renderer.md`, the task D3 row in `docs/plans/mvp-long-range/PLAN.md`, and `.agents/memorys/status.md` with measured counts and outcomes.

- [x] **Step 3: Archive and verify gates**

Update the plan header to reflect the delivered outcome and move the plan with `git mv docs/plans/track-h-d3-hmi-host-surface docs/plans/_archive/track-h-d3-hmi-host-surface`; update `docs/plans/README.md` and every module/plan link to the archive path, and flip the index row to delivered after all tasks are ticked. Run `pixi run agent-sync`, `pixi run ci-all`, `pixi run accept-mvp` (must remain `pass`), and verify `git status --short` is clean after commit.

- [x] **Step 4: Final commit**

```bash
git add crates/omnilet-hmi-host crates/omnilet-render crates/omnilet-hmi-render docs/modules docs/plans .agents/memorys/status.md Cargo.lock
git commit -m "docs(hmi): close Track H D3 host surface round"
```

---

## Non-goals (D55 / adjudications 1-5)

- Real font loading, shaping, multilingual text, DisplayList v3, or font assets; these require a separate later round and ruling.
- Local WebView OSR (Linux WPE and Windows WebView2 Composition) and in-engine touch coordinate replay; this is a separate platform-dependent slice and is recorded blocked here.
- Wayland, Windows, and macOS HMI host surfaces; only the fixed Linux X11 host baseline is implemented and smoked.
- Real OS IME integration, AT-SPI/screen-reader bridges, or full accessibility semantics beyond the logical snapshot/state models.
- Native wgpu primitive rendering or performance claims; A1 stays record-only and the CPU raster upload path is the D3 proof.
- Dynamic HMI semantics, runtime events/patch delivery, compiler changes, CSS expansion, cross-axis overflow validation, or changing DisplayList/compiler/golden bytes.
- Changing the frozen `Renderer` three ops, MVP checklist entries, `accept-mvp` status, or T4 real-device sampling.

## Adjudication record (2026-12-25, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | A | Scope D3 to the host-surface slice on the fixed Linux X11 host; real text shaping/fonts and local WebView OSR are separate later rounds requiring a new ruling. |
| 2 | A | Add `Renderer` lifecycle slots (`resize`, `detach`, `device_lost`, `report_damage_rects`) as additive `#[doc(hidden)] ext-slot` default methods; frozen three ops unchanged. |
| 3 | A | Present frames via wgpu fullscreen pass over deterministic Skia CPU raster bytes; offscreen readback must be byte-identical to the CPU frame; native wgpu primitives and Skia GPU backends are deferred. |
| 4 | A | Host input/IME/accessibility are pure Rust logical models plus an X11 window smoke; real OS IME and AT-SPI/screen-reader integration are not claimed and stay blocked for a later round. |
| 5 | A | Fixed Linux X11 is the only D3 host baseline; Wayland/Windows/macOS host surfaces, WPE OSR, and WebView2 Composition are explicitly blocked/non-goals. |

Open items: none skipped; execution completed 2026-12-25; real text shaping/fonts and local WebView OSR remain later rounds per adjudication 1, and non-X11 surfaces / real OS IME/AT-SPI stay blocked non-goals per adjudication 5.
