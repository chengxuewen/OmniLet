# HMI Renderer — Track H D1 (DisplayList v1 and headless proof)

**Status**: D1 delivered 2026-12-24 (D55, adjudications 1-2 A); D2 extends DisplayList v2/text in [hmi-compiler-target.md](hmi-compiler-target.md); D3 adds lifecycle slots and public `rasterize` in [hmi-host.md](hmi-host.md); D4 adds DisplayList v3 real-font shaping/rendering in [hmi-text.md](hmi-text.md); D5 adds dynamic tree layout/DisplayList v3/damage rects in [hmi-dynamic.md](hmi-dynamic.md); D6 adds PixelFrame, damage-clipped partial raster and typeface cache in [hmi-partial.md](hmi-partial.md); D7 adds dynamic input parsing/layout/render composition and `input_damage_rects` in [hmi-input.md](hmi-input.md) | **Evidence**: `docs/plans/_archive/track-h-displaylist-v1/evidence/d1.log`

D1 proves the Track H self-draw foundation without a browser: a zero-dependency
binary DisplayList contract, a taffy layout pass, a deterministic skia-safe CPU
headless renderer behind the frozen three-op `omnilet-render::Renderer` trait,
and pointer hit testing. D2 adds DisplayList v2 node/text ops; D3 exposes
`rasterize`, adds the additive `Renderer` lifecycle slots, and presents the CPU
frame through wgpu in [hmi-host.md](hmi-host.md). D4 replaces the v3 text path
with real fonts and cosmic-text shaping in [hmi-text.md](hmi-text.md).

**Backend architecture (D66, 2026-12-30)**: the CPU Skia backend remains the
reference/default/fallback; the adopted architecture adds a scene/item index
and dirty-viewport direction inspired by Qt Graphics View, an optional GPU
accelerator inspired by Qt Quick Scene Graph, and a separate embedded/MCU
profile inspired by Slint. See [hmi-backend-architecture.md](hmi-backend-architecture.md)
and `docs/plans/hmi-backend-architecture/PLAN.md` (execution gate NOT opened).

## Crates

| Crate | Role | Dependencies |
|---|---|---|
| `crates/omnilet-displaylist` | Append-only DisplayList v1/v2/v3 wire contract (`OMDL`) and validation | none |
| `crates/omnilet-hmi-render` | `layout` (taffy -> DisplayList + hit regions), `renderer` (skia-safe CPU headless), `font` (explicit registry + cosmic-text shaping, D4), `input` (half-open topmost hit test) | `omnilet-displaylist`, `omnilet-render`, `taffy =0.17.0`, `skia-safe =0.159.0`, `cosmic-text =0.19.0`, `fontdb =0.23.0` |

Pinned versions live in `crates/omnilet-hmi-render/Cargo.toml` and `Cargo.lock`.

## DisplayList v1 wire format

Header: magic `OMDL` (4 bytes) + version `u16` LE (`1`) + width `u32` LE +
height `u32` LE + op count `u32` LE. Every float is an IEEE-754 `f32` as
little-endian bits. Limits: width/height in `1..=8192`, op count `<= 65536`.

| Tag | Op | Payload after tag |
|---|---|---|
| 1 | `Clear` | RGBA bytes |
| 2 | `FillRect` | x, y, width, height (f32 LE) + RGBA bytes |
| 3 | `StrokeRect` | x, y, width, height, stroke width (f32 LE) + RGBA bytes |
| 4 | `PushClip` | x, y, width, height (f32 LE) |
| 5 | `PopClip` | none |

Validation (encode and decode): finite coordinates/floats, non-negative rect
sizes, stroke width in `(0, min(rect.width, rect.height)]`, balanced clips with
no pop at depth zero; decode rejects bad magic, non-1 versions, truncation,
trailing bytes, unknown tags, and bound violations with typed
`DisplayListError` values.

## Layout and input rules

- `layout_tree(root, viewport, clear)` lays out a `LayoutNode` tree at the
  viewport with taffy flexbox, emits `Clear` first, then pre-order `FillRect`,
  `StrokeRect`, and `HitRegion` entries (nodes with `id: Some`).
- Leaf nodes must have fixed `width`/`height`; containers may use `None` (auto).
  Negative padding/gap/dimensions, non-positive strokes, and strokes wider than
  the box are rejected as `LayoutError::InvalidNode`.
- Absolute coordinates accumulate parent taffy locations; nested fixtures pin
  exact rects and paint order.
- `hit_test` returns the topmost (last-emitted) region using half-open rects
  `[x, x + width) x [y, y + height)`; zero-size, outside, and non-finite points
  return `None`.

## Headless renderer

- `HeadlessRenderer` retains `HeadlessSurface`, `Frame`, `full_redraw`, damage
  rects, and since D4 a `FontRegistry` between frames; Skia surfaces/paints are
  created and dropped inside `submit` (delegating to `rasterize_with_fonts`;
  `rasterize` uses a fresh default registry), so it is `Send` without unsafe
  state and clips cannot leak across frames. D3 lifecycle overrides (`resize`,
  `detach`, `device_lost`, `report_damage_rects`) are documented in
  [hmi-host.md](hmi-host.md); v3 font/glyph rules live in
  [hmi-text.md](hmi-text.md).
- `attach` accepts `SurfaceHandle(Box<HeadlessSurface>)` once; wrong payloads or
  repeat attaches return `RenderError::AttachFailed`. `submit` decodes the
  DisplayList, requires matching dimensions, and returns `CommandsRejected` for
  malformed/mismatched input. `report_damage` records `full_redraw`.
- Skia rendering uses `surfaces::raster_n32_premul`, anti-alias off, `Src`
  clear, and inside-inset stroke geometry `(x + w/2, y + w/2, rect.width - w,
  rect.height - w)` with a centre stroke. RGBA bytes are read as `RGBA8888`
  premultiplied; PNG encoding is byte-compared against the checked-in golden
  `crates/omnilet-hmi-render/tests/golden/d1-headless.png` (sha256
  `c65c5d523263e538afe048a9876406a3c4169120cc05091c174d49a57c6b650b`).

## Environment note

The fixed Linux x86_64 host is Ubuntu 20.04 (glibc 2.31). The `skia-safe` 0.159.0
prebuilt archive references glibc 2.32's `__libc_single_threaded`; the crate
provides a documented Linux-gnu compatibility static (`0` = multi-thread-safe
path). Building skia-safe from the crates.io tarball fails because GitHub
codeload lacks `third_party/externals` submodules; the prebuilt binary-cache
asset (`jpegd-jpege-pdf`) is used instead. If a future host/toolchain revisits
this, record the measured replacement in a new decision.

## Commands

```bash
pixi run cargo test -p omnilet-displaylist
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run test-unit
pixi run ci-all
```

D1 baseline: displaylist 12 tests, hmi-render 16 tests. Current after D7:
displaylist 33 tests, hmi-render 69 tests (D6 pixel/partial raster and
headless damage state; D7 adds dynamic_input 6 covering input schema, v3
composition, caret/preedit geometry, damage rects, and `d7-input.png`), clippy
clean, `ci-all` 23/23.

## D1 gaps / non-goals (D55)

- No text ops, shaping, or font pinning (superseded by D2 DisplayList v2 node ops + built-in 5x7 fallback and D4 DisplayList v3 real shaping/font pinning; see [hmi-text.md](hmi-text.md)).
- No wgpu/GPU presentation, windowed surface, IME/accessibility, or OSR (D3 adds wgpu/window/input/IME/accessibility basics in `omnilet-hmi-host`; OSR remains blocked).
- No compiler HMI target emission or shared semantic fixtures (D2); dynamic template semantics and dynamic layout/damage are delivered in D5 ([hmi-dynamic.md](hmi-dynamic.md)), partial raster/baseline in D6 ([hmi-partial.md](hmi-partial.md)), and input layout/caret/preedit in D7 ([hmi-input.md](hmi-input.md)).
- No resize/detach/device-lost/rect-damage Renderer extension slots (landed in D3; see [hmi-host.md](hmi-host.md)).
- No performance claim or threshold; A1 remains record-only evidence.


## Canvas 2D ops (DisplayList v6, D68-D72)

DisplayList v6 adds tags 13-21 for Canvas state/transform/clip/clear/fill/stroke paths, linear/radial gradients, and fill/stroke text with align/baseline/letter-spacing. `omnilet-hmi-render` parses the JS-facade JSON ops and renders them on CPU Skia (cap/join/dash, fill rules, even-odd clip, two-point conical radial gradients, canvas text). Canvas ops fall back to full-frame raster on partial damage; see [hmi-canvas.md](hmi-canvas.md).
