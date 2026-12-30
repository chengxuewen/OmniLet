# OmniLet Status

**Generated**: 2026-12-30 | Phase 5 delivered/archived (accept-mvp pass; T4 real-device pending); Track H D1-D11 delivered/archived; HMI gallery/mobile Native/typography/responsive layout rounds delivered (D59-D65); mobile-native-phase2 archived 2026-12-30; Linux full gate delivered 2026-12-30 (ci-all 24/24; budget <= 17000) | Branch: master

## Overview

| Item | State |
|----|-------|
| Project | OmniLet (万应) — embeddable light-app runtime; industrial HMI/configuration is the first vertical wedge; external mini-program compilation targets retired by D51; definition = docs/whitepaper.md v1.1 |
| Tech stack | Engine/container = Rust (D3): Linux standard = CefBackend (D18), wry macOS; self-built GPU HMI (skia-safe/vello + wgpu + taffy); rquickjs/rusty_v8 + Apple JSC; compiler = TS table-driven Web-only (D51); console = TS full-stack; 4-tier test matrix (D6) |
| Docs | whitepaper v1.1, tech-whitepaper V4.0.1, architecture v0.3, docs/modules/ (container SDD, mobile, hmi-*), docs/plans/README.md |
| Source | Rust workspace 20 crates under crates/ + TS compiler/runtime/packages/console; gallery + mobile hosts; PolyOrch submodule + CMake |
| Agent toolchain | 44 repo skills; rules/memory under .agents/; generated layers via `pixi run agent-sync` |

## Phase status

| Phase | State |
|-------|:----:|
| -1..2 bootstrap/definition/stack/scaffold | done (D1/D2/D3/D5/D6/D10/D11) |
| 3 cef-backend slices (T1-T11) | green 2026-10-20 |
| 4 compile-side slice | done-slice1; WeChat human-review tier retired (D51) |
| MVP Phase 4 | delivered 2026-12-18 (D44 blocked set; T4 pending) |
| MVP Phase 5 | delivered/archived 2026-12-24 (accept-mvp pass; T4 real-device pending) |
| Track H D1-D11 | delivered/archived 2026-12-24/27 |
| Gallery/mobile rounds | HMI gallery demo, interactive parity, binary envelope, macOS parity, mobile Native phase 2, typography/responsive layout delivered/archived (D59-D65) |

## Next steps

1. **Linux full gate delivered/archived 2026-12-30** (`_archive/linux-full-gate/PLAN.md`): memory rotated/trimmed, generated layers synced, advisories patched (url/cookie/tokio), Linux section_render pins refreshed, hmi-render clippy fixed; ci-all 0 red/24, test-unit cargo 425 passed + 15 ignored, accept-mvp pass, fixed-X11 check + 3x smoke; evidence `_archive/linux-full-gate/evidence/linux-full-gate.log`.
2. **mobile-native-phase2 delivered/archived 2026-12-30** (`_archive/mobile-native-phase2/PLAN.md`): mobile Native HMI implementation plus D59-D65 follow-ups; unverified/carried: counter E2E rerun, Android standard V8+hmi build/device validation, T4 real-device sampling, historical mobile evidence logs/screenshots missing from git.
3. Full history and detailed prior rounds: `.agents/memorys/status-archived.md`.
4. Open platform items unchanged: T4 real-device sampling pending/unverified; winmac-wry blocked on runners; `.github/workflows/ci.yml` never run on a runner; Windows front door syntax-only.
5. Registered slices: P3 permission lane trigger prior to non-demo capability; P1 distribution slice trigger first deliverable binary; P2 update slice trigger first outside offline package.
6. **HMI renderer backend architecture (D66) adopted 2026-12-30**: CPU reference (Qt Graphics View-inspired scene/index/dirty), optional GPU accelerator (QML Scene Graph-inspired), separate embedded/MCU profile (Slint-inspired); design `docs/modules/hmi-backend-architecture.md`; planned roadmap `docs/plans/hmi-backend-architecture/PLAN.md` (execution gate NOT opened); Phase 1 `hmi-cpu-scene-index` delivered/archived 2026-12-30 (Tasks 1-3 green; CPU baseline evidence `_archive/hmi-cpu-scene-index/evidence/cpu-scene-baseline.json`; Phase 2 decision pending).

## Open items (doc-audit 2026-10-16 register — each with its trigger)

**At scaffold**: G3 DSL/API-surface doc skeleton · toolchain pins (G2) · S3 §4.2 path-traversal annotation.
**At phase-2 modules**: R2 quotas · R3 multi-version retention · O2 audit bus · U1 SDK self-upgrade · G4 watchdog · G6 environment floor · G7 container hardening · G5 crash-domain/Failed emission.
**Standing**: finclip-style compliance at commercial start · 3-flavor CI macOS cost · mvp-checklist exclusion review triggers; compiler CLI nonexistent-root fail-closed landed 2026-12-28.

## Archive note

Predecessor VisiaEngine history lives in `.refinfo/VisiaEngine/` (gitignored, read-only); prior status detail in `.agents/memorys/status-archived.md`.
