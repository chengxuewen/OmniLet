# HMI Canvas 2D Subset (D68-D72)

**Status**: delivered 2026-12-30 (D68-D72); closeout evidence `docs/plans/_archive/hmi-canvas/evidence/final.log` (record-only stress baseline in the same archive).

## Supported subset

The same page code runs on Web (native browser Canvas 2D API) and Native (HMI facade over DisplayList v6 + CPU Skia). Supported API:

- State/transform: `save`, `restore`, `translate`, `rotate`, `scale`, `transform`, `setTransform`, `resetTransform`, `clearRect`.
- Paths: `beginPath`, `closePath`, `moveTo`, `lineTo`, `rect`, `roundRect`, `arc`, `ellipse`, `bezierCurveTo`, `quadraticCurveTo`, `fill`, `fillRect`, `stroke`, `strokeRect`, `clip`, `setLineDash`, `getLineDash`.
- Styles: CSS hex/rgb/rgba colors, `lineWidth`, `lineCap`, `lineJoin`, `miterLimit`, `lineDashOffset`, `createLinearGradient`/`createRadialGradient` with `addColorStop` (sorted stops), solid/linear/radial `fillStyle` and `strokeStyle`.
- Text: `font` (`normal|bold <size>px OmniLet Sans`), `letterSpacing`, `textAlign`, `textBaseline`, `fillText`, `strokeText`, `measureText` (`width`, `actualBoundingBoxAscent/Descent`).
- Template: `<canvas class="...">` with explicit integer width/height via CSS, `@ready`/`bindready` draw handler, canvas-only `@pointerenter/@pointerleave/@pointerdown/@pointermove/@pointerup` and `bindpointer*`.
- Animation: `requestAnimationFrame` / `cancelAnimationFrame` in page code, driven on demand by the Native session when callbacks are pending.

Unsupported APIs and properties fail closed with `CanvasSubsetError` on Native. The full WHATWG Canvas 2D spec is not implemented.

## Web / Native mapping

- **Web**: `<canvas>` stays a native browser canvas; `compiler/runtime/web/dom-adapter.ts` wraps the native 2D context for DPR-scaled logical pixels, delegates `measureText` unwrapped to the browser, preserves the canvas node/context across DOM morphs, re-initializes when the canvas element or size changes, and binds canvas pointer listeners with canvas-local coordinates.
- **Native**: `runtime_canvas.js` records drawing commands; `omnilet-hmi-render` parses them into DisplayList v6 ops, offsets/clips them to the canvas node rect, and rasterizes through CPU Skia. Canvas results are cached per canvas uid; state-driven redraws are performed by page handlers/rAF callbacks into the same context.
- **Text metrics bridge (D71)**: Native `measureText` calls synchronous host `__omniletMeasureText` backed by real cosmic-text shaping (`measure_canvas_text`), not a synthetic formula. rquickjs is implemented and verified; V8/JSC engine crates expose the trait hook but their tests are unverified in this environment (see `final.log`).
- **Pointer payloads**: `{ x, y, dx, dy }` canvas-local logical pixels; Native tracks hover/enter/leave and implicit capture until pointer up; Web uses DOM pointer listeners.
- **DPR**: Web wrapper scales the base transform by `devicePixelRatio`; Native renders at host scale via the existing scaled raster path.

## Performance HUD

The gallery stress page runs a shared HUD text template calling `getPerfMetrics()` and `resetPerfMetrics()` from the facade:

- Idle state: exact `HUD idle` placeholder when animation is off; `HUD off` when the HUD toggle is disabled (no HUD rAF).
- Active state refreshes at most every 250 ms and shows mode/backend, canvas size @ dpr, FPS, frame/work/render/raster p50/p95; render/raster print `n/a` on Web because browser paint timing is unobservable.
- Backend labels: `native/hmi-cpu-skia`, `web/cef-osr`, `web/wkwebview`, `web/browser`; Web hosts inject `__omniletHostInfo` at page init/load (plain browser defaults to `browser`).
- Native samples `AnimationFrame { work_ms, raster_ms }` into `omnilet_hmi_host::perf::PerfMonitor` (120-sample rolling window, trailing-1000 ms FPS, nearest-rank p50/p95 per metric; `render = work + raster`). The HUD update work is excluded from stress samples.
- Explicit reset hook: stress settings/start/stop and page-switch handlers call `resetPerfMetrics()`; the Native gallery host consumes `take_perf_reset()` and resets the monitor; mode/engine switches reset directly. Pointer move/hover does not reset samples.

## DisplayList v6 summary

Tags 13-21 add canvas state push/pop, set-transform, clear-rect, clip path, fill path, stroke path, fill text, and stroke text (paint solid/linear/radial, path verbs move/line/quad/cubic/close, caps/joins/dash, align/baseline/letter-spacing). v1-v5 decoding remains compatible; the TypeScript writer emits the same bytes.

## Deferred / limits

- Full WHATWG Canvas 2D spec; images/patterns/asset pipeline; OffscreenCanvas/FBO; Box gradient; AA/pixel-align/high-quality switches; custom TTF; extra weights/italic; text glow; automatic wrapping/rect overload; QPainter comparison; GPU selector (D67 unchanged).
- Canvas partial damage currently falls back to full raster; record-only stress baseline is direct DisplayList raster scope (`docs/plans/_archive/hmi-canvas/evidence/canvas-stress-baseline.json`) with no FPS/perf threshold.
- macOS `section_render` pins are compile-safe ignored under explicit D72 waiver pending macOS runner verification; WKWebView/CEF host runs and T4 real-device sampling remain unverified in this environment.
