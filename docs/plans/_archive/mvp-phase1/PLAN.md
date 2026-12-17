# Phase 1 — Standard-mode window host B0 and UI/E2E base Implementation Plan

> Status: ✅ delivered 2026-12-17 | opened 2026-12-17 | execution gate opened by user (explicit go, 2026-12-17)
> Goal: deliver a real Linux desktop window host that opens a signed package visibly, plus a testlab-owned UI/E2E harness with DOM/state, click, screenshot, and failure-injection evidence.
> Attachments: none — PLAN.md only. Program authority: `docs/plans/mvp-roadmap/PLAN.md` (D36, rev 3).
> Rulings: D36 card 2 C (timeboxed window-form spike with pre-registered decision rule, then implement the winner); D36 card 4 C (local Linux gates are the immediate hard gate; no platform claim without a real run).

## Global Constraints

- All commands go through `pixi run` (D11 single environment source); future aliases are created by their owning task with an existence test, never as inactive placeholders.
- Tracked docs are English-only (D33/C4); no circled-number glyphs (C2).
- Every task follows TDD (RED -> GREEN -> refactor) and ends with its layer tests green.
- Every new gate/command proves it can bite: one planted-red + one green sample recorded as evidence.
- Evidence lives under `docs/plans/mvp-roadmap/evidence/phase1/` (never gitignored, PIT-17); ephemeral caches stay gitignored.
- Tier labels: T1/T2/T3/T3-sim/T4; T3-sim never ticks T4. Blocked providers/machines return `status: "blocked"` JSON and non-zero exit.
- Existing CEF behavior contracts stay intact (SDD CEF-01/02/06/07/08/09/10); never assume `backend.eval` returns a value (current result channel is null).
- Memory write-back follows C9; no ledger is appended without checking headroom (PIT-21).

## Review Focus

1. **Silent pass when a provider is missing** - `test-e2e-container` / `testlab run` must fail non-zero with `status: "blocked"` if the required provider or binary is unavailable, never skip green. Pinned to Task 1.2 failure-injection test.
2. **Dev/window path bypassing signature verification** - the unpacked-dir development flag must not weaken the production signed-package path; tampered and missing-manifest packages must fail closed in window mode. Pinned to Task 1.1/1.2 signed-package failure tests.
3. **Flaky screenshot regression** - fixed viewport/fonts/scale/clock, bounded waits, and 3-5 identical repeated runs must pass before a screenshot baseline is accepted. Pinned to Task 1.2 determinism test.
4. **Harness duplication or eval-return dependency** - container E2E lives only in `scripts/testlab/` as the `linux-host` provider; state assertions use CDP/eval, not the null eval return channel. Pinned to Task 1.2 file-ownership grep + scenario test.
5. **Window spike decision by preference instead of measurement** - the decision rule is pre-registered before running probes; both options' results and the verdict are recorded. Pinned to Task 1.0 evidence file checks.

---

### Task 1.0: Window-form spike (timebox <= 1 day)

**Files:**
- Create (throwaway or evidence): `docs/plans/mvp-roadmap/evidence/phase1/window-spike.md`
- Any spike code stays outside production crates or in a clearly marked throwaway example removed/not depended on after verdict.

**Interfaces:**
- Competing paths: (A) existing OSR frame path + Rust window present (blit) vs (B) CEF native window mode.
- Five probes run for both: open + resize + clean close; render the real compiled+signed counter package; read page state via debug channel; simulate click + assert state; save a screenshot under Xvfb.

- [x] **Step 1**: Pre-register the decision rule in the evidence file before running: choose B only if all five probes pass with no blocking platform unknowns and no more custom host glue than A; otherwise choose A.
- [x] **Step 2**: Run both probes with the same fixture/viewport; record measurement table, glue notes, failures, and logs.
- [x] **Step 3**: Write the explicit verdict and losing-option reason; if A wins, register the production GPU-compositing performance review item for Phase 5/G2.
- [x] **Step 4**: Review the evidence file before Task 1.1 starts; no production code depends on the losing branch.

**Acceptance:** `docs/plans/mvp-roadmap/evidence/phase1/window-spike.md` contains pre-registered rule, both result sets, and verdict. This task must finish before Task 1.1 implementation details are finalized.

---

### Task 1.1: Windowed Linux host (B0)

Conditional on Task 1.0 verdict; exact code steps (files/signatures/tests) are appended to this plan immediately after the verdict, then executed.

**Task 1.0 verdict (2026-12-17)**: B wins (CEF native window mode); evidence
`docs/plans/mvp-roadmap/evidence/phase1/window-spike.md`. A's throwaway probe and temporary
production edits were removed. Implementation below is the B branch only.

**Exact files for B branch:**
- Modify `crates/omnilet-cef/src/lib.rs`: add `BootOptions { windowed: bool, debug_port: u16 }`,
  `CefBackend::boot_with(options)` (windowed sets `windowless_rendering_enabled=false`,
  omits headless/ozone/disable-gpu switches, passes `remote_debugging_port`), `create()` native
  `WindowInfo` (parent=0, runtime style alloy, no render handler), `is_closed()`.
- Modify `crates/omnilet-cef/src/bridge.rs`: `OmniletLsp` carries a shared closed flag and sets
  it in `on_before_close`.
- Modify `crates/omnilet-container/src/main.rs`: CLI parser, headless `--dir` lane preserved,
  windowed `--window --dir` host loop, named errors, bounded watcher hook.
- Create `crates/omnilet-container/src/watch.rs`: bounded snapshot + debounce state.
- Modify `crates/omnilet-container/src/verify.rs`: named package-error classification.

**CLI interface (fixed for Task 1.2):**
- `--dir <path>` (headless proof lane, unchanged default; keeps `LOADED ... probe=OK`).
- `--window --dir <path>`: CEF native window host, 1024x768, loads signed package via the same
  fail-closed `verify_package` path; clean exit when the window closes (CDP close).
- `--dev-unpacked`: explicit dev-only bypass of package signature verification.
- `--watch`: bounded (<=512 entries, depth<=8) debounced (300 ms) hot reload (windowed only).
- `--debug-port <port>`: `0` disables; otherwise 1024-65535; default 9222 loopback in windowed
  mode, 0 in headless mode. Named arg error on bad value.
- Named stderr errors: `ENGINE_BOOT_FAILED`, `PACKAGE_MISSING_MANIFEST`,
  `PACKAGE_MISSING_SIGNATURE`, `PACKAGE_BAD_SIGNATURE`, `PACKAGE_TAMPERED`,
  `INVALID_DEBUG_PORT`, `INVALID_ARGS`, `WATCH_REQUIRES_WINDOW`.

**Interfaces:**
- `omnilet_cef::{BootOptions, CefBackend::boot_with, CefBackend::is_closed}`.
- Debug-only failure injection `OMNILET_TEST_ENGINE_BOOT_FAIL=1` -> exit 1 with
  `ENGINE_BOOT_FAILED` (Task 1.2 engine-boot failure injection; absent from release builds).

**RED tests (written before production code):**
- `crates/omnilet-container/src/main.rs` unit tests: CLI parse (headless default, windowed,
  dev-unpacked, watch requires window, debug-port range/default, unknown flag), error mapping
  names, deterministic argv helpers.
- `crates/omnilet-container/src/watch.rs` unit tests: snapshot changes on file edit, max entry
  bound returns bounded error, debounce waits for quiet period and resets on subsequent change.
- `crates/omnilet-container/src/verify.rs` tests: missing manifest -> `PACKAGE_MISSING_MANIFEST`,
  missing sig -> `PACKAGE_MISSING_SIGNATURE`, tampered file -> `PACKAGE_TAMPERED`,
  bad signature -> `PACKAGE_BAD_SIGNATURE`.
- Integration proof against real binary happens in Task 1.2 harness (CEF cannot unit-test
  in-process: libtest argv trips CEF-01).

**Files (expected):**
- Modify: `crates/omnilet-container/src/main.rs`, new host/window module(s) in `crates/omnilet-container/src/`
- Modify: `pixi.toml` if a host run alias is added
- Tests: unit tests in `crates/omnilet-container` for arg parsing, watch debounce/state, error mapping; CLI/integration tests in the Task 1.2 harness.

**Interfaces (fixed regardless of A/B):**
- `--dir <path>` keeps loading signed packages with the same fail-closed verification as the headless lane.
- an explicit dev-only flag for unpacked directories; default behavior remains signature-verified.
- failure cases (bad signature, missing manifest, engine boot failure) return non-zero with named errors.
- B0 dev-shell capabilities from `docs/contracts/devtools-spec.md` §1: bounded debounced watch/hot-reload and a local-only debugging port (loopback default; otherwise explicit opt-in/disabled).

- [x] **Step 1**: After Task 1.0 verdict, append exact files/interfaces/RED tests for the winning path (A or B) before writing production code; keep CEF process-launch ordering untouched (CEF-01).
- [x] **Step 2**: Implement window presentation + resize/input forwarding + clean shutdown + headless `--dir` proof lane preserved; add unit tests for arg parsing, debounce/watch state, error mapping.
- [x] **Step 3**: Add signed-package open scenario proving real compiled fixture loads in the windowed host; failure cases must fail closed with named errors.
- [x] **Step 4**: Record one human visual check as T4/manual evidence; do not conflate with automated tests. **PASS (2026-12-17)**: human operator confirmed visual acceptance passed; record at `docs/plans/mvp-roadmap/evidence/phase1/t4-manual.md`; screenshots at `task-1.1-windowed.png` / `e2e/counter-state.png`.

**Acceptance:** Task 1.2 harness scenarios pass against the real windowed binary; B0 evidence recorded; headless lane still green.

---

### Task 1.2: Container UI/E2E harness via testlab `linux-host` provider

**Files:**
- Create/modify: `scripts/testlab/testlab.py` (extend doctor CLI with `run`/`scenario` support or delegate to provider module), `scripts/testlab/providers/linux_host.py` (or single-file provider interface as chosen by implementation), `scripts/testlab/scenarios/container_smoke.json`
- Create/modify: `scripts/test_testlab.py` (provider/scenario tests and failure-injection)
- Modify: `pixi.toml` (add `test-e2e-container = { cmd = "python3 scripts/testlab/testlab.py run --provider linux-host --scenario container-smoke" }`)
- Evidence: `docs/plans/mvp-roadmap/evidence/phase1/` logs, screenshots, JSON reports

**Interfaces:**
- `pixi run test-e2e-container` launches the real container binary with a compiled+signed fixture, waits readiness, asserts page text/state, clicks, captures screenshots/logs, tears down.
- No duplicate `scripts/e2e/container` harness; `scripts/testlab` is the single scenario/provider owner.
- Debug port via Playwright `connectOverCDP` if the spike shows it stable; otherwise direct CDP evaluation + screenshots; never rely on `backend.eval` return value.
- Provider/scenario missing capability returns `status: "blocked"` JSON and non-zero exit.

- [x] **Step 1 (RED)**: Add tests for the `linux-host` provider/scenario: missing binary -> non-zero blocked JSON; tampered package -> non-zero named error; missing manifest -> non-zero named error; provider capability matrix declared.
- [x] **Step 2**: Implement the provider + scenario runner: readiness wait, state assertion, click, screenshot capture, log/artifact collection, teardown; add `test-e2e-container` alias and existence test.
- [x] **Step 3**: Add screenshot baselines (first frame + counter state) with documented viewport/font/scale/clock; run 3-5 repeated runs and prove identical baseline before accepting.
- [x] **Step 4 (GREEN)**: Run `pixi run test-e2e-container`; add failure-injection cases (tampered package, missing manifest, engine boot failure, missing provider blocked contract, headless fallback without DISPLAY); record evidence.
- [x] **Step 5**: Record a file-ownership grep confirming no `scripts/e2e/container` duplicate exists; run `pixi run ci-all`, `pixi run test-unit`, `pixi run test-int`, `pixi run test-ui-web`, `pixi run test-e2e-container`.

**Acceptance:** all listed commands green; screenshot baseline deterministic; failure injection passes; blocked contract enforced; evidence tracked.

---

### Task 1.3: Phase 1b — Windows/macOS wry host (conditional)

Separate round outside Phase 1 exit criteria. Starts only when TL-2 Windows provider / documented real Windows runner and a macOS build/run environment exist; otherwise returns `status: "blocked"`/UNVERIFIED. Exact files/interfaces/TDD steps are authored as `docs/plans/phase1b-wry-host/PLAN.md` at that time; reuse Task 1.2 scenario contract on real machines only.

**Status (2026-12-17): BLOCKED / UNVERIFIED.** No Windows/macOS build-run environment and no TL-2 Windows provider or documented real Windows runner exist on this host; Task 1.3 is not implemented or claimed. Phase 1 exit does not gate on this round.

---

## Phase 1 acceptance

```bash
pixi run ci-all
pixi run test-unit
pixi run test-int
pixi run test-ui-web
pixi run test-e2e-container
```

Exit criteria: B0 evidenced; windowed signed-package run (A3 window evidence) covered; Linux host window + reproducible UI/E2E harness green; Phase 1b status tracked separately as verified or blocked. One human visual check recorded as T4/manual evidence.

## Self-review record (2026-12-17)

| writing-plans check | Result | Confirmation |
|---|---|---|
| Scope is one executable round | Pass | Phase 1 only; 1.0 spike gates 1.1 branch details; 1.3 is explicitly a separate round. |
| Every task has a failing test | Pass with spike gate | Task 1.0 is measurement evidence with pre-registered rule; 1.1 adds explicit RED tests after verdict; 1.2 has RED tests for blocked/tamper/missing-manifest. |
| Interfaces named for later tasks | Pass | Harness CLI, provider capability contract, blocked JSON/non-zero, screenshot baseline inputs are named; exact code signatures for winner path added post-spike. |
| Verification commands real or owned | Pass | Existing commands real; `test-e2e-container` created by Task 1.2 with existence test; other aliases created in Phase 0. |
| Global constraints exact | Pass | D11/D33/C4/C2/PIT-17/PIT-21/blocked contract/CEF constraints copied. |
| Review Focus pinned | Pass | Five items name Task 1.0, 1.1, 1.2 tests/evidence. |
