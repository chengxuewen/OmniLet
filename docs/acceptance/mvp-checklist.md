# OmniLet MVP Acceptance Checklist

> English-only since 2026-12-15 (D33); the former Chinese original lives in git history.

**Version**: v1.2 (D51 entry amendment + cleanup landed, 2026-12-23; original v1.0 user-adjudicated 2026-10-16) | **Date**: 2026-12-23
**Nature**: definition of MVP done (tier-1 entries are stable; changing an entry = a new decision entry, guarding against scope creep). D51 retired external mini-program adaptation and repurposed A1 to the renderer-level performance benchmark.
**Source**: aggregation of all rulings D2/D3/D5-series/D6 in decisions.md — this file creates no new decisions.
**Tier-2 expansion**: the scaffold phase expands tier-1 entries into executable task sequences (plans); checkbox state rolls forward with implementation.

## Machine-readable evidence manifest (Phase 5 Task 5.3)

The machine-readable companion is `docs/acceptance/mvp-evidence.json`
(`{schemaVersion: 1, entries: {<ID>: {status, evidence, note?}}}`). Status is
`pass`, `unverified`, or `blocked`; every `pass` needs at least one existing
evidence path inside the repo root, and every `unverified`/`blocked` entry needs
a non-empty note. `pixi run accept-mvp` validates the 21-id coverage and prints
one row per id, exiting 0 with `pass` only when all 21 are `pass`;
`pixi run release-gate` composes the fixed release suite list including R1/R2/R3
and `accept-mvp`. Checklist/manifest sync extracts only leading
`- [ ] <ID> ` / `- [x] <ID> ` id tokens; checklist wording is never parsed. Human steps and record formats live in `docs/contracts/manual-acceptance.md`; known risks and yanked lock entries live in `docs/governance/known-risk-register.md`.

## Tier-1 acceptance entries (all ✅ = MVP done)

### A. Compilation and own-runtime package (D5 main body; re-scoped by D51)
- [x] A1 unified DSL/TS sample project → own-runtime package: **renderer-level performance benchmark** (startup/memory/frame time/large-data chart on the same fixture vs at least one WebView/CEF baseline) — 2026-12-23 record-only pass per Adjudication 1 ruling A: own runtime standard CEF vs Playwright Chromium 136 on the 1500-bar chart, 5 measured runs + 2 warmup, windowed display `:0`; startup median 207.5ms vs 261.8ms, firstPaint median 293.9ms vs 621.1ms, peak RSS 774.8MB vs 809.5MB, rAF p50 20.0ms both, size_delta 3057072B; evidence `docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.json` + `.md`; NOT a performance-superiority claim (HMI self-draw/other gaps recorded); old WeChat artifact/runbook historical only
- [x] A2 same sample → **Web artifact** runnable in Chrome/Firefox/Safari/Edge (component→DOM mapping + omnilet- prefix) — 2026-12-18 D50 ruling A: automated matrix green 6/6 each in Chromium 136 / Chrome for Testing 159 / Microsoft Edge 159 / Firefox 137 / WebKit 18.4 (`docs/plans/mvp-roadmap/evidence/phase5/a2/browser-matrix.log`, `acceptance-record.md`) plus Linux signed-package window/click phase1 task-1.1 + T4 visual record; branded macOS Safari and Windows/macOS desktop/install smoke documented as unavailable-host limitations (not a fake human signature)
- [x] A3 same sample → **in-house container package** runnable inside the container SDK — 2026-12-17: compiled counter package loaded in CEF container with `LOADED painted served probe=OK` (Playwright container closed-loop leg; `docs/plans/_archive/slice2-web-container/evidence/browser-tier-green.log`); windowed host evidence follows in Phase 1 B0
- [x] A4 compiler = table-driven architecture (rule tables independent of the kernel); Babel v1 kernel drives the own-runtime/Web package pipeline — 2026-12-17 historical evidence: table-driven rules (former WeChat rule table + `compiler/rules/web.ts` at that time), schema/golden/gate tests green in compiler 235/235; 2026-12-23 D51 cleanup landed: Web-only compiler target (`compiler/rules/web.ts`), WeChat rules/codegen/vendor/deps/tests/goldens removed, compiler suite 211 tests green, Web browser/container chain green

### B. Container SDK (D5 add1/2 + D3 + D9)
- [x] B0 desktop dev shell: the standard-mode host doubles as it (load unpacked dir + watch hot-reload + CDP debug port) — container-target dev iteration at second scale + T2/T3 container-layer automated test driver (D9 ruling 1) — 2026-12-18 fresh verification: unsigned `--dev-unpacked` load, CDP port connected, watch reload 432.4ms (`docs/plans/mvp-roadmap/evidence/phase5/b0/devshell.log`; testlab driver `phase1/task-1.2.log`)
- [x] B1 SDK embedded in **iOS + Android** demo apps; light app can open / foreground-background switch / destroy — 2026-12-18 Task 4.7 closeout: Android embedding/lifecycle verified on AVD lite (`docs/plans/mvp-roadmap/evidence/phase4/task-4.5.log`); 2026-12-18 Android standard V8 E2E green on AVD (`mobile-android-standard` 21/21, engine v8, local V8 source build; `docs/plans/mvp-roadmap/evidence/phase5/android-v8/source-build.md`, `standard/report.json`); iOS is blocked (no macOS resource) under D44, so this stays unchecked; 2026-12-24 iOS Simulator evidence via apple-local (iPhone 16/iOS 18.3, Xcode 26.5, XCUITest, engine jsc, 17/17 steps; docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json); T4 real-device sampling remains pending/unverified
- [x] B2 JS engine matrix in effect: iOS=JSC (OC glue bridge) / Android=V8; the lite flavor (rquickjs) is demoable on embedded targets — 2026-12-18 Task 4.7 closeout: host rquickjs/V8 parity green and Android lite/rquickjs E2E green (`.../phase4/r1/r1.json`, `.../phase4/e2e/android/report.json`); 2026-12-18 Android standard V8 source build + AVD E2E green (`mobile-android-standard` 21/21, engine v8; `docs/plans/mvp-roadmap/evidence/phase5/android-v8/source-build.md`, `standard/report.json`); iOS JSC still blocked; stays unchecked (D44); 2026-12-24 iOS JSC verified in WKWebView demo host via apple-local Simulator E2E (report engine=jsc, Rust JSC C-API + thin Objective-C++ bridge; docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json); T4 real-device sampling remains pending/unverified
- [x] B3 dual channel in place: standard mode StructuredChannel / HMI mode SharedRingBuffer, with a unified upper-layer setData API — 2026-12-18 Task 4.4/4.5/4.7: both envelopes carry identical DownFrame semantics and apply to the same tree, unified setData + runtime TS helper landed, Android E2E applied frames (`docs/plans/mvp-roadmap/evidence/phase4/task-4.4.log`, `docs/plans/mvp-roadmap/evidence/phase4/task-4.5.log`)
- [x] B4 Worker three-tier capability usable (L1 all platforms; L2 vtree-diff dual-mode; L3 architecture-reserved) — 2026-12-18 Task 4.7 closeout: L1/L2 contract and Worker evidence green on available engines (`.../phase4/task-4.4.log`, `.../phase4/f2/worker.log`, Android E2E worker_l1); 2026-12-18 Android standard V8 E2E green on AVD (21/21 including Worker L1, engine v8, local source build; `docs/plans/mvp-roadmap/evidence/phase5/android-v8/source-build.md`, `standard/report.json`); iOS JSC platform matrix still blocked under D44, so this stays unchecked; 2026-12-24 iOS Simulator E2E via apple-local includes Worker L1 state/frame marker (worker_l1 ok, sum 3) and engine storage bridge (docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json); T4 real-device sampling remains pending/unverified

### C. Hot update (D5 add2-3)
- [x] C1 offline package = manifest signature + directory-level diff format landed — signature half landed 2026-12-14 (D30: detached Ed25519 + per-file sha256, verified at the container entry); diff-format half = manifest `files[]` unit (D5 add2-3) applied by Task 2.2 directory diff/atomic switch (evidence: `docs/plans/mvp-roadmap/evidence/phase2/task-2.2.log`, testlab `update` 14/14)
- [x] C2 full chain: console release → object storage/CDN → SDK diff download → signature verify → silent switch — 2026-12-17 Task 3.3: console publish -> local filesystem object store + HTTP CDN test double -> container `--update-url` download -> verify/apply/atomic switch -> headless DOM probe `probe=OK` -> console rollback -> update back to v1/probe OK (evidence: `docs/plans/mvp-roadmap/evidence/phase3/e2e/console/report.json`, `full_chain.json`; testlab `full-release-chain` 25/25)
- [x] C3 tampered samples always rejected (fail-closed, measured) — 2026-12-14, D30: six refusal shapes measured against a freshly compiled package (byte appended, same-size byte flip, sig removed, sig swapped, unknown keyId, manifest edited), each rc=1 with a named error; baseline rc=0 `probe=OK`. Log: `docs/plans/_archive/package-signature/evidence/tamper-matrix.log`

### D. Security sandbox (invariant ⑤ + D5 add5)
- [x] D1 permission three-tier model in effect: manifest declaration → low-sensitivity silent grant → audit-log record — Task 2.1 landed (signed `appId` + sidecar declaration, sticky grants, host callback default deny, JSONL audit; evidence: `docs/plans/mvp-roadmap/evidence/phase2/task-2.1.log`, testlab `permissions` 4/4)
- [x] D2 sandbox isolation: storage isolation / network allowlist / no host-sensitive-data access path — Task 2.4 landed (per-app storage roots, shipped fail-closed omnilet-only filter with audit, traversal/path denial audit; evidence: `docs/plans/mvp-roadmap/evidence/phase2/task-2.4.log`, testlab `sandbox` 5/5)

### E. Management console (D6-1)
- [x] E1 app management / version management / release flow usable (TS full-stack console/) — 2026-12-17 Phase 3 Tasks 3.1/3.2: Node+PostgreSQL backend, React UI, auth/roles/review/canary/audit/ops; Playwright 5/5 + axe + screenshot baselines (evidence: `docs/plans/mvp-roadmap/evidence/phase3/task-3.2.log`, `e2e/console/playwright.log`)
- [x] E2 manifest issuance & key management (KMS config) in place — 2026-12-17 Task 3.1b: independent sign-only service, key metadata settings UI, manifest issuance + detached Ed25519 signatures; cloud KMS/HSM and dual-key rollover deferred/unverified (evidence: `docs/plans/mvp-roadmap/evidence/phase3/task-3.1b.log`)

### F. Testing & gates (D6-2)
- [x] F1 T1 unit tier CI in place (cargo test + vitest + rule-table golden samples) — 2026-12-18 D48 ruling A scoped local T1 gates as CI: fresh `pixi run test-unit` rc=0 (cargo test --workspace + clippy --workspace --all-targets -- -D warnings + pnpm -r test: compiler 240, console 22, rule-schema 22, runtime 5); evidence `docs/plans/mvp-roadmap/evidence/phase5/f1/local-t1-ci.log`; `.github/workflows/ci.yml` remains unverified on a real runner and is recorded as an accepted risk
- [x] F2 T2 integration tier running: three-flavor engine consistency (R1) + permission three-tier matrix + Worker cases — 2026-12-18 D49 Linux JSC C-API backend: R1 three-engine diff empty across rquickjs/V8/JSC (`phase5/redlines/r1.json`), permission unit 6/6 + scenario 4/4 + Worker 7/7 green, f2 mapping pass (`phase5/redlines/f2-mapping.json`); Linux JSC is engine-semantics evidence only; iOS glue remains blocked under D44
- [x] F3 the three release red-line mechanisms standing: any R1/R2/R3 red = no release (R3 whitelist process documented); each red-line delivered with bidirectional red/green verification records — 2026-12-18 D49: R1 three-engine pass + planted-bad exit 1 (`phase5/redlines/r1.json`, `planted-bad.json`); R2/R3 green with bidirectional tests (`r2.json`, `r3.json`, `task-5.2.log`)

### G. Performance metrics (tech-whitepaper §9 lite column [landed] / standard column [V8 Linux baseline landed, D47], D5 add1-② split-column system)
- [x] G1 lite flavor (rquickjs): cold start < 50ms, memory baseline < 15MB, size delta < 5MB (measured, met) — 2026-12-18 corrected child peak RSS measurement: cold start 1.629ms, memory 4.488MB, size delta 1797128B (`docs/plans/mvp-roadmap/evidence/phase5/perf/g1-lite.json`, `task-5.1.log`)
- [x] G2 standard flavor metric numbers measured, locked, and backfilled into the tech-whitepaper §9 standard column — 2026-12-18 D47 V8 C-ABI probe baseline: cold start 6.319ms, memory 17.223MB, size delta 50312032B (48.0MiB) on fixed Linux x86_64 host (`docs/plans/mvp-roadmap/evidence/phase5/perf/g2-standard.json`, `task-5.1.log`); gaps: no renderer/CEF, no snapshot/code-cache tuning, JSC/iOS blocked D44

## Explicit non-goals (MVP exclusion list)
- Alipay/Feishu/QuickApp compile targets (roadmap activation)
- Visual designer (Phase 2 on, D5 add4)
- Full SCADA dataChannel implementation (only ring-buffer data partitions architecture-reserved, D5 add3-3)
- Open platform / third-party developer onboarding (Phase 3)
- High-sensitivity permission runtime dialog details (the three-tier architecture is finalized; details come with the open platform, D5 add5)
- Runtime engine switching (the compile-time flavor matrix is the final form; zero industry precedent, D5 add1)
- Hermes engine (RN-ecosystem-exclusive, no independent maintainer community; removed from the engine matrix, D5 add1; corresponds to the whitepaper v1.0.1 errata)

## Tier-2 expansion placeholder
Scaffold phase: tier-1 entries → vertical-slice task sequences (plans); this section records references to slice-order rulings.
