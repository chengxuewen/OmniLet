# Phase 5 — Performance, red-lines, and MVP acceptance Implementation Plan

> Status: ⏳ planned | opened 2026-12-17 | execution gate: **NOT opened** — nothing below runs until the user says go.
> Goal: turn Phase 4 features into measurable, release-gated MVP acceptance with honest blocked/unverified handling.
> Attachments: none — PLAN.md only. Program authority: `docs/plans/mvp-roadmap/PLAN.md` (rev 10, D42).
> Rulings: D42 cards P5-1/P5-2/P5-3 (2026-12-17, all A); prior anchors D36, D37, D38, D39, D40, D41, D24, D33/C4.

## Global Constraints

- All commands go through `pixi run` (D11); new aliases are created by their owning task with an existence test.
- Tracked docs are English-only (D33/C4); no circled-number glyphs (C2).
- Every task follows RED -> GREEN; a test that passes before the change is not a test of the change.
- Evidence lives under `docs/plans/mvp-roadmap/evidence/phase5/` (tracked, never gitignored, PIT-17).
- G1 lite thresholds stay exactly `<50ms` cold start, `<15MB` memory, `<5MB` size delta; record actual numbers and gaps, never move thresholds.
- Performance baseline (D42 card P5-1): fixed Linux x86_64 host as the G1 lite baseline; outputs include OS/arch/CPU/RAM/Rust version/build profile/commit metadata; missing-platform/standard rows stay blocked or unverified; T3-sim/emulator numbers are non-release reference only and never fill G1/G2 pass columns; G2 standard backfill only with measured numbers through the document/decision path.
- R3 whitelist (D42 card P5-2): checked-in JSON whitelist keyed by path + sha256 + reason + approver/date; user approval required for edits; release gate compares compiled artifacts against golden baselines and fails on any unwhitelisted diff; bidirectional red/green tests required.
- accept-mvp (D42 card P5-3, D24): checked-in machine-readable evidence manifest keyed by stable checklist ids A1..G2; validate full 21-id coverage, status enum `pass|unverified|blocked`, and evidence paths; never parse checklist markdown wording; exit 0 and print pass only when all 21 are pass with evidence.
- F3 red-lines: R1 engine consistency (Phase 4 engine matrix), R2 signature fail-closed, R3 golden whitelist wired into one release gate; any red = no release; blocked/missing suite returns blocked JSON and non-zero exit, never a green result.
- T3-sim never ticks T4 real-device boxes; A1 WeChat DevTools, A2 non-Chromium browsers/desktop install smoke and T4 real-device sampling remain human-run gates; missing resources (per D41) stay blocked/unverified, never fabricated.
- Files stay under 800 lines; no `unwrap()` outside Rust tests; strict TypeScript; clippy `-D warnings`; no secrets in fixtures/logs/evidence; no secrets in security review artifacts.

## Review Focus

1. **accept-mvp fabricating a pass** - missing/blocked/unknown entry or missing evidence file must exit non-zero and never print pass; pinned to Task 5.3 output tests and manifest validation tests.
2. **release-gate swallowing a missing or blocked platform suite** - R1/R2/R3 red, missing suite, or blocked contract must return non-zero and name the blocker; pinned to Task 5.2/Task 5.3 gate tests.
3. **R3 gate unable to bite or whitelist bypass** - unwhitelisted compiler diff must fail, exact whitelisted diff must pass, stale/forged hash must fail; pinned to Task 5.2 golden-whitelist tests.
4. **Performance numbers without fixed env metadata or with T3-sim masquerading as release data** - outputs without full metadata fail validation; T3-sim rows are labeled reference-only; thresholds are never rewritten by the harness; pinned to Task 5.1 tests.
5. **Manual gates or platform gaps silently converted to pass** - missing WeChat DevTools/real devices/Windows/macOS resources keep the affected checklist entries unverified/blocked with runbook evidence; pinned to Task 5.4 checklist/evidence tests.
6. **Secrets or known risks hidden in the security review** - known-risk register records the yanked transitive warning and residual risks, no secrets/tokens in review/evidence; pinned to Task 5.4 security checks.

---

## Task 5.1: Performance measurement harness (G1 baseline and blocked-aware G2)

**Files:**
- Create: `scripts/perf_harness.py`, `scripts/test_perf_harness.py`, `scripts/perf_baselines.json`, `docs/modules/performance.md`
- Modify: `pixi.toml` (add `measure-perf = "python3 scripts/perf_harness.py"`), `scripts/test_pixi_tasks.py`, `docs/modules/README.md`
- Evidence: `docs/plans/mvp-roadmap/evidence/phase5/perf/{g1-lite.json,task-5.1.log}`

**Interfaces:**
- Consumes: existing Rust container/compiler build outputs; Phase 4 optional lite/standard engine artifacts when available; existing `pixi` task surface.
- Produces:
  - `scripts/perf_baselines.json`: `{schemaVersion:1, thresholds:{g1:{coldStartMsMax:50,memoryMbMax:15,sizeDeltaMbMax:5}}}`; harness reads thresholds read-only and never writes them.
  - `scripts/perf_harness.py --profile lite --out <json>`: measures cold start, peak memory, package size delta and first-frame time on the current fixed Linux x86_64 host; output JSON includes `schemaVersion`, `profile`, `referenceOnly:false`, `environment:{os,arch,cpuModel,cpuCount,memoryBytes,rustVersion,buildProfile,commit}`, `metrics:{coldStartMs,memoryPeakMb,sizeDeltaBytes,firstFrameMs}`, `thresholds`, `status:"pass"|"fail"|"blocked"`, `gaps:[...]`; missing environment metadata or platform resources yields `status:"blocked"` and non-zero where required.
  - `scripts/perf_harness.py --profile standard --out <json>`: runs only where the standard target/environment is available; otherwise returns `{status:"blocked", reason:"PLATFORM_RESOURCE_UNAVAILABLE"}` non-zero and never copies lite numbers into the standard column. A `--reference-sim` mode labels any emulator/T3-sim numbers `referenceOnly:true` and excludes them from pass verdicts.
  - G2 documentation output: a helper/JSON field mapping measured standard rows to `docs/tech-whitepaper.md` §9 for the later decision/document backfill; missing rows explicitly `blocked`/`unverified`.

**Steps:**
- [ ] **Step 1 (RED)**: Add harness tests: missing env field fails validation; missing platform/resource returns blocked non-zero; `referenceOnly:true` cannot produce pass; thresholds file is not modified by runs; output schema contains all required metrics/metadata.
- [ ] **Step 2 (GREEN)**: Implement measurement harness and baseline file; add `measure-perf` alias and existence test; document measurement commands and T3-sim labeling in `docs/modules/performance.md`.
- [ ] **Step 3**: Run `pixi run measure-perf -- --profile lite --out docs/plans/mvp-roadmap/evidence/phase5/perf/g1-lite.json` on the fixed host, record actual numbers and gaps (do not move thresholds), run `pixi run ci-all`, and write `task-5.1.log`.

## Task 5.2: R3 golden whitelist and F3 red-lines release gate

**Files:**
- Create: `compiler/tests/golden-whitelist.json` (checked-in schema `{schemaVersion:1, entries:[{path, sha256, reason, approvedBy, approvedAt}]}`), `scripts/check_goldens.py`, `scripts/test_check_goldens.py`, `compiler/src/golden-whitelist.test.ts`
- Modify: `pixi.toml` (add `check-goldens = "python3 scripts/check_goldens.py"`), `scripts/test_pixi_tasks.py`, `docs/contracts/test-matrix.md` (document R3 whitelist process)
- Evidence: `docs/plans/mvp-roadmap/evidence/phase5/redlines/{r1.json,r2.json,r3.json,task-5.2.log}`

**Interfaces:**
- Consumes: compiler golden tests/artifacts under `compiler/tests/golden/`; Phase 4 `scripts/engine_consistency.py` for R1; existing signature tamper tests/R2; `pixi` task aliases.
- Produces:
  - `scripts/check_goldens.py`: compiles/open fixture artifacts to a temporary directory, compares against golden baseline bytes, computes diff entries `{path, sha256}`; passes only when every diff matches a whitelist entry with exact path + sha256 + non-empty reason/approvedBy/approvedAt; fails on unwhitelisted diff, stale/duplicate entry, malformed whitelist or missing golden; prints named failures and exits non-zero.
  - Whitelist approval rule: edits require explicit user approval (recorded in the change/commit evidence); no environment-variable bypass or automatic update path.
  - R1/R2/R3 check commands and expected exit behavior consumed by Task 5.3's release gate: R1 engine consistency (`pixi run engine-consistency`), R2 signature fail-closed tests (`pixi run cargo test -p omnilet-container`/signature proof), R3 `pixi run check-goldens`; each red or blocked returns non-zero with named reason; bidirectional evidence saved for R1/R2/R3 (planted bad fails, good passes). Task 5.3 owns `release_gate.py`, the `release-gate` alias and composition.

**Steps:**
- [ ] **Step 1 (RED)**: Add tests with temporary compiler diff fixtures: unwhitelisted diff exits non-zero; exact whitelisted diff passes; wrong hash/path/empty reason fails; env bypass attempt fails; planted-bad red and good green recorded for R3. Release-gate composition and missing/blocked check tests belong to Task 5.3.
- [ ] **Step 2 (GREEN)**: Implement `check_goldens.py`, whitelist schema/test, documented approval process, and provide R1/R2/R3 check commands and expected exit behavior for Task 5.3's release-gate composition; no existing compiler golden is updated without a whitelist entry and approval record.
- [ ] **Step 3**: Run `pixi run check-goldens` and R1/R2/R3 bidirectional evidence, record `r1.json`/`r2.json`/`r3.json` and `task-5.2.log`.

## Task 5.3: `accept-mvp` evidence manifest and output tests

**Files:**
- Create: `docs/acceptance/mvp-evidence.json`, `scripts/accept_mvp.py`, `scripts/test_accept_mvp.py`, `scripts/release_gate.py`, `scripts/test_release_gate.py`
- Create: `scripts/check_checklist_sync.py` (or fold into test) validating that manifest ids A1..G2 match the 21 checklist ids without parsing prose.
- Modify: `pixi.toml` (add `accept-mvp = "python3 scripts/accept_mvp.py"`, `release-gate = "python3 scripts/release_gate.py"`), `scripts/test_pixi_tasks.py`, `docs/acceptance/mvp-checklist.md` (add pointer to evidence manifest; keep human checklist face).
- Evidence: `docs/plans/mvp-roadmap/evidence/phase5/accept-mvp/{blocked.json,all-pass.json,task-5.3.log}`

**Interfaces:**
- Consumes: Task 5.2 R1/R2/R3 check commands and evidence; existing task aliases `test-unit`, `test-int`, `test-ui-web`, `test-e2e-container`, `test-e2e-console`, `test-e2e-mobile` (blocked contract), `engine-consistency`.
- Produces:
  - `docs/acceptance/mvp-evidence.json`: `{schemaVersion:1, entries:{A1:{status, evidence:[...], note?}, ... G2:{...}}}` with exactly the 21 stable ids `A1..G2`; `status` in `pass|unverified|blocked`; every `pass` requires at least one evidence path that exists and resolves inside the repo; `unverified`/`blocked` require a non-empty note/reason.
  - `scripts/accept_mvp.py [--manifest <path>]`: validates manifest schema/coverage/status/evidence paths, prints one row per 21 ids with status and evidence pointers, and exits 0 printing `pass` only when all 21 are `pass`; otherwise exits non-zero, lists open/blocked entries with reasons, and never prints `pass`.
  - `scripts/release_gate.py`: runs required automated acceptance surface (`test-unit`, `test-int`, `test-ui-web`, `test-e2e-container`, console/mobile suites when applicable, R1/R2/R3 checks) and `accept-mvp`; any red/blocked suite returns non-zero with blocked contract and never exits 0; reports each member command/result JSON.
  - Sync guard: manifest ids must equal the 21 checklist ids; adding/removing an entry requires new decision + manifest update; checklist wording is never parsed.

**Steps:**
- [ ] **Step 1 (RED)**: Add output tests: one `blocked`/`unverified` entry (or missing evidence path/wrong status/unknown id/duplicate/missing id) exits non-zero and never prints `pass`; all-21-pass fixture exits 0 and prints `pass`; checklist/manifest id mismatch fails; release-gate missing/blocked suite returns non-zero and does not claim pass.
- [ ] **Step 2 (GREEN)**: Create initial evidence manifest with current honest statuses (existing evidence `pass`; gaps `unverified`/`blocked` with reasons), implement `accept_mvp.py`, `release_gate.py` (composing Task 5.2's R1/R2/R3 checks and the automated acceptance surface), sync/check tests, aliases and existence tests; document manifest format in `docs/acceptance/mvp-checklist.md` or `docs/modules/` as appropriate.
- [ ] **Step 3**: Run `pixi run accept-mvp` (expected non-zero while any entry open/blocked), fixture output tests (`pixi run pnpm -r test` / `pixi run cargo test --workspace` as applicable), `pixi run release-gate` (expected blocked/non-zero until full evidence), record `task-5.3.log`.

## Task 5.4: Security review, known-risk register, manual gates runbook, and closeout

**Files:**
- Create: `docs/governance/known-risk-register.md`, `docs/contracts/manual-acceptance.md`, `scripts/test_known_risks.py`
- Modify: `docs/acceptance/mvp-checklist.md` (tick only evidence-backed entries), `docs/modules/README.md` if a module doc changes, `docs/plans/README.md`, `.agents/memorys/status.md`, `.agents/memorys/decisions.md` only for new rulings; evidence `docs/plans/mvp-roadmap/evidence/phase5/security/`, `docs/plans/mvp-roadmap/evidence/phase5/manual/`, `task-5.4.log`.

**Interfaces:**
- Consumes: `security-hardening` checklist; Task 5.1-5.3 outputs; Phase 4 R1/Worker/permission evidence; D41 resource policies; existing manual gates A1/A2/T4.
- Produces:
  - Known-risk register with sections for release blockers, accepted risks with mitigation/trigger, yanked transitive lock warning, deferred D38/D39/D41 items, and explicit unverified platform/device rows.
  - Manual acceptance runbook: A1 WeChat DevTools sign-off steps, A2 Chrome/Firefox/Safari/Edge + Windows/macOS/Linux desktop/install smoke steps, T4 real-device sampling template; each gate has a human execute/evidence record format and stays `unverified`/`blocked` until actually run.
  - Security checks: no hardcoded secrets/tokens/keys in tracked source/evidence; existing security-hardening rule scan; dev-1 keys marked TEST-ONLY; no release-profile claim.
  - Closeout checklist sync: only entries with fresh evidence become `pass`; blocked entries stay out of pass; plan archived by `git mv` only after delivery record (with blocked items explicitly listed), evidence moved under `docs/plans/mvp-roadmap/evidence/phase5/`, roadmap/status updated.

**Steps:**
- [ ] **Step 1 (RED)**: Add tests: known-risk register required fields/sections; manual acceptance entries missing execute/evidence fields fail; blocked/unverified checklist entry is never marked pass by closeout checks; secret-pattern scan bites a planted fake token in a temp fixture but finds none in repo evidence.
- [ ] **Step 2 (GREEN)**: Run security-hardening review, write known-risk register and manual acceptance runbook, update checklist/status based only on evidence, fix any concrete findings within scope or register them as explicit risks.
- [ ] **Step 3**: Run `pixi run ci-all`, `pixi run test-unit`, `pixi run test-int`, `pixi run test-ui-web` (as available), `pixi run test-e2e-container`, `pixi run release-gate` and `pixi run accept-mvp`; record actual outputs and blocked/unverified list in `task-5.4.log`; archive plan only when delivery record is complete and all 21 checklist entries pass with evidence; keep active with the blocked list while any open/blocked entry remains.

## Phase 5 Acceptance

```bash
pixi run ci-all
pixi run release-gate
pixi run accept-mvp
```

Exit criteria: D42 cards P5-1/P5-2/P5-3 each mapped to passing tests/evidence; `accept-mvp` output tests prove blocked non-zero and all-pass zero; R1/R2/R3 bidirectional red/green evidence wired into `release-gate`; R3 whitelist and approval process documented/tested; performance output includes required environment metadata with G1 lite numbers recorded and blocked G2/platform rows explicit; security review/known-risk register complete; manual gates (A1/A2/T4/desktop) recorded honestly as blocked/unverified until executed; all 21 checklist entries pass with evidence before release exit (any open/blocked entry blocks release exit, not satisfies it); docs/roadmap/status synchronized.

## Self-review (writing-plans)

- [x] Every D42 card maps to a task: P5-1 -> Task 5.1, P5-2 -> Task 5.2, P5-3 -> Task 5.3; roadmap Phase 5 tasks mapped (perf harness/G1/G2 -> 5.1; F3/R3 -> 5.2; accept-mvp/release-gate -> 5.3; A1/A2/security/closeout -> 5.4).
- [x] Every task has a fail-first test step; verification commands are existing tasks or new aliases created by the owning task with an existence test (`measure-perf` by 5.1, `check-goldens` by 5.2, `accept-mvp`/`release-gate` by 5.3).
- [x] Produces names are consumed by later tasks (baseline file -> harness; engine consistency/R2 -> release gate; manifest -> accept-mvp; evidence -> closeout sync).
- [x] No placeholder steps; Global Constraints carry D42/D24/D41/D11/C2/C4 exact values; Review Focus lines pinned to owning tests.
