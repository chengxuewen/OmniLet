# Phase 5 Task 5.4 security review (2026-12-18)

## Scope

Reviewed tracked source/evidence for hardcoded secrets/tokens/keys, package
signing key custody, release-key compile-time gate, dependency warnings and
deferred security features per the `security-hardening` skill and D30/D38/D41.
This is a local audit on the Linux host; no penetration test or external
reviewer participation is claimed.

## Checks and results

- **Secret-pattern scan** (`scripts/test_known_risks.py`): scans tracked
  evidence files and tracked source under `crates/`, `scripts/`, `compiler/`,
  `console/`, `runtime/`, `packages/` for credential patterns (API-key-like,
  cloud access key, GitHub token, private-key header, Google API key). 0
  findings in repo evidence/source; planted-fake-token fixture is detected.
  The tracked `packages/keys/dev-1.private.pem` is the documented TEST-ONLY
  fixture exception and is excluded from the source scan.
- **TEST-ONLY key custody**: `packages/keys/README.md` and
  `crates/omnilet-container/src/verify.rs` mark `dev-1` TEST-ONLY; debug builds
  pin it, release builds require external `OMNILET_RELEASE_KEY_ID` and
  `OMNILET_RELEASE_PUBLIC_KEY_FILE` at compile time and refuse dev-1 otherwise.
- **Dependency warnings**: `pixi run gate-cargo-deny` exits 0 with one
  documented yanked warning (`owned_ttf_parser 0.25.1` via `ab_glyph 0.2.32`,
  PIT-23); no advisory, license or ban exemptions are added. Entry recorded in
  `docs/governance/known-risk-register.md`.
- **Unsafe/FFI boundary**: existing SAFETY annotations and the frozen
  WebViewBackend surface were not widened by Phase 5; no new unsafe code was
  added in Task 5.4.
- **Secret-handling deployment posture**: local console uses generated
  per-test passwords/sessions and local signer token; cloud KMS/HSM, dual-key
  rollover, HTTPS production CDN and central audit bus remain deferred D38
  items. There is no release-profile claim for the TEST-ONLY local stack.
- **Release posture**: `accept-mvp` and `release-gate` remain non-zero/blocked;
  no release artifact is signed with production keys in this phase.

## Evidence files

- `docs/plans/mvp-roadmap/evidence/phase5/security/security-review.md` (this file)
- `docs/plans/mvp-roadmap/evidence/phase5/security/secret-scan.log`
- `docs/plans/mvp-roadmap/evidence/phase5/security/gate-cargo-deny.log`
