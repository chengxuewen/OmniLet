# Lynx — ByteDance's dual-thread self-rendering engine (the strongest same-track reference for OmniLet)

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-16; facts, numbers and links are as of that snapshot date.
> Profile | Snapshot: 2026-10-16 | repo HEAD `abe6aad` (lynx-family/lynx, develop) | License: **Apache-2.0** (the clay/ subtree carries Flutter engine derivative code with LICENSE.flutter — introducing its render code triggers NOTICE obligations)

## Profile

- **Lineage**: ByteDance internal framework (used by Douyin TikTok/Lark etc.), open-sourced 2025-04; the lynx-family org = core engine + ReactLynx (Preact core) + Rspeedy (Rspack build chain) + PrimJS (QuickJS fork).
- **Governance/funding**: company-led open source, core committers are ByteDance employees; release cadence is bimonthly from 2026 (3.4->3.5->3.6->3.7); the official 2026 roadmap explicitly covers desktop and production hardening.
- **Platforms**: iOS / Android / HarmonyOS (from 3.4) / Web isomorphic; 3.7 officially supports desktop macOS/Windows.
- **In one line**: the open-source engine most isomorphic to OmniLet's container technology route — dual-thread runtime + QuickJS-family engine + binary Display List self-rendering; directly validates several D3 rulings.

## Architecture Essentials

- **Dual-thread model**: the main thread runs first-screen rendering, layout and main-thread script (executing PrimJS bytecode); the background thread runs ReactLynx scheduling, lifecycle and most side effects (PrimJS/JSCore, SWC transpiles to ES2015). Isomorphic to the WeChat-style "render/logic dual thread", but **the main thread can execute restricted JS** (`'main thread'` functions + `main-thread:` prefixed events), bypassing the dual-thread communication bottleneck.
- **Element tree, not DOM**: a unified element abstraction mappable to native views or a self-drawn renderer; custom tags like `view`/`text` map to native controls; no `window`/`document`; nodes are accessed via the `lynx` global object + SelectorQuery — consistent with OmniLet's "logic layer has no DOM/BOM" ruling.
- **Render pipeline**: `gfx/display_list` defines `DisplayListOpType` + `DisplayListReader` — **a serialized binary Display List instruction stream**, consumed by the self-drawn mode (Clay); the same shape as D3's "compile-time Display List binary instruction stream".
- **Clay self-drawn engine**: a render runtime deeply modified from the Flutter engine, with the 2D library replaced by in-house **Skity**; absorbs Chromium's frame-scheduling state machine, GPU-thread animation and lazy image decoding, cross-API/cross-process graphics resource sharing; supports embedding in **Qt and Electron**. Desktop pixel consistency relies on Clay, not WebView.
- **IFR (Instant First-Frame Rendering)**: template + `initData` synchronously produce the first frame on the main thread, without waiting for the JS bundle — the core selling point of first-screen performance.
- **Layout/styles**: CSS subset (linear/flex/grid/relative, `rpx` unit, `-x-` prefixed extensions); explicitly does not support `min-content`, `grid-area` — an engineering precedent for CSS-subset boundaries.
- **Host integration**: `platform/embedder` provides a C++ embedding layer (LynxGroup/fetcher/http_service etc.); two more host extension channels: Native Modules / Custom Elements.
- **Build toolchain**: Rspeedy (Rspack) produces the Lynx bundle (JS bytecode + styles binary); `engineVersion` gates bundle<->engine compatibility.

## Strengths

- Dual-thread + main-thread script escape hatch: keeps thread-isolation safety while enabling responsive gesture animation — the most direct reference for OmniLet HMI mode's interaction design.
- Binary Display List + bytecode bundle: no JS parsing on the cold-start path, corroborating D3's instruction-stream ruling.
- Active, bimonthly releases, official desktop route; complete docs (machine-friendly llms.txt) and DevTools.
- PrimJS = a QuickJS fork with bytecode optimization, proving the rquickjs family can carry first-tier production scale.

## Weaknesses

- Huge C++ codebase (GN build, three trees core+clay+gfx), not Rust — one can read the architecture but not directly reuse the implementation.
- Clay binds the Flutter engine: it introduces a secondary engine for pixel consistency, unlike OmniLet's "wgpu direct self-drawing" route; its LICENSE.flutter derivative code is a license attention point when introducing it.
- ReactLynx is the only official first-class DSL; Vue/other DSLs are unofficial routes (the multi-end compilation story is weaker than the Taro/uni-app camp).
- Young ecosystem: only open-sourced 2025-04; few long-tail third-party libraries/cockpit-scenario cases.

## Adopts for OmniLet

1. **Main-thread script mechanism** -> HMI mode's responsive-interaction solution: restricted scripts execute on the render thread, events with the `main-thread:` prefix go straight to the element — write into the container SDK interaction-layer design.
2. **Display List binary format + Reader separation** -> our DSL->DisplayList instruction stream needs a symmetric design of `OpType` enum + serialized reader; Lynx's `gfx/public/display_list*.h` is a ready-made field-list reference.
3. **IFR first-frame direct output**: the startup phase split (template/data first, logic later) maps directly to the light-app startup data flow (architecture.md §3).
4. **engineVersion compatibility gating**: bundle and container engine version handshake — a precondition for hot-update safety.
5. **CSS-subset negative list** (state clearly what is not supported): more engineering value than "how much is supported"; define the HMI-mode style subset in this format.

## Avoids

1. Clay-style "borrow the Flutter engine to self-draw" — dual-engine-stack maintenance tax; we use wgpu/skia-safe direct output (D3).
2. GN multi-repo giant build — Cargo workspace single chain (decided in Phase 2).
3. Single-DSL binding — OmniLet is compile-time multi-end (§4 multi-end compilation model); the DSL layer must allow multiple front ends.

## Sources

- https://lynxjs.org/llms.txt (official full doc index, fetched 2026-10-16)
- https://github.com/lynx-family/lynx HEAD `abe6aad` @ 2026-10-16 (including clay/README.md, gfx/display_list/, platform/embedder/)
- Lynx 3.7 release blog (desktop support/SVG): https://lynxjs.org/blog/lynx-3-7.md
- Skity 2D library: https://github.com/lynx-family/skity
