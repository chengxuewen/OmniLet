# Phase 3 — Console and full-chain E2E Implementation Plan

> Status: ✅ delivered 2026-12-17 | opened 2026-12-17 | execution gate: **OPENED** by user (explicit start instruction, 2026-12-17)
> Goal: replace the console stub with a usable TS full-stack management surface and prove release-to-container publication, download, verification, switch, launch, and rollback end to end.
> Attachments: none — PLAN.md only. Program authority: `docs/plans/mvp-roadmap/PLAN.md` (rev 5, D38).
> Rulings: D38 cards 1-7 (2026-12-17, all A); prior anchors D6, D8-2/D8-5, D30, D37 cards 4-5, D33/C4.

## Global Constraints

- All commands go through `pixi run` (D11); new task aliases are created by their owning task with an existence test.
- Tracked docs are English-only (D33/C4); no circled-number glyphs (C2).
- Every task follows RED -> GREEN; a test that passes before the change is not a test of the change.
- Evidence lives under `docs/plans/mvp-roadmap/evidence/phase3/` until closeout moves it to `docs/plans/mvp-roadmap/evidence/phase3/` (tracked, never gitignored, PIT-17).
- Console stack stays TS full-stack Node + React + PostgreSQL (D6); `postgresql` joins the pixi environment so tests use a temporary real PostgreSQL cluster and `pg` as the driver.
- Console auth: local accounts + server-side sessions + fixed roles admin/operator/reviewer; server-side checks; no public signup; no default or hardcoded credentials; one-time admin bootstrap via CLI/env.
- Console auth: no public signup; one-time bootstrap only; CSRF token required on mutating requests; session cookie HttpOnly + SameSite=Strict.
- Sign-only service runs outside the console process; private key is supplied externally and never enters console DB/backups/logs/frontend; single active keyId; dual-key rollover and real cloud KMS/HSM stay explicitly unimplemented/unverified (D38 card 3).
- Release workflow: draft -> submitted -> approved/rejected -> published; submitter != approver enforced server-side (admin not exempt); automated preflight; approved bytes locked; only approved versions may be signed/published; rejection reason required; every transition audited (D38 card 4).
- Canary: manual device-level allowlist + deterministic percentage bucket keyed by appId/version/deviceId; missing or unmatched device gets stable only; promote/rollback move channel pointers only on already signed versions; signed version-disable list as kill switch; user/region/A-B/auto deferred (D38 card 5).
- Object store/CDN test double: local filesystem immutable object store + lightweight read-only HTTP server; container adds minimal HTTP update download into staging and reuses existing verify/diff/atomic switch/rollback; production CDN/HTTPS/cache stay unverified (D38 card 6).
- Audit: PostgreSQL append-only `audit_events` table (DB trigger blocks UPDATE/DELETE), fixed envelope, admin-only read API/page, no secrets/tokens/private keys in detail; backed up with the DB; container runtime JSONL stays local and central audit bus stays deferred (D38 card 7).
- Console ops: `/healthz`, one-command logical backup/restore script with automated round-trip test, structured logs, documented restore procedure; no HA/auto-failover/automatic alerting in MVP (D38 card 2).
- Files stay under the 800-line cap; no `unwrap()` outside Rust tests; strict TypeScript; clippy `-D warnings`; no secrets in fixtures/logs; no mock API in E2E.

## Review Focus

1. **Secrets leaking into console storage, backups, logs, API, or audit** - private key, session tokens, and passwords must never appear; pinned to Task 3.1a auth/audit tests, Task 3.1b signer-call tests, and Task 3.2 Playwright checks.
2. **Self-approval or unapproved signing/publishing** - a single operator, including admin, must not approve their own submission; signing and publishing must fail closed before approval; approved content must become immutable; pinned to Task 3.1b workflow tests.
3. **Canary non-determinism or accidental canary exposure** - the same device must map to the same bucket across requests; devices without an id or outside allowlist/threshold must receive stable only; pinned to Task 3.1b canary tests.
4. **HTTP update fail-open or path escape** - 404/truncated/corrupted/traversing download must return named errors and leave the current version intact; pinned to Task 3.2/Task 3.3 container `--update-url` tests and full-chain scenario.
5. **Role or auth bypass on the console API/UI** - unauthenticated requests return 401, wrong role returns 403, missing CSRF on mutations is rejected, non-admin audit read is refused, and UI hides actions it cannot perform; pinned to Task 3.1a/Task 3.2 tests.
6. **Backup/restore losing audit or release state** - backup -> restore must preserve apps/versions/audit records; pinned to the ops round-trip test in Task 3.1a.

## Task 3.1a: Console foundation, auth, audit, and ops

**Files:**
- Modify: `pixi.toml`, `pixi.lock` (add `postgresql` conda dependency via `pixi add postgresql`), `console/package.json`, `pnpm-lock.yaml`
- Create: `console/tsconfig.json`, `console/vitest.config.ts`, `console/src/backend/{db,migrations,auth,audit,app,server,cli}.ts`, `console/src/backend/types.ts`
- Create: `console/tests/helpers/pg.ts` (temporary PostgreSQL cluster: initdb/createdb/stop), `console/tests/backend/auth.test.ts`, `console/tests/backend/audit.test.ts`, `console/tests/backend/ops.test.ts`
- Create: `scripts/console_backup.sh` and a console backup/restore test invoking it.

**Interfaces:**
- Consumes: none; existing workspace/toolchain (`pnpm-workspace.yaml`, `tsconfig.base.json`).
- Produces:
  - Console env: `DATABASE_URL`; `CONSOLE_PORT` (default 8787); `OMNILET_STATIC_DIR` optional; `OMNILET_SESSION_TTL_SECONDS` optional.
  - Migrations create tables: `users(id, username unique, password_hash, role, created_at)`, `sessions(token_hash primary key, user_id, csrf_token, expires_at)`, `audit_events(id bigserial, ts timestamptz, actor_id text, action text, target_type text, target_id text, outcome text, detail jsonb)` with immutability trigger; later tasks add app/version tables in `migrations.ts`.
  - `console/src/backend/auth.ts`: `hashPassword(password)`, `verifyPassword(password, stored)`, `createSession(db, userId) -> {token, csrfToken, expiresAt}`, `authenticate(request, db)`; middleware returns JSON errors with status 401/403.
  - Roles: `admin`, `operator`, `reviewer`; session cookie `omnilet_session` (HttpOnly, SameSite=Strict); mutating requests require `x-csrf-token`.
  - `console/src/backend/cli.ts create-user <username> <role>` reads password from `OMNILET_USER_PASSWORD` (never a default); refuses duplicate username; no password printed.
  - `console/src/backend/audit.ts`: `recordAudit(db, {actorId, action, targetType, targetId, outcome, detail?})`; detail must be a safe allowlisted JSON object.
  - `console/src/backend/app.ts`: `createApp(options) -> Hono app`; routes `GET /healthz` -> `{status:"ok", db:"ok"}`, `POST /api/auth/login`, `POST /api/auth/logout`, `GET /api/auth/me`.
  - `scripts/console_backup.sh backup <database-url> <out-file>` / `restore <database-url> <in-file>` using `pg_dump`/`psql`, non-zero on failure.

**Steps:**
- [x] **Step 1 (RED)**: Add auth/audit/ops tests: unauthenticated 401; login sets session; wrong password rejected; missing CSRF rejected; role 403; audit insert succeeds and raw `UPDATE/DELETE` on `audit_events` is rejected by the DB trigger; `/healthz` reports db ok; backup -> new DB restore preserves users/apps/audit rows.
- [x] **Step 2 (GREEN)**: Add `postgresql` to pixi deps and console workspace deps; implement migration runner, scrypt password hashing, sessions/CSRF, role middleware, append-only audit, health endpoint, CLI bootstrap, backup/restore script, ops runbook section in `docs/modules/console.md` (or console README) covering single-node restore; keep modules under 800 lines.
- [x] **Step 3**: Run `pixi run pnpm -r test` and record `docs/plans/mvp-roadmap/evidence/phase3/task-3.1a.log`.

## Task 3.1b: Console domains, sign-only service, release/canary, and storage

**Files:**
- Create: `console/src/backend/{signer.ts,storage.ts,release.ts,routes.ts}`; modify `migrations.ts`, `app.ts`, `cli.ts`
- Create: `console/src/backend/signer-service.ts` (standalone sign-only HTTP service), `console/tests/backend/workflow.test.ts`, `console/tests/backend/canary.test.ts`, `console/tests/backend/signer.test.ts`
- Create: `scripts/cdn-server.mjs` (lightweight read-only HTTP static server for the object-store test double) and `console/tests/backend/storage.test.ts`.

**Interfaces:**
- Consumes: Task 3.1a app/db/auth/audit/sessions.
- Produces:
  - Migration tables: `apps(app_id unique, name, created_by, created_at, updated_at)`, `versions(id serial, app_id, package_version, min_engine_version, state draft|submitted|approved|rejected|published, files_json jsonb, manifest_bytes bytea, submitted_by, submitted_at, approved_by, approved_at, rejected_by, rejection_reason, published_at, unique(app_id, package_version))`, `version_files(version_id, path, content bytea, sha256 text, size bigint)`, `release_state(app_id unique, stable_version_id, previous_stable_version_id, canary_version_id, canary_percent, canary_devices jsonb, updated_at)`, `reviews(id, version_id, state pending|approved|rejected, reviewer_id, reason, created_at)`, `key_config(key_id primary key, public_key_b64, signer_url, updated_by, updated_at)`, `disabled_versions(app_id, version, disabled_at, disabled_by, disable_list_url, disable_list_sig_url, primary key(app_id, version))`.
  - Manifest issuance: `buildManifestBytes(appId, packageVersion, minEngineVersion, files)` produces the exact JSON bytes (`schemaVersion:1`, sorted files `{path, hash:"sha256:<hex>", size}`, `JSON.stringify(..., null, 2) + "\n"`), same shape as `scripts/sign-package.mjs`; draft create/edit computes hashes; submit locks `manifest_bytes` + files; preflight rejects duplicate version, empty files, unsafe paths, invalid appId/version; edit after submit/reject returns named error; approved bytes immutable.
  - Sign-only service env: `OMNILET_SIGNER_KEY_PATH`, `OMNILET_SIGNER_KEY_ID`, `OMNILET_SIGNER_TOKEN`, `OMNILET_SIGNER_PORT` (optional); `POST /sign` with bearer token and JSON `{keyId, manifestBase64}` -> `{algorithm:"ed25519", keyId, value}`; rejects wrong token/keyId/malformed bytes; `GET /healthz`; no key material in responses/logs.
  - Signer client env: `OMNILET_SIGNER_URL`, `OMNILET_SIGNER_TOKEN`, `OMNILET_SIGNER_KEY_ID`, `OMNILET_SIGNER_PUBLIC_KEY_B64`; named errors `SIGNER_UNAVAILABLE`, `SIGNER_REJECTED`, `SIGNER_BAD_RESPONSE`; no private key in console env or storage.
  - Storage env: `OMNILET_OBJECT_STORE_DIR`, `OMNILET_CDN_BASE_URL`; `writePublishedPackage(...)` writes `<root>/<appId>/<packageVersion>/{manifest.json,manifest.sig,<files>}` atomically and refuses overwrite; packageBaseUrl = `${CDN_BASE_URL}/${appId}/${packageVersion}`; disable list writes `<root>/<appId>/disable-list.json` + `.sig` from signed bytes.
  - Role rules: apps/version CRUD/submit/publish/canary/promote/rollback/disable -> `operator`; approve/reject -> `reviewer`; audit read + key settings + user management -> `admin`; reads allowed to all authenticated roles; approve/reject server-side refuses `submitted_by == actor_id` even for admin.
  - API routes (JSON errors `{error:{code,message}}`):
    - `GET/POST /api/apps`, `GET/PATCH/DELETE /api/apps/:appId`
    - `GET/POST /api/apps/:appId/versions`, `GET/PATCH/DELETE /api/apps/:appId/versions/:version` (delete only draft)
    - `POST /api/apps/:appId/versions/:version/submit`
    - `GET /api/reviews`, `POST /api/reviews/:id/approve`, `POST /api/reviews/:id/reject` (reason required)
    - `POST /api/apps/:appId/versions/:version/publish` body `{channel:"stable"|"canary",canaryPercent?:0..100,canaryDevices?:string[]}`
    - `POST /api/apps/:appId/canary/promote`, `POST /api/apps/:appId/rollback`
    - `POST /api/apps/:appId/versions/:version/disable`
    - `GET /api/apps/:appId/release?deviceId=...` returns selected `{version, channel, packageBaseUrl}`; canary selection = allowlist OR sha256(`${appId}:${version}:${deviceId}`) first 8 bytes modulo 100 < percent; missing id -> stable only.
    - `GET /api/settings/key`, `PUT /api/settings/key` (admin)
    - `GET /api/audit?limit=...` (admin only)
  - `release.ts` exports `selectRelease(...)` and `bucketDevice(...)` deterministic pure functions; `storage.ts` exports immutable package writer and path safety.

**Steps:**
- [x] **Step 1 (RED)**: Workflow tests: create app/version draft, edit, submit, preflight failures; submitter approve/reject denied 403; reviewer approve locks content and blocks edits; only approved version signs/publishes; rejected cannot publish; rejection reason required; publish writes immutable manifest/signature/files to temp object store and signature verifies with dev public key; signer down/wrong token fail closed; audit records every transition with no secrets.
- [x] **Step 2 (RED)**: Canary tests: deterministic bucket repeats; allowlist overrides bucket; missing device only stable; 0% canary none, 100% all; promote/rollback move pointers only to signed versions; disable list signed and verifies; admin-only key/audit access; operator forbidden from settings/reviewer actions.
- [x] **Step 3 (GREEN)**: Implement sign-only service/client, migration additions, manifest builder, workflow routes, storage writer, canary/rollback/disable, key settings; keep files <=800 lines; validate all inputs at boundaries.
- [x] **Step 4**: Run `pixi run pnpm -r test` and record `docs/plans/mvp-roadmap/evidence/phase3/task-3.1b.log`.

## Task 3.2: React console frontend and Playwright E2E

**Files:**
- Create: `console/index.html`, `console/vite.config.ts`, `console/src/ui/{main.tsx,App.tsx,api.ts,styles.css}` (split pages if needed)
- Create: `console/playwright.config.cts`, `console/tests/e2e/console.spec.ts`, tracked screenshot baselines under `console/tests/e2e/baselines/`; add `console` build/e2e scripts in `console/package.json`
- Modify: `pixi.toml` add `test-e2e-console`; `scripts/test_pixi_tasks.py` existence test.

**Interfaces:**
- Consumes: Task 3.1a/b backend API + env contract.
- Produces:
  - Vite builds `console/dist`; server serves `index.html` + assets for `/` and keeps `/api/*`, `/healthz`; UI uses same-origin fetch with session cookie + `x-csrf-token`.
  - UI flows: login/logout; apps list/create/rename/delete; app detail versions list/create draft/upload files/submit; review queue approve/reject with reason; release publish stable/canary with percent/allowlist, promote, rollback, disable; key/KMS settings (metadata + signer URL/keyId/public key) admin-only; audit viewer admin-only; loading/empty/error states; role-gated actions hidden/disabled.
  - `console/playwright.config.cts`: headless Chromium channel, baseURL from `CONSOLE_BASE_URL`, single worker for deterministic screenshots, trace/screenshot on failure.
  - `console/tests/e2e/console.spec.ts`: login failure + success, app/version CRUD main flow, review reject/approve separation, publish stable/canary/promote/rollback, admin key settings + audit view, role-hidden controls, failure states (wrong creds, denied action), accessibility check via `@axe-core/playwright` on login/app/review critical pages, screenshot baselines for login/app/review pages.

**Steps:**
- [x] **Step 1 (RED)**: Add Playwright tests asserting login failure/success, labels/roles for accessibility, app/version/release/review flows, role-hidden buttons, admin key/audit views; run under a temporary console env and watch them fail before UI exists.
- [x] **Step 2 (GREEN)**: Implement React UI + Vite config + static serving integration; add axe accessibility assertions and screenshot baselines generated with headless Chromium; keep CSS accessible with visible focus, labels, and error messaging.
- [x] **Step 3**: Add `pixi run test-e2e-console` alias; prove existence test bites; run Playwright green against the orchestrator added in Task 3.3; record `docs/plans/mvp-roadmap/evidence/phase3/task-3.2.log`.

## Task 3.3: Container HTTP update and full release chain E2E

**Files:**
- Modify: `crates/omnilet-container/Cargo.toml` (direct `ureq` edge only if feature-compatible with lock), `crates/omnilet-container/src/main.rs`, `crates/omnilet-container/src/update.rs` (or new `update_http.rs`)
- Create: `console/src/e2e/orchestrator.ts` or `scripts/console_e2e.py` (single command boots temp Postgres, signer, CDN, console server, runs Playwright + full chain, emits report JSON), `scripts/test_pixi_tasks.py` existence check, `scripts/testlab/scenarios/full-release-chain.json`, provider handler update; modify `scripts/testlab/providers/linux_host.py`, `scripts/test_console_ops.py` if needed
- Evidence: `docs/plans/mvp-roadmap/evidence/phase3/task-3.3.log`, full-chain report JSON.

**Interfaces:**
- Consumes: Task 3.1a/b backend + object store/CDN layout + release selection API; Task 3.2 built UI/Playwright suite; Phase 1 testlab container driver and Phase 2 update fixtures/container CLI.
- Produces:
  - Container CLI `--update-url <base-url>` (mutually exclusive with `--update`; allowed with `--dry-run`): GET `${base}/manifest.json`, `${base}/manifest.sig`, and every file in `manifest.files[]` into a private temporary staging directory with strict size caps, safe relative path checks, timeout, and named fail-closed errors (`UPDATE_DOWNLOAD_FAILED`, `UPDATE_DOWNLOAD_STATUS`, `UPDATE_DOWNLOAD_TOO_LARGE`, `UPDATE_INVALID_MANIFEST`); then reuses existing `verify_package`, diff/atomic switch, rollback, state/events behavior; staging removed on success/failure; current version untouched on failure.
  - `scripts/cdn-server.mjs --root <dir> --port <p>`: read-only GET/HEAD static serving of the object store test double; 404 for missing; no listing/traversal.
  - `pixi run test-e2e-console`: one command boots isolated services, runs Playwright console UI/accessibility/screenshot suite and full release chain; emits report JSON; non-zero on failure; no secrets printed.
  - Testlab scenario `full-release-chain` wired into `pixi run test-e2e-container --scenario full-release-chain`, invoking the same chain; chain: compile counter v1/v2 -> console create app/version -> submit -> reviewer approve -> operator publish stable -> query release for device -> container `--update-url` from local CDN -> verify/apply/switch -> launch headless and assert `probe=OK` -> publish v2 -> update container -> assert new state/probe -> console rollback -> query returns v1 -> container update back to v1 -> launch probe OK; evidence report includes every step result.
  - `scripts/test_pixi_tasks.py` checks `test-e2e-console` exists and `test-e2e-container` default still passes.

**Steps:**
- [x] **Step 1 (RED)**: Add Rust unit/integration tests with an in-process tiny HTTP server: successful download+update; 404 named status error; truncated body/hash mismatch leaves current intact; path traversal rejected; unsupported scheme/too-large refused; CLI parse conflict `--update` vs `--update-url`. Add testlab/console E2E tests asserting `test-e2e-console` fails before implementation.
- [x] **Step 2 (GREEN)**: Implement `--update-url` download staging + named errors, CDN test-double server, chain orchestrator and testlab scenario; wire `test-e2e-console` alias + planted-red existence test.
- [x] **Step 3**: Run `pixi run test-e2e-console`, `pixi run test-e2e-container --scenario full-release-chain`, `pixi run ci-all`; record evidence + scenario report under `docs/plans/mvp-roadmap/evidence/phase3/`.

## Phase 3 Acceptance

```bash
pixi run ci-all
pixi run pnpm -r test
pixi run test-e2e-console
pixi run test-e2e-container --scenario full-release-chain
```

Exit criteria: E1/E2 evidenced; C2 ticked only after `test-e2e-console` and `full-release-chain` pass; console UI/API/accessibility/screenshot baselines green in isolated environments; backup/restore round-trip green; D38 cards 1-7 each mapped to passing tests; every new alias has a planted-red proof; no secrets in fixtures/logs; docs updated (SDD/console module doc, checklist, roadmap/status).

## Self-review (writing-plans)

- [x] Every D38 card maps to a task: 1 -> 3.1a/3.2, 2 -> 3.1a/3.2, 3 -> 3.1b/3.2, 4 -> 3.1b/3.2, 5 -> 3.1b/3.2, 6 -> 3.1b/3.3, 7 -> 3.1a/3.1b/3.2; roadmap Tasks 3.1-3.3 covered.
- [x] Every task has a fail-first test step; verification commands are existing tasks or new aliases created by the owning task with existence tests.
- [x] Produces names are consumed by later tasks (db/auth/audit -> routes; routes/signer/storage -> UI/chain; CDN layout -> container/download chain).
- [x] No placeholder steps; Global Constraints carry D38/D6/C2/C4 values; Review Focus lines pinned to owning tests.

## Delivery record (2026-12-17)

- **Acceptance run**: `pixi run ci-all` 0 red / 22 checks; `pixi run pnpm -r test` rc=0 (compiler 238/238, rule-schema 22/22, console 22/22); `pixi run cargo test --workspace` + clippy rc=0; `pixi run test-e2e-console` rc=0 (Playwright 5/5 + full chain 25/25); `pixi run test-e2e-container --scenario full-release-chain` rc=0 (25/25).
- **Evidence**: `docs/plans/mvp-roadmap/evidence/phase3/` (`task-3.1a.log`, `task-3.1b.log`, `task-3.2.log`, `task-3.3.log`, `e2e/console/`, `e2e/full-release-chain/`).
- **Rulings landed**: D38 cards 1-7 — local accounts/sessions/fixed roles/CSRF/rate limit; single-node ops with `/healthz` + tested backup/restore; independent sign-only service with external key and single keyId; mandatory reviewer approval with submitter != approver and locked bytes; deterministic device canary + promote/rollback + signed disable list; filesystem object store + lightweight HTTP CDN test double + container `--update-url` download; append-only audit table admin-only read. Checklist E1, E2, C2 ticked; SDD CEF-19 added.
- **Known limits**: cloud KMS/HSM + dual-key rollover unimplemented/unverified; production object storage/CDN/HTTPS/proxy/cache unverified; HA/auto-alerting and central audit bus deferred; user/region canary, A/B metrics, automatic promote/rollback deferred; E2E test env uses dev test key and debug container profile; Playwright screenshots are Linux headless Chromium only.
