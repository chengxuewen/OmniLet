# OmniLet Known Risk Register

**Date**: 2026-12-23 (D51 update; original 2026-12-18) | **Owner**: Phase 5 Task 5.4 | **Status**: active, not release-ready

This register records known blockers, accepted risks, yanked transitive lock
entries, deferred rulings, and unverified platform/device rows. It does not
mark any checklist entry pass; open evidence stays in
`docs/acceptance/mvp-evidence.json`.

## Release blockers

- **iOS/mobile platform evidence is simulator-only**: `apple-local` TL-3
  provider and `mobile-ios` XCUITest scenario are green on iPhone 16 / iOS 18.3
  Simulator (Xcode 26.5, engine jsc); B1/B2/B4 moved to pass with the iOS
  report at `docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json`. T4
  real-device sampling remains pending/unverified; Android standard V8 E2E is
  green on the AVD via local V8 source build (21/21, engine v8); Android
  lite/rquickjs remains green.
- **Manual gates unverified**: T4 real-device sampling is not executed; steps
  and record formats are in `docs/contracts/manual-acceptance.md`. A1 closed as
  record-only pass by Adjudication 1 ruling A (2026-12-23 benchmark record; not
  a performance-superiority claim); A2 was closed for MVP by D50 ruling A on the
  automated browser matrix plus documented unavailable hosts.
- **Windows Phase 1b / TL-2 blocked**: no licensed Windows image or runner
  supplied under D41; Windows-specific behavior remains unverified.

## Accepted risks

- **External mini-program compilation retired (D51, 2026-12-23)**: WeChat,
  Alipay, Feishu, and Quick App output are no longer product scope; existing
  WeChat-target compiler rules/codegen/tests/dependencies were removed in the
  D51 cleanup slice (2026-12-23) and are not a support promise. Re-entry for a paying
  customer requires new rules, goldens, tests, and WeChat DevTools verification.
  Trigger: paying customer requirement or new ruling.
- **Performance positioning stays evidence-only (D51 + Adjudication 1 A)**: A1
  record-only benchmark recorded (standard CEF path vs Playwright Chromium 136);
  HMI self-draw renderer is not built, rAF/memory methodology gaps are recorded,
  and no numeric threshold or superiority claim exists. Trigger: a later ruling
  before any external performance-superiority claim or C-wedge customer promise;
  include HMI self-draw path when Track H opens.
- **Branded Safari and Windows/macOS desktop/install smoke unverified (D50)**:
  A2 is closed for MVP via automated Chromium/Chrome/Edge/Firefox/WebKit Linux
  runs plus Linux desktop evidence; branded macOS Safari, Windows/macOS desktop
  window/install smoke and distribution install-tree testing remain unverified.
  Trigger: available macOS/Windows host or distribution slice.
- **Android standard V8 source build uses local workarounds**: the AVD E2E is
  green (mobile-android-standard 21/21, engine v8) using a local V8 158.1.0
  source build whose crate/GN/ICU/Rust-vendor workarounds are recorded in
  `docs/plans/mvp-roadmap/evidence/phase5/android-v8/source-build.md` and not
  yet automated in a checked-in provisioning script; it is AVD-only (T4
  pending) and remains a heavy build. Trigger: a fresh host or CI needs the
  standard flavor, then automate the workarounds or upgrade v8.
- **Linux JSC is engine-semantics evidence only (D49)**: R1/F2/F3 run JSC through
  the host WebKitGTK JavaScriptCore 2.38.6 C API (T2 semantics); iOS
  Objective-C++ glue, iOS device/simulator behavior and platform parity remain
  blocked under D44 and B1/B2/B4 stay unchecked. Trigger: real macOS/iOS
  resource and Task 4.6 verification.
- **TEST-ONLY `dev-1` signing key pair**: tracked at `packages/keys/` and
  labelled TEST-ONLY in `packages/keys/README.md` and
  `crates/omnilet-container/src/verify.rs`. Debug builds pin it for tests and
  demos; release builds refuse it via compile-time
  `OMNILET_RELEASE_KEY_ID`/`OMNILET_RELEASE_PUBLIC_KEY_FILE` injection. No
  release-profile key claim is made. Trigger to revisit: production release key
  provisioning and rotation.
- **Local single-node console/signing stack (D38)**: local accounts, sessions,
  review/canary/audit, local filesystem object store, HTTP CDN test double and
  sign-only service are accepted for the MVP. Mitigation: role/session tests,
  signer isolation, no secrets in audit; trigger: production deployment,
  cloud KMS/HSM, HTTPS CDN and HA requirements.
- **Hosted CI workflow unverified on a real runner (D48)**: F1 was scoped to
  local T1 gates (`pixi run test-unit`) by user ruling A because no CI runner
  credentials exist here; `.github/workflows/ci.yml` YAML, setup-pixi action,
  submodule checkout and cache behavior remain unproven until a real runner
  executes it. Local evidence: `docs/plans/mvp-roadmap/evidence/phase5/f1/local-t1-ci.log`.
- **Testlab evidence refresh side effect (PIT-27)**: running release-gate suites
  writes fresh reports into historical tracked evidence paths. Mitigation:
  restore incidental edits after local gate runs and keep gate report under the
  active phase evidence directory.

## Yanked transitive lock entries

### CRT-YANK-1: owned_ttf_parser 0.25.1 (via ab_glyph 0.2.32)

- `crate`: `owned_ttf_parser`
- `version`: `0.25.1`
- `warning_source`: `pixi run gate-cargo-deny` output: `warning[yanked]: detected yanked crate (try cargo update -p owned_ttf_parser)`
- `dependency_chain`: `owned_ttf_parser 0.25.1 -> ab_glyph 0.2.32 -> sctk-adwaita 0.10.1 -> winit 0.30.13 -> omnilet-container 0.1.0 -> omnilet-abi 0.1.0 -> omnilet-android-jni 0.1.0`
- `reason_retained`: `owned_ttf_parser 0.25.1` stays locked because `0.25.3` breaks `ab_glyph 0.2.32` compilation (PIT-23); reference at D46 ruling `Cargo.lock:1790-1793`, current lock after the Task 5.1 probe addition `Cargo.lock:1796-1803`.
- `impact_mitigation`: yanked warning is documented and non-blocking; no new advisory, license or ban exemption is added; the desktop dependency path remains covered by workspace build and deny checks on lock changes.
- `upgrade_trigger`: a compatible `ab_glyph` upgrade (or compatible `owned_ttf_parser` path) that removes yanked `0.25.1` without breaking compilation.
- `recheck_command`: `pixi run cargo test --workspace && pixi run gate-cargo-deny`

## Deferred items (D38/D39/D41)

- **D38 deferred**: cloud KMS/HSM, dual-key rollover, HA/alerting, production
  object storage/HTTPS CDN, and central audit bus. Current mitigation: local
  signer, tested backup/restore, append-only local audit and test-double CDN;
  trigger: production deployment or a new ruling.
- **D39/D40 deferred**: L3 Worker isolation remains architecture-reserved;
  iOS Objective-C++ thin glue and Simulator E2E are delivered, while real iOS
  device checks wait for a physical device; L1/L2 contracts are verified on
  available engines. Trigger: physical iOS device for T4 and any L3
  implementation ruling.
- **D41 deferred**: Windows requires a user-provided licensed image or runner
  (no auto-download); `apple-local` is now implemented and green on the local
  MacBook, while `apple-remote` stays optional/not-configured (no Linux-VM
  macOS); Android SDK license acceptance is human-recorded local. Trigger:
  user-supplied Windows resource and optional remote Mac runner.

## Unverified platform/device rows

| Platform/device | Status | Why / trigger |
|---|---|---|
| Windows desktop (WebView2/V8) | blocked | TL-2 licensed image/runner absent (D41) |
| macOS desktop (WKWebView/JSC) | blocked | no Apple provider/macOS resource (D41) |
| iOS simulator | verified on Simulator, T4 pending | `apple-local` + `mobile-ios` XCUITest green on iPhone 16 / iOS 18.3 Simulator (Xcode 26.5, engine jsc); `phase4/e2e/ios/report.json`; real-device sampling pending T4 |
| iOS real device | unverified | simulator evidence never ticks T4; physical device not available |
| Android real device | unverified | only official AVD lite/rquickjs E2E run; vendor fragmentation sampling pending T4 |
| Android standard V8 | verified on AVD, T4 pending | `mobile-android-standard` E2E green 21/21 with engine v8 via local source build (`phase5/android-v8/`); real-device sampling pending T4 |
| Linux real-device/manual | unverified for full matrix | Phase 1 windowed T4 record exists at `docs/plans/mvp-roadmap/evidence/phase1/t4-manual.md`; full T4 matrix pending |
| Web browser matrix | closed for MVP via D50 | Automated Linux matrix green (Chromium 136, Chrome for Testing 159, Edge 159, Firefox 137, WebKit 18.4; 6/6 each); branded macOS Safari and Windows/macOS desktop/install smoke documented as unavailable limits |
| WeChat DevTools | retired by D51 | external mini-program compilation retired; old A1 WeChat runbook is historical evidence only |
| Renderer-level performance benchmark (A1) | record-only pass (Adjudication 1 A) | standard CEF path vs Playwright Chromium 136 on 1500-bar chart recorded (`phase5/perf/a1-renderer-baseline.json`); HMI self-draw path not built; no superiority claim/threshold |

## Resolved during closeout

- **A1 renderer-level benchmark record (Adjudication 1 ruling A, 2026-12-23)**:
  own runtime standard CEF (debug host binary) vs Playwright Chromium 136 on the
  1500-bar chart, 5 runs + 2 warmup, windowed X11 display; startup median
  207.5ms vs 261.8ms, firstPaint median 293.9ms vs 621.1ms, peak RSS 774.8MB vs
  809.5MB, rAF p50 20.0ms both, size delta 3057072B; record-only pass, explicit
  gaps recorded (no negative rAF samples); evidence
  `docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.{json,md}`.
- **RUSTSEC-2026-0709 dependency advisory (2026-12-23)**: upgraded
  `rquickjs`/`rquickjs-core`/`rquickjs-macro`/`rquickjs-sys` from 0.11.0 to
  0.15.0 in `crates/omnilet-jsengine/Cargo.toml` and `Cargo.lock`;
  `pixi run gate-cargo-deny` now reports advisories ok, `engine-consistency`
  is green, and Android lite JNI + `test-e2e-mobile --platform android`
  revalidated (APK sha256 `7b8e37be...f9d0`). Gate was not waived.
- **External mini-program target retirement and B/C/D positioning (D51,
  2026-12-23)**: user ruling after strategy discussion retired external
  mini-program platform compilation (WeChat/Alipay/Feishu/Quick App), kept the
  in-house light-app runtime and unified DSL/Web target, set B (performance
  runtime) as foundation, C (industrial HMI/configuration) as first vertical
  wedge, and D (one runtime across OS/hosts) as architecture principle; A1
  repurposed to renderer-level performance benchmark. Docs:
  `docs/whitepaper.md` v1.1, `docs/architecture.md` v0.3,
  `docs/acceptance/mvp-checklist.md` v1.1. Implementation cleanup (default
  target web + WeChat-side removal) landed 2026-12-23 (Web-only compiler,
  WeChat rules/codegen/vendor/deps/tests/goldens removed; 211 compiler tests).
- **Android standard V8 source build + AVD E2E (2026-12-18 user-authorized
  local build)**: built V8 158.1.0 for `x86_64-linux-android` with local
  workarounds (documented in
  `docs/plans/mvp-roadmap/evidence/phase5/android-v8/source-build.md`); the
  `mobile-android-standard` E2E is green on `omnilet_api35` (21/21, engine
  `v8`, APK sha256 `9e50e4d0...f892`). Evidence:
  `docs/plans/mvp-roadmap/evidence/phase5/android-v8/standard/report.json`.
  iOS JSC/Objective-C glue remains blocked under D44; B1/B2/B4 stay unchecked.
- **R1/F2/F3 Linux JSC engine semantics (D49)**: host JavaScriptCore backend
  (`omnilet-jsengine-jsc`, system libjavascriptcoregtk-4.0.so.18) runs the shared
  fixtures across rquickjs/V8/JSC with empty diff and planted-bad exit 1;
  `f2-mapping.json` reports `f2: pass`; F2/F3 checklist entries ticked with
  iOS platform evidence still blocked. Evidence:
  `docs/plans/mvp-roadmap/evidence/phase5/redlines/{r1.json,planted-bad.json,f2-mapping.json}`.
- **G2 standard V8 baseline (D47)**: `--profile standard` V8 C-ABI probe measured
  on the fixed Linux x86_64 host (2026-12-18): cold start 6.319ms, memory
  17.223MB, size delta 50312032B (48.0MiB), first logic frame 6.315ms; gaps are
  recorded (no renderer/CEF, no V8 snapshot/code-cache tuning, JSC/iOS blocked
  under D44, no G2 threshold invented). Evidence:
  `docs/plans/mvp-roadmap/evidence/phase5/perf/g2-standard.json`; backfilled
  into `docs/tech-whitepaper.md` §9 per D47.
- **G1 lite performance thresholds**: corrected child peak-RSS measurement
  using GNU `time` wait4 (Python `os.wait4` was inheriting the harness parent
  RSS high-water mark) gives cold start 1.629ms, memory 4.488MB (<15MB), size
  delta 1797128B; thresholds unchanged. Evidence:
  `docs/plans/mvp-roadmap/evidence/phase5/perf/g1-lite.json` and
  `docs/plans/mvp-roadmap/evidence/phase5/perf/task-5.1.log`.
