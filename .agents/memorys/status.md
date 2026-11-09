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
6. agent-governance implementation LIVE (D23): batches 1-2 committed (d7484b4, 2026-11-06: sources live, gate family green end-to-end — MCP single-source with-node.sh dialect + codegraph 1.6.2, AGENTS.md marker regions + English digest, four translation surgeries + C4, CMake version single-source both-ways + PIT-8, CI governance steps, 8/8 planted-red, PIT-6 delayed-write escalation); batch 3 done 2026-11-09 (4/5 cards: pre-commit hook installed via core.hooksPath, 0.057s, drift-path-1 proven live; GATE-INSTRUCTIONS existence layer added; CONSTRAINTS.md anti-gaming + verification-discipline handwritten, generation one-way proven; F13 always-on budget measured 12.4k tokens — edit-safety alone 93%, slimming = open item). PENDING from batch 3: RESOLVED 2026-11-09 — Qoder fresh-session probe CONFIRMED VISIBLE: the probe rule's full body appeared in the host-injected always-on context of the next session reassembly (direct observation, no user relay needed); probe recycled (canonical + targets entry removed, layer back to 18 rules, check green). Combined probe conclusion: FULL-SET pickup confirmed — canonical → sync → `.qoder/rules/` → host injection works end-to-end for both tiers (always-on bodies injected verbatim; on-demand rules listed), shape stays as-is. Batch 4 done 2026-11-09 (3/3 cards, commits same day): pixi task surface complete (7 new tasks; ci-all = no-early-exit full sweep whose check set is DISCOVERED from `pixi task list` — zero command bodies in scripts/ci-all.sh, single source stays pixi.toml; gate-skills exists but stays OFF the ci chain until batch-5 TRIGGERS.md, table shows it honestly as KNOWN-RED rc=1); CI governance steps switched to pixi task names (direct-path residue 0, structural asserts green, agent-sync proven idempotent-superset of batch-2 sync); `omnilet.sh` front door live (pure pass-through + PATH/TMPDIR fallbacks — the /tmp read-only window hit again this session, fallback proven needed; spot-checked across gate/read-only/action task kinds) with AGENTS.md COMMANDS unified onto task names. Batch 5 in progress 2026-11-09 (2/6 cards checked; 5.2/5.3 translation pairs PRODUCED pending user review — 5.1 skill audit: TRIGGERS.md 28 rows one-intent-one-owner, book-to-skill marked inoperative, Status column in both generated registry surfaces, skill-lint 23 clean + self-test 3/3, gate-skills joined the chain 4→5 members, ci-all first ALL-GREEN; 5.4 language gate: scripts/language-gate.py scope docs/+root+.agents/ with FUNCTIONAL/HISTORICAL/GRACE exemption classes — all .agents/ hits audited as the routing function itself (trigger phrases are product data), GRACE = 26 pending-migration docs, planted-red rc=1 proven pipe-free, edit-safety rule #41 found-in-Chinese translated in place; ci 5 members green; 5.3 docs migration: scope ruling = 6 living docs + reference README migrate / 17 dated profiles → HISTORICAL, byte-identical `.zh.md` archives, GRACE emptied 24→0, `docs/*.zh.md` → FUNCTIONAL (38), TERMS term-level exemption added for 万应 inside EN prose (strictly stronger than file-level), 0 dead links, 0 CJK residue in the 7 new EN files, ci + ci-all 0 red / 5). REMAINING: user review of the 7 EN translation pairs (5.2 chapter review, 5.3 per-file diff) then tick both cards, 5.5 memory write-back + acceptance record, 5.6 final acceptance (scratch-branch --no-verify drift CI double-red + archive — needs a push), compile-side mainline preempts at any boundary; unrelated in-flight compiler test work present in worktree (excluded from governance commits); repo-wide English migration mandated (14-B, session prose stays Chinese)

## Open items (doc-audit 2026-10-16 register — each with its trigger)

**At scaffold**: G3 DSL/API-surface doc skeleton (docs/dsl-spec.md; rule tables must not become the de-facto spec) · toolchain pins (G2, registered in Next steps) · S3 §4.2 sample-code path-traversal annotation (one-off, with next tech-whitepaper touch)
**At phase-2 modules**: R2 sandbox resource quotas (minimal form with sandbox module) · R3 multi-version retention advanced option · O1 console ops spec (backup/DR/alerting/console authn) · U1 SDK-self upgrade strategy (highest-risk upgrade path of a hot-update product) · G4 SDK health/liveness watchdog
**Standing observations**: finclip-style compliance materials (MLPS/等保, ISO — at commercial-edition start) · 3-flavor CI macOS-runner cost · mvp-checklist exclusion-list review triggers (any exclusion re-proposal = new decision)

## Archive note

The predecessor project VisiaEngine's full history (Phases, bands, decisions D1-D25, pitfalls, conventions C15-C24, PolyOrch embedding) lives in `.refinfo/VisiaEngine/` (gitignored, read-only, complete — verified 2026-10-16). Its Rust methodology (edit-safety, clippy discipline, wgpu backend lessons) is now directly applicable per D3.
