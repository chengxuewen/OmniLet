# Phase 2 — Security, update, and distribution closure Implementation Plan

> Status: ✅ delivered 2026-12-17 | opened 2026-12-17 | execution gate: **OPENED** by user (explicit start instruction, 2026-12-17)
> Goal: deliver the P3 permission lane, P2 update/rollback chain, P1 Linux distribution slice, and D2 sandbox isolation with automated tests and tracked evidence.
> Attachments: none — PLAN.md only. Program authority: `docs/plans/mvp-roadmap/PLAN.md` (rev 4, D37).
> Rulings: D37 cards 1-7 (2026-12-17, all A); prior anchors D8-3/D8-5, D17, D29, D30, D5-add5, D12-add4.

## Global Constraints

- All commands go through `pixi run` (D11); new task aliases are created by their owning task with an existence test.
- Tracked docs are English-only (D33/C4); no circled-number glyphs (C2).
- Every task follows RED -> GREEN -> refactor; a test that passes before the change is not a test of the change.
- Evidence lives under `docs/plans/mvp-roadmap/evidence/phase2/` (tracked, never gitignored, PIT-17).
- `WebViewBackend` keeps its frozen ten-method surface (D12-add4) plus the two extension slots; no new trait method is added by this phase.
- Manifest v1 adds required `appId` without bumping `schemaVersion` (D37 card 1); packages lacking it fail closed with a named `PACKAGE_*` error.
- Grants are sticky per (appId, capability word) and independent of package version (D37 card 2); capability-word semantic expansion needs a new word.
- MVP permission prompt = host decision callback only; no built-in dialog; MVP exclusion list unchanged (D37 card 3).
- Rollback counts 3 consecutive pre-ready launch failures; per-app state file is the single truth; status is JSON; events are local JSONL; dry-run mutates no installed state (D37 cards 4-5).
- Linux primary artifact is a relocatable tar.gz install tree + dependency/install manifest; optional deb comes from the same tree; single-distro floor is Ubuntu 20.04 x86_64 measured at Task 2.3 (D37 cards 6-7).
- Files stay under the 800-line cap; no `unwrap()` outside tests; clippy `-D warnings`.

## Review Focus

1. **Old or unsigned packages bypassing identity/grant checks** - missing/empty `appId` must fail closed before any load; declarations are read only from the signed package. Pinned to `verify.rs` missing/empty `appId` tests and Task 2.1 permission matrix.
2. **Grant or prompt logic running outside the single bridge dispatch point** - denial/revocation must fail closed at `bridge.rs` dispatch, not per handler. Pinned to bridge dispatch guard tests and the permissions scenario.
3. **Update dry-run or failed switch mutating installed state** - dry-run and every failed injection leave current pointer and grants untouched. Pinned to update.rs atomicity/dry-run tests and update fault-injection E2E.
4. **Package install depending on dev tree or root** - tar.gz extraction into a temp prefix must run with cleared `LD_LIBRARY_PATH` and no root; missing dependency preflight is a named error. Pinned to `test-dist` and its planted-red sample.
5. **Sandbox cross-app leak or fail-open network filter** - each `appId` gets its own storage root; shipped container arms the fail-closed network filter and audits denials. Pinned to Task 2.4 isolation/network tests.

## Task 2.1: Manifest v1 `appId` and P3 permission lane

**Files:**
- Modify: `packages/rule-schema/schema/manifest.schema.json`, `compiler/src/codegen/manifest.ts`, `compiler/src/compileProject.ts`, `compiler/src/cli.ts`, `scripts/sign-package.mjs`
- Modify: `crates/omnilet-container/src/verify.rs`, `crates/omnilet-container/src/main.rs`, `crates/omnilet-cef/src/lib.rs`, `crates/omnilet-cef/src/bridge.rs`, `crates/omnilet-cef/src/cage.rs`
- Create: `crates/omnilet-container/src/state.rs`, `crates/omnilet-container/src/permission.rs`
- Modify testlab: `scripts/testlab/providers/linux_host.py`, `scripts/testlab/scenarios/container_smoke.json`, new scenario `scripts/testlab/scenarios/permissions.json`, `scripts/test_testlab.py`
- Re-sign: `examples/demo-app/manifest.json` + `manifest.sig`; update compiler web fixtures/goldens.

**Interfaces:**
- Consumes: D30 `verify::verify_package(&Path) -> Result<(), String>`; T7 bridge registry `register_bridge(name, handler)`; container `Cli` / `run` dispatch.
- Produces:
  - `manifest.json` v1 gains required `"appId": string` matching `^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$`.
  - `emitManifestEnvelope(files, { appId, packageVersion, minEngineVersion })`.
  - `CompileOptions.appId?: string`; CLI `--app-id <id>`; `--target web` without `appId` is a named diagnostic (code 110) and writes nothing.
  - `pub struct VerifiedPackage { pub app_id: String, pub capabilities: Vec<String> }`; `verify::verify_package(&Path) -> Result<VerifiedPackage, String>`; `verify_with_key(&Path, &[u8;32]) -> Result<VerifiedPackage, String>`; `classify_error` adds `PACKAGE_MISSING_APP_ID`.
  - `crates/omnilet-container/src/state.rs`: `state_root() -> PathBuf` (env `OMNILET_STATE_DIR`, else `$XDG_STATE_HOME/omnilet`, else `$HOME/.local/state/omnilet`), `app_state_dir(app_id) -> PathBuf`.
  - `crates/omnilet-container/src/permission.rs`: `PermissionRequest { app_id, capability, sensitivity }`; `PermissionDecision { Allow, Deny }`; `trait PermissionHost { fn decide(&mut self, req: &PermissionRequest) -> PermissionDecision; }`; `NonInteractiveHost` defaults Allow for `storage` and Deny otherwise; `PermissionGate::authorize(method)` checks declared capabilities and persisted grants, prompts host on first high-sensitivity use, writes `audit.jsonl`.
  - `omnilet_cef::set_dispatch_guard(Arc<dyn Fn(&str) -> Result<(), String> + Send + Sync>)`; bridge Dispatcher consults it before invoking a handler and fails the request (`CAPABILITY_DENIED`) when the guard refuses.
  - Grant file: `<app_state_dir>/grants.json` mapping capability word to `"allow"`/`"deny"`, sticky across versions; audit file `<app_state_dir>/audit.jsonl`.
  - Test-only host callback hook: `OMNILET_TEST_PERMISSION_DECISION=allow|deny` (debug builds only) selects `NonInteractiveHost` decision for E2E allow/deny/revoke cases.

**Steps:**
- [x] **Step 1 (RED)**: Add schema/manifest tests: web compile emits `appId`; missing/empty/invalid `appId` rejected with code 110 and zero files; `verify.rs` tests refuse missing/empty `appId` with `PACKAGE_MISSING_APP_ID`; bridge dispatch test proves guard-denied method answers failure and handler not called.
- [x] **Step 2 (RED)**: Add permission unit tests: declared `storage` grants silently and audits; unknown/high-sensitivity capability invokes host callback and defaults deny; grant persists across restart and across package versions; denied/revoked call fails closed; different appId directories do not share grants; audit line fields pinned.
- [x] **Step 3 (GREEN)**: Implement manifest `appId`, `VerifiedPackage`, state root, permission store/callback, bridge guard; switch container storage root and cage audit identity from directory name to `appId`; update `scripts/sign-package.mjs` to preserve `appId`; re-sign `examples/demo-app`; update web goldens/fixtures and testlab fixture `--app-id dev.omnilet.counter`.
- [x] **Step 4 (GREEN)**: Add testlab `permissions` scenario (declared low-sensitivity silent grant; high-sensitivity default deny; debug callback allow; revoke/deny audit) and wire into `test-e2e-container`; update capability matrix.
- [x] **Step 5**: Run `pixi run cargo test --workspace`, `pixi run pnpm -r test`, `pixi run test-e2e-container --scenario permissions`; save evidence under `docs/plans/mvp-roadmap/evidence/phase2/task-2.1.log`.

## Task 2.2: P2 update slice

**Files:**
- Create: `crates/omnilet-container/src/update.rs`, `crates/omnilet-container/src/supervisor.rs`
- Modify: `crates/omnilet-container/src/main.rs`, `crates/omnilet-container/src/state.rs`, `scripts/testlab/providers/linux_host.py`, new scenario `scripts/testlab/scenarios/update.json`, `scripts/test_testlab.py`
- Modify: `pixi.toml` only if a new alias is required by the owning task (no placeholders).

**Interfaces:**
- Per-app state under `app_state_dir(app_id)`: `state.json` (`{schemaVersion, current, previous, attempts, lastFailure}`), `events.jsonl`, `versions/<packageVersion>/`, `current` symlink -> `versions/<version>`.
- CLI:
  - `--dir <slot> --update <candidate-dir> [--dry-run]`: verifies candidate and matching `appId`, applies manifest `files[]` diff into staging, atomically switches `current`; dry-run shares the pipeline and mutates nothing; prints JSON result.
  - `--dir <slot> --status`: prints state JSON.
  - `--supervise --dir <slot> [existing launch flags]`: records attempt, spawns child with `OMNILET_READY_MARKER`, writes ready marker after page load; on ready / clean exit resets attempts; 3 consecutive pre-ready failures switch `current` to `previous` and record rollback; propagates child exit code and output.
  - `--disable-list <signed-json>`: verifies detached signature and refuses disabled app versions with `VERSION_DISABLED`.
- Failure codes: `UPDATE_APP_ID_MISMATCH`, `UPDATE_BAD_SIGNATURE`, `UPDATE_BAD_HASH`, `UPDATE_TRUNCATED`, `UPDATE_STORAGE_FULL`, `UPDATE_SWITCH_FAILED`, `UPDATE_ROLLED_BACK`, `VERSION_DISABLED`, `DRY_RUN_PLANNED`.

**Steps:**
- [x] **Step 1 (RED)**: Unit tests for state read/write atomicity, diff apply, appId mismatch refusal, dry-run zero mutation, switch interruption leaving current intact, storage-full named error, version-disable refusal, supervisor 3-strike rollback and counter reset.
- [x] **Step 2 (GREEN)**: Implement `update.rs`/`supervisor.rs` and CLI flags; keep existing `--dir` launch behavior unchanged when not updating/supervising.
- [x] **Step 3 (GREEN)**: Add `update` scenario with fault injections: corrupted diff, wrong hash, truncated package, storage-full, disabled version, switch interruption, startup crash loop rollback, dry-run zero side effects; assert JSON state/status and JSONL events.
- [x] **Step 4**: Wire scenario into `test-e2e-container --scenario update`; save evidence `docs/plans/mvp-roadmap/evidence/phase2/task-2.2.log`; keep R2 tamper refusal green.

## Task 2.3: P1 distribution slice and G6 floor

**Files:**
- Modify: `crates/omnilet-container/build.rs` (new), `crates/omnilet-cef/src/lib.rs` (resource/locale path resolution), `crates/omnilet-container/src/main.rs` (preflight check)
- Create: `scripts/dist.sh` (repo-root build/package script), `scripts/test_dist.py` (or bash smoke), `scripts/dist/install-manifest.schema.json`
- Modify: `pixi.toml` add `test-dist`; `docs/plans/mvp-roadmap/evidence/phase2/task-2.3.log`; `crates/omnilet-container/SDD.md` CEF-03/CEF-04/CEF-13 closure notes.

**Interfaces:**
- `scripts/dist.sh <out-dir>` builds a relocatable tree `bin/omnilet-container`, `lib/libcef.so` + CEF resources/locales, `install-manifest.json` (schemaVersion, appVersion, arch, files with sha256/size, runtime deps from `ldd`, environment floor fields), optional tree `deb/`.
- Tar primary: `omnilet-<version>-linux-x86_64.tar.gz`; extracted prefix runs without root with `LD_LIBRARY_PATH` unset via rpath `$ORIGIN/../lib`.
- Deb metadata/dependency fields generated from the same tree; `test-dist` validates `dpkg-deb -I/-c` without requiring root.
- Missing-dependency preflight prints `ENGINE_MISSING_DEP` with missing library names and exits non-zero.
- `pixi run test-dist` runs clean-prefix extract/launch headless signed fixture/uninstall cleanup plus one planted-red missing-dependency sample.

**Steps:**
- [x] **Step 1 (RED)**: Add dist script tests/checker: missing artifact fails; missing dependency sample fails; rpath check with cleared `LD_LIBRARY_PATH`; manifest schema validation.
- [x] **Step 2 (GREEN)**: Implement release-time CEF path resolution and install manifest generation; build tar.gz primary and optional deb from same tree.
- [x] **Step 3 (MEASURE)**: Measure Ubuntu 20.04 x86_64 floor for standard headless and windowed modes (CPU/RAM/GPU/software rendering); record command/output in evidence and update SDD CEF-13 + install-manifest floor fields.
- [x] **Step 4**: Add `pixi run test-dist` alias + existence test; run clean smoke and record evidence `docs/plans/mvp-roadmap/evidence/phase2/task-2.3.log`.

## Task 2.4: D2 sandbox isolation

**Files:**
- Modify: `crates/omnilet-container/src/permission.rs` / `state.rs` (per-app storage root), `crates/omnilet-cef/src/lib.rs` / `cage.rs` (network filter arming + audit), `crates/omnilet-container/src/main.rs`
- Modify: `scripts/testlab` scenario `sandbox.json`, `scripts/test_testlab.py`, `pixi.toml` (only if alias needed).

**Interfaces:**
- Storage root = `app_state_dir(appId)/storage`; offline package serving still only serves package dir; cross-app read/write attempts fail with `SANDBOX_STORAGE_DENIED` + audit line.
- Shipped container arms fail-closed request filter before first navigation; non-allowlisted network hosts blocked with `[AUDIT] blocked kind=network app=... url=... reason=...`; host-sensitive paths denied by existing traversal guard + explicit check.
- `sandbox` scenario: cross-app storage isolation, denied network host/audit line, host-sensitive path read denied, no host filesystem escape; wired into `test-e2e-container --scenario sandbox` and `test-int` where applicable.

**Steps:**
- [x] **Step 1 (RED)**: Unit/integration tests for per-app storage root, cross-app denial, network filter default deny/audit, host-sensitive path denial.
- [x] **Step 2 (GREEN)**: Implement isolation wiring and arm filter in shipped container; add `sandbox` scenario.
- [x] **Step 3**: Run `pixi run test-int`, `pixi run test-e2e-container --scenario sandbox`, `pixi run ci-all`; record `docs/plans/mvp-roadmap/evidence/phase2/task-2.4.log`.

## Phase 2 Acceptance

```bash
pixi run ci-all
pixi run test-unit
pixi run test-int
pixi run test-e2e-container --scenario permissions
pixi run test-e2e-container --scenario update
pixi run test-e2e-container --scenario sandbox
pixi run test-dist
```

Exit criteria: D37 cards 1-7 implemented with tests; D1/D2/P1 evidence tracked; G6 single-distro floor measured; every new gate/alias has a planted-red proof; `ci-all` green.

## Self-review (writing-plans)

- [x] Every D37 card maps to a task: 1 -> Task 2.1, 2 -> 2.1, 3 -> 2.1, 4 -> 2.2, 5 -> 2.2, 6 -> 2.3, 7 -> 2.3; D2 sandbox -> 2.4.
- [x] Every task has a fail-first test step.
- [x] Produces names appear in later tasks' Consumes (state root/permission gate -> update/sandbox; manifest appId/verify meta -> update/dist fixtures).
- [x] Verification commands are existing tasks or created by the owning task with an existence test (`test-dist` by Task 2.3; scenarios by their tasks).
- [x] No placeholder steps; Global Constraints carry exact values; Review Focus lines pinned to owning tests.

## Delivery record (2026-12-17)

- **Acceptance run**: `pixi run ci-all` 0 red / 22 checks; `pixi run test-unit` (cargo test workspace + clippy + pnpm tests) rc=0; `pixi run test-int` 24 passed; `pixi run test-e2e-container --scenario permissions` 4/4; `--scenario update` 14/14; `--scenario sandbox` 5/5; `pixi run test-dist` 12/12 checks.
- **Evidence**: `docs/plans/mvp-roadmap/evidence/phase2/` (task-2.1..2.4 logs + permissions/update/sandbox reports).
- **Rulings landed**: D37 cards 1-7 (signed appId, sticky grants, host callback only, supervisor 3-strike rollback, state/JSONL/dry-run, tar.gz + optional deb, measured Ubuntu 20.04 x86_64 floor); checklist C1/D1/D2 ticked; SDD CEF-03/04/13/16/17/18 updated.
- **Known limits**: distribution verified on debug-profile binary (release cargo profile fetch blocked offline); fault injections storage-full/switch/crash use debug-only hooks; non-Ubuntu/Wayland/HMI GPU floor unmeasured.
