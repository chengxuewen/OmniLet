# HMI Gallery Demo — Single-Window Web/Native Showcase Plan
> Status: ⏳ planned | opened 2026-12-27 | Adjudications 1-4 ruled C/A/A/A one by one (2026-12-27); detailed Tasks/acceptance and panel review not yet written; execution gate NOT opened
> Goal: define the single-window gallery demo scope ruled by the user: one native window with a native top control bar, whole body (left menu + right content) drawn by the active stack (native HMI or embedded web), same gallery source compiled for both targets, launched through `./omnilet.sh`, and a backend selector that only offers truly available backends.
> Attachments: none — PLAN.md only so far; detailed Tasks/acceptance matrix, review record and evidence will be appended to this document.
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling), D51 (2026-12-23: B performance/HMI foundation, C industrial HMI/configuration wedge design-partner gated, D one runtime across OS/hosts), D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs), C11 (decision-lenses web search); D11 delivered/archived (`docs/plans/_archive/track-h-d11-scope/PLAN.md`).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D; predecessor `docs/plans/_archive/track-h-d11-scope/PLAN.md`.
> Execution gate: **NOT opened** — no implementation starts until detailed Tasks/acceptance are appended to this plan, review is recorded, and the user explicitly authorizes the start.

## Context

D11 closed the input editing follow-up and D11 Adjudication 2 set a trigger-aware fallback order: HMI-Renderer consumer when a design-partner/demo trigger exists. The user declared a concrete demo trigger: inspect and demonstrate current HMI features and display effects through a gallery-style demo application. The user chose C (complete gallery prototype) and specified a single application window with a native top control bar, left menu navigation, right feature showcase, web/native switching and a rendering backend selector, launched through `omnilet.sh`.

Current base: `omnilet.sh` is a pure pixi task pass-through; the web target emits static web packages; the HMI target emits `index.hmi.js`/`index.hmi.bin` packages; no generic native package viewer exists (only `window_smoke` and `hmi_render_bench` examples); the HMI subset has fixed-px flex, boxes/text/buttons/single-line inputs, interpolation, `v-if`, keyed `v-for`, reactive/computed/watch, input editing and partial redraw, but no images/icons/charts/scroll/multi-page/animations; CEF OSR software rendering exists in `omnilet-container`; the HMI host presents CPU raster frames through wgpu on fixed Linux X11.

## Adjudication record (2026-12-27, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | Demo scope: complete gallery prototype (C) | One demo app launched via `omnilet.sh`, web+native showcase, top control bar + left menu + right content, cover all current features/components/layouts/UI, mainstream project showcase style |
| 2 | Dual-end form: same-source dual-target, start from current capabilities, stage gaps (A) | Same gallery source compiles to web and native; first phase uses the shared HMI subset; visual/page capabilities are added in later ruled batches when real gaps require them |
| 3 | Host architecture: native shell + content frame compositing (A), clarified | Single native window; top control bar always native (web/native switch + backend selector); below the top bar the whole body (left menu + right content) is drawn by the active stack (native HMI frame or embedded browser offscreen frame); full body swap; input/focus released on switch; browser failure falls back to native; per-mode state independent by default unless a later ruling adds synchronization |
| 4 | Backend selector: dynamic probe, promise only truly available backends (A) | Top bar lists only probes that actually work on the current host; unavailable backends (Metal/D3D without platform host, unverified WebGL/WebGPU) are disabled with explicit reasons; web mode does not fake WebGL/WebGPU toggles; selection failure fails closed with visible fallback; real WebGL/WebGPU demos deferred until CEF OSR probe and separate content/ruling |

## Ruled scope and constraints

- **Single-window layout**: native shell top bar with mode switch and backend selector; below it the entire body is either the native stack's left menu + right showcase or the web stack's left menu + right showcase. No mixed left-native/right-web body and no duplicated shell inside the web frame.
- **Same-source dual-target**: one gallery project source; compiler emits full web package and full HMI package (left menu + right content each). First phase stays inside the existing shared subset (boxes/text/buttons/single-line input, fixed-px flex, current CSS subset, interpolation, `v-if`, keyed `v-for`, reactive/ref/computed/watch, input editing, partial redraw). New visual/page capabilities require separate rulings; no DisplayList v4 or new ops in this scope unless separately adjudicated under D55.
- **Launch path**: `omnilet.sh` gains gallery build/launch entry/tasks (exact command names and flags pinned in detailed plan); web and native outputs derive from the same source; native runs in the single native window; embedded browser OSR is used for web mode.
- **Backend selector honesty**: startup probes current host; native Linux presents real probed wgpu presentation backends (candidate Vulkan/OpenGL/GLES; exact probe results to be measured; Metal/Direct3D disabled with reason, no platform fake); Web mode shows actual browser rendering path and disabled WebGL/WebGPU note until verified; failed selection falls back visibly to default, never reports success silently.
- **Mode state boundary**: native and web modes keep independent page state; switching retains each stack's own session/page if alive, but no cross-mode state bridge is promised unless a later ruling adds it.
- **Failure policy**: browser/OSR frame or input failure keeps or returns to native mode with a visible status; unavailable backend selections are rejected fail-closed; no silent downgrade.
- **Formatting/file rules**: keep touched files <=800 lines; English-only tracked docs; no circled glyphs; D28 plan shape; memory budget <=18000 tokens.

## Open items (before detailed plan, review and execution)

- Detailed Tasks 0-N with exact commands, failing-first tests, file plan, milestones (native shell gallery content first; browser OSR frame compositing + input/IME/focus routing + mode switch second; backend probe selector third), and automated acceptance matrix: not yet written.
- Gallery section catalog (which feature groups/pages/sections cover every current feature/component/layout/UI) and visual baseline/screenshot policy: not yet written.
- CLI task/command names, flags, build outputs and failure messages for `./omnilet.sh` gallery entry: not yet written.
- Native generic gallery runner design (package loading, window sizing, input/IME routing, error surface): not yet written.
- Browser frame embedding details (CEF OSR pump/lifecycle, frame upload/compositing, input/focus/IME forwarding, web package serving strategy): not yet written; feasibility/risks to be pinned in plan.
- Backend probe matrix and exact enabled/disabled fallback behavior: behavior ruled (A); actual Linux Vulkan/GL/GLES probe results not yet measured.
- WebGL/WebGPU real support and web-only canvas demo content: explicitly deferred until CEF OSR probe and a separate ruling/example; not part of first phase.
- Cross-mode state synchronization and persisted gallery state: explicitly deferred; default independent state.
- Panel review and test/acceptance review: not yet run.
- Execution gate: NOT opened; no source/test/CLI implementation for the gallery has started.

## Next-step protocol

1. Review this adjudication record and append detailed Tasks/acceptance matrix + test/acceptance review in this same `PLAN.md`.
2. Resolve any new forks through one-at-a-time adjudication with decision lenses and web search evidence.
3. Open the execution gate only after explicit user authorization; execute in order with RED-GREEN steps and full gates (workspace tests, clippy, goldens, ci-all, accept-mvp, language-gate, memory budget, fixed-X11/native evidence).
4. Closeout syncs living docs, module index, plans index, status/memory, evidence log, then archive via `git mv` to `docs/plans/_archive/`.
