# HMI Renderer Backend Architecture (D66)

**Status**: architecture adopted 2026-12-30 (D66, user ruling A); runtime implementation unchanged until the staged plan's execution gate is opened.
**Anchors**: `docs/plans/hmi-backend-architecture/PLAN.md`; `docs/modules/hmi-host.md`; `docs/modules/hmi-renderer.md`; `docs/modules/hmi-partial.md`.

## Current state

- `omnilet-hmi-render` lays out with taffy, shapes text with cosmic-text, and rasterizes DisplayList v5 with `skia-safe` on the CPU. Output is an RGBA8 CPU frame, full or damage-clipped.
- `omnilet-hmi-host::GpuRenderer` is a presenter only: it uploads the CPU RGBA frame to a wgpu texture and draws one fullscreen triangle to a Vulkan/GL/Metal surface. It is not a GPU primitive renderer.
- Mobile Native hosts present CPU RGBA frames through Android `ImageView` and iOS `UIImageView`; mobile GPU surfaces were explicitly deferred in the mobile phase-2 ruling.
- Existing D6 baseline (800x600, 130 ops, 64 text cells, llvmpipe, p50, record-only): CPU full 2.7 ms vs small-damage partial 0.4 ms; GPU composite full 4.3 ms vs partial 1.6 ms (composite includes CPU raster + upload + full blit + readback). Full-frame upload is 1,920,000 bytes; small partial upload is 12,288 bytes.

## Three-layer reference model (D66)

The architecture borrows well-tested patterns; it does not import Qt or Slint code or runtime dependencies.

| Layer | Reference pattern | What to borrow | What not to copy |
|---|---|---|---|
| CPU reference backend | Qt Widgets Graphics View / QGraphicsScene | scene/item model, item coordinates and boundingRect, z-order, spatial index (grid/quadtree/BSP), view/world mapping, dirty bounding rectangles, SmartViewportUpdate-style viewport updates | per-item virtual `paint()` dispatch on the hot path; keep batched DisplayList + skia-safe CPU raster |
| GPU optional accelerator | Qt Quick Scene Graph | geometry/material separation, batching by material/texture, glyph/image texture atlases, basic/threaded render-loop choice, immutable sync snapshot, render-thread resource ownership | QML/QObject/JS binding layer; GPU backend consumes our scene/DisplayList snapshot and must fall back to CPU |
| Embedded/MCU profile | Slint software renderer | `no_std` tiny CPU renderer, line-buffer or small-framebuffer modes, on-demand refresh, compiled static UI descriptors, minimal allocations and bounded RAM | the assumption that the desktop Skia/CEF/JS stack fits a microcontroller; MCU support is a separate profile and plan |

## Target layer diagram

```text
App DSL / JS (desktop, mobile, embedded Linux; future MCU profile uses compiled static UI)
        |
        v
Scene / Item model (Graphics View-inspired)
  - item tree: transforms, z-order, boundingRect, dirty markers
  - spatial index: grid/quadtree/BSP, threshold-enabled
  - view mapping: identity now, zoom/pan later
  - dirty-region accumulation (SmartViewportUpdate-style)
        |
        v
Layout (taffy) + text shaping (cosmic-text) + DisplayList snapshot
        |
        +----------------------+----------------------------+
        v                      v                            v
CPU reference backend    GPU accelerator (future)     MCU tiny profile (future)
skia-safe CPU raster     QML scene-graph-inspired     no_std software raster
deterministic goldens    geometry/material batching   static UI descriptors
damage-clipped partial   glyph/texture atlases        line/full framebuffer
no-GPU fallback          render thread/sync snapshot  bounded memory
        |                      |                            |
        v                      v                            v
wgpu texture upload +    wgpu surface                 LCD/SPI/LTDC or
fullscreen presentation  Vulkan/Metal/GL, fallback    framebuffer (separate crate)
bitmap/framebuffer       to CPU on probe/device loss
```

## Backend selection and no-GPU compatibility

- CPU reference is always compiled and remains the default, reference oracle, and fallback. DisplayList stays the backend-neutral contract; backends must not change application-visible semantics.
- A future GPU accelerator is optional and feature-gated. Runtime selection is `auto | cpu | gpu` (configuration surface to be ruled in the GPU phase), with an explicit probe of adapter, surface, and software-adapter status (llvmpipe/lavapipe/SwiftShader).
- Software adapters are classified honestly as software presentation, not hardware GPU acceleration. On llvmpipe or missing adapters, the default path stays CPU raster; GPU primitive rendering must not be required for correctness.
- Fallback must be observable (logged reason/diagnostic state), never a silent switch. CPU-visible failures such as adapter loss or surface loss map to explicit errors and backend re-selection.
- Presentation ladder on no-GPU platforms: desktop GPU surface (current); CPU bitmap/framebuffer/Remote surface; mobile `ImageView`/`UIImageView`; headless offscreen RGBA; Web/CEF OSR frames remain a separate Web path.

## Scope and non-goals

- The current round is documentation/architecture adoption only: no runtime code, dependency, or DisplayList version change.
- GPU implementation proceeds through the staged plan's gate after a comparison of a wgpu primitive probe versus a skia-safe GPU route, with CPU parity and measurable acceptance criteria.
- Embedded Linux (no GPU) and MCU (STM32-class) are separate tiers: embedded Linux can reuse the CPU pipeline with framebuffer/DRM/KMS presentation; MCU requires a concrete board/RAM/display ruling and a separate `no_std` tiny profile with compiled UI, not a compile flag on the desktop engine.
- No performance pass/fail thresholds are invented here; new benchmark fixtures (1k/10k items, text-heavy, full vs small damage) stay record-only until ruled.

## Performance implications

- Item count alone does not determine cost: damage area, text shaping count, layout churn, upload bytes, and full-frame reconstruction dominate.
- Spatial index + dirty bounding rectangles should cut large static-scene hit testing and partial update cost on the CPU path while keeping batched DisplayList rasterization; naive per-item paint or rebuilding the index every frame is forbidden.
- GPU batching/atlases/static buffers remove the full-frame CPU raster and upload ceiling for high-refresh large-item scenes, but CPU-side layout, shaping, and snapshot construction still bound performance; CPU caches (shaped text, layout reuse, persistent Skia surface) are prerequisites for both paths.
- 2026-12-30: `FontRegistry` now caches shaped text runs (bounded 4096 entries, cleared on font registration); raw CPU `scene_bench` warm-cache p50 dropped for 10000 items / 1000 texts from 70.3 ms to 5.5 ms `rasterFull` and 62.8 ms to 0.3 ms shaping-stage lookups, and 1000 items / 100 texts from 8.8 ms to 2.8 ms `rasterFull` (record-only, same host/fixture, no threshold ruled; evidence `docs/plans/hmi-backend-architecture/evidence/shaping-cache-baseline.json` + `.md`).
- 2026-12-30 D67 target scenario: desktop/mobile HMI default at `<=1024x712` event-driven workloads uses the CPU backend; warm-cache raw CPU raster is sufficient after shaping caching. Phase 2 GPU primitive work is deferred/trigger-gated: re-open only when a real target requires 1080p/2K large-area high-frequency redraw or measured p95 exceeds frame budget on target hardware; the minimal backend capability/fallback contract remains a separate future gate. Cold first-frame shaping for large unique-text scenes and the 4096-entry wholesale cache clear remain known limits.
