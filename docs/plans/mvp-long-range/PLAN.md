# MVP Remaining Program — Long-Range Multi-Phase Plan

> Status: ⏳ planned | opened 2026-12-18
> Goal: sequence the remaining MVP program and post-MVP track after Phase 4 delivery (Tasks 4.1-4.5 and 4.7 evidenced; Task 4.6 blocked under D44) into explicit phases, tasks, gates, evidence and blocked-track triggers.
> Attachments: none — PLAN.md only
> Rulings: D36, D39, D40, D41, D42, D43, D44, D45, D51; program authority `docs/plans/mvp-roadmap/PLAN.md`; phase execution authority `docs/plans/_archive/mvp-phase4/PLAN.md` and `docs/plans/_archive/mvp-phase5/PLAN.md`. This document sequences and tracks remaining work; it adds no ruling and does not override a phase plan. D51 (2026-12-23) revised positioning: external mini-program targets retired; B performance runtime foundation, C industrial HMI/configuration wedge, D one runtime across OS/hosts; A1 repurposed to renderer-level benchmark.
> Execution gate: Phase A (Phase 4) delivered/archived 2026-12-18 with the D44 blocked set explicitly recorded. Phase B remains **NOT opened**; Phase D was opened by D55 for Track H and D1-D11 are delivered/archived (D4 closed real text; D5 delivered dynamic HMI semantics; D6 delivered partial redraw and baseline; D7 delivered logical input editing and Web/HMI parity; D8 delivered real host input wiring with fixed-X11 `HOST_INPUT_SMOKE`; D9 delivered real X11 IME service/candidate-window/caret-x; D10 delivered selection/pointer drag/undo/redo editing closure with the tenth `EDIT_CLOSURE_SMOKE` line); later Track H rounds need new decisions and gates. Nothing else runs until the user says go; Phase C tracks open only when their named external resource or user authorization exists.
> Panel review: 2026-12-18, 5-role sequential; 10 findings + 1 conflict, all adjudicated one by one (see Adjudication record).

## Baseline (measured 2026-12-18)

- Branch `master`, working tree clean; original baseline commit `4d99514` (before this plan landed; testlab acceptance exact fixed-reason matching), refreshed 2026-12-18 after Phase 4 Task 4.7 delivery.
- Phase 0-3 delivered and archived; unified testlab CLI delivered (D45); `pixi run ci-all` 0 red / 23 check tasks; `pixi run testlab-accept` 6/6 passed.
- Phase 4 delivered/archived 2026-12-18 (`docs/plans/_archive/mvp-phase4/PLAN.md`): Tasks 4.1-4.5 and 4.7 complete; Task 4.6 (iOS/JSC/TL-3) blocked with no macOS resource. Evidence: Android lite E2E 21/21, host rquickjs+V8 fixture parity, planted-bad probe fail, permissions 6/6 + scenario 4/4, Worker 7/7, `ci-all` 0 red / 23; R1/F2 initially open because JSC was blocked; D49 later ran R1/F2/F3 green with host Linux JSC engine semantics; B3 ticked; B1/B2/B4 and iOS boxes still unchecked per D44.
- Phase 5: Tasks 5.1-5.4 planned in `docs/plans/_archive/mvp-phase5/PLAN.md`; B0 expert-panel review ran 2026-12-18 and 8 findings were adjudicated one by one all A (D46); plan updated; execution gate OPENED by user 2026-12-18; Tasks 5.1-5.4 executed; Phase 5 delivered/archived 2026-12-24 with all 21 MVP checklist entries pass (iOS Simulator evidence via D52-D54; T4 real-device pending/unverified). D51 (2026-12-23) retired external mini-program targets and repurposed A1 to the renderer-level performance benchmark.
- External blockers: no real Mac or cloud Mac runner confirmed (D39 card 4 / D41 T2), so iOS Task 4.6, TL-3 and iOS JSC platform glue are blocked; D49 resolved host R1/F2/F3 engine semantics via Linux JSC; no licensed Windows image or Windows runner supplied (D41 T1), so Phase 1b and TL-2 are blocked; A1 renderer-level benchmark evidence is open (WeChat DevTools gate retired by D51), T4 real-device sampling is not executed (A2 closed for MVP by D50 ruling on automated matrix + documented unavailable hosts); testlab real qemu-kvm/ova lifecycle and cloud cache deferred with triggers. Android standard V8 source build + AVD E2E is green (`docs/plans/mvp-roadmap/evidence/phase5/android-v8/`).

## Global Constraints

- All commands go through `pixi run` (D11); a new alias is created by its owning task together with an existence test.
- Tracked docs are English-only (D33/C4); no circled-number glyphs (C2).
- Every task follows RED -> GREEN; a test that passes before the change is not a test of the change.
- Evidence stays tracked under `docs/plans/mvp-roadmap/evidence/phase4/` or `phase5/` as owning phase plans specify (PIT-17); evidence is never gitignored or parked outside the plan tree.
- Blocked contract: a missing provider, platform, license or resource returns JSON `status: "blocked"` and non-zero exit (normally 3); it never downgrades to manual and never reports pass.
- T3-sim numbers and emulator results are non-release reference only and never tick T4 real-device boxes; real-device sampling stays pending until actually run.
- D44 blocked set (amended by D49 for host engine semantics): `B1`, `B2`, `B4` and the iOS checklist boxes stay unchecked while real macOS verification is absent; D49 permits host Linux JSC evidence for R1/F2/F3 engine semantics only; `accept-mvp` remains non-zero until all entries pass. A4 and A5 reference this single list.
- D51 scope (2026-12-23): external mini-program targets (WeChat/Alipay/Feishu/Quick App) are retired; the own runtime/Web target stays; B is the performance foundation with A1 renderer-level benchmark (record-only pass recorded 2026-12-23), C is the industrial HMI/configuration wedge (design partner-gated, not full SCADA), D is the one-runtime-across-OS/hosts architecture principle; WeChat-target compiler cleanup landed 2026-12-23.
- No Linux-VM macOS path; no automatic Windows image download; no agent acceptance of the Android SDK license.
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; strict TypeScript; no secrets in fixtures, logs or evidence; real host builds stay debug-profile.
- Plan tree rule (D28): one `PLAN.md` per round; the index row plus the header are the status authority; delivered rounds move to `_archive/` by `git mv`.
- Closeout discipline (C3/C9/C10): each phase closeout updates `docs/plans/README.md`, `.agents/memorys/status.md` where state changes, and records any new decision only through user adjudication.

## Review Focus

Five failure modes this long-range sequence implies but individual tasks could miss. Each is pinned to an owning task's check or evidence review:

1. **Duplicate authority or roadmap drift** - this document must not become a competing roadmap; each task cites its owning phase plan, and any scope or ruling change goes back through the roadmap/user adjudication. Pinned to the Baseline snapshot and every phase closeout index sync (A5, B4).
2. **Phase 5 gate opened by the agent or by momentum** - no Phase 5 task starts without the user's explicit go after Task B0 review. Pinned to Task B0's gate record check and header authority; any accidental start is a process defect recorded in closeout.
3. **External-blocked tracks silently ticked or replaced by fake evidence** - iOS, Windows, human gates and real-device rows stay blocked/unverified without the named resource. Pinned to Task A3/Task 4.5 iOS blocked contract tests, Task A4/Task 4.6 macOS provider tests, Task B3 manifest status tests, Task B4 checklist checks, and Task C1-C3 blocked/evidence formats.
4. **Acceptance marked pass from stale or missing evidence** - every closeout reads fresh command output and every evidence path exists and is tracked. Pinned to Task B3 output tests, Task B4 secret/evidence checks, and each closeout's fresh-run evidence log.
5. **Engine matrix or Worker boundary degraded to a single engine or simulated pass** - V8 absence returns `V8_PREBUILT_UNAVAILABLE` instead of falling back; R1 diff must be empty with a planted-bad probe; Worker L1 must be real on supported engines, L2 contract-only. Pinned to Task A1/A2/A5 tests in `docs/plans/_archive/mvp-phase4/PLAN.md`.

---

## Phase A — Phase 4 completion (delivered/archived 2026-12-18 with D44 blocked set; execution authority `docs/plans/_archive/mvp-phase4/PLAN.md`)

Phase A tasks map 1:1 to the remaining Phase 4 plan tasks. That plan owns exact file lists, interfaces and RED/GREEN steps.

### Task A1: Engine abstraction, Android V8 backend, and rquickjs lite demo

- **Authority**: `mvp-phase4` Task 4.3.
- **Depends on**: Task 4.1, Task 4.2 (complete).
- **Deliverables**: `ScriptEngine` / `ScriptEngineFactory` trait plus rquickjs backend; `crates/omnilet-jsengine-v8` with pinned `v8` version compatible with the locked pixi Rust toolchain (`pixi.toml` `>=1.97,<1.98`; verify with `pixi run rustc --version`); compile-time engine factory selection in `omnilet-abi`; `om_container_open` executes verified `app.js` and emits `OM_EVENT_READY`; shared fixtures `scripts/testlab/fixtures/engine_matrix/{business_api.js,expected.json}`; `mobile_lite` scenario; Android `standard`/`lite` Gradle flavors; provider variant support; `task-4.3.log` with locked version.
- **Verification**: host `pixi run cargo test -p omnilet-jsengine -p omnilet-jsengine-v8`; `pixi run rustc --version` recorded with the locked `v8` version; Android `standard` build/launch smoke on AVD; `mobile_lite` scenario on AVD (provider command created by Task 4.1/4.3 as specified in the phase plan); `pixi run cargo clippy --workspace --all-targets -- -D warnings`.
- **Blocked contract**: missing V8 prebuilt returns named `V8_PREBUILT_UNAVAILABLE` and non-zero; never falls back to rquickjs on the `standard` flavor. Unsupported lite target records the blocker and does not claim a demo.
- **Exit**: tests and smoke green, or explicit named blocked evidence recorded honestly.

### Task A2: Dual channels, unified setData, and Worker L1/L2 contract

- **Authority**: `mvp-phase4` Task 4.4.
- **Depends on**: Task A1.
- **Deliverables**: StructuredChannel JSON envelope and SharedRingBuffer v1 binary layout with semantic equality; unified `setData`; TS runtime helper/test-double consumer; patch apply/vtree diff; Worker L1 dedicated host thread + fresh engine via `ScriptEngineFactory` + bounded queues + `WORKER_CAPABILITY_DENIED`; L2 contract verified with test-double consumers; L3 absent from public API/header; `docs/modules/channels-workers.md`; `task-4.4.log`.
- **Verification**: `pixi run cargo test --workspace`; `pixi run pnpm -r test`; `pixi run cargo clippy --workspace --all-targets -- -D warnings`.
- **Exit**: both envelopes apply identical frames to the same final tree; wraparound/overflow/corruption errors named; worker overreach denied; files under 800 lines.

### Task A3: Android emulator E2E and `test-e2e-mobile` alias

- **Authority**: `mvp-phase4` Task 4.5.
- **Depends on**: Task A2.
- **Deliverables**: `scripts/testlab/mobile_e2e.py`; provider build/deploy/run/input/logcat/screenshot/reset; Android scenario installing the built APK, launching the real Activity, opening a signed package, asserting DOM/state/tap/storage/lifecycle; `pixi run test-e2e-mobile` alias with existence test; iOS returns blocked non-zero; missing adb/license returns `status: "blocked"` exit 3; `task-4.5.log`.
- **Verification**: `pixi run test-e2e-mobile --platform android`; `pixi run test-e2e-mobile --platform ios` (expected blocked on this host); `pixi run ci-all`.
- **Exit**: Android E2E green with logcat/screenshot evidence; missing-resource and assertion failures proven by tests.

### Task A4: iOS embedding, JSC glue, and TL-3 apple provider (macOS-gated)

- **Authority**: `mvp-phase4` Task 4.6.
- **Depends on**: Tasks A1-A3, and the real macOS resource or documented cloud Mac runner (C2).
- **Deliverables on Linux today**: provider/doctor tests that report `apple-local` not-applicable and `apple-remote` not-configured, plus the explicit blocked record; the `test-e2e-mobile --platform ios` blocked-JSON contract and alias remain owned and evidenced by Task A3 (consume its regression, do not duplicate it). On real macOS only: iOS demo host, WKWebView/JSC glue over the same C ABI, apple provider and mobile-ios scenario.
- **Verification**: on Linux `pixi run test-e2e-mobile --platform ios` returns blocked non-zero (Task A3 contract); on macOS `pixi run test-e2e-mobile --platform ios` green with evidence.
- **Blocked contract**: without a Mac resource this task stays blocked/unverified; the D44 blocked set (Global Constraints) stays unticked; do not use a Linux-VM macOS path.
- **Exit**: macOS verification evidence, or explicit blocked record that continues to Task A5 under D44.
- **Outcome (2026-12-24, D52-D54)**: delivered as `docs/plans/_archive/mvp-ios-host/PLAN.md`; `apple-local` + `mobile-ios` green on iPhone 16 / iOS 18.3 Simulator with engine jsc; evidence `docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json`; native macOS equivalent command `python3 scripts/testlab/mobile_e2e.py --platform ios` per D52 card 1; T4 real-device sampling remains pending.

### Task A5: R1 engine consistency, F2 mapping, and Phase 4 closeout

- **Authority**: `mvp-phase4` Task 4.7.
- **Depends on**: Tasks A1-A3; A4 verified or explicitly blocked per D44.
- **Deliverables**: `engine-consistency` runner/alias with existence test; three-engine fixture diff empty plus planted-bad probe non-zero; F2 mapping/check; module docs and checklist updates; `task-4.7.log` and closeout record listing verified versus blocked items; archive `mvp-phase4` by `git mv` after delivery record.
- **Verification**: `pixi run ci-all`; `pixi run cargo test -p omnilet-container permission`; `pixi run testlab run --provider linux-host --scenario permissions`; `pixi run cargo test -p omnilet-worker`; `pixi run engine-consistency` (created by this task); `pixi run test-int` (compiler integration tests only; does not cover permission/R2 evidence); applicable Android/iOS E2E commands.
- **Exit**: Android/contract/Worker evidence green; missing engines return blocked/non-zero; blocked iOS items explicit (D44); the D44 blocked set (Global Constraints) stays unchecked while Mac verification is absent.

---

## Phase B — Phase 5 MVP acceptance (gate opened 2026-12-18; Tasks 5.1-5.4 executed; delivered/archived 2026-12-24; execution authority `docs/plans/_archive/mvp-phase5/PLAN.md`)

### Task B0: Pre-gate review and user gate opening

- **Status (2026-12-18)**: review and one-by-one adjudication complete (8 cards all A, D46); plan header/authority/content updated; execution gate OPENED by user on 2026-12-18 (explicit start instruction).
- **Authority**: D42, roadmap Phase 5 gate, and `docs/plans/_archive/mvp-phase5/PLAN.md`.
- **Depends on**: Task A5 (or explicit Phase 4 closeout state) and user instruction.
- **Deliverables**: independent expert-panel review of `docs/plans/_archive/mvp-phase5/PLAN.md` against the roadmap and D42; one-by-one adjudication of any findings; plan header/authority updated; user explicitly opens the Phase 5 execution gate.
- **Verification**: review record in the plan; header execution-gate line updated only on explicit user go; `docs/plans/README.md` row synced.
- **Exit**: every review finding is adjudicated or explicitly accepted and recorded (with any required plan edits landed), the plan header/authority and index row are updated, and the user explicitly opens the Phase 5 execution gate; otherwise the gate stays NOT opened.
- **Blocked contract**: no Phase 5 task starts while the gate reads NOT opened, even if Phase 4 closes early.

### Task B1: Performance measurement harness (G1 baseline and blocked-aware G2)

- **Authority**: `mvp-phase5` Task 5.1.
- **Depends on**: Task B0.
- **Deliverables**: `scripts/perf_harness.py`, `scripts/test_perf_harness.py`, `scripts/perf_baselines.json`, `docs/modules/performance.md`, `pixi run measure-perf` alias; G1 lite baseline on fixed Linux x86_64 host with full environment metadata; G2/platform rows blocked/unverified; T3-sim rows labeled reference-only; thresholds never rewritten by the harness.
- **Verification**: harness tests for missing env field, missing platform/resource blocked non-zero, `referenceOnly: true` cannot pass, thresholds file unmodified; `pixi run measure-perf -- --profile lite --out docs/plans/mvp-roadmap/evidence/phase5/perf/g1-lite.json`; `pixi run ci-all`; `task-5.1.log`.
- **Exit**: actual numbers and gaps recorded; G1 lite thresholds `<50ms` cold start, `<15MB` memory, `<5MB` size delta stay exact; no fabricated G2 pass.

### Task B2: R3 golden whitelist and F3 red-line check set

- **Authority**: `mvp-phase5` Task 5.2.
- **Depends on**: Task B0.
- **Deliverables**: `scripts/check_goldens.py`; checked-in JSON whitelist keyed by path + sha256 + reason + approver/date; documented approval process; `pixi run check-goldens` alias; R1 (engine consistency), R2 (signature fail-closed) and R3 (golden whitelist) check commands, expected exit behavior and bidirectional red/green tests; no release-gate script or alias ownership (Task B3 owns composition).
- **Verification**: unwhitelisted diff exits non-zero; exact whitelisted diff passes; wrong hash/path/empty reason fails; env bypass attempt fails; planted-bad red and good green recorded for R3; `task-5.2.log` with `r1.json`/`r2.json`/`r3.json`; Task B3 separately tests missing/blocked suite handling in `release-gate`.
- **Exit**: no existing compiler golden updated without a whitelist entry and approval record; every red-line check can be observed failing and passing.

### Task B3: `accept-mvp` evidence manifest and output tests

- **Authority**: `mvp-phase5` Task 5.3.
- **Depends on**: Task B1, Task B2 (consumes perf/red-line evidence pointers).
- **Deliverables**: checked-in machine-readable evidence manifest keyed by stable checklist ids A1..G2; status enum `pass|unverified|blocked`; `accept_mvp.py`; B3 is the single owner of `scripts/release_gate.py`, the `release-gate` alias and its composition of the R1/R2/R3 checks from Task B2; aliases `accept-mvp` and `release-gate` with existence tests; initial honest manifest with current statuses; documented manifest format; `task-5.3.log`.
- **Verification**: one blocked/unverified entry, missing evidence path, wrong status, unknown/duplicate/missing id exits non-zero and never prints pass; all-21-pass fixture exits 0 and prints pass; checklist/manifest id mismatch fails; `release-gate` composes R1/R2/R3 checks and a missing/blocked suite returns non-zero; `pixi run pnpm -r test` / `pixi run cargo test --workspace` as applicable.
- **Exit**: output tests prove both non-zero blocked and zero all-pass; `accept-mvp` remains expected non-zero while open/blocked entries exist; never parses checklist markup wording (D24).

### Task B4: Security review, known-risk register, manual gates runbook, and closeout

- **Authority**: `mvp-phase5` Task 5.4.
- **Depends on**: Tasks B1-B3.
- **Deliverables**: `docs/governance/known-risk-register.md`; `docs/contracts/manual-acceptance.md` with A1/A2/T4 execution/evidence record formats; `scripts/test_known_risks.py`; secret-pattern scan; concrete security findings fixed or explicitly registered; checklist ticked only with fresh evidence; list of blocked/unverified entries; archived Phase 5 plan after delivery record.
- **Verification**: known-risk register fields/sections tests; manual entries missing execute/evidence fail; blocked/unverified entry never marked pass; secret scan bites planted fake token and finds none in repo; `pixi run ci-all`; `pixi run test-unit`; `pixi run test-int`; `pixi run test-ui-web` (as available); `pixi run test-e2e-container`; `pixi run release-gate`; `pixi run accept-mvp`; `task-5.4.log`.
- **Exit**: Phase 5 archives as delivered only when all 21 checklist entries pass with evidence and `release-gate`/`accept-mvp` pass; until then the plan stays active, the open/blocked/unverified list is recorded, and `accept-mvp` stays non-zero. On archive, roadmap/status/index are synchronized.

---

## Phase C — Platform and external-resource tracks (conditional, parallel to A/B)

Each track opens only when its trigger exists. Before that, it stays blocked/unverified in plans and acceptance manifests; no track may be replaced by a simulated or manual downgrade.

### Task C1: Windows host (Phase 1b / TL-2)

- **Trigger**: user supplies a licensed Windows image or a real/cloud Windows runner (D41 T1). Automatic download of Windows images is forbidden.
- **Scope**: TL-2 provider lane (`windows-runner` preferred or `qemu-windows` with user-provided licensed image), wry Windows/macOS host work from `docs/plans/container-core-wry/PLAN.md` and roadmap Task 1.3, WebView2 install, one UI/E2E scenario with screenshot, and a new round plan if the legacy draft plan does not cover the current interfaces.
- **Verification**: owning round plan's Windows provider/scenario commands created with existence tests; build/sync/install/run evidence tracked; missing resource returns blocked JSON non-zero.
- **Exit**: Windows host verified on real Windows; until then Phase 1b stays blocked and dependent acceptance entries stay unverified.

### Task C2: Apple host (Task A4 / TL-3)

- **Trigger**: confirmed real Mac or cloud Mac runner (D41 T2); provider-neutral `apple-local` / `apple-remote`, no vendor commitment.
- **Scope**: TL-3 provider, iOS demo host/JSC glue from Task A4, mobile-ios scenario; no Linux-VM macOS path.
- **Verification**: on real macOS only, `pixi run test-e2e-mobile --platform ios` green with tracked evidence; Mac absence keeps blocked JSON non-zero on Linux.
- **Exit**: macOS evidence unblocks A4 and iOS checklist entries (host R1/F2/F3 engine semantics was resolved via D49 Linux JSC); without it iOS entries remain blocked/unverified.
- **Outcome (2026-12-24, D52-D54)**: `apple-local` provider and `mobile-ios` scenario landed; iOS Simulator XCUITest evidence tracked at `docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json`; T4 real-device sampling stays pending/unverified.

### Task C3: Acceptance evidence gates A1 (renderer benchmark), A2, and T4

- **Trigger**: human execution with required external tools/devices or benchmark runs, using the runbook created by Task B4.
- **Scope**: A1 renderer-level performance benchmark (repurposed by D51; same fixture on own runtime vs WebView/CEF baseline); A2 browser matrix (Chrome/Firefox/Safari/Edge plus Windows/macOS/Linux desktop and install smoke); T4 real-device sampling template executed on real devices; T3-sim never ticks T4. WeChat DevTools sign-off is retired by D51.
- **Verification**: each gate's evidence record contains executor, date, environment, command/steps and output pointers per `docs/contracts/manual-acceptance.md`; missing record keeps entry `unverified` or `blocked`; A1 uses benchmark raw samples/reproducible record.
- **Exit**: only executed gates with evidence can become `pass`; otherwise they remain open and block release exit.

### Task C4: Testlab deferred slices (real VM lifecycle and cloud cache)

- **Trigger**: real qemu-kvm/ova lifecycle when Track T supplies a licensed image; cloud cache when a second host or CI runner needs shared artifacts.
- **Scope**: new round plan required (archived `testlab-unified-cli` is delivered and not reopened); when VM lifecycle starts, move VM image env/policy configuration into `environments.json` per code-review adjudication 1B; keep declared-only blocked contracts and fail-closed tests as baseline.
- **Verification**: new plan's acceptance suite and `pixi run ci-all`; real provider lifecycle evidence only from actual VM/OVA runs.
- **Exit**: triggered slice delivered or remains deferred; no fabricated VM pass.

### Task C5: Compile-side human-review tier (compile-slice1 A1) — retired by D51

- **Status**: retired (2026-12-23, D51): external mini-program targets, including WeChat output, are no longer product scope, so the WeChat DevTools human-review tier has no active trigger.
- **Scope if ever reopened by a new ruling**: execute the documented human review for `docs/plans/compile-slice1/PLAN.md`; machine-tier results stay as recorded; old WeChat artifact/runbook are historical evidence only.
- **Verification**: none while retired; reopening requires a new decision and tracked evidence.
- **Exit**: retired; not an open MVP gate.

### Task C6: Registered deferred items (non-critical backlog)

- Open items recorded in `.agents/memorys/status.md` (for example G7 container hardening, G5 crash-domain `WebviewEvent::Failed`, G3 DSL skeleton, U1 SDK self-upgrade strategy) remain tracked there with their triggers. They enter a round only through a new plan or explicit user authorization; this long-range sequence does not silently pull them into Phase 4/5 acceptance.

---

## Phase D — Post-MVP Track H: HMI self-draw renderer (requires new decision / gate)

Deferred by ruling (adjudication 1 A); the MVP checklist is unchanged. Opening Track H requires a new decision if MVP scope changes. D51 (2026-12-23) makes this track the B foundation (performance runtime) and prerequisite for the C industrial HMI/configuration wedge; A1 is the renderer-level benchmark gate. **Opened by D55 (2026-12-24) for Task D1 only**: D1 delivered/archived as `docs/plans/_archive/track-h-displaylist-v1/PLAN.md`; D2 delivered/archived as `docs/plans/_archive/track-h-d2-compiler-hmi-target/PLAN.md`; D3 delivered/archived as `docs/plans/_archive/track-h-d3-hmi-host-surface/PLAN.md` (host-surface slice on fixed Linux X11; adjudications 1-5 ruled 2026-12-25 A/A/A/A/A); D4 delivered/archived as `docs/plans/_archive/track-h-d4-font-shaping/PLAN.md` (real font loading/shaping/multilingual text on fixed Linux X11; adjudications 1-5 ruled 2026-12-25 A/A/C/A/A); D5 delivered/archived as `docs/plans/_archive/track-h-d5-dynamic-hmi/PLAN.md` (dynamic template subset, rquickjs lite HMI facade, key-path patch/channel ordering, tap events, full-frame DisplayList v3 + damage rects, web/HMI dynamic parity + fail-closed; adjudications 1-6 and re-review 1-6 ruled 2026-12-25 A/A/A/A/A/A each; execution gate opened 2026-12-25); D6 delivered/archived as `docs/plans/_archive/track-h-d6-partial-redraw/PLAN.md` (adjudications 1-6 and re-review 1-6 ruled 2026-12-25 A/A/A/A/A/A each; execution gate opened 2026-12-25); D7 input editing delivered/archived as `docs/plans/_archive/track-h-d7-input-text-edit/PLAN.md` (single-line `<input>`, logical focus/keyboard/IME editor, v3 caret/preedit, shared Web/HMI parity golden + `EDIT_SMOKE`; adjudications and re-review 1-6 A/A/A/A/A/A; execution gate opened 2026-12-25); local WebView OSR remains a separate later round.

### Task D1: DisplayList v1 and deterministic headless renderer proof

- **Status (2026-12-24, D55)**: delivered and archived as `docs/plans/_archive/track-h-displaylist-v1/PLAN.md`; Tasks 0-5 delivered (dependency preflight, DisplayList v1 11 tests, taffy layout, skia-safe CPU headless golden proof, pointer hit-test; hmi-render 13 tests); ci-all 23/23, accept-mvp pass; wgpu presentation, text/shaping and Renderer lifecycle extension slots remain D3/later.
- **Depends on**: explicit Track H opening decision (D55 satisfied).
- **Deliverables**: minimal-op DisplayList v1 contract; deterministic headless renderer proof using layout via taffy and wgpu/skia-safe backend (D1: skia-safe CPU raster); golden PNG comparison; input-injection tests.
- **Verification**: owning round plan tests; deterministic repeat-run screenshot proof; headless renderer golden verification.
- **Exit**: contract and headless renderer proven on fixed fixtures.

### Task D2: Compiler HMI target

- **Status (2026-12-25)**: delivered and archived as `docs/plans/_archive/track-h-d2-compiler-hmi-target/PLAN.md`; Tasks 1-5 delivered (DisplayList v2 ops/5x7 ASCII fallback, `hmi` static compiler target with diagnostics 215-219, integer-px TS layout oracle, static semantic parity + cross-language golden decode); displaylist 27 tests, hmi-render 23 tests, compiler 235 tests, ci-all 23/23, accept-mvp pass; evidence `docs/plans/_archive/track-h-d2-compiler-hmi-target/evidence/d2.log`.
- **Depends on**: Task D1.
- **Deliverables**: compiler target emitting DisplayList and the shared semantic test set against standard mode.
- **Verification**: semantic fixture parity with standard-mode outputs; owning round plan tests.
- **Exit**: compiler produces DisplayList outputs validated by shared semantic tests.

### Task D3: HMI host surface and local WebView OSR

- **Status (2026-12-25)**: delivered and archived as `docs/plans/_archive/track-h-d3-hmi-host-surface/PLAN.md`; Tasks 0-6 delivered (wgpu 31.0.1/winit 0.30.13/pollster 1.0.3 preflight, incremental lifecycle slots + surface error mapping, deterministic CPU raster to wgpu offscreen parity with padded readback, X11 window surface smoke 360x240, input/IME/accessibility logical models, docs/evidence closeout); displaylist 27 tests, render 2, hmi-render 33, hmi-host 29 (21 default + 8 explicit ignored adapter tests on llvmpipe Vulkan), compiler 235, clippy workspace clean, ci-all 23/23, accept-mvp pass; evidence `docs/plans/_archive/track-h-d3-hmi-host-surface/evidence/d3.log`; fonts/shaping, WPE/WebView2 OSR, Wayland/Windows/macOS surfaces, OS IME/AT-SPI remain blocked later rounds.
- **Depends on**: Tasks D1-D2.
- **Deliverables**: HMI host surface/input/IME/accessibility basics; local WebView OSR (WPE on Linux, WebView2 Composition on Windows) as a separate slice.
- **Verification**: owning round plan UI/input/OSR tests on supported hosts; unsupported platforms blocked.
- **Exit**: Track H host surface verified or its remaining platform gaps explicitly blocked.

### Task D4: Real fonts, text shaping, and multilingual text

- **Status (2026-12-25)**: delivered and archived as `docs/plans/_archive/track-h-d4-font-shaping/PLAN.md`; Tasks 0-7 delivered (DisplayList v3 `DrawTextV3` tag 9 with v2 5x7 fallback kept, bundled OFL Noto Sans CJK SC default font + explicit font registry without system scan, cosmic-text 0.19.0 explicit-database shaping, Skia CPU glyph raster, compiler v3 UTF-8 emission + regenerated goldens, host GPU/X11 `FONT_SMOKE font=default`); displaylist 33 tests, render 2, hmi-render 47, hmi-host 32 (22 default + 10 explicit ignored adapter tests on llvmpipe Vulkan), compiler 241, clippy workspace clean, ci-all 23/23, accept-mvp pass; evidence `docs/plans/_archive/track-h-d4-font-shaping/evidence/d4.log`; CSS fonts/manifest registration/subsetting, WPE/WebView2 OSR, Wayland/Windows/macOS, OS IME/AT-SPI, dynamic HMI semantics remain blocked later rounds.
- **Depends on**: Tasks D1-D3.
- **Deliverables**: real font loading, deterministic shaping/multilingual rendering, v3 tagged text contract, compiler/rendering/host proof; later rounds cover paragraphs/OS IME/OSR/non-X11 surfaces.
- **Verification**: owning round plan tests, golden PNGs and X11 smoke evidence on fixed Linux host.
- **Exit**: real text renders deterministically from compiler to host with explicit font policy and evidence; blocked gaps explicitly recorded.

### Task D5: Dynamic HMI semantics, events, and incremental updates

- **Status (2026-12-25)**: delivered and archived as `docs/plans/_archive/track-h-d5-dynamic-hmi/PLAN.md` (evidence `docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log`; adjudications and re-review 1-6 A/A/A/A/A/A; dynamic template subset + `index.hmi.js`, rquickjs lite HMI runtime facade, patch/channel seq/view_seq transactional session, tap-only ordered events, full-frame DisplayList v3 + damage rects, web/HMI jsdom parity golden, fixed Linux X11 `DYNAMIC_SMOKE`; all gates green).
- **Depends on**: Tasks D1-D4.
- **Deliverables**: compiler dynamic template subset and HMI page JS emission, host rquickjs runtime/event/patch session, dynamic layout and damage rects, web/HMI dynamic parity fixture, fixed Linux X11 smoke evidence; later rounds cover partial pixel rasterization/performance, richer input events, non-X11 hosts/OSR.
- **Verification**: owning round plan tests, dynamic parity golden, X11 smoke evidence, unchanged D1-D4 goldens.
- **Exit**: dynamic HMI single-page flow renders and updates deterministically from compiler to host with semantic parity and explicit blocked gaps.

### Task D6: Damage-rect partial redraw and renderer performance baseline

- **Status (2026-12-25)**: delivered and archived as `docs/plans/_archive/track-h-d6-partial-redraw/PLAN.md` (evidence `docs/plans/_archive/track-h-d6-partial-redraw/evidence/d6.log`; adjudications and re-review 1-6 A/A/A/A/A/A; PixelFrame partial CPU raster, DynamicSession integration, GPU persistent partial upload, exact one-shot damage state, byte parity, fixed-X11 `PARTIAL_SMOKE`, record-only baseline JSON+md; hmi-render 63, hmi-host 50 default + 15 ignored, ci-all 23/23, accept-mvp pass).
- **Depends on**: Task D5.
- **Deliverables**: partial CPU raster and GPU persistent-texture partial upload, safe fallback/stats, X11 smoke evidence, reproducible record-only performance baseline; later rounds cover OS partial present, caches, richer inputs, non-X11 hosts/OSR.
- **Verification**: owning round tests, GPU offscreen parity, X11 smoke exact output, D1-D5 goldens unchanged, record-only baseline evidence.
- **Exit**: partial redraw proven byte-identical with safe fallback and baseline recorded; no hard performance threshold is claimed.

### Task D7: HMI input controls, focus/keyboard/IME logical model, and Web/HMI parity

- **Status (2026-12-25)**: delivered and archived as `docs/plans/_archive/track-h-d7-input-text-edit/PLAN.md` (evidence `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log`; adjudications and re-review 1-6 ruled 2026-12-25 A/A/A/A/A/A each; execution gate opened 2026-12-25; single-line `<input>` + one-way `value`/`placeholder`, normalized `{ type, value }` input/confirm/focus/blur events, logical focus/keyboard/IME editor on fixed Linux X11, DisplayList v3-composed input/caret/preedit, shared Web/HMI semantic golden + fixed-X11 `EDIT_SMOKE`; compiler 267, hmi-render 69, hmi-host 61 default + 15 ignored, ci-all 23/23, accept-mvp pass; no OS IME/winit/AT-SPI/shortcuts).
- **Depends on**: Task D6.
- **Deliverables**: compiler/Web input subset and DOM event/focus retention, dynamic input layout/render via existing v3 ops, logical editor/focus/IME model, runtime payload + transactional session integration, shared parity fixture/golden, seven-line X11 smoke, living `docs/modules/hmi-input.md`.
- **Verification**: compiler tests, hmi-render/hmi-host tests, shared parity golden, `EDIT_SMOKE` exact seven-line order, D1-D6 golden hashes unchanged, ci-all 23/23, accept-mvp pass.
- **Exit**: single-line logical input editing and Web/HMI semantic parity proven on fixed Linux X11; real OS IME/AT-SPI/shortcuts explicitly remain non-goals for later host rounds.

### Task D8: Real host input wiring (winit/X11 keyboard, IME, focus)

- **Status (2026-12-27)**: delivered and archived as `docs/plans/_archive/track-h-d8-host-input/PLAN.md` (evidence `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`; adjudications 1-6 A/A/A/A/A/A, panel findings 1-8 A/A/A/A/A/A/A/A, re-review R1-R3 A/A/A; execution gate opened 2026-12-27; platform-neutral `HostInputAdapter` + thin `WinitInputState` edge, `DynamicSession::blur_input`, focus-driven IME enable/area, guarded XTEST-injected fixed-X11 smoke appending exact eighth `HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1` line; hmi-host 75 default + 15 ignored, ci-all 23/23, accept-mvp pass; real OS IME service/candidate window and caret-x geometry remain follow-up non-goals).
- **Depends on**: Task D7.
- **Deliverables**: `host_input` adapter + winit edge, session blur operation, unit/integration tests, fixed-X11 XTEST smoke with `HOST_INPUT_SMOKE`, living module docs/evidence.
- **Verification**: adapter/bridge tests, fixed-X11 smoke eight lines (seven unchanged + appended), D1-D7 goldens unchanged, workspace tests/clippy, ci-all 23/23, accept-mvp, language-gate, memory budget.
- **Exit**: real X11 pointer/keyboard/window-focus events route through winit into the D7 editor and session with exact smoke state; OS IME service/candidate window, caret-x geometry, clipboard/selection/undo remain non-goals for later rounds.

### Task D9: Real X11 IME service, candidate window, and caret-x geometry

- **Status (2026-12-27)**: delivered and archived as `docs/plans/_archive/track-h-d9-real-ime-caret/PLAN.md` (evidence `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`; adjudications 1-6 A/A/A/A/A/A and panel findings F1-F6 A/A/A/A/A/A; execution gate opened 2026-12-27; Task 0/1 probe measured winit XIM + system ibus/libpinyin preedit/commit/candidate and service-restart lifecycle; tracked engine save/switch/restore wrapper, shared renderer caret query/pixel helper, caret-marker area with change-only updates, D8 lifecycle policy preserved, fixed-X11 nine-line smoke appending exact `IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact` with `IME_CANDIDATE` screenshot evidence; hmi-render 72, hmi-host 78 default + 15 ignored, workspace tests/clippy/goldens green, ci-all 23/23, accept-mvp pass; preedit internal composition cursor, exact candidate placement assertion, direct IBus/custom candidate, non-X11 hosts and AT-SPI remain follow-up non-goals).
- **Depends on**: Task D8.
- **Deliverables**: shared caret query API, caret-marker IME area actions/tests, real ibus/libpinyin smoke stage + ninth `IME_SMOKE` line + candidate screenshot evidence, documented XIM/lifecycle boundaries, living docs/evidence.
- **Verification**: hmi-render/hmi-host caret and adapter tests, fixed-X11 nine-line smoke with system ibus/libpinyin and candidate screenshot evidence, D1-D8 goldens/contracts unchanged, workspace tests/clippy, ci-all 23/23, accept-mvp, language-gate, memory budget.
- **Exit**: real ibus/libpinyin preedit/commit and candidate-window presence verified through the winit XIM path with exact caret-x IME area updates; exact preedit internal cursor geometry and candidate placement assertion remain follow-up non-goals.

### Task D10: Input editing closure (selection, pointer drag, undo/redo)

- **Status (2026-12-27)**: delivered and archived as `docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md` (adjudications 1-5 A/B/A/A/A, panel re-review pass; execution gate opened per user start authorization; evidence `docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log`). Scope delivered: single-line selection with keyboard + pointer click/live drag, per-input coalesced bounded undo/redo, minimal shortcuts (Ctrl+A/Z/Y, Ctrl+Shift+Z, Shift+movement) with Ctrl+C/X/V no-op, existing DisplayList v3 selection highlight, and fixed-X11 tenth `EDIT_CLOSURE_SMOKE` line; system/internal clipboard, word movement/deletion, configurable keybinding layer, multiline, AT-SPI deferred.
- **Depends on**: Task D9.
- **Deliverables**: renderer selection/hit-test geometry, editor/session selection and per-input history, adapter pointer drag and minimal shortcut mapping, selection highlight via existing v3 ops, tests, fixed-X11 tenth-line smoke + evidence, living docs.
- **Verification**: hmi-render/hmi-host tests, D1-D9 goldens/contracts unchanged, fixed-X11 ten-line smoke, workspace tests/clippy, ci-all 23/23, accept-mvp, language-gate, memory budget.
- **Exit**: single-line selection and undo/redo proven end to end on fixed X11; clipboard, word movement and multiline remain follow-up non-goals.
### Task D11: Input editing follow-up (keymaps, word editing, clipboard)
- **Status (2026-12-27)**: delivered and archived as `docs/plans/_archive/track-h-d11-scope/PLAN.md` (adjudications 1-2 A/A: scope = input editing follow-up, fallback = trigger-aware product-first; detailed Tasks 0-5 and test/acceptance review pass; execution gate opened per user start authorization; evidence `docs/plans/_archive/track-h-d11-scope/evidence/d11.log`). Delivered: internal/system clipboard with X11 CLIPBOARD/UTF8_STRING backend, deterministic word movement/deletion, configurable programmatic keybinding layer with Chord winit edge, eleventh fixed-X11 `EDIT_FOLLOWUP_SMOKE` line; persisted keybinding config, rich clipboard formats, multiline and non-X11 hosts remain non-goals.
- **Depends on**: Task D10.
- **Deliverables**: keymap/word/clipboard contracts and tests, winit Chord + adapter routing, X11 clipboard backend, `InputFollowupStage`/guarded XTEST sequence/eleventh-line smoke + evidence, living docs.
- **Verification**: hmi-host keymap/word/session/adapter tests (110 default + 15 ignored), workspace 334 passed + 15 ignored, D1-D10 goldens/parity unchanged, clippy, ci-all 23/23, accept-mvp, language-gate, memory budget, exact eleven-line fixed-X11 smoke three times.
- **Exit**: word editing, configurable keymaps and clipboard proven end to end on fixed X11; fallback order for future Track H work: HMI-Renderer consumer on design-partner/demo trigger, else binary-envelope performance, winmac-wry last until Windows/macOS runners/resources confirmed.

### Task D12: HMI gallery consumer demo (demo trigger)

- **Status (2026-12-28)**: delivered and archived as `docs/plans/_archive/hmi-gallery-demo/PLAN.md` (adjudications 1-6 C/A/A/A/A/A; Tasks 0-7; evidence `docs/plans/_archive/hmi-gallery-demo/evidence/gallery.log`). Delivered: `crates/omnilet-gallery` single-window demo via `./omnilet.sh gallery` (native top bar, whole-body Native/Web switch, 7-section same-source gallery, CEF OSR early boot, probed Vulkan/OpenGL backends with disabled reasons, independent per-mode state), fixed-X11 `--check` + 3x `--smoke` exact lines + per-backend smokes green; workspace 370 passed + 15 ignored, compiler 269, ci-all 23/23, accept-mvp pass. Next fallback: binary-envelope performance, then winmac-wry until runners/resources confirmed; WebGL/WebGPU/Metal/Direct3D and cross-mode state sync remain deferred by ruling.

### Task D13: HMI renderer backend architecture (D66, staged)

- **Status (2026-12-30)**: architecture adopted by user ruling D66; staged roadmap in `docs/plans/hmi-backend-architecture/PLAN.md` (execution gate NOT opened); Phase 1 executable plan delivered/archived as `docs/plans/_archive/hmi-cpu-scene-index/PLAN.md` (2026-12-30; Tasks 1-3 green; record-only CPU baseline evidence `_archive/hmi-cpu-scene-index/evidence/cpu-scene-baseline.json`); D67 (2026-12-30) records the CPU target scenario and defers Phase 2 GPU primitive work/trigger-gated; CPU shaping cache landed (evidence `docs/plans/hmi-backend-architecture/evidence/shaping-cache-baseline.*`). Three layers: CPU reference backend (Qt Graphics View-inspired scene/item/spatial-index/dirty-viewport semantics, retaining skia-safe CPU raster as default/reference/fallback), optional GPU accelerator (QML Scene Graph-inspired batching/atlas/render-thread snapshot on wgpu after a measured probe), and a separate embedded/MCU profile (Slint-inspired no_std tiny software renderer; STM32-class only after a concrete board/RAM/display ruling). Embedded Linux no-GPU presentation and MCU are deferred gates with explicit triggers; current runtime behavior is unchanged.
- **Exit**: Phase 1 CPU scene/index/dirty foundation and Phase 2 GPU probe/decision delivered under their own gates; embedded/MCU remain blocked until their triggers; tracked design `docs/modules/hmi-backend-architecture.md`.

---

## Dependency graph

Task `Depends on` fields in this plan are authoritative; update this diagram whenever a dependency changes.

```text
Phase A (delivered/archived 2026-12-18; D44 blocked set recorded):
  Baseline (Phase 4 Tasks 4.1-4.2 + testlab D45 delivered) -> A1 -> A2 -> A3 -> A5
  A3 -> C2 (uses the A3 alias) -> A4 (also needs A1-A3); A4 (blocked per D44) -> A5
  Delivered: A1-A3, A5; blocked: A4 (iOS/JSC/TL-3); Android standard V8 later green via source build + AVD E2E; R1/F2 later green via D49 host Linux JSC (iOS glue blocked)

Phase B:
  A5 -> B0 -> B1 -> B3 -> B4 -> MVP acceptance (accept-mvp / release-gate)
  A5 -> B0 -> B2 -> B3
  B1 -> B3 (evidence); B2 -> B3 (R1/R2/R3 check commands)

Phase C/D (conditional / post-MVP):
  C1 (Windows resource) -> feeds platform/acceptance rows
  B4 -> C3 (runbook) -> feeds checklist status (never auto-pass)
  C4/C5/C6 -> independent triggers, not on the critical path
  D1 -> D2 -> D3 -> D4 -> D5 -> D6 -> D7 (delivered/archived 2026-12-25) -> D8 (delivered/archived 2026-12-27) -> D9 (delivered/archived 2026-12-27) -> D10 (delivered/archived 2026-12-27) -> D11 (delivered/archived 2026-12-27) -> post-MVP Track H (new decision / gate)
```

## Program acceptance

Per-phase acceptance commands stay owned by the phase plans; this sequence is complete only when (note: `release-gate` and `accept-mvp` are contract targets until Task B3 creates those aliases; before then only `ci-all` exists):

```bash
pixi run ci-all
pixi run release-gate   # created by Task B3
pixi run accept-mvp     # created by Task B3
```

- Phase A exit: Tasks A1-A3 and A5 evidenced; `pixi run ci-all` green; A4 either verified on macOS or explicitly blocked/unverified with no iOS boxes ticked.
- Phase B exit: Tasks B0-B4 complete; `release-gate` wired to R1/R2/R3 + automated acceptance surface; `accept-mvp` exits 0 and prints pass only when all 21 checklist entries have fresh evidence; otherwise it stays non-zero with the blocked/unverified list recorded.
- Phase C exit per task: only real resources/human execution unlock pass; missing resource keeps blocked/unverified and blocks release exit.
- Phase D exit per task: only after a new Track H decision/gate; never changes MVP scope retroactively.
- Program release exit: all 21 MVP checklist entries pass with evidence, release candidate built and clean-environment install/upgrade/rollback evidenced, gates and perf baselines green. Any blocked entry means the program is not at release exit, not that the checklist is satisfied.

## Out of scope

- New engine or stack decisions (stack decisions closed; D5/D3/D39 remain authority).
- Widening the frozen `WebViewBackend` trait or C ABI v1 exports without a new ruling.
- HMI full self-draw before the Track H decision (post-MVP per adjudication 1 A; D51 makes it the B foundation/C prerequisite but does not open it before the gate).
- Cloud cache or real VM lifecycle work before their triggers; reopening the archived `testlab-unified-cli` plan.

## Adjudication record (2026-12-18, user-adjudicated one by one)

Expert-panel review of this plan (2026-12-18, 5 roles sequential) produced 10 findings and 1 conflict; all 10 were presented one at a time with web-searched decision lenses and ruled by the user:

| # | Decision | Ruling | Key note |
|---|---|---|---|
| 1 | Release-gate ownership cycle between B2/B3 | **A** | B3 owns `release_gate.py`/`release-gate` and composition; B2 supplies only R1/R2/R3 check commands and tests |
| 2 | Phase 5 archive gate | **A** | Archive as delivered only when all 21 checklist entries pass and `release-gate`/`accept-mvp` pass; otherwise stay active with blocked list |
| 3 | A4/A3 iOS blocked-contract ownership and A4 dependencies | **A** | A3 owns alias and Linux blocked contract; A4 depends A1-A3 + C2 and keeps macOS provider/host work (resolves conflict C1) |
| 4 | Rust version constraint in plans | **A** | Follow `pixi.toml` locked `>=1.97,<1.98`; verify with `pixi run rustc --version`; sync Phase 4 Task 4.3 |
| 5 | Nonexistent Task A0 reference | **A** | Reference Baseline + A5/B4 closeout index sync instead of A0; no new task |
| 6 | A4 blocked list vs D44 | **C** | Keep one D44 blocked-set definition in Global Constraints; A4/A5 reference it; sync Phase 4 Task 4.6 wording |
| 7 | Dependency graph mismatch | **A** | Redraw ASCII graph from task Depends on fields and state they are authoritative; fix missing edges |
| 8 | "latest commit" baseline wording | **A** | Reword to baseline commit `4d99514` before this plan landed |
| 9 | B0 Authority/Exit and future alias commands | **A** | Add B0 Authority/Exit criteria and annotate Program acceptance commands as created by Task B3 |
| 10 | `test-int` scope in A5 verification | **A** | Keep `test-int` with explicit note it is compiler integration tests only and does not cover permission/R2 evidence |

Open items: none.

## Self-review (writing-plans)

| Check | Result | Confirmation |
|---|---|---|
| Every spec requirement maps to a task or is named in a non-goal | Pass with program-level note | Remaining roadmap Phases 4/5 map 1:1 to Tasks A1-A5/B1-B4; conditional tracks map to C1-C6; post-MVP Track H maps to D1-D3 and Out of scope states the boundaries. |
| Every task has a test that fails first | Pass with program-level note | This is a sequencing document; A/B tasks inherit exact RED/GREEN steps from archived `mvp-phase4/PLAN.md` and `mvp-phase5/PLAN.md`, and each task lists verification commands plus a blocked/failure condition; B0 has a review/gate check. |
| Every Produces name appears in a later Consumes | Pass | Task dependencies and Dependency graph name A1 -> A2 -> A3 -> A5 -> B0 -> B1/B2 -> B3 -> B4; A3 -> C2 -> A4 -> A5; B4 -> C3; C4/C5/C6 and D1-D3 note triggers. |
| Every command in a verification step is a real task in `pixi.toml` (or created by its owning task with an existence test) | Pass with explicit staging | Existing commands: `ci-all`, `cargo test`, `cargo clippy`, `pnpm -r test`, `testlab-accept`, `testlab run`, `testlab provider`, `test-int`, `test-unit`, `test-ui-web`, `test-e2e-container`. Future aliases (`engine-consistency`, `measure-perf`, `check-goldens`, `accept-mvp`, `release-gate`, `test-e2e-mobile`) are marked created by their owning tasks with existence tests per Global Constraints. |
| No step decides nothing; plan does not write code | Pass | Each task cites its owning phase plan and states deliverables, verification, blocked contract, exit; no implementation bodies. |
| Global Constraints carry exact values | Pass | D11 pixi, D33/C4 English-only, C2 glyph ban, D28 plan shape, PIT-17 evidence, file 800-line cap, no `unwrap()` outside tests, clippy `-D warnings`, D41/D44/T3-sim/T4 rules, D42 thresholds copied verbatim. |
| Review Focus lines each pinned to an owning test | Pass | Five focus items name their owning tasks/checks: Baseline/A5/B4, B0, A3/A4/B3/B4/C1-C3, B3/B4/closeout logs, A1/A2/A5. |
| Duplicate-authority risk | Pass | Header names `mvp-roadmap` as program authority and phase plans as execution authority; this file only sequences remaining work and adds no ruling. |
