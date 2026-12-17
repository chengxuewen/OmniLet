# Console (TS full-stack management surface)

Implemented under `console/` per D6 (Node + React + PostgreSQL) and D38 (Phase 3 pre-phase rulings).

## Backend

- Entry: `console/src/backend/server.ts` (Hono API + static UI) and `console/src/backend/cli.ts`.
- Required environment: `DATABASE_URL`; optional `CONSOLE_PORT` (default 8787),
  `OMNILET_STATIC_DIR`, `OMNILET_SESSION_TTL_SECONDS`.
- Auth: local accounts with roles `admin`, `operator`, `reviewer`; scrypt password hashes;
  server-side sessions stored as SHA-256 token hashes; `omnilet_session` cookie is
  HttpOnly + SameSite=Strict; mutating API calls require `x-csrf-token`.
- No public signup and no default credentials. Create the first operator/reviewer/admin
  with the CLI:

```bash
DATABASE_URL=... OMNILET_USER_PASSWORD='...' \
  pixi run pnpm --dir console exec tsx src/backend/cli.ts create-user admin admin
```

- Audit: PostgreSQL `audit_events` is append-only (a trigger rejects UPDATE/DELETE);
  secret-shaped detail keys are stripped before insert; only admin can read `/api/audit`.
- Health: `GET /healthz` checks the database connection.

## Domain API and signing boundary

- Apps/versions/reviews/releases/key settings/disabled versions live under `/api/*` in
  `console/src/backend/routes.ts`; shared helpers in `routeHelpers.ts`; auth/audit in
  `app.ts`/`auth.ts`/`audit.ts`.
- Manifest issuance rebuilds `manifest.json` from uploaded files (sorted `files[]` with
  `sha256:` hashes) and locks exact bytes at submit; only approved versions can be signed
  and published.
- Sign-only service: `console/src/backend/signer-service.ts` (env
  `OMNILET_SIGNER_KEY_PATH`, `OMNILET_SIGNER_KEY_ID`, `OMNILET_SIGNER_TOKEN`,
  `OMNILET_SIGNER_PORT`); console env `OMNILET_SIGNER_URL`,
  `OMNILET_SIGNER_TOKEN`, `OMNILET_SIGNER_KEY_ID`, `OMNILET_SIGNER_PUBLIC_KEY_B64`.
  The service is a sign-only endpoint (`POST /sign`) and never returns key material.
- Object store: console writes immutable packages to `OMNILET_OBJECT_STORE_DIR` and
  reports URLs under `OMNILET_CDN_BASE_URL`; `scripts/cdn-server.mjs` is the local
  read-only CDN test double. Published version URLs are
  `<cdnBaseUrl>/<appId>/<packageVersion>/manifest.json` etc.
- Release selection: `GET /api/apps/:appId/release?deviceId=...` returns stable or canary
  using explicit allowlist + deterministic percentage bucket; missing device id returns
  stable only. Promote/rollback move pointers only; disable signs a version-disable list.

## Local operations (D38 card 2)

Single-node console + PostgreSQL; no HA, auto-failover, or automatic alerting in MVP.
Keep one logical backup file per release/change window and restore with the pair:

```bash
pixi run bash scripts/console_backup.sh backup "$DATABASE_URL" console-backup.sql
pixi run bash scripts/console_backup.sh restore "$DATABASE_URL" console-backup.sql
```

Restore runbook: stop the console process, restore into an empty database, verify
`/healthz` and the audit event count, then start the console again. The backup/restore
round-trip is covered by `console/tests/backend/ops.test.ts`.

## Task aliases

```bash
pixi run test-e2e-console
pixi run test-e2e-container --scenario full-release-chain
```

`test-e2e-console` boots a temporary PostgreSQL cluster, signer, CDN test double,
and console server; runs Playwright UI/accessibility/screenshot checks and the
console -> CDN -> container update -> probe -> rollback chain. `full-release-chain`
runs the same chain through the testlab scenario. Evidence:
`docs/plans/mvp-roadmap/evidence/phase3/`.

## Threat-model boundaries

- Private signing key material is never stored in the console database, backups, logs, or
  frontend; signing calls go to the separate sign-only service (D38 card 3).
- Release approval enforces submitter != approver server-side; only approved immutable
  version bytes are signed and published (D38 card 4).
- Canary selection is device allowlist + deterministic percentage bucket; missing device
  id or unmatched devices receive the stable channel only (D38 card 5).
- Production object storage/CDN, HTTPS, and cache behavior are not verified; the local
  filesystem object store plus HTTP server is an explicit test double (D38 card 6).
- Container runtime audit JSONL remains local; a central audit bus is deferred (D38 card 7).
