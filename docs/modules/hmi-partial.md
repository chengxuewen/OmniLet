# HMI Partial — Track H D6 (damage-rect partial redraw and baseline)

**Status**: delivered 2026-12-25 (D55 Track H; adjudications 1-6 and re-review 1-6 A/A/A/A/A/A each; execution gate opened 2026-12-25); D7 adds local input damage/partial refresh and `EDIT_SMOKE` in [hmi-input.md](hmi-input.md); D8 adds host input stage/wiring and the `HOST_INPUT_SMOKE` eighth line in [hmi-input.md](hmi-input.md); D9 adds real fixed-X11 ibus/libpinyin IME candidate/caret proof and the `IME_SMOKE` ninth line in [hmi-input.md](hmi-input.md); D10 adds selection/undo/redo editing closure and the tenth `EDIT_CLOSURE_SMOKE` line in [hmi-input.md](hmi-input.md) | **Evidence**: D6 `docs/plans/_archive/track-h-d6-partial-redraw/evidence/d6.log`; D8 `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`; D9 `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`; D10 `docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log`

D6 turns D5's damage rectangles into actual partial work on the fixed Linux X11
baseline: CPU rasterization only repaints damaged rectangles, GPU submission
only uploads damaged texture rectangles, and `DynamicSession` uses the partial
pixel path for taps. Output bytes remain identical to full rasterization, unsafe
hints fall back to full redraw, and a standalone record-only baseline stores
CPU and GPU timings plus uploaded-byte counts.

## Pixel and Frame API

`crates/omnilet-hmi-render/src/renderer.rs` adds:

- `PixelFrame { width: u32, height: u32, rgba: Vec<u8> }`: hot-path pixel result.
- `rasterize_pixels_with_fonts(list, fonts)`: full pixel raster without PNG.
- `rasterize_damage_pixels_with_fonts(list, fonts, previous, damage_rects)`:
  validates/normalizes damage, seeds an n32 raster surface from `previous.rgba`,
  clips and replays only damaged rectangles, and returns complete RGBA without PNG.
- `Frame` functions `rasterize_with_fonts` / `rasterize_damage_with_fonts` wrap
  the pixel functions and encode PNG; D1-D5 golden bytes are unchanged.
- `normalize_damage_rects` rejects negative/out-of-bounds/overflowing rects,
  drops zero-area rects, and merges overlapping/touching rects deterministically.

Partial raster requires the DisplayList to start with exactly one opaque
`Op::Clear` and no later `Op::Clear`; otherwise it returns
`RenderError::CommandsRejected` so callers fall back to full redraw.

## Damage contract and report-damage state machine

- `FrameMode { Full, Partial, Empty }` and
  `RenderStats { full, partial, empty, uploaded_bytes }`.
- `plan_damage(has_previous_frame, full_redraw, pending_damage, width, height)`
  returns `Full` when there is no previous frame, `full_redraw` is true, no hint
  exists, or the hint is invalid/out-of-bounds/overflowing; `Empty` for an
  explicit empty or zero-only hint; otherwise `Partial` with normalized rectangles.
- Only `report_damage_rects` establishes a one-shot next-frame hint.
  `report_damage(false)` alone does not create a hint; `report_damage(true)`
  clears rects and hint; repeated `report_damage_rects` replaces the hint; every
  `submit` attempt consumes the hint, including failed submits.
- `resize`, `detach`, `device_lost`, `SurfaceLost`, `SurfaceOutdated`, and
  reattach clear cached pixels/pending hints and force the next frame to `Full`.
- Malformed or dimension-mismatched DisplayList payloads remain
  `RenderError::CommandsRejected` with no corrupt frame committed.

## Partial CPU raster

For each normalized damage rect, the renderer paints the leading clear color
inside the rect, applies the rect as an outer clip, replays the remaining ops
while preserving PushClip/PopClip and node-stack pairing, and skips draw ops
whose conservative bounds do not intersect that rect. The previous pixels are
seeded into an n32 raster surface via `Pixmap::new` +
`Surface::write_pixels_from_pixmap` so text blending and edge pixels match the
full path byte-for-byte. Empty damage returns a frame equal to the previous one.

A supporting fix caches one Skia `Typeface` per `FontRegistry` face (instead of
creating a 16MB font typeface per text op per frame, which leaked via Skia glyph
caches and caused benchmark OOM). PNG encoding from a `PixelFrame` uses
premultiplied RGBA.

## DynamicSession integration

`DynamicSession` stores the previous committed `PixelFrame` (public
`frame_rgba()` keeps returning `&[u8]`). `finish_dispatch` computes candidate
tree/layout/damage before rasterizing, calls
`rasterize_damage_pixels_with_fonts` with previous pixels and merged damage
(including content-change damage), and retries with full pixel raster on a
partial error; a full failure propagates through existing rollback with old
state/pixels/seq preserved. D7 adds local input refresh (focus/cursor/preedit
changes via `input_damage_rects`, no channel seq) and grouped input handler
transactions using the same partial/fallback path in
[hmi-input.md](hmi-input.md). `load`/`replace_fonts` remain full and
`replace_fonts` re-layouts focused input state and clears stale damage. No PNG
is emitted by the session.

## GpuRenderer partial upload

`GpuRenderer` keeps one persistent source texture/bind group and the previous
`PixelFrame`. `Full` rasterizes and uploads full; `Partial` uploads one
`Queue::write_texture` sub-rect per normalized damage rectangle; `Empty` skips
CPU raster/upload and still blits the existing source texture (offscreen
readback keeps previous `frame_rgba`). Presentation remains a full-surface blit
(no OS-level partial present). `uploaded_bytes` counts full surface bytes on
`Full`, sum of rect bytes on `Partial`, and zero on `Empty`/headless. Resize and
reattach recreate the source texture/bind group.

## Diagnostics and fixed-X11 smoke

Both renderers expose `stats() -> RenderStats` and `last_mode() -> Option<FrameMode>`.
`crates/omnilet-hmi-host/examples/window_smoke.rs` snapshots the initial dynamic
DisplayList before the tap, submits it full, reports damage, submits the updated
frame, asserts the partial delta and uploaded bytes, and prints:

```text
INPUT_SMOKE active=2 ime_bytes=2
A11Y_SMOKE nodes=2
FONT_SMOKE font=default
DYNAMIC_SMOKE taps=1 patches=1
PARTIAL_SMOKE partial=1 empty=0 full=0
EDIT_SMOKE focus=3 first=abc input=4 confirm=1 ime=1
WINDOW_SMOKE frames=2 resized=true size=360x240
```

## Performance baseline record (2026-12-25, record-only)

Standalone harness `crates/omnilet-hmi-host/examples/hmi_render_bench.rs`
(release profile, warmup 5, samples 30, 800x600 130-op fixture with 64 text
cells) writes `docs/plans/_archive/track-h-d6-partial-redraw/evidence/hmi-renderer-baseline.{json,md}`.
Representative p50 values on the fixed Linux host (i9-12950HX, llvmpipe Vulkan):

| Scenario | CPU pixel full | CPU pixel partial | GPU composite full | GPU composite partial | Uploaded bytes full -> partial |
|---|---:|---:|---:|---:|---:|
| small_text (0.64%) | 2.719 ms | 0.426 ms | 4.342 ms | 1.643 ms | 1920000 -> 12288 |
| medium_block (12.80%) | 2.569 ms | 0.970 ms | 4.660 ms | 2.573 ms | 1920000 -> 245760 |
| large_full (100%) | 2.763 ms | 3.309 ms | 4.831 ms | 5.067 ms | 1920000 -> 1920000 |

Empty HeadlessRenderer reuse p50 was 0.007 ms; GPU empty reuse p50 0.930 ms.
CPU Frame PNG-wrapper timings and full p95/max samples are in the evidence JSON.
GPU submission timing is explicitly composite (CPU pixel raster + upload + full
blit + full offscreen readback). Every GPU sample asserts `FrameMode`/stat
deltas and uploaded bytes. Result is record-only per Adjudications 5 and A1;
large_full is recorded as the worst-case boundary and no threshold or
WebView/CEF superiority claim is made.

## Verification (2026-12-25; D7/D8/D9 smoke outputs historical/superseded by D10)

D6 measured: `omnilet-displaylist` 33; `omnilet-render` 2; `omnilet-hmi-render`
63; `omnilet-hmi-host` 50 default + 15 ignored; adapter preflight 1 and GPU 14
pass on llvmpipe Vulkan; clippy clean; `check-goldens` pass; `test-unit` pass;
`ci-all` 23/23; `accept-mvp` pass; six-line smoke. Measured D7 results
(historical, superseded by D8): displaylist 33, render 2, hmi-render 69,
hmi-host 61 default + 15 ignored, compiler 267 tests in 31 files, clippy clean,
`check-goldens` pass with D1-D6 hashes unchanged, `test-unit` pass, `ci-all`
23/23, `accept-mvp` pass, fixed-X11 smoke exit 0 with the seven lines above.
Measured D8 results (historical, superseded by D9): displaylist 33, render 2,
hmi-render 69, hmi-host 75 default + 15 ignored, compiler 267 tests, clippy
clean, `check-goldens` pass with D1-D7 hashes unchanged, `test-unit` pass,
`ci-all` 23/23, `accept-mvp` pass, fixed-X11 smoke exit 0 with the eighth
`HOST_INPUT_SMOKE` line appended. Measured D9 results (historical, superseded by D10): displaylist 33, render 2,
hmi-render 72, hmi-host 78 default + 15 ignored, compiler 267 tests, workspace
tests pass, clippy clean, `check-goldens` pass with D1-D8 hashes unchanged,
`test-unit` pass, `ci-all` 23/23, `accept-mvp` pass, fixed-X11 smoke exit 0
with the ninth `IME_SMOKE` line and candidate metrics. Measured D10 results
supersede those counts: displaylist 33, render 2, hmi-render 77, hmi-host 91
default + 15 ignored, compiler 267 tests, workspace tests pass, clippy clean,
`check-goldens` pass with D1-D9 hashes unchanged, `test-unit` pass, `ci-all`
23/23, `accept-mvp` pass, fixed-X11 smoke exit 0 with the exact tenth
`EDIT_CLOSURE_SMOKE` line, one `IME_CANDIDATE` line, and zero edit errors. Full
commands and outputs are in archived `evidence/d6.log`, the D7 evidence log,
`docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`,
`docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`, and
`docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log`.

## Non-goals (D6)

OS-level partial window presentation, persistent Skia canvas retention,
node-level/tile caches, DisplayList v4, non-X11/Wayland/Windows/macOS hosts,
preedit internal composition-cursor geometry, exact candidate placement,
direct IBus D-Bus/custom candidate windows, AT-SPI, system clipboard/global
shortcuts, local WebView OSR, font/CSS manifest/subsetting changes,
WebView/CEF benchmark comparison, and numeric performance
thresholds/superiority claims remain out of scope. D7 adds the logical input
control/editor/partial refresh contract in [hmi-input.md](hmi-input.md), D8 the
host input wiring, D9 the fixed-X11 ibus/libpinyin IME candidate/caret proof,
and D10 the selection/undo/redo editing closure; presentation changes remain
out of scope. MVP checklist entries and A1
evidence are unchanged.

D66 (2026-12-30) adopts the three-layer renderer backend architecture; a
Qt Graphics View-inspired scene/item spatial index and dirty-viewport foundation
is staged in `docs/plans/hmi-backend-architecture/PLAN.md` (execution gate NOT
opened) and does not change D6 behavior yet. See
[hmi-backend-architecture.md](hmi-backend-architecture.md).
