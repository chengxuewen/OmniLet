# HMI Canvas 2D Subset (D68-D72, in progress)

**Status**: implementation in progress on Ubuntu; execution plan `docs/plans/hmi-canvas/PLAN.md`.
**Scope**: cross-platform Canvas 2D subset: Web uses browser Canvas API; Native implements the same API over DisplayList v6 + CPU Skia; gallery Canvas group, rAF animation, canvas pointer events, HUD metrics and stress baseline follow the plan.

## Implemented so far

- DisplayList v6 canvas contract (`crates/omnilet-displaylist`): `NodeRole::Canvas`, tags 13-21 (state, transform, clearRect, clip/fill/stroke paths, linear/radial gradients, fill/stroke text with align/baseline/letter-spacing), Rust + TS encoder/decoder, v1-v5 compatibility.
- Compiler: `<canvas>` tag, `bindready/@ready`, Web `<canvas>` handoff (`canvas-compat.ts`, DPR wrapper, native `measureText` delegation), `data-canvas-key`, web pointer event mappings/listeners.
- Native facade/engine: `crates/omnilet-hmi-host/src/runtime_canvas.js` Canvas API subset producing DisplayList commands; rquickjs synchronous host text metrics bridge (`__omniletMeasureText`) backed by `measure_canvas_text` (V8/JSC trait hook present, engine-matrix tests pending); on-demand `requestAnimationFrame`/`cancelAnimationFrame` session ticks plus gallery winit timer wiring.
- Renderer: CPU Skia rendering of Canvas v6 ops (paths, fill rules, caps/joins/dash, gradients, transforms/clips, text); partial damage falls back to full raster when canvas ops are present.
- Pointer events: Native template/session routing (`pointerenter/leave/down/move/up`, implicit capture) and Web DOM listeners; event payload `{x,y,dx,dy}` canvas-local logical pixels.
- Perf foundations: `omnilet_hmi_host::perf::PerfMonitor`, HMI facade `getPerfMetrics/resetPerfMetrics`, compiler facade vocabulary/d.ts, Web rAF perf tracker.
- Record-only benchmark: `crates/omnilet-hmi-host/examples/canvas_bench.rs` + `docs/plans/hmi-canvas/evidence/canvas-stress-baseline.{json,md}` (direct DisplayList v6 raster scope; no perf thresholds).

## Known limits / pending

- Gallery Canvas group (8 pages), HUD UI in the stress page, parity/pins updates, layout_dump split, Android emulator validation, full gate/evidence closeout are still pending in `docs/plans/hmi-canvas/PLAN.md`.
- Gradients/patterns, images, offscreen/FBO, custom fonts, automatic wrapping, AA/pixel-align switches, and the full WHATWG Canvas 2D specification remain deferred per D68-D72.
- `measureText` host bridge is verified on rquickjs on this host; V8/JSC runs are unverified until their engine-matrix commands execute.
