# OmniLet Test Matrix (D6 deliverable)

> English-only since 2026-12-15 (D33); the former Chinese original lives in git history.

**Version**: v1.1 | **Date**: 2026-10-16 | **Nature**: release-gate panorama table (user-adjudicated 2026-10-16, incl. the T4 platform fix)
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
| Compiler pipeline | input sample library → three-target (WeChat/Web/in-house container) artifact snapshot diff | D5-3 |
| Compiler artifacts (structure/behavior passes) | artifact file tree + app.json ajv + wxml syntax lint (miniprogram-compiler) + zero-#ifdef grep; miniprogram-simulate Component behavior assertions | D9 S-4 landing + compile-slice-1 spec §6 (2026-10-21 joint review ruling) |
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
| **WeChat DevTools** | one human-eye acceptance pass of the compiled artifacts (the A1 tier-1 checkbox hangs here; not executable on this Linux box → manual sign-off recorded pending) | compile-slice-1 spec §6 human-eye pass |
| HMI hardware-in-the-loop | vehicle/industrial targets | from Phase 2 |

## Release red-lines (any red = no release)
| # | red-line | source |
|---|------|------|
| R1 | three-flavor engine-consistency diff is empty | D5 add1-③ |
| R2 | signature fail-closed passes fully (incl. tampered samples always rejected) | invariant ⑤ + D5 add2-3 |
| R3 | compiler golden-file: artifact diff beyond the whitelist = silent release forbidden (intentional changes must be whitelisted) | D5-3 |

## CI landing notes
- T1 stood up with the scaffold; T2 rides each module; T3 rides the console/host demos; the T4 checklist enters status.md and is executed at every release
- CI cost note for the three-flavor matrix: iOS JSC can only run on a macOS runner (a real cost, adjudicated as accepted)
- the "no test runner configured yet" placeholder in status.md was replaced by this table at scaffold time
