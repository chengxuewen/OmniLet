# Phase 5 — Performance, red-lines, and MVP acceptance Implementation Plan

> Status: ✅ delivered 2026-12-24 | opened 2026-12-17 | execution gate: **OPENED** by user (explicit start instruction, 2026-12-18) after B0 review and D46 adjudications | Tasks 5.1-5.4 landed; Phase 5 closed 2026-12-24 with all 21 MVP checklist entries `pass` (iOS Simulator evidence via D52-D54; T4 real-device sampling pending/unverified); Linux `ci-all` 23/23, `accept-mvp` pass, `release-gate --evidence` pass; archived.
> Goal: turn Phase 4 features into measurable, release-gated MVP acceptance with honest blocked/unverified handling.
> Attachments: none — PLAN.md only. Program authority: `docs/plans/mvp-roadmap/PLAN.md` (rev 22, D42-D51).
> Rulings: D42 cards P5-1/P5-2/P5-3 (2026-12-17, all A); D44 Phase 4 blocked closeout; D45 unified testlab CLI; D46 Phase 5 plan detail adjudications (2026-12-18, eight cards all A); D51 positioning revision (2026-12-23: external mini-program targets retired; A1 repurposed to renderer-level performance benchmark); prior anchors D36, D37, D39, D40, D41, D47-D50, D24, D33/C4.
> Panel review: 2026-12-18, 5-role sequential B0 review; 8 findings, all adjudicated one by one (D46; see Adjudication record).

## Global Constraints

- All commands go through `pixi run` (D11); new aliases are created by their owning task with an existence test.
- Tracked docs are English-only (D33/C4); no circled-number glyphs (C2).
- Every task follows RED -> GREEN; a test that passes before the change is not a test of the change.
- Evidence lives under `docs/plans/mvp-roadmap/evidence/phase5/` (tracked, never gitignored, PIT-17).
- G1 lite thresholds stay exactly `<50ms` cold start, `<15MB` memory, `<5MB` size delta; record actual numbers and gaps, never move thresholds.
- Performance baseline (D42 card P5-1; D46 card 2): fixed Linux x86_64 host as the G1 lite baseline; outputs include OS/arch/CPU/RAM/Rust version/build profile/commit metadata; missing-platform/standard rows stay blocked or unverified; T3-sim/emulator numbers are non-release reference only and never fill G1/G2 pass columns; G2 standard backfill only with measured numbers through the document/decision path.
- R3 whitelist (D42 card P5-2; D46 card 1): checked-in JSON whitelist keyed by path + sha256 + reason + approver/date; user approval required for edits; release gate compiles the fixed fixture and compares output bytes against the checked-in baseline under `compiler/tests/golden-output/counter-web-dev/`, failing on any unwhitelisted diff; bidirectional red/green tests required.
- accept-mvp (D42 card P5-3, D24; D46 card 4): checked-in machine-readable evidence manifest keyed by stable checklist ids A1..G2; validate full 21-id coverage, status enum `pass|unverified|blocked`, and evidence paths; never parse checklist markdown wording; checklist ids are extracted only as leading `- [ ] <ID> ` / `- [x] <ID> ` tokens; exit 0 and print pass only when all 21 are pass with evidence.
- F3 red-lines: R1 engine consistency (Phase 4 engine matrix), R2 signature fail-closed, R3 golden whitelist wired into one release gate; any red = no release; blocked/missing suite returns blocked JSON and non-zero exit, never a green result.
- R1 host expectation (D46 card 3; amended by D49): initially blocked on Linux with `JSC_REQUIRES_MACOS`; D49 added the host Linux JavaScriptCore C-API backend for engine-semantics R1/F2/F3 (three engines match + planted-bad bites), while iOS Objective-C glue/platform evidence stays blocked under D44 and `release-gate`/`accept-mvp` stay non-zero while any open entry remains.
- T3-sim never ticks T4 real-device boxes; A1 (repurposed by D51 from the retired WeChat DevTools criterion to the renderer-level performance benchmark) and T4 real-device sampling remain open evidence gates; A2 was closed for MVP by D50 ruling on automated browser matrix + Linux desktop evidence with documented unavailable hosts; missing resources (per D41) stay blocked/unverified, never fabricated. External mini-program targets are retired by D51; WeChat-target compiler code was removed by the cleanup slice (2026-12-23).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; strict TypeScript; clippy `-D warnings`; no secrets in fixtures/logs/evidence; no secrets in security review artifacts.

## Baseline (2026-12-18)

- Phase 4 is delivered and archived with the D44 blocked/unverified list at `docs/plans/_archive/mvp-phase4/PLAN.md`; evidence stays under `docs/plans/mvp-roadmap/evidence/phase4/`.
- Android lite/rquickjs E2E is green on the AVD (21/21); Android standard V8 source build + AVD E2E is green (mobile-android-standard 21/21, engine v8; workarounds in `docs/plans/mvp-roadmap/evidence/phase5/android-v8/source-build.md`); iOS/JSC/TL-3 is blocked `APPLE_PROVIDER_UNAVAILABLE`.
- R1 and F2 are green via host Linux JSC C API (D49): rquickjs, V8 and JSC match both shared fixtures, `--planted-bad` exits non-zero, permission unit 6/6, testlab permissions 4/4 and Worker 7/7 evidence are green; iOS JSC glue/platform evidence stays blocked under D44.
- Phase 5 execution gate OPENED by user 2026-12-18; Tasks 5.1-5.4 executed. The plan remains active (not archived) because 4 checklist entries are still open/blocked: A1 unverified (repurposed by D51 to renderer-level performance benchmark; old WeChat DevTools criterion retired); B1/B2/B4 blocked; iOS provider unavailable. G2 standard baseline is now measured/locked/backfilled per D47 (V8 C-ABI probe; 6.319ms / 17.223MB / 50312032B). G1 lite now passes after the corrected child-RSS measurement (cold start 1.629ms, memory 4.488MB <15MB, size delta 1797128B; thresholds unchanged); B0 passes fresh dev-shell verification (unsigned load/read-only watch reload 432.4ms/CDP port). Closure log: `docs/plans/mvp-roadmap/evidence/phase5/task-5.4.log`.

## Closeout status (2026-12-18)

Tasks 5.1-5.4 are executed with evidence under `docs/plans/mvp-roadmap/evidence/phase5/`. `accept-mvp` and `release-gate` exit 3 blocked on this host; no checklist entry without fresh evidence is marked pass. G1 lite now meets its thresholds after correcting child peak-RSS measurement (GNU time wait4; thresholds unchanged) and B0 passes fresh dev-shell verification (unsigned load/watch reload 432.4ms/CDP port); A2 closed for MVP per D50 (automated Linux browser matrix Chromium 136/Chrome for Testing 159/Edge 159/Firefox 137/WebKit 18.4 6/6 each + Linux desktop evidence + documented unavailable hosts); G2 standard V8 baseline measured and locked per D47 (cold start 6.319ms, memory 17.223MB, size delta 50312032B; gaps recorded); F1 local T1 gates scoped as CI per D48 (fresh test-unit rc=0; workflow runner run remains unverified risk); R1/F2/F3 green via host Linux JSC C API per D49 (three-engine diff empty, planted-bad exit 1; iOS glue stays blocked under D44); D51 (2026-12-23) retired external mini-program targets and repurposed A1 to the renderer-level performance benchmark; 4 open entries remain (A1 unverified; B1/B2/B4 blocked). The plan is NOT archived per D44/D46 while those open entries remain; see `docs/acceptance/mvp-evidence.json` and `docs/governance/known-risk-register.md`.

## Review Focus

1. **accept-mvp fabricating a pass** - missing/blocked/unknown entry or missing evidence file must exit non-zero and never print pass; pinned to Task 5.3 output tests and manifest validation tests.
2. **release-gate swallowing a missing or blocked platform suite** - R1/R2/R3 red, missing suite, or blocked contract must return non-zero and name the blocker; the fixed required suite list and result envelope are pinned in Task 5.3 tests.
3. **R3 gate unable to bite or whitelist bypass** - fixed counter compile against the checked-in output baseline must fail on an unwhitelisted diff, pass with an exact whitelisted diff, and reject stale/forged hash; pinned to Task 5.2 golden-whitelist tests.
4. **Performance numbers without fixed env metadata or with T3-sim masquerading as release data** - outputs without full metadata fail validation; T3-sim rows are labeled reference-only; thresholds are never rewritten by the harness; pinned to Task 5.1 tests.
5. **Manual gates or platform gaps silently converted to pass** - missing renderer-benchmark evidence (A1 after D51)/real devices/Windows/macOS resources keep the affected checklist entries unverified/blocked with runbook evidence; pinned to Task 5.4 checklist/evidence tests.
6. **Secrets or known risks hidden in the security review** - known-risk register records concrete yanked transitive entries (crate/version/chain/reason/mitigation/trigger/recheck) and residual risks, no secrets/tokens in review/evidence; pinned to Task 5.4 security checks.

---

## Task 5.1: Performance measurement harness (G1 baseline and blocked-aware G2)

**Files:**
- Create: `scripts/perf_harness.py`, `scripts/test_perf_harness.py`, `scripts/perf_baselines.json`, `docs/modules/performance.md`
- Create: `crates/omnilet-perf-probe/Cargo.toml`, `crates/omnilet-perf-probe/src/main.rs` (minimal lite host probe over the C ABI v1, `omnilet-abi` `lite` feature only)
- Modify: `pixi.toml` (add `measure-perf = "python3 scripts/perf_harness.py"`), `scripts/test_pixi_tasks.py`, `docs/modules/README.md`, `Cargo.lock`
- Evidence: `docs/plans/mvp-roadmap/evidence/phase5/perf/{g1-lite.json,task-5.1.log}`

**Interfaces:**
- Consumes: existing Rust container/compiler build outputs; `omnilet-abi` lite/rquickjs C ABI; fixed fixture `compiler/tests/fixtures/counter` compiled with pinned args (`--target web --mode dev --app-id dev.omnilet.counter --package-version 0.1.0`) and signed with an ephemeral harness-only Ed25519 key via `scripts/sign-package.mjs` (same key passed to the release probe build through `OMNILET_RELEASE_KEY_ID`/`OMNILET_RELEASE_PUBLIC_KEY_FILE`, so the release probe never embeds dev-1); existing `pixi` task surface.
- Produces:
  - `scripts/perf_baselines.json`: `{schemaVersion:1, thresholds:{g1:{coldStartMsMax:50,memoryMbMax:15,sizeDeltaMbMax:5}}}`; harness reads thresholds read-only and never writes them.
  - `crates/omnilet-perf-probe`: minimal release-profile lite probe built with `omnilet-abi` `lite` feature only (rquickjs), loading the fixed signed counter package through C ABI v1 (create, attach view, open, READY event, fixture triggers a `setData` frame, destroy). It is a measurement host only; functional host builds remain debug-profile.
  - `scripts/perf_harness.py --profile lite --out <json>`: builds the probe and a pinned minimal empty baseline stub with the same toolchain and release profile, compiles/signs the fixed package deterministically, then measures with fixed `--warmup 2 --runs 10`:
    - `coldStartMs`: median of measured runs from probe process spawn to `READY` event; raw samples retained in output.
    - `memoryPeakMb`: maximum child peak RSS across measured runs via `wait4`/`getrusage` `ru_maxrss` (KiB converted to MB).
    - `firstFrameMs`: median of measured runs from spawn to the first `OM_EVENT_FRAME` emitted by the fixture `setData` (logic-to-host frame time, not visual paint; emit a gap noting the lite probe has no renderer).
    - `sizeDeltaBytes`: stripped release probe binary size minus stripped release minimal baseline stub binary size, with both raw sizes recorded.
    - Output JSON includes `schemaVersion`, `profile`, `referenceOnly:false`, `environment:{os,arch,cpuModel,cpuCount,memoryBytes,rustVersion,buildProfile,commit}`, `metrics:{coldStartMs,memoryPeakMb,sizeDeltaBytes,firstFrameMs}`, `samples:{coldStartMs:[...],memoryPeakMb:[...],firstFrameMs:[...]}`, `artifactSizes:{probeBytes,baselineStubBytes}`, `thresholds`, `status:"pass"|"fail"|"blocked"`, `gaps:[...]`; missing environment metadata or platform resources yields `status:"blocked"` and non-zero where required.
  - `scripts/perf_harness.py --profile standard --out <json>`: runs only where the standard target/environment is available; otherwise returns `{status:"blocked", reason:"PLATFORM_RESOURCE_UNAVAILABLE"}` non-zero and never copies lite numbers into the standard column. A `--reference-sim` mode labels any emulator/T3-sim numbers `referenceOnly:true` and excludes them from pass verdicts.
  - G2 documentation output: a helper/JSON field mapping measured standard rows to `docs/tech-whitepaper.md` §9 for the later decision/document backfill; missing rows explicitly `blocked`/`unverified`.

**Steps:**
- [x] **Step 1 (RED)**: Add harness tests: fixed fixture/target/profile pinned; warmup/runs counts and raw samples present; cold-start/memory/first-frame/size-delta definitions checked; missing env field fails validation; missing platform/resource returns blocked non-zero; `referenceOnly:true` cannot produce pass; thresholds file is not modified by runs; output schema contains all required metrics/metadata; probe smoke test fails before the crate exists. Use a fake probe for fast unit tests; actual probe is exercised in Step 3.
- [x] **Step 2 (GREEN)**: Implement the minimal lite probe crate, measurement harness, and baseline file; add `measure-perf` alias and existence test; document measurement commands, metric definitions, artifact size delta, and T3-sim labeling in `docs/modules/performance.md`.
- [x] **Step 3**: Run `pixi run measure-perf -- --profile lite --out docs/plans/mvp-roadmap/evidence/phase5/perf/g1-lite.json` on the fixed host, record actual numbers and gaps (do not move thresholds), run `pixi run ci-all`, and write `task-5.1.log`.

## Task 5.2: R3 golden whitelist and F3 red-lines release gate

**Files:**
- Create: `compiler/tests/golden-output/counter-web-dev/` (checked-in output baseline bytes for the fixed fixture/target/mode/appId/version), `compiler/tests/golden-whitelist.json` (checked-in schema `{schemaVersion:1, entries:[{path, sha256, reason, approvedBy, approvedAt}]}`), `scripts/check_goldens.py`, `scripts/test_check_goldens.py`, `compiler/src/golden-whitelist.test.ts`
- Create: `scripts/check_signature_fail_closed.py`, `scripts/test_check_signature_fail_closed.py`
- Modify: `pixi.toml` (add `check-goldens = "python3 scripts/check_goldens.py"`, `check-signature = "python3 scripts/check_signature_fail_closed.py"`), `scripts/test_pixi_tasks.py`, `docs/contracts/test-matrix.md` (document R3 whitelist process and R2 evidence contract)
- Evidence: `docs/plans/mvp-roadmap/evidence/phase5/redlines/{r1.json,r2.json,r3.json,task-5.2.log}`

**Interfaces:**
- Consumes: fixed fixture `compiler/tests/fixtures/counter` compiled via `pnpm --dir compiler exec tsx src/cli.ts --dir <fixture> --out <tmp> --target web --mode dev --app-id dev.omnilet.counter --package-version 0.1.0`; existing `compiler/tests/golden/` remains rule-table input/output fixtures and is not the R3 output baseline; Phase 4 `scripts/engine_consistency.py` for R1; existing signature tests in `crates/omnilet-container/src/verify.rs:338-387`; `pixi` task aliases.
- Produces:
  - R3 baseline: checked-in output bytes under `compiler/tests/golden-output/counter-web-dev/` generated only by the pinned compile command and approved by the user. `scripts/check_goldens.py` compiles the fixture to a temporary directory, compares the full output file set (missing, extra, changed) against the baseline bytes, and computes diff entries `{path, sha256}` relative to the baseline directory. It passes only when every diff matches a whitelist entry with exact relative path + sha256 + non-empty reason/approvedBy/approvedAt; fails on unwhitelisted diff, missing/extra file, stale/duplicate entry, malformed whitelist or missing baseline; prints named failures and exits non-zero; writes structured `r3.json`.
  - Whitelist approval rule: edits require explicit user approval (recorded in the change/commit evidence); no environment-variable bypass or automatic update path.
  - R2 check: `scripts/check_signature_fail_closed.py` (`pixi run check-signature`) lists and verifies required cases in `crates/omnilet-container/src/verify.rs` (`a_well_signed_package_verifies` positive; `a_tampered_file_is_refused`, `a_tampered_manifest_is_refused`, `the_wrong_key_is_refused`, `a_missing_signature_is_refused`, `an_unknown_key_id_is_refused_not_downgraded_to_the_dev_key` negative) via `cargo test -p omnilet-container verify::tests -- --list`, then runs `cargo test -p omnilet-container verify::tests`; missing/zero cases or non-zero exit cannot pass. Writes `r2.json` `{schema_version, status, command, required_cases, observed_cases, exit_code, reason?}`. Reuses existing tests; no duplicate signature logic.
  - R1/R2/R3 check commands and expected exit behavior consumed by Task 5.3's release gate: R1 engine consistency (`pixi run engine-consistency`; D49 host Linux JSC C-API backend makes R1/F2/F3 green when all three engines match and planted-bad fails non-zero; iOS glue remains blocked under D44), R2 `pixi run check-signature` (`r2.json`), R3 `pixi run check-goldens` (`r3.json`); each red or blocked returns non-zero with named reason; bidirectional evidence saved for R1/R2/R3 (planted bad fails, good passes). Task 5.3 owns `release_gate.py`, the `release-gate` alias and composition.
  - Phase 5 cannot archive while checklist entries remain blocked/open (currently A1/B1/B2/B4); D49 resolved host R1/F2/F3 engine semantics with Linux JSC, D50 closed A2 with automated matrix + documented unavailable hosts, while iOS platform evidence still requires a real macOS resource and Task 4.6.

**Steps:**
- [x] **Step 1 (RED)**: Add tests: R3 baseline fixture compile determinism and temporary diff fixtures (unwhitelisted diff exits non-zero; exact whitelisted diff passes; wrong hash/path/empty reason fails; missing/extra output fails; env bypass attempt fails; planted-bad red and good green recorded for R3); R2 required-case checks (missing/renamed/zero-hit case fails, positive and negative cases green); R1 blocked exit 3 and reason recording. Release-gate composition and missing/blocked check tests belong to Task 5.3.
- [x] **Step 2 (GREEN)**: Implement the checked-in output baseline, `check_goldens.py`, whitelist schema/test, documented approval process, `check_signature_fail_closed.py`, and provide R1/R2/R3 check commands and expected exit behavior for Task 5.3's release-gate composition; no existing compiler golden or output baseline is updated without a whitelist entry and approval record.
- [x] **Step 3**: Run `pixi run check-goldens`, `pixi run check-signature`, and R1/R2/R3 bidirectional evidence; record `r1.json`/`r2.json`/`r3.json` and `task-5.2.log`; D49 later upgraded host R1 to green with Linux JSC while preserving blocked semantics for missing engines.

## Task 5.3: `accept-mvp` evidence manifest and output tests

**Files:**
- Create: `docs/acceptance/mvp-evidence.json`, `scripts/accept_mvp.py`, `scripts/test_accept_mvp.py`, `scripts/release_gate.py`, `scripts/test_release_gate.py`
- Create: `scripts/check_checklist_sync.py` (or fold into test) validating that manifest ids equal the 21 checklist ids without parsing prose.
- Modify: `pixi.toml` (add `accept-mvp = "python3 scripts/accept_mvp.py"`, `release-gate = "python3 scripts/release_gate.py"`), `scripts/test_pixi_tasks.py`, `docs/acceptance/mvp-checklist.md` (add pointer to evidence manifest; keep human checklist face).
- Evidence: `docs/plans/mvp-roadmap/evidence/phase5/accept-mvp/{blocked.json,all-pass.json,task-5.3.log}`

**Interfaces:**
- Consumes: Task 5.2 R1/R2/R3 check commands and evidence; existing task aliases `test-unit`, `test-int`, `test-ui-web`, `test-e2e-container`, `test-e2e-console`, `test-e2e-mobile` (blocked contract), `engine-consistency`, `check-signature`, `check-goldens`.
- Produces:
  - `docs/acceptance/mvp-evidence.json`: `{schemaVersion:1, entries:{A1:{status, evidence:[...], note?}, ... G2:{...}}}` with exactly the 21 stable ids (A1, A2, A3, A4, B0-B4, C1-C3, D1, D2, E1, E2, F1-F3, G1, G2); `status` in `pass|unverified|blocked`; every `pass` requires at least one evidence path that exists and resolves inside the root; `unverified`/`blocked` require a non-empty note/reason.
  - `scripts/accept_mvp.py [--manifest <path>] [--root <dir>]`: default root is the repo root; validates manifest schema/coverage/status/evidence paths inside root, prints one row per 21 ids with status and evidence pointers, and exits 0 printing `pass` only when all 21 are `pass`; otherwise exits non-zero, lists open/blocked entries with reasons, and never prints `pass`. Tests pass `--root` with a temporary directory for all fixtures.
  - Sync guard: extract only leading `- [ ] <ID> ` / `- [x] <ID> ` id tokens from `docs/acceptance/mvp-checklist.md` under root (never parse prose), require exactly 21 unique ids, and require bijective equality with manifest keys; adding/removing an entry requires new decision + manifest update.
  - `scripts/release_gate.py [--root <dir>]`: fixed required suite list in order: `test-unit`, `test-int`, `test-ui-web`, `test-e2e-container`, `test-e2e-console`, `test-e2e-mobile --platform android`, `test-e2e-mobile --platform ios`, `engine-consistency`, `check-signature`, `check-goldens`, `accept-mvp`. Each member returns a result envelope `{name, command, exit_code, status: "pass"|"fail"|"blocked", reason}`; all pass plus `accept-mvp` pass exits 0; any fail exits 1; any blocked or missing suite/command exits 3 and never exits 0; reports every member result as JSON. Platform suites record blocked reasons on this host (`APPLE_PROVIDER_UNAVAILABLE` for iOS; R1 `JSC_REQUIRES_MACOS`), and missing suite names are never treated as pass.
  - Checklist wording is never parsed; checklist sync uses only stable id anchors.

**Steps:**
- [x] **Step 1 (RED)**: Add output tests: one `blocked`/`unverified` entry (or missing evidence path/wrong status/unknown id/duplicate/missing id) exits non-zero and never prints `pass`; all-21-pass fixture exits 0 and prints `pass` using `--root` temporary directory; checklist/manifest id mismatch (missing/duplicate/extra id or malformed leading token) fails; release-gate fixed-list membership, missing suite, failed suite, blocked suite, and all-pass fixture tests (exit 0/1/3 semantics).
- [x] **Step 2 (GREEN)**: Create initial evidence manifest with current honest statuses (existing evidence `pass`; gaps `unverified`/`blocked` with reasons), implement `accept_mvp.py`, `release_gate.py` (composing Task 5.2's R1/R2/R3 checks and the fixed automated acceptance surface), sync/check tests, aliases and existence tests; document manifest format in `docs/acceptance/mvp-checklist.md` or `docs/modules/` as appropriate.
- [x] **Step 3**: Run `pixi run accept-mvp` (expected non-zero while any entry open/blocked), fixture output tests (`pixi run pnpm -r test` / `pixi run cargo test --workspace` as applicable), `pixi run release-gate` (expected blocked/non-zero until full evidence), record `task-5.3.log`.

## Task 5.4: Security review, known-risk register, manual gates runbook, and closeout

**Files:**
- Create: `docs/governance/known-risk-register.md`, `docs/contracts/manual-acceptance.md`, `scripts/test_known_risks.py`
- Modify: `docs/acceptance/mvp-checklist.md` (tick only evidence-backed entries), `docs/modules/README.md` if a module doc changes, `docs/plans/README.md`, `.agents/memorys/status.md`, `.agents/memorys/decisions.md` only for new rulings; evidence `docs/plans/mvp-roadmap/evidence/phase5/security/`, `docs/plans/mvp-roadmap/evidence/phase5/manual/`, `task-5.4.log`.

**Interfaces:**
- Consumes: `security-hardening` checklist; Task 5.1-5.3 outputs; Phase 4 R1/Worker/permission evidence; D41 resource policies; existing manual gates A1/A2/T4.
- Produces:
  - Known-risk register with sections for release blockers, accepted risks with mitigation/trigger, yanked transitive lock entries, deferred D38/D39/D41 items, and explicit unverified platform/device rows. Each yanked entry requires concrete fields: `crate`, `version`, warning source (`pixi run gate-cargo-deny` output), `dependency_chain`, `reason_retained`, `impact_mitigation`, `upgrade_trigger`, `recheck_command`; the initial entry records `owned_ttf_parser 0.25.1` via `ab_glyph 0.2.32` per PIT-23 and `Cargo.lock:1790-1793`, kept because 0.25.3 breaks `ab_glyph` compilation; upgrade trigger is a compatible `ab_glyph` upgrade, recheck is workspace tests plus `pixi run gate-cargo-deny`.
  - Manual acceptance runbook: A1 renderer-level performance benchmark (D51 replacement for the retired WeChat DevTools sign-off), A2 Chrome/Firefox/Safari/Edge + Windows/macOS/Linux desktop/install smoke steps, T4 real-device sampling template; each gate has an execute/evidence record format and stays `unverified`/`blocked` until actually run.
  - Security checks: no hardcoded secrets/tokens/keys in tracked source/evidence; existing security-hardening rule scan; dev-1 keys marked TEST-ONLY; no release-profile claim.
  - Closeout checklist sync: only entries with fresh evidence become `pass`; blocked entries stay out of pass; plan archived by `git mv` only after delivery record (with blocked items explicitly listed), evidence moved under `docs/plans/mvp-roadmap/evidence/phase5/`, roadmap/status updated.

**Steps:**
- [x] **Step 1 (RED)**: Add tests: known-risk register required fields/sections, including required concrete yanked fields and presence of the `owned_ttf_parser 0.25.1` entry; manual acceptance entries missing execute/evidence fields fail; blocked/unverified checklist entry is never marked pass by closeout checks; secret-pattern scan bites a planted fake token in a temp fixture but finds none in repo evidence.
- [x] **Step 2 (GREEN)**: Run security-hardening review, write known-risk register (including the concrete `owned_ttf_parser 0.25.1` entry) and manual acceptance runbook, update checklist/status based only on evidence, fix any concrete findings within scope or register them as explicit risks.
- [x] **Step 3**: Run `pixi run ci-all`, `pixi run test-unit`, `pixi run test-int`, `pixi run test-ui-web`, `pixi run test-e2e-container`, `pixi run release-gate` and `pixi run accept-mvp`; record actual outputs and blocked/unverified list in `task-5.4.log`; archive plan only when delivery record is complete and all 21 checklist entries pass with evidence; keep active with the blocked list while any open/blocked entry remains.

## Phase 5 Acceptance

```bash
pixi run ci-all
pixi run release-gate
pixi run accept-mvp
```

Exit criteria: D42 cards P5-1/P5-2/P5-3 each mapped to passing tests/evidence; `accept-mvp` output tests prove blocked non-zero and all-pass zero; R1/R2/R3 bidirectional red/green evidence wired into `release-gate`; R3 whitelist and approval process documented/tested; performance output includes required environment metadata with G1 lite numbers recorded and blocked G2/platform rows explicit; security review/known-risk register complete; manual gates recorded honestly (A1/T4 still unverified; A2 closed for MVP by D50 ruling on automated matrix + documented unavailable hosts); all 21 checklist entries pass with evidence before release exit (any open/blocked entry blocks release exit, not satisfies it); docs/roadmap/status synchronized. On this Linux host `release-gate` and `accept-mvp` are expected to remain non-zero with named blocked reasons (iOS platform entries and remaining open checklist evidence) until those resources exist; exit 3 blocked is never treated as pass.

## Adjudication record (2026-12-18, user-adjudicated one by one)

B0 expert-panel review (5-role sequential) produced 8 findings; each was walked one at a time with web-searched decision lenses and ruled by the user (all A):

| # | Finding | Ruling | Key note |
|---|---|---|---|
| 1 | R3 golden baseline contract undefined / mismatched existing rule-table goldens | **A** | New checked-in output baseline under `compiler/tests/golden-output/counter-web-dev/` from the fixed fixture compile; whitelist keyed by relative path + sha256 |
| 2 | G1 lite measurement target and protocol undefined | **A** | Minimal C ABI lite probe (`omnilet-perf-probe`) over rquickjs, release profile, pinned signed counter fixture, warmup 2 / runs 10 median cold start, wait4 peak RSS, logic first-frame, size delta vs minimal stub |
| 3 | R1 blocked on Linux not reflected in Phase 5 expectations | **A** | Record blocked `r1.json` (`JSC_REQUIRES_MACOS`); release-gate/accept-mvp stay non-zero until real macOS/Task 4.6 green (D49 later made host R1/F2/F3 green via Linux JSC engine semantics; iOS platform remains blocked) |
| 4 | accept-mvp 21-id sync source and temp fixture root undefined | **A** | Checklist leading `- [ ] <ID>` / `- [x] <ID>` tokens are the single sync source; add `--root` for isolated temporary fixtures |
| 5 | release-gate suite membership and blocked/fail semantics ambiguous | **A** | Fixed required suite list; result envelope `{name, command, exit_code, status, reason}`; exit 0 all pass, 1 any fail, 3 any blocked; missing suite never pass |
| 6 | Plan header authority/current state stale (roadmap rev 10) | **A** | Header/authority refreshed to roadmap rev 14 with D44/D45 and a 2026-12-18 baseline; no new doc-freshness gate |
| 7 | R2 check command and r2.json evidence contract vague | **A** | `check-signature` script verifies required verify cases exist and runs them, writing structured `r2.json` |
| 8 | Known-risk yanked transitive warning too generic | **A** | Concrete required fields and initial `owned_ttf_parser 0.25.1` entry tied to PIT-23 and `Cargo.lock`; test-enforced |

Open items: none. Phase 5 execution gate was **OPENED** by the user on 2026-12-18 (explicit start instruction after D46).

## Self-review (writing-plans)

- [x] Every D42 card maps to a task: P5-1 -> Task 5.1, P5-2 -> Task 5.2, P5-3 -> Task 5.3; roadmap Phase 5 tasks mapped (perf harness/G1/G2 -> 5.1; F3/R3 -> 5.2; accept-mvp/release-gate -> 5.3; A1/A2/security/closeout -> 5.4).
- [x] Every task has a fail-first test step; verification commands are existing tasks or new aliases created by the owning task with an existence test (`measure-perf` by 5.1, `check-goldens`/`check-signature` by 5.2, `accept-mvp`/`release-gate` by 5.3).
- [x] Produces names are consumed by later tasks (baseline file -> harness; engine consistency/R2/R3 -> release gate; manifest -> accept-mvp; evidence -> closeout sync).
- [x] No placeholder steps; Global Constraints carry D42/D44/D45/D46/D24/D41/D11/C2/C4 exact values; Review Focus lines pinned to owning tests.
