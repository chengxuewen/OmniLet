# OmniLet Test Matrix (D6 deliverable)

> English-only since 2026-12-15 (D33); the former Chinese original lives in git history.

**Version**: v1.3 | **Date**: 2026-12-23 (D51 cleanup landed; original 2026-10-16) | **Nature**: release-gate panorama table (user-adjudicated 2026-10-16, incl. the T4 platform fix; D51 scope sync and WeChat-target removal 2026-12-23)
**Philosophy** (D1 distillation "testing-honesty"): reporting "pass" must carry the tier name; gates must prove they can bite (positive sample must red); no observable assertions on HashMap/iteration order.

## The four-tier pyramid

### T1 unit tier (every commit)
| domain | tooling | content |
|----|------|------|
| Rust engine/container core | cargo test + clippy -D warnings | unit tests for container core / render / sandbox modules |
| TS compiler/shims | vitest | compiler kernel, @omnilet/runtime shims, rule-table parsing |
| Rule tables | schema validation + golden samples | schema and sample locking for table-driven rules (D5-3); the compiler golden-file lives at this tier |

### T2 integration tier (every PR)
| domain | content | source |
|----|------|------|
| Compiler pipeline | input sample library → own-runtime/Web package artifact snapshot diff (D51 cleanup landed: Web-only target; WeChat target removed) | D5-3 + D51 |
| Compiler artifacts (structure/behavior passes) | artifact file tree + manifest-v1 schema/signature + zero-#ifdef grep; browser-tier Web behavior assertions; bare-vm Web detach regression; WeChat wxml/miniprogram-simulate coverage removed by D51 | D9 S-4 landing + compile-slice-1 spec §6 + D51 |
| Container SDK | sandbox / permission three-tier combination matrix / Worker three-tier capability / dataChannel partitions | D5 add2/3/5 |
| **Engine consistency** | the same business-API test set × {standard-V8, standard-JSC, lite-QuickJS}; diff must be empty | D5 add1 detail ③ |
| CSS/component mapping | omnilet- prefix isolation, DOM mapping consistency | D5 add3-1 |

### T3 end-to-end tier (pre-release)
| domain | content |
|----|------|
| Host integration | Qt / Flutter demo-host real-embedding smoke |
| Hot-update full chain | console release → object storage/CDN → SDK diff download → manifest verify (fail-closed) → silent switch |
| Management console | Playwright E2E: app/version/canary/review main flows |

### T3-sim simulation sub-tier (VM / emulator evidence, pre-release)
Simulation evidence produced by Track T providers (QEMU/KVM Linux/Windows VMs, Android official emulator, Apple local/remote simulator lanes) is a **sub-label under T3**. It proves simulation-level behavior only; a missing/unavailable provider reports `status: "blocked"` with a non-zero exit. **T3-sim results never tick a T4 real-device/manual box.**

### T4 real-device/manual tier (manual, pre-release)
| platform | content | note |
|------|------|------|
| **Windows** | real-device smoke (WebView2 + V8 flavor) | user correction: all-platform coverage, not mobile-only |
| **Linux** | real-device smoke (WebKitGTK/Flatpak + V8; embedded targets use the lite flavor) | |
| **macOS/iOS** | real-device smoke (WKWebView + JSC; zero size-delta verification) | |
| **Android** | real-device smoke (WebView + V8, vendor-fragmentation sampling) | |
| **Web target** | mainstream browser matrix (Chrome/Firefox/Safari/Edge) manual checklist | acceptance of the compiled-to-web artifacts |
| **Renderer-level performance benchmark (A1, repurposed by D51)** | same fixture rendered on the own runtime: startup/memory/frame time/large-data chart or 3D vs at least one WebView/CEF baseline; evidence record required before any performance claim | D51; replaces the retired WeChat DevTools human-eye gate |
| HMI hardware-in-the-loop | vehicle/industrial targets | from Phase 2 |

## Release red-lines (any red = no release)
| # | red-line | source |
|---|------|------|
| R1 | three-flavor engine-consistency diff is empty | D5 add1-③ |
| R2 | signature fail-closed passes fully (incl. tampered samples always rejected) | invariant ⑤ + D5 add2-3 |
| R3 | compiler golden-file: artifact diff beyond the whitelist = silent release forbidden (intentional changes must be whitelisted) | D5-3 |

### R1/R2/R3 check contracts (Phase 5 Task 5.2)

**R1 engine consistency** — `pixi run engine-consistency` runs
`scripts/engine_consistency.py`. On Linux it executes JSC through the host
WebKitGTK JavaScriptCore C API (D49, `omnilet-jsengine-jsc`); R1 exits `0` with
`r1: "pass"` only when rquickjs, V8 and JSC all match both fixtures. Linux JSC
is engine-semantics evidence only; iOS Objective-C++ glue/platform evidence
remains blocked under D44. If JSC or another engine is unavailable, it records
`status: "blocked"`, `r1: "open"` and exits `3`; a missing/failing engine or a
planted-bad diff exits non-zero and keeps R1 open.

**R2 signature fail-closed** — `pixi run check-signature` runs
`scripts/check_signature_fail_closed.py`, which lists `verify::tests` via
`cargo test -p omnilet-container verify::tests -- --list`, checks the required
positive case (`a_well_signed_package_verifies`) and negative cases
(`a_tampered_file_is_refused`, `a_tampered_manifest_is_refused`,
`the_wrong_key_is_refused`, `a_missing_signature_is_refused`,
`an_unknown_key_id_is_refused_not_downgraded_to_the_dev_key`), then runs
`cargo test -p omnilet-container verify::tests`. Missing/renamed/zero-hit cases
or a non-zero test exit cannot pass. `--out` writes the structured report
`schema_version`, `status`, `command`, `required_cases`, `observed_cases`,
`exit_code`, and optional `reason`; exit `0` is pass, non-zero is fail. The
checker reuses the existing container tests and duplicates no signature logic.

**R3 golden output whitelist** — `pixi run check-goldens` runs
`scripts/check_goldens.py`. It compiles the fixed fixture
`compiler/tests/fixtures/counter` with the pinned command
`pnpm --dir compiler exec tsx src/cli.ts --dir tests/fixtures/counter --out <tmp> --target web --mode dev --app-id dev.omnilet.counter --package-version 0.1.0`
(default dev-1 signing environment, no signing overrides), compares the full
output file set against the checked-in baseline
`compiler/tests/golden-output/counter-web-dev/`, and computes `{path, sha256}`
diff entries relative to that baseline. The checked-in
`compiler/tests/golden-whitelist.json` schema is
`{schemaVersion: 1, entries: [{path, sha256, reason, approvedBy, approvedAt}]}`.
A pass requires every diff to match an exact relative path + sha256 entry with
non-empty `reason`/`approvedBy`/`approvedAt`; unwhitelisted diffs, missing/extra
files, stale/duplicate entries, malformed whitelist, or missing baseline fail
with named errors and exit non-zero. Edits require explicit user approval
recorded in the change/commit evidence. There is no environment-variable bypass
(`RECORD_GOLDEN` and signing overrides are ignored) and no automatic baseline
or whitelist rewrite path. `--out` writes the structured `r3.json`; exit `0` is
pass, non-zero is fail.

## CI landing notes
- T1 stood up with the scaffold; T2 rides each module; T3 rides the console/host demos; the T4 checklist enters status.md and is executed at every release
- CI cost note for the three-flavor matrix: iOS JSC platform validation still requires a macOS runner (a real cost, adjudicated as accepted); host R1 engine semantics uses Linux JavaScriptCore per D49
- the "no test runner configured yet" placeholder in status.md was replaced by this table at scaffold time
