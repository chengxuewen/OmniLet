# OmniLet Status

**Generated**: 2026-12-18 | Phase: 4 done-slice1 (compile-side) + cef-backend T1-T11 green + unified testlab CLI delivered | Branch: master

## Overview

| Item | State |
|----|-------|
| Project | OmniLet (万应) — multi-end light-app container platform ("compile-time multi-end + runtime container"); definition = docs/whitepaper.md v1.0 (D2) |
| Tech stack | **Engine/container = Rust** (D3): standard mode = CefBackend Linux (D18) + wry win/mac (winmac-wry slice); self-built GPU HMI mode (skia-safe/vello + wgpu + taffy), rquickjs/rusty_v8 logic layer, C ABI host integration. Compile-side stack: compiler = table-driven + kernel-replaceable (Babel v1 → SWC v2), MVP targets = WeChat/Web/own-container, monorepo (D5); console = TS full-stack (Node+React+PostgreSQL, monorepo console/), test matrix = 4-tier pyramid + 3 release red-lines (D6) |
| Docs | whitepaper v1.0.1 + tech-whitepaper V4.0.1 + architecture v0.2 + reference/ (23 profiles) + test-matrix.md (D6) + crates/omnilet-container/SDD.md (CEF-01..20) + docs/modules/mobile.md (Task 4.7) |
| Source | live workspace: 8 crates (contract render/webview/patch/channel/jsengine/protocol + omnilet-cef with cage.rs + omnilet-container) + TS monorepo: compiler (web/wechat rules, runtime, CLI src/cli.ts, golden + browser tiers — compile-slice1 landed), packages/ (rule-schema schemas + capabilities.json; keys/ holds the TEST-ONLY dev-1 signing pair), runtime/ stub; console/ Phase 3 delivered — cef slices green (lifecycle example rc=0 pixel-proof, container --dir smoke); PolyOrch submodule + CMake assembly (D7) |
| Agent toolchain | ported and neutralized from VisiaEngine (D1); rules/rust/ + rust-analyzer CORRECT per D3; archive at `.refinfo/VisiaEngine/`. Plugin layer trimmed 2026-12-15 (PIT-19); 44 repo skills under `.agents/skills/` are OpenCode-native |

## Phase status

| Phase | State |
|-------|:----:|
| -1 config bootstrap (toolchain port + neutralization) | done (D1) |
| 0 project definition (whitepaper + architecture baseline) | done (D2) |
| 1 engine stack decision (Rust dual-mode) | done (D3) |
| 1b compile-side + console + test-matrix decisions | done (D5 + D6) |
| 2 repo scaffold | done (D10/D11; scaffold-monorepo plan executed) |
| 3 cef-backend slices (T1-T11) | green 2026-10-20 (072a12b); T7 landed 2026-10-20 after D20 ruling A (6f18578) |
| 4 compile-side first slice (D5 track) | done-slice1 2026-10-21 (compile-slice1 plan T0-T12): machine three tiers green (235 compiler tests) + gates.test.ts four-probe assembly; human-review tier pending (runbook compiler/README.md → A1 tier-1) |
| MVP Phase 4 (mobile hosts, engine matrix, channels, workers) | delivered 2026-12-18 with D44 blocked/unverified items (`docs/plans/_archive/mvp-phase4/PLAN.md`; evidence `docs/plans/mvp-roadmap/evidence/phase4/`): Tasks 4.1-4.5/4.7 done; Task 4.6 macOS-gated/blocked; B3 ticked; B1/B2/B4/F2/R1/iOS unchecked; R1 open on JSC blocked; F2 open |

## Next steps

> **Long-range remaining sequence planned 2026-12-18** (`docs/plans/mvp-long-range/PLAN.md`): Phase 4 delivered/archived 2026-12-18 with D44 blocked set (Tasks 4.1-4.5/4.7 evidenced; Task 4.6 macOS-gated/blocked); Phase 5 active (B0 review + 8 adjudications complete D46; execution gate OPENED by user 2026-12-18; Tasks 5.1-5.4 in progress), conditional C1-C6 tracks (Windows, Mac, human gates, deferred testlab/compile human tiers, backlog triggers), post-MVP Track H D1-D3; sequencing only, `mvp-roadmap` and phase plans remain authority; Phase 5 gate OPENED 2026-12-18. Panel review 2026-12-18: 10 findings + 1 conflict adjudicated one by one (9 A, 1 C); fixes landed in long-range/phase4/phase5 plans.
1. **Phase 4 delivered 2026-12-18** (`docs/plans/_archive/mvp-phase4/PLAN.md`; roadmap `docs/plans/mvp-roadmap/PLAN.md` rev 14): Tasks 4.1-4.5 and 4.7 done; Task 4.6 iOS/JSC/TL-3 macOS-gated/blocked; engine runner + R1/F2 mapping landed (rquickjs/V8 parity green, planted-bad bites, JSC blocked `JSC_REQUIRES_MACOS`, R1/F2 open); Android lite E2E 21/21; checklist B3 ticked, B1/B2/B4/F2/R1/iOS unchecked per D44; evidence `docs/plans/mvp-roadmap/evidence/phase4/`. Next: Task B0 expert-panel review + 8 findings adjudicated all A (D46), Phase 5 plan updated (header rev 14, baseline, R3 baseline, G1 probe, R1 blocked semantics, accept-mvp root/sync, fixed release-gate list, R2 check-signature, concrete yanked risk fields); Phase 5 execution gate OPENED by user 2026-12-18; executing Tasks 5.1-5.4 (Task 5.1 perf harness landed; G1 lite measured fail on memory 21.875MB > 15MB, thresholds unchanged; Task 5.2 redline gates landed: R2/R3 pass, R1 blocked/open on JSC_REQUIRES_MACOS; Task 5.3 acceptance manifest/release gate landed: accept-mvp and release-gate exit 3 blocked (11 open entries, iOS provider unavailable, R1 JSC_REQUIRES_MACOS); Task 5.4 next). **Phase 3 delivered 2026-12-17** (`docs/plans/_archive/mvp-phase3/PLAN.md`): D38 implemented; E1/E2/C2 ticked; evidence `mvp-roadmap/evidence/phase3/`. **Pre-phase rulings 2026-12-17**: D39 Phase 4 four cards A; D40 ABI post_event; D41 Track T policies; D42 Phase 5 three cards A; D43 Phase 4 details; D44 blocked closeout; D45 unified testlab CLI. macOS unconfirmed so 4b/JSC blocked; TL-1 provider green; 1b Windows blocked.
2. T7 bridge lane LIVE (D20-A, 6f18578: facade render-local, hits=3 echo=true); eval result-channel stays T7+ event-surface extension
3. Renderer interface consumers: winmac-wry slice (D18: wry-Linux retired; win/mac keep wry)
4. Post-T7 slice candidates: binary-envelope perf measurement (mvp-checklist) / HMI-Renderer consumer contract check / doc-audit quick pass
5. compile-slice1 done pending the human-review tier (A1 tier-1 hangs on WeChat DevTools real-device testing, runbook compiler/README.md). slice-2 candidates: setData path fine-grained refresh / styleRules refinement / web+container target rule tables
6. **testlab unified CLI delivered 2026-12-18** (D45; archived plan `docs/plans/_archive/testlab-unified-cli/PLAN.md`): registry + `-h` help + `env`/`cache`/`provider` commands + `testlab-accept`/`gate-testlab`; 6/6 acceptance checks incl. manual consistency and planted-defect self-test; `ci` 23 checks, ci-all green; qemu-kvm/ova declared user-provided-only blocked, cloud cache deferred.
7. **Delivered governance records (details in decisions.md + archives)**: agent-governance D23/D25/D27 + GOV-PARITY fresh-clone green (D25; 52 governance tests; browser tier green 2026-12-14); language boundary D27; doc-audit + panel 2026-12-14; docs tree D28; package signing D30 (MVP C3); skills D31/D32 (44 skills); docs English-only D33; hardening D34/D35 (memory rotation, gates). **Not verified, declared**: Windows front door (syntax only) and `ci.yml` (never run on a runner); open deviations: model aliases unprobed (T4.1), `design-library` deferred with console slice.

## Open items (doc-audit 2026-10-16 register — each with its trigger)

**At scaffold**: G3 DSL/API-surface doc skeleton (docs/contracts/dsl-spec.md; rule tables must not become the de-facto spec) · toolchain pins (G2, registered in Next steps) · S3 §4.2 sample-code path-traversal annotation (one-off, with next tech-whitepaper touch)
**At phase-2 modules**: R2 sandbox resource quotas (minimal form with sandbox module) · R3 multi-version retention advanced option · O2 central audit bus (console audit schema landed Phase 3; bus deferred) · U1 SDK-self upgrade strategy (highest-risk upgrade path of a hot-update product) · G4 SDK health/liveness watchdog · G6 environment floor measurement (D37 card 7: measure single-distro Ubuntu 20.04 floor at Task 2.3; other distros/architectures stay unmeasured; contract = SDD CEF-13) · G7 container hardening (SDD CEF-12 gap list; 2 of 6 fixed 2026-12-14 — fail-open gates and the audit line; before first non-demo host) · G5 crash-domain + `WebviewEvent::Failed` emission (contract = SDD CEF-12; today the variant is declared and never produced; trigger = the first host consumer that must react to a failure, at latest the MVP monitoring acceptance)
**Registered slices (named here because clauses already lean on them)**: P3 permission lane — grant store + prompt channel + first-use interception in front of bridge dispatch, bound to a signed app identity (D29; inputs ruled in D37, today dispatch checks only the method-name shape). Trigger = before any capability beyond storage reaches a non-demo package. · P1 distribution slice — productize the runtime (rpath `$ORIGIN` or install-tree layout, CEF-03) and dependency fields (CEF-04; D37 cards 6-7); trigger = first deliverable binary. · P2 update slice — hot-update with crash-loop rollback/dry-run (D8-5; D37 cards 4-5); trigger = first offline package distributed outside this repo.
**Found, registered (not fixed here)**: the compiler CLI accepts a NON-EXISTENT project root and emits a 6-file package with rc=0 and zero diagnostics (measured 2026-12-14 with `--dir tests/fixtures/DOES-NOT-EXIST`); ingest should fail closed. · **Standing observations**: finclip-style compliance materials (MLPS/等保, ISO — at commercial-edition start) · 3-flavor CI macOS-runner cost · mvp-checklist exclusion-list review triggers (any exclusion re-proposal = new decision)

## Archive note

The predecessor project VisiaEngine's full history (Phases, bands, decisions D1-D25, pitfalls, conventions C15-C24, PolyOrch embedding) lives in `.refinfo/VisiaEngine/` (gitignored, read-only, complete — verified 2026-10-16). Its Rust methodology (edit-safety, clippy discipline, wgpu backend lessons) is now directly applicable per D3.
