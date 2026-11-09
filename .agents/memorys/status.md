# OmniLet Status

**Generated**: 2026-10-20 | Phase: 2 done (D10/D11) + cef-backend slices T1-T6/T8/T9 green | Branch: master (072a12b)

## Overview

| Item | State |
|----|------|
| Project | OmniLet (万应) — multi-end light-app container platform ("compile-time multi-end + runtime container"); definition = docs/whitepaper.md v1.0 (D2) |
| Tech stack | **Engine/container = Rust** (D3): standard mode = CefBackend Linux (D18) + wry win/mac (winmac-wry slice); self-built GPU HMI mode (skia-safe/vello + wgpu + taffy), rquickjs/rusty_v8 logic layer, C ABI host integration. Compile-side stack: compiler = table-driven + kernel-replaceable (Babel v1 → SWC v2), MVP targets = WeChat/Web/own-container, monorepo (D5); console = TS full-stack (Node+React+PostgreSQL, monorepo console/), test matrix = 4-tier pyramid + 3 release red-lines (D6) |
| Docs | whitepaper v1.0 + tech-whitepaper V4.0 + architecture v0.2 + reference/ (18 files: +mpx/glass-easel/kbone/remax profiles + dsl-design-space nine-axis comparison synthesis 2026-10-21; +uniapp-compiler-internals source-level compiler map 2026-10-21) + test-matrix.md (D6) + crates/omnilet-container/SDD.md (CEF-01..10) |
| Source | live workspace: 8 crates (contract render/webview/patch/channel/jsengine/protocol + omnilet-cef with cage.rs + omnilet-container) + TS monorepo cells (compiler/runtime/packages/rule-schema/console, code at zero) — cef slices green (lifecycle example rc=0 pixel-proof, container --dir smoke); PolyOrch submodule + CMake assembly (D7) |
| Agent toolchain | ported and neutralized from VisiaEngine (D1); rules/rust/ + rust-analyzer now CORRECT per D3; archive at `.refinfo/VisiaEngine/` |

## Phase status

| Phase | State |
|-------|:----:|
| -1 config bootstrap (toolchain port + neutralization) | done (D1) |
| 0 project definition (whitepaper + architecture baseline) | done (D2) |
| 1 engine stack decision (Rust dual-mode) | done (D3) |
| 1b compile-side + console + test-matrix decisions | done (D5 + D6) |
| 2 repo scaffold | done (D10/D11; scaffold-monorepo plan executed) |
| 3 cef-backend slices (T1-T6/T8/T9) | green 2026-10-20 (072a12b); T7 expected-blocked (CEF-07) |
| 4 compile-side first slice (D5 track) | done-slice1 2026-10-21 (compile-slice1 plan T0-T12): machine three tiers green (~205 compiler tests: unit/golden + structural + behavior-simulate) + gates.test.ts four-probe assembly; human-review tier pending (runbook compiler/README.md → A1 tier-1) |

## Next steps

1. cef-backend plan COMPLETE (T1-T11; T7 landed same day after D20 ruling A — 6f18578). Next slices open: binary-envelope perf / winmac-wry / HMI-Renderer consumer contract
2. T7 bridge lane LIVE (D20-A, 6f18578: facade render-local, hits=3 echo=true); eval result-channel stays T7+ event-surface extension
3. Renderer interface consumers: winmac-wry slice (D18: wry-Linux retired; win/mac keep wry)
4. Post-T7 slice candidates: binary-envelope perf measurement (mvp-checklist) / HMI-Renderer consumer contract check / doc-audit quick pass
5. compile-slice1 done pending the human-review tier (A1 tier-1 hangs on WeChat DevTools real-device testing, runbook compiler/README.md). slice-2 candidates: setData path fine-grained refresh / styleRules refinement (selector coverage) / web+container target rule tables (spec §1 explicitly defers → later slices)
6. agent-governance implementation LIVE (D23, 2026-11-06): batch 1 done (17-file toolchain port into `scripts/`, brand-neutralized, expected-red first run) + batch 2 done same day (sources live, gate family GREEN end-to-end: MCP single-source in the repo's with-node.sh dialect + codegraph pin re-anchored 1.6.2 + server-github deleted; AGENTS.md marker regions + English four-ledger digest, double-sync byte-stable; four memory-translation surgeries — ledgers were already English-first, real work was structural: lint-lexicon fit, 2 dangling rewrites, 12 archive ids allowlisted, D20-D22 full translation; C4 language-boundary convention; CMake version single-source proven both directions with PIT-8 cmake-regex POSIX-class rejection logged; CI governance steps on both jobs, check-before-sync ordering; 8/8 planted-red surface proof; PIT-6 escalated with the delayed-write face). Worktree uncommitted (user review pending); next: batch 3 (hosts + commit gate), 5 batches total, compile-side mainline preempts at any boundary; repo-wide English migration mandated (14-B, session prose stays Chinese)

## Open items (doc-audit 2026-10-16 register — each with its trigger)

**At scaffold**: G3 DSL/API-surface doc skeleton (docs/dsl-spec.md; rule tables must not become the de-facto spec) · toolchain pins (G2, registered in Next steps) · S3 §4.2 sample-code path-traversal annotation (one-off, with next tech-whitepaper touch)
**At phase-2 modules**: R2 sandbox resource quotas (minimal form with sandbox module) · R3 multi-version retention advanced option · O1 console ops spec (backup/DR/alerting/console authn) · U1 SDK-self upgrade strategy (highest-risk upgrade path of a hot-update product) · G4 SDK health/liveness watchdog
**Standing observations**: finclip-style compliance materials (MLPS/等保, ISO — at commercial-edition start) · 3-flavor CI macOS-runner cost · mvp-checklist exclusion-list review triggers (any exclusion re-proposal = new decision)

## Archive note

The predecessor project VisiaEngine's full history (Phases, bands, decisions D1-D25, pitfalls, conventions C15-C24, PolyOrch embedding) lives in `.refinfo/VisiaEngine/` (gitignored, read-only, complete — verified 2026-10-16). Its Rust methodology (edit-safety, clippy discipline, wgpu backend lessons) is now directly applicable per D3.
