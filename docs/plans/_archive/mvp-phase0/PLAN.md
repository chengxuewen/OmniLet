# Phase 0 — Closeout and baseline Implementation Plan

> Status: ✅ delivered 2026-12-17 | opened 2026-12-17 | execution gate opened by user (user "A, explicit go", 2026-12-17)
> Goal: make the recorded state match measured reality, add the first local acceptance task aliases, establish a reproducible clean-environment Linux gate, and add the Track T TL-0 testlab `doctor` scaffold.
> Attachments: none — PLAN.md only. Program authority: `docs/plans/mvp-roadmap/PLAN.md` (D36, rev 3).
> Rulings: D36 (cards 1-4 A/C/A/C and provider-based two-tier test lab B).

## Global Constraints

- All commands go through `pixi run` (D11 single environment source).
- Tracked docs are English-only (D33/C4); no circled-number glyphs (C2).
- Every task follows TDD (RED -> GREEN -> refactor) and ends with its layer tests green.
- A new gate or script must prove it can bite: one planted-red sample and one green sample recorded as evidence.
- Evidence belongs under tracked `docs/plans/<slug>/evidence/` (never gitignored, PIT-17); ephemeral caches stay gitignored.
- Platform claims carry a tier label: T1 unit, T2 integration, T3 E2E, T3-sim (VM/emulator simulation), T4 real-device/manual. T3-sim never ticks a T4 box.
- Blocked contract: any blocked/skipped/unverified provider, machine, or platform reports `status: "blocked"` in JSON and exits non-zero (or a dedicated non-pass sentinel); a green exit with blocked text is forbidden.
- Command availability: existing commands are real today; new `pixi` aliases are created by their owning task with an existence test, never as inactive placeholders.
- Memory write-back follows C9; no ledger is appended without checking headroom (PIT-21).

## Review Focus

Five failure modes this phase can miss; each has a test pinned to the owning task:

1. **Over-ticking MVP checklist entries** - A2/C1/F1 must stay open with a reason; only A3/A4 evidence-backed entries may tick. Pinned to Task 0.2 review table + checklist text review in evidence.
2. **Pixi alias exists only in prose** - every new alias must exist in `pixi.toml` and be listed by `pixi task list`. Pinned to Task 0.4 `test_pixi_tasks.py` existence test.
3. **Clean-environment gate is a one-off host command** - the recipe and `test-linux-clean` alias must be committed and runnable from a sanitized environment; evidence must be logged in a tracked path. Pinned to Task 0.5 script + planted-red evidence-path test.
4. **Testlab `doctor` falsely reports ready** - with no qemu/adb/emulator, doctor must return valid JSON with non-empty blockers and never `ready`/`pass`. Pinned to Task 0.6 doctor unit test.
5. **New tier vocabulary has no single source** - T3-sim must be defined in `docs/contracts/test-matrix.md` and referenced consistently. Pinned to Task 0.7 contract edit + grep evidence.

---

### Task 0.1: Close out slice plans and plan index

**Files:**
- Move: `docs/plans/_archive/slice2-web-container/` -> `docs/plans/_archive/slice2-web-container/` via `git mv`
- Modify: `docs/plans/_archive/slice2-web-container/PLAN.md` (add delivered header note before move)
- Modify: `docs/plans/compile-slice1/PLAN.md` (add active header note)
- Modify: `docs/plans/README.md` (rows: slice2 archived delivered; compile-slice1 active; add mvp-phase0 and mvp-phase1 rows)
- Modify: `docs/plans/mvp-roadmap/PLAN.md` (mark Task 0.3 resolved: adjudication A, `f345606`)

- [x] **Step 1**: Record slice2 delivery decision from evidence: its acceptance red-lines in `design.md` §5 are covered by the 2026-12-14 green logs (`browser-tier-green.log`: 6 passed; `vitest-235-green.log`: 235 passed) and container `LOADED probe=OK`; residual browser-matrix/manual items stay open in `mvp-checklist` (Task 0.2). Move the directory with `git mv`.
- [x] **Step 2**: Add a header line to the moved slice2 `PLAN.md`: `> Status: delivered 2026-12-17 (archived; machine acceptance green 2026-12-14; residual T4/manual items tracked in mvp-checklist)` and add an active header line to `compile-slice1/PLAN.md`: `> Status: active (machine tiers green; A1 human-review tier open)`.
- [x] **Step 3**: Update `docs/plans/README.md` rows and sweep all repo references to the old slice2 path (grep; update status/plan/evidence references and keep links resolving).
- [x] **Step 4**: Update `mvp-roadmap/PLAN.md` Task 0.3 to resolved with adjudication A and commit `f345606`.
- [x] **Step 5**: Run `pixi run gate-prose`, `pixi run gate-citations`, `pixi run language-gate`; log output in `docs/plans/mvp-roadmap/evidence/phase0/task-0.1.log`.

**Acceptance:** slice2 directory under `_archive/`, index row ✅ delivered, compile-slice1 active, no stale old-path references, gates green.

---

### Task 0.2: Sync MVP checklist without over-ticking

**Files:**
- Modify: `docs/acceptance/mvp-checklist.md`
- Evidence: `docs/plans/mvp-roadmap/evidence/phase0/task-0.2.log`

- [x] **Step 1**: Update per entry from measured evidence:
  - **A2**: keep `[ ]`, add note: Chromium evidence only (Playwright 6/6, 2026-12-14); Chrome/Firefox/Safari/Edge matrix pending.
  - **A3**: mark `[x]`, add note/evidence: same compiled counter package loaded in CEF container with `LOADED painted served probe=OK` (Playwright container closed-loop leg green; `docs/plans/_archive/slice2-web-container/evidence/browser-tier-green.log`); windowed host evidence follows in Phase 1 B0.
  - **A4**: mark `[x]`, add note: table-driven compiler with `rules/wechat.ts` + `rules/web.ts`, schema/golden/gate tests green in compiler 235/235.
  - **C1**: keep `[ ]`, add note: signature half landed D30; diff-format half pending P2 directory-diff slice.
  - **F1**: keep `[ ]`, add note: local T1 commands exist (`cargo test --workspace`, `pnpm -r test`, wired as `test-unit` in Task 0.4), but `.github/workflows/ci.yml` has never run on a real runner; tick only after a real CI run or a ruling scoping local gates as CI.
  - Leave A1, B*, D*, E*, F2/F3, G* unchanged (open with existing notes or no note; do not fabricate passes).
- [x] **Step 2**: Verify diff only touches the listed lines; record the entry table and `git diff -- docs/acceptance/mvp-checklist.md` in the evidence log.
- [x] **Step 3**: Run `pixi run gate-prose` and `pixi run language-gate`.

**Acceptance:** A2/C1/F1 open with reasons; A3/A4 ticked with evidence; no other entry changed; gates green.

---

### Task 0.3: `untitled.gitgraph` disposition (already resolved)

- [x] Resolved 2026-12-17: adjudication A, deletion committed as `f345606`; working tree clean. No further action; record in Task 0.1 closeout evidence.

---

### Task 0.4: First local acceptance aliases in `pixi.toml`

**Files:**
- Modify: `pixi.toml`
- Create: `scripts/test_pixi_tasks.py`
- Evidence: `docs/plans/mvp-roadmap/evidence/phase0/task-0.4.log`

**Interfaces:**
- `pixi run test-unit` = `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings && pnpm -r test`
- `pixi run test-int` = `pnpm --dir compiler exec vitest run tests/gates.test.ts src/structure.test.ts src/same-source.test.ts src/behavior.test.ts` (non-empty initial existing integration subset; grows in later phases)
- `pixi run test-ui-web` = `pnpm --dir compiler exec playwright test`

- [x] **Step 1 (RED)**: Write `scripts/test_pixi_tasks.py` (unittest): parse `pixi.toml` tasks table and assert `test-unit`, `test-int`, `test-ui-web` are present with non-empty `cmd`; run it and see it fail because the tasks are missing.
- [x] **Step 2**: Add the three task entries to `pixi.toml`; keep existing `test` task unchanged; add no placeholder tasks for future names.
- [x] **Step 3 (GREEN)**: Re-run the test; run `pixi task list | grep -E '^test-(unit|int|ui-web)'` and record the output.
- [x] **Step 4**: Run `pixi run test-ui-web` and `pixi run test-int` to prove the new aliases work (record results); `test-unit` is covered in the final Phase 0 acceptance log.

**Acceptance:** test passes, all three aliases exist and are listed, their commands run green; no inactive stubs added.

---

### Task 0.5: Reproducible clean-environment Linux gate

**Files:**
- Create: `scripts/clean-linux.Containerfile` (committed recipe)
- Create: `scripts/test-linux-clean.sh` (script recipe: uses Containerfile with podman/docker when available; otherwise sanitized-host clean mode with temp HOME and sanitized PATH using the frozen lockfile/project env)
- Create: `scripts/evidence_paths.py` (helper accepting only `docs/plans/<slug>/evidence/<file>` paths, rejecting absolute/`..`/ignored/outside paths)
- Create: `scripts/test_evidence_paths.py` (unit tests incl. planted-red rejection)
- Modify: `pixi.toml` (add `test-linux-clean = { cmd = "bash scripts/test-linux-clean.sh" }`)
- Extend: `scripts/test_pixi_tasks.py` (assert `test-linux-clean` exists)
- Evidence: `docs/plans/mvp-roadmap/evidence/phase0/task-0.5.log`, `docs/plans/mvp-roadmap/evidence/phase0/clean-linux.log`

- [x] **Step 1 (RED)**: Write `scripts/test_evidence_paths.py` asserting the helper accepts `docs/plans/mvp-roadmap/evidence/phase0/clean.log` and rejects `target/clean.log`, `docs/plans/mvp-roadmap/PLAN.md`, `../outside.log`, and a path under `docs/plans/_archive/` (not an active evidence path); run and see it fail before the helper exists.
- [x] **Step 2**: Implement `scripts/evidence_paths.py` with a CLI usable by the clean script (`python3 scripts/evidence_paths.py <path>` exits 0 only for an allowed tracked evidence path; prints a named error otherwise).
- [x] **Step 3**: Write `scripts/clean-linux.Containerfile` and `scripts/test-linux-clean.sh`: script creates/validates the evidence path via the helper, runs `ci-all`, `test` (cargo + pnpm), and `pnpm --dir compiler exec playwright test`, tees output to the tracked evidence log; container path runs the same commands inside the built image when podman/docker exists, otherwise prints a clear "sanitized-host (container runtime absent)" mode and runs with a temporary HOME and clean PATH against the frozen repo env.
- [x] **Step 4**: Add the `test-linux-clean` pixi task and extend the task-existence test; run the planted-red sample (`python3 scripts/evidence_paths.py target/clean.log` must exit non-zero) and record it.
- [x] **Step 5**: Run `pixi run test-linux-clean`; record the mode used and any unverified container-build caveat in the evidence log. Run `pixi run gate-agent-tests` (ruff + unittest suite) and `pixi run ci-all`.

**Acceptance:** helper tests pass incl. planted-red; `pixi run test-linux-clean` exits 0 and writes tracked evidence; if no container runtime exists, the log states that the container-image build path is unverified and the sanitized-host path ran.

---

### Task 0.6: Track T TL-0 testlab `doctor` scaffold

**Files:**
- Create: `scripts/testlab/testlab.py` (stdlib-only CLI; future providers/scenarios directories may be empty placeholders only if documented, otherwise stay absent)
- Create: `scripts/test_testlab.py`
- Modify: `pixi.toml` (add `testlab = { cmd = "python3 scripts/testlab/testlab.py" }`)
- Evidence: `docs/plans/mvp-roadmap/evidence/phase0/task-0.6.log` (doctor JSON captured with current host blockers)

**Interfaces:**
- `python3 scripts/testlab/testlab.py doctor` -> prints one JSON object to stdout, exit 0 for diagnostic mode; `--require-ready` exits 1 when blockers exist.
- JSON fields: `schema_version`, `status` (`"ready"` only when no blockers, otherwise `"provisioning-required"`), `host` (`arch`, `cpus`, `memory_bytes`, `disk_free_bytes`), `checks` (`kvm`, `qemu`, `adb`, `emulator` with present/accessible/binary), `providers` (linux-host, linux-container, qemu-linux, android-emulator, qemu-windows, windows-runner, apple-local, apple-remote), `blockers` (non-empty string list when not ready).
- Injectable lookup/env for tests; missing qemu/adb/emulator must produce non-empty blockers and never `ready`/`pass`.

- [x] **Step 1 (RED)**: Write `scripts/test_testlab.py` with importlib loading and subprocess tests: (a) with a PATH containing no qemu/adb/emulator, doctor prints valid JSON with `status != "ready"`, `status != "pass"`, non-empty `blockers`, and blocked providers; (b) with fake tools present and kvm true, `status == "ready"` and empty blockers; (c) `--require-ready` returns non-zero with missing tools.
- [x] **Step 2**: Implement `scripts/testlab/testlab.py` doctor accordingly (no image downloads, no network); add the `testlab` pixi task.
- [x] **Step 3 (GREEN)**: Run the tests; run `pixi run testlab doctor` and record JSON in the evidence log; run `pixi run gate-agent-tests`.

**Acceptance:** tests pass; doctor JSON valid with current host blockers; no network/image download implemented; ruff/unittest clean.

---

### Task 0.7: T3-sim vocabulary in the test-matrix contract

**Files:**
- Modify: `docs/contracts/test-matrix.md`
- Modify: `docs/plans/mvp-roadmap/PLAN.md` (reference the defined term; no extra gates needed unless prose gate supports it)
- Evidence: `docs/plans/mvp-roadmap/evidence/phase0/task-0.7.log`

- [x] **Step 1**: Add a `### T3-sim simulation sub-tier` section between T3 and T4 defining: virtual-machine/emulator evidence produced by Track T providers; a sub-label under T3; proves simulation-level behavior only; never ticks a T4 real-device/manual box; blocked provider returns `status: "blocked"` non-zero.
- [x] **Step 2**: Record grep evidence (`grep -n 'T3-sim' docs/contracts/test-matrix.md docs/plans/mvp-roadmap/PLAN.md`) and state whether any automated prose check applies (gate-prose does not assert this phrase; evidence grep is recorded).
- [x] **Step 3**: Run `pixi run gate-prose`, `pixi run language-gate`. Mark this task done and close the phase only if all previous tasks are green.

**Acceptance:** T3-sim defined in the contract, roadmap wording consistent, gates green.

---

## Final Phase 0 acceptance

```bash
pixi run ci-all
pixi run test-unit
pixi run test-int
pixi run test-ui-web
pixi run test-linux-clean
pixi run testlab doctor
pixi run gate-agent-tests
```

Exit criteria: all commands pass (doctor diagnostic exits 0 with valid JSON blockers); evidence logs tracked under `docs/plans/mvp-roadmap/evidence/phase0/`; roadmap Phase 0 tasks marked done; Phase 0 plan archived or closed with any unverified items explicitly listed.

## Self-review record (2026-12-17)

| writing-plans check | Result | Confirmation |
|---|---|---|
| Every roadmap Phase 0 task maps to a step | Pass | Tasks 0.1-0.7 cover roadmap tasks 0.1-0.7; 0.3 already resolved and recorded. |
| Every task has a failing test or explicit verification | Pass | 0.4 task-existence RED test; 0.5 `test_evidence_paths.py` RED test; 0.6 doctor RED tests; doc tasks use named gate commands + evidence logs. |
| Every Produces name appears in a later Consumes | Pass | Commands `test-unit`/`test-int`/`test-ui-web`/`test-linux-clean`/`testlab` consumed by Phase 1+ acceptance; helper consumed by clean script. |
| Verification commands are real or created by owning task | Pass | Existing `ci-all`, `test`, Playwright are real; new aliases created in 0.4/0.5/0.6 with existence tests. |
| No step decides nothing; no code body written | Pass | Steps specify files, tests, values, and expected outcomes only. |
| Global Constraints carry exact values | Pass | Copied from roadmap rev 3 (D11/D33/C4/C2/PIT-17/PIT-21/blocked contract/C9). |
| Review Focus lines pinned to owning tests | Pass | Five items name Task 0.2, 0.4, 0.5, 0.6, 0.7 with explicit checks. |
