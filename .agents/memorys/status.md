# OmniLet Status

**Generated**: 2026-12-14 | Phase: 4 done-slice1 (compile-side) + cef-backend T1-T11 green + agent-governance D23/D25/D26/D27 landed | Branch: master

## Overview

| Item | State |
|----|------|
| Project | OmniLet (万应) — multi-end light-app container platform ("compile-time multi-end + runtime container"); definition = docs/whitepaper.md v1.0 (D2) |
| Tech stack | **Engine/container = Rust** (D3): standard mode = CefBackend Linux (D18) + wry win/mac (winmac-wry slice); self-built GPU HMI mode (skia-safe/vello + wgpu + taffy), rquickjs/rusty_v8 logic layer, C ABI host integration. Compile-side stack: compiler = table-driven + kernel-replaceable (Babel v1 → SWC v2), MVP targets = WeChat/Web/own-container, monorepo (D5); console = TS full-stack (Node+React+PostgreSQL, monorepo console/), test matrix = 4-tier pyramid + 3 release red-lines (D6) |
| Docs | whitepaper v1.0.1 + tech-whitepaper V4.0.1 + architecture v0.2 + reference/ (18 files: +mpx/glass-easel/kbone/remax profiles + dsl-design-space nine-axis comparison synthesis 2026-10-21; +uniapp-compiler-internals source-level compiler map 2026-10-21) + test-matrix.md (D6) + crates/omnilet-container/SDD.md (CEF-01..13) |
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
| 3 cef-backend slices (T1-T11) | green 2026-10-20 (072a12b); T7 landed 2026-10-20 after D20 ruling A (6f18578) |
| 4 compile-side first slice (D5 track) | done-slice1 2026-10-21 (compile-slice1 plan T0-T12): machine three tiers green (235 compiler tests: unit/golden + structural + behavior-simulate) + gates.test.ts four-probe assembly; human-review tier pending (runbook compiler/README.md → A1 tier-1) |

## Next steps

1. cef-backend plan COMPLETE (T1-T11; T7 landed same day after D20 ruling A — 6f18578). Next slices open: binary-envelope perf / winmac-wry / HMI-Renderer consumer contract
2. T7 bridge lane LIVE (D20-A, 6f18578: facade render-local, hits=3 echo=true); eval result-channel stays T7+ event-surface extension
3. Renderer interface consumers: winmac-wry slice (D18: wry-Linux retired; win/mac keep wry)
4. Post-T7 slice candidates: binary-envelope perf measurement (mvp-checklist) / HMI-Renderer consumer contract check / doc-audit quick pass
5. compile-slice1 done pending the human-review tier (A1 tier-1 hangs on WeChat DevTools real-device testing, runbook compiler/README.md). slice-2 candidates: setData path fine-grained refresh / styleRules refinement (selector coverage) / web+container target rule tables (spec §1 explicitly defers → later slices)
6. **agent-governance implementation** (D23; shipped through D25/D27): batches 1-5 landed 2026-11-06..11-09 — single-source generation, the gate family, the pre-commit hook, the pixi task surface, `omnilet.sh`, and the English migration (5.2/5.3 pairs produced; the user's chapter/per-file review is still outstanding). Full record: `decisions.md` D23/D24/D25. **Browser tier GREEN 2026-12-14**: playwright 6/6 + vitest 235/235, logs tracked in the plan's evidence dir — D24 card 5's UNVERIFIED label is washed off. **Not verified, declared**: the Windows front door (syntax only) and `ci.yml` (never executed on a runner; enforcement = hook + `pixi run ci-all`). Playwright evidence: `docs/plans/slice2-web-container/evidence/sdd/progress.md`.

7. **GOV-PARITY program COMPLETE 2026-12-14** (D25) — plan, rulings, review panel and adjudication ledger in `docs/plans/_archive/agent-governance-parity/`; the surface map is `docs/agents/governance-surfaces.md`. Measured outcome: resident instructions **24 228 → 17 010 tok** (cap 18 000); `ci` **5 → 16** members, all green with a planted-red proof per gate; skills **23 → 40** (4 inoperative console-track); roles **0 → 9** + 5 team intents; MCP enabled seats **1 → 2** (codegraph + serena, each answering a real `tools/call`); governance unit tests **0 → 52**; first `cargo-deny` run cleared four advisories by lock bumps (no exemptions registered). **Acceptance 2026-12-14**: fresh clone (`git clone --no-hardlinks .`) + `pixi run agent-sync` + `pixi run ci` → **green** (the only machine-level shortcut is a `.pixi` symlink: the environment is per-machine, the repo is not). The leg earned its keep twice — it found PIT-12 (a `[path]` predicate reaching into the submodule reds every default clone) and PIT-13 (the P9 lockfile bump was never staged, so the clone still resolved the vulnerable versions while the dev tree passed). Both fixed, both recorded. **Not verified here** (declared, never implied): the Windows front door (no Windows machine — syntax only) and `ci.yml` (has never executed on any runner — enforcement face is the hook + `pixi run ci-all`). Open deviations: model aliases unprobed (T4.1), `design-library` data payload deferred with the console slice, Windows entry syntax-verified only. The playwright MCP seat is **on** (D26) and the browser **test tier ran green 2026-12-14** — D24 card 5 is closed.

8. **Language boundary = whole repo 2026-12-14** (D27; C4 amplified in place): `language-gate` 192 -> **359** files (`crates/`, `compiler/`, `.sisyphus/` + comment lines in source/config); migrated SDD, compiler README, 3 plan files and 38 code comments; `gate-prose` keeps the narrow live-docs corpus on purpose (widening it returned 47 findings on records that are correct as records -- PIT-9). Chinese kept by class: diagnostic copy, skill trigger phrases, ledger quotations, dated archives, 万应.
9. **Doc-audit + expert panel 2026-12-14**: 20 audit findings corrected (worst: architecture §7 taught the D12-add2/D16/D18-killed architecture for two months; the digest silently dropped D9/D10/D12; 7 phantom `pixi run` names in 5 skills). Then a 4-role panel on my own output: D29's "no new mechanism" withdrawn, X11 downgraded from proven, tiers win over blanket prompting; SDD CEF-11/12/13 + D29 + G5/G6/G7/P1/P2/P3 landed; digest-completeness guard added.
10. **Docs tree reorg COMPLETE 2026-12-14** (D28, 12 cards): `docs/plans/_archive/docs-tree-reorg/PLAN.md` — `8bb848e` gate wiring, `79da79b` the move (22 records + 8 evidence + 5 headers + 2 indexes + 12-surface sweep), `4be2a0a` cleanup. Fresh clone green; 449 scanned / 11 record / 190 prose; budget 17 125.

11. **Package signing landed 2026-12-14** (D30, plan `docs/plans/_archive/package-signature/`): detached Ed25519 over the exact manifest bytes + per-file sha256, verified at the container entry; ring/base64 were already in the lock so zero new crates. **MVP C3 ticked** on a measured six-shape tamper matrix; release builds cannot carry the dev key (compile-time gate, both directions measured). Browser tier 6/6 and the lifecycle example still green on signed packages.

## Open items (doc-audit 2026-10-16 register — each with its trigger)

**At scaffold**: G3 DSL/API-surface doc skeleton (docs/dsl-spec.md; rule tables must not become the de-facto spec) · toolchain pins (G2, registered in Next steps) · S3 §4.2 sample-code path-traversal annotation (one-off, with next tech-whitepaper touch)
**At phase-2 modules**: R2 sandbox resource quotas (minimal form with sandbox module) · R3 multi-version retention advanced option · O1 console ops spec (backup/DR/alerting/console authn) · O2 console event schema + audit bus (D8 registered it; CEF-09 defers the structured audit bus here — fold into O1's scope when the console slice starts) · U1 SDK-self upgrade strategy (highest-risk upgrade path of a hot-update product) · G4 SDK health/liveness watchdog · G6 environment floor measurement (minimum CPU/RAM/GPU + distro matrix; contract = SDD CEF-13, where two rows are proven and the rest are assumed/unmeasured (X11 included); trigger = first external host integration or first release artifact) · G7 container hardening (SDD CEF-12 gap list; 2 of 6 fixed 2026-12-14 — fail-open gates and the audit line; before first non-demo host) · G5 crash-domain + `WebviewEvent::Failed` emission (contract = SDD CEF-12; today the variant is declared and never produced; trigger = the first host consumer that must react to a failure, at latest the MVP monitoring acceptance)
**Registered slices (named here because clauses already lean on them)**: P3 permission lane — grant store + prompt channel + first-use interception in front of bridge dispatch, bound to a signed app identity (D29's model; today dispatch checks only the method-name shape); Inputs still unruled: grant state on rollback, remove/re-add, word-semantics expansion, signed appId. Trigger = before any capability beyond storage reaches a non-demo package. · P1 distribution slice — productize the runtime (rpath `$ORIGIN` or an install-tree layout, CEF-03) and generate the machine-checkable dependency fields (CEF-04); trigger = the first deliverable binary handed to a host. · P2 update slice — the hot-update implementation including crash-loop rollback/dry-run (D8-5 semantics are already ruled); trigger = the first offline package distributed outside this repo.
**Found, registered (not fixed here)**: the compiler CLI accepts a NON-EXISTENT project root and emits a 6-file package with rc=0 and zero diagnostics (measured 2026-12-14 with `--dir tests/fixtures/DOES-NOT-EXIST`); ingest should fail closed. · **Standing observations**: finclip-style compliance materials (MLPS/等保, ISO — at commercial-edition start) · 3-flavor CI macOS-runner cost · mvp-checklist exclusion-list review triggers (any exclusion re-proposal = new decision)

## Archive note

The predecessor project VisiaEngine's full history (Phases, bands, decisions D1-D25, pitfalls, conventions C15-C24, PolyOrch embedding) lives in `.refinfo/VisiaEngine/` (gitignored, read-only, complete — verified 2026-10-16). Its Rust methodology (edit-safety, clippy discipline, wgpu backend lessons) is now directly applicable per D3.
