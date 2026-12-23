# Plan — mvp-roadmap (MVP delivery roadmap and multi-platform test lab)

> Status: ▶ active | opened 2026-12-17 | rev 22 revised 2026-12-23 (Phase 4 delivered/archived with D44 blocked set; Phase 5 gate opened, Tasks 5.1-5.4 executed, closeout blocked with 4 open entries; G2 measured per D47; F1 scoped per D48; R1/F2/F3 green per D49; A2 closed per D50; D51 retired external mini-program targets and repurposed A1 to renderer-level benchmark)
> Goal: sequence the remaining MVP work into phase-gated vertical slices, each with automated unit / integration / UI / E2E acceptance and explicit manual gates, plus a staged multi-platform simulation test lab.
> Attachments: none for the program. Each phase opens its own `docs/plans/<phase-slug>/PLAN.md` with files, interfaces, TDD steps, and the exact verification commands before that phase starts.
> Rulings: D36 — MVP roadmap cards 1-4 (A / C / A / C) plus accepted provider-based two-tier test lab architecture; D37 — Phase 2 pre-phase adjudications, seven cards all A (2026-12-17, user-adjudicated one by one); D38 — Phase 3 pre-phase adjudications, seven cards all A (2026-12-17, user-adjudicated one by one); D39 — Phase 4 pre-phase adjudications, four cards all A (2026-12-17, user-adjudicated one by one); D40 — Phase 4 C ABI v1 host-to-core event dispatch supplement to D39 card 3 (2026-12-17, user ruling A); D41 — Track T kickoff Windows provider/license and macOS resource policies, two cards all A (2026-12-17, user-adjudicated one by one); D42 — Phase 5 pre-phase adjudications, three cards all A (2026-12-17, user-adjudicated one by one); D43 — Phase 4 plan detail adjudications, three cards all A (2026-12-17, user-adjudicated one by one); D44 — Phase 4 blocked-closeout rule (2026-12-17, user ruling A); D51 — positioning revision (2026-12-23, user ruling after strategy discussion: external mini-program targets retired; A1 repurposed to renderer-level performance benchmark; B/C/D focus); full tables below.
> Scope note: this is a multi-system program roadmap, not a single-round executable plan. Per the writing-plans scope rule, each phase is its own round; the program file records phase boundaries, rulings, acceptance contracts, and cross-phase risks.
> Revision history: rev 2 added the writing-plans header, Review Focus and ruling table; rev 3 applies independent review fixes (D36 ledger cite, D2/F2/R3 coverage, C2 timing, blocked contract, Track T ownership, single harness owner, pinned tests); rev 4 integrates D37 rulings into Tasks 2.1-2.4, acceptance, risks and exit criteria, updates the delivered baseline, and records the re-review; rev 5 integrates D38 Phase 3 pre-phase rulings into the adjudication table, deferred list and Task 3.0, keeping the Phase 3 execution gate closed; rev 6 records Phase 3 delivery (console + full-chain E2E) and updates the baseline/gates; rev 7 integrates D39 Phase 4 pre-phase rulings into the adjudication table, deferred list, Task 4.0 and Task 4a/4b notes, keeping the Phase 4 execution gate closed; rev 8 records D40 supplement (minimal `om_container_post_event` export) resolving Phase 4 expert-panel conflict C1; rev 9 records D41 Track T Windows/macOS policies and updates the deferred/open lists; rev 10 records D42 Phase 5 pre-phase rulings and the Phase 5 plan draft; rev 11 records D43 Phase 4 detail rulings (Android toolchain pins, SharedRingBuffer v1, Worker L1 execution model); rev 12 records D44 explicit blocked/unverified iOS closeout rule. rev 13 opens the Phase 4 execution gate for Task 4.1; rev 14 records Phase 4 Task 4.7 delivery and archival with the D44 blocked/unverified list (rquickjs/V8 parity green, JSC blocked, R1/F2/B1/B2/B4 open). rev 15 records Phase 5 gate opening and Tasks 5.1-5.4 execution; Phase 5 stays active with blocked/unverified list (R1/JSC, iOS, Android V8, G1 memory 21.875MB > 15MB, G2 blocked, manual gates unverified). rev 16 records the G1 child-RSS measurement correction (GNU time wait4; G1 now passes 1.629ms/4.488MB/1797128B, thresholds unchanged) and current 10 open entries. rev 17 records B0 fresh dev-shell verification (unsigned load, CDP port, 432.4ms watch reload) and current 9 open entries. rev 18 records D47 G2 standard V8 baseline measurement/backfill (6.319ms cold start, 17.223MB memory, 50312032B size delta; gaps recorded) and current 8 open entries. rev 19 records D48 F1 local T1 gates scoped as CI (fresh test-unit rc=0; ci.yml runner-unverified risk) and current 7 open entries. rev 20 records D49 host Linux JSC backend making R1/F2/F3 green (three-engine diff empty, planted-bad exit 1; iOS glue still blocked) and current 5 open entries. rev 21 records D50 A2 closure on automated browser matrix + Linux desktop evidence + documented unavailable hosts, and current 4 open entries. rev 22 records D51 positioning revision (external mini-program targets retired; own runtime/Web target kept; B performance foundation, C industrial HMI/configuration wedge, D one runtime across OS/hosts; A1 repurposed to renderer-level performance benchmark) and current 4 open entries (A1 unverified; B1/B2/B4 blocked).
> Execution gate: **Phase 2 delivered** (opened 2026-12-17); **Phase 3 delivered** (opened 2026-12-17; plan archived at `docs/plans/_archive/mvp-phase3/PLAN.md`); **Phase 4 delivered** 2026-12-18 with D44 blocked/unverified items recorded (plan archived at `docs/plans/_archive/mvp-phase4/PLAN.md`); Phase 5 execution gate OPENED by user 2026-12-18; Tasks 5.1-5.4 executed; Phase 5 remains active with blocked closeout (not archived).

## Baseline (measured 2026-12-17)

- Contract crates and Linux CEF backend (T1-T11) are green; package signing verifies six tamper shapes and rejects them (MVP C3).
- Compiler slice 1 machine tiers are green; D51 (2026-12-23) retired external mini-program targets (WeChat output) and repurposed A1 from the WeChat DevTools human sign-off to a renderer-level performance benchmark (open); WeChat-target cleanup remains a follow-up implementation slice.
- Compiler slice 2 (web + container closed loop) is machine-green: vitest 235/235, Playwright real-Chromium browser tier 6/6, container `LOADED probe=OK`; archived 2026-12-17 (residual T4 browser matrix remains in `mvp-checklist`).
- Gate chain: `pixi run ci-all` is 0 red / 23 check tasks. `.github/workflows/ci.yml` has never executed on a real runner; the remote is Gitee (`origin`), not GitHub.
- Delivered: Phase 0 (closeout, acceptance aliases, clean-env gate, testlab doctor), Phase 1 (CEF native window host B0, testlab `linux-host` UI/E2E harness, T4 human visual check), Phase 2 (signed appId + P3 permission lane, P2 update/rollback, P1 distribution + G6 floor, D2 sandbox), Phase 3 (D38 console auth/ops, sign-only service, review/canary, audit, React UI, container HTTP update, full-chain E2E; Phase 1b stays blocked/UNVERIFIED), and Phase 4 delivered 2026-12-18 with D44 blocked/unverified list (Android lite embedding + E2E, C ABI v1, engine abstraction, dual channels/setData, Worker L1/L2 contracts, engine runner/R1/F2 mapping; Phase 4b/iOS/JSC remain blocked; Android standard V8 later verified green on AVD via local source build, `docs/plans/mvp-roadmap/evidence/phase5/android-v8/`).
- Not implemented / blocked: iOS embedding and JSC platform glue (B1/B2), full HMI renderer (Track H post-MVP; needed for B/C positioning), mobile UI and E2E on real devices (T4 pending); A1 renderer-level benchmark open per D51. G2 standard V8 baseline measured/locked per D47; R1/F2/F3 engine semantics green via host Linux JSC per D49 (iOS platform remains blocked); F1 local T1 scoped as CI per D48.

## Global constraints

- All commands go through `pixi run` (D11 single environment source).
- Tracked docs are English-only (D33/C4); no circled-number glyphs (C2).
- Every task follows TDD (RED -> GREEN -> refactor) and ends with its layer tests green.
- A new gate or script must prove it can bite: one planted-red sample and one green sample recorded as evidence.
- Evidence belongs under `docs/plans/<slug>/evidence/` (never gitignored, PIT-17); ephemeral VM disks/caches stay in a gitignored cache directory.
- Platform claims carry a tier label: T1 unit, T2 integration, T3 E2E, T3-sim (VM/emulator simulation, defined in `docs/contracts/test-matrix.md`), T4 real-device/manual. T3-sim never ticks a T4 box.
- No feature is "done" because it compiles; it is done when its acceptance command and evidence exist.
- Memory write-back follows C9; no ledger is appended without checking headroom (PIT-21).
- Command availability: existing acceptance commands (`pixi run ci-all`, `pixi run test`, `pixi run pnpm --dir compiler exec playwright test`) are real today. Commands named in future task surfaces and phase acceptance blocks are contracts introduced by Task 0.4 or by the owning task; the introducing task must add the `pixi` entry and an existence check before its own acceptance is green.
- Blocked contract: any blocked/skipped/unverified provider, machine, or platform must report `status: "blocked"` in JSON and exit non-zero (or use a dedicated non-pass sentinel); a green exit code with "blocked" text is forbidden. `accept-mvp` consumes the blocked status and never prints pass for it.

## Review Focus

Five failure modes the roadmap implies but individual tasks could miss. Each is pinned to an owning task's test:

1. **Silent pass when a platform/provider or machine is missing** - a missing capability or unavailable Windows/macOS runner must return blocked/unverified, never a green result. Pinned to Task 1.2 failure assertions and Track T TL-0 `doctor` capability tests (missing provider = explicit blocker).
2. **Window or development path bypassing signed-package verification** - opening an unpacked directory must be an explicit dev-only flag and a tampered/unsigned package must still fail closed in window mode. Pinned to Task 1.2 tamper/missing-manifest failure-injection tests and Task 2.1 permission matrix.
3. **UI/screenshot assertions that flake or hide regressions** - fixed viewport/fonts/scale/clock, bounded waits, and a repeat-run determinism check must precede any screenshot baseline gate. Pinned to Task 1.2 deterministic screenshot test (repeat runs must match baseline).
4. **A new gate or command that cannot bite or does not exist** - every new `pixi` task must be listed by `pixi task list`, and every new gate must demonstrate one planted-red + one green sample before acceptance. Pinned to Task 0.4 task-existence test and per-gate planted-red evidence in the owning tasks.
5. **Evidence or plan state drifting out of date** - evidence must live under tracked `docs/plans/<slug>/evidence/`, phase closeout must update the plan index/status in the same commit, and `accept-mvp` must print evidence pointers or an explicit open status, never a fabricated pass. Pinned to Task 0.5 evidence-path check, per-phase closeout tasks, and Phase 5 `accept-mvp` output test.
6. **A resolved pre-phase ruling silently not implemented or widened** - every D37 card maps to an owning Task 2.1-2.4 acceptance test: manifest `appId` fail-closed and fixture re-sign, sticky grant persistence, host callback only without dialog or trait widening, supervisor 3-strike rollback, dry-run zero mutation, tar/deb package smoke, and measured single-distro floor. Pinned to Tasks 2.1-2.3 tests and Phase 2 exit criteria.

## User adjudications and design rulings (2026-12-17, one by one)

| # | Decision | Ruling | Key effect |
|---|---|---|---|
| 1 | Full HMI self-draw renderer in the MVP gate? | **A** | Keep the 21-entry MVP checklist unchanged; full HMI becomes post-MVP Track H; only contracts/HMI channel work stays inside MVP. |
| 2 | Linux standard-mode first real window host + UI test surface | **C** | Run a timeboxed (<=1 day) spike with a pre-registered decision rule comparing OSR + Rust window vs CEF native window; implement the winner in Phase 1. |
| 3 | Mobile delivery order | **A** | Android first (4a), then iOS (4b); macOS build/test resource must be confirmed before Phase 4b starts. |
| 4 | Cross-platform and CI verification | **C** | Local containerized Linux gates are the immediate hard gate; platform-specific machines/runners are required before their phase's acceptance; no platform is marked verified without a real run. |
| 5 | Multi-platform test lab architecture (follow-up analysis, user accepted the optimal solution) | **B** | One scenario layer + target-native provider adapters; two operational tiers (Tier 1 general non-Apple providers: Linux/KVM + Windows lanes; Tier 2 Apple-hardware lane); no Linux-QEMU macOS path. |
| 6 | App identity in the signed package | **A** | Manifest v1 requires a signed `appId` (no schemaVersion bump); packages without it fail closed; all fixtures/demo re-signed (D37 card 1). |
| 7 | Grant lifecycle across update, rollback, re-add, semantic expansion | **A** | Sticky grants per (appId, capability word), independent of version; semantic expansion requires a new capability word (D37 card 2). |
| 8 | Permission prompt scope and host contract | **A** | MVP implements host decision callback only, no built-in dialog; MVP exclusion list unchanged (D37 card 3). |
| 9 | Startup failure detection for crash-loop rollback | **A** | Launch supervisor records attempts plus ready marker; 3 consecutive pre-ready failures trigger rollback (D37 card 4). |
| 10 | Update/rollback observation and dry-run | **A** | Per-app state file is truth; JSON status query; local JSONL events; named errors; dry-run mutates no installed state (D37 card 5). |
| 11 | Linux distribution package form | **A** | Primary relocatable tar.gz install tree + dependency manifest; optional deb from the same tree (D37 card 6). |
| 12 | Minimum environment floor (G6) | **A** | Measure/freeze single-distro baseline (Ubuntu 20.04 x86_64); all other distros/architectures stay unmeasured; named missing-dependency error (D37 card 7). |
| 13 | Console authentication and roles (D38 card 1) | **A** | Local accounts + server-side sessions + fixed roles (admin/operator/reviewer), server-side enforcement; no public signup; one-time admin bootstrap; OIDC/SSO later. |
| 14 | Console operations envelope (D38 card 2) | **A** | Single-node console + PostgreSQL, `/healthz`, one-command logical backup/restore with round-trip test, structured logs, restore runbook; no HA/auto-failover/automatic alerting in MVP. |
| 15 | Signing-key custody and KMS boundary (D38 card 3) | **A** | Local sign-only service outside the console process; private key externally supplied, never in console DB/backups/logs/frontend; single active keyId; dual-key rollover and real cloud KMS/HSM deferred/unverified. |
| 16 | Release review rules (D38 card 4) | **A** | Mandatory human review, submitter != approver server-side (admin not exempt), automated preflight, approved bytes locked, only approved versions signed/published, rejection reason required, all transitions audited. |
| 17 | Canary, promotion, rollback, disable rules (D38 card 5) | **A** | Manual device-level canary via allowlist + deterministic percentage bucket; missing/unmatched device gets stable only; promote/rollback to approved version with audit; signed disable list kill switch; user/region/A-B/auto deferred. |
| 18 | Object-store/CDN test double and download path (D38 card 6) | **A** | Filesystem immutable object store + lightweight local HTTP CDN test double (no MinIO/nginx/Docker); container minimal HTTP update download to staging + existing verify/apply/rollback; production CDN/HTTPS/cache unverified. |
| 19 | Audit event model and retention (D38 card 7) | **A** | PostgreSQL append-only audit table with fixed envelope, no secrets/tokens/private keys, admin-only read API/page, no update/delete, DB-backed; container JSONL stays local; central audit bus and retention deferred. |
| 20 | Worker L1/L2/L3 Phase 4 implementation boundary (D39 card 1) | **A** | L1 pure-compute worker implemented on all platforms; L2 vtree-diff lands as a contract over the existing standard StructuredChannel and HMI SharedRingBuffer envelopes, verified with test-double consumers (HMI L2 = contract verification, not pixel rendering); L3 stays architecture-reserved/document-only with no public API; full HMI renderer stays post-MVP Track H. |
| 21 | Mobile host embedding form (D39 card 2) | **A** | Phase 4 standard form is native-view embedding: Android View + iOS UIView hosted by a host Activity/ViewController that forwards lifecycle; other forms (container-owned Activity/VC, Fragment wrappers) are deferred thin wrappers and not claimed as supported. |
| 22 | C ABI surface boundary (D39 card 3) | **A** | Minimal versioned C ABI v1 (opaque container handle, native view attach/detach, open/destroy, foreground/background, host event callback) is the single cross-language boundary; Android JNI and iOS Objective-C++ are thin glue; wider capability exports deferred until real consumers exist. |
| 23 | Android TL-1 provider and macOS resource prerequisites (D39 card 4) | **A** | Provision TL-1 android-emulator locally with official Android SDK, pinned image, headless AVD and adb; Android SDK license accepted by a human and recorded; Task 4a gates on it. No macOS resource is confirmed, so Phase 4b stays blocked/unverified and never uses a Linux-VM macOS path. |
| 24 | C ABI v1 host-to-core event dispatch supplement (D40) | **A** | Add the single exported `om_container_post_event(container, event_json)` for validated StructuredChannel up-events; all other D39 card 3 surface limits and thin JNI/Objective-C++ glue stay unchanged. |
| 25 | Track T Windows provider and license policy (D41 card T1) | **A** | TL-2 accepts only user-provided licensed Windows base images or a real/cloud Windows runner; never auto-download/ship Windows images; missing resources return blocked/non-zero and keep Phase 1b blocked. |
| 26 | Track T macOS resource choice (D41 card T2) | **A** | Keep `apple-local` real Mac or configured `apple-remote` cloud Mac runner provider-neutral; no vendor/account commitment now; no macOS resource confirmed, so Phase 4b/JSC/R1 stay blocked/unverified and no Linux-VM macOS path is allowed. |
| 27 | Performance baseline environment and platform gaps (D42 card P5-1) | **A** | Fixed Linux x86_64 host is the G1 lite baseline with environment metadata; missing-platform/standard rows stay blocked/unverified; T3-sim numbers are non-release reference only; G2 backfill only via measured numbers and decision path. |
| 28 | R3 golden whitelist process (D42 card P5-2) | **A** | Checked-in JSON whitelist keyed by path + sha256 + reason + approver/date; user approval required; release gate compares compiler outputs to golden baselines and fails on unwhitelisted diffs; bidirectional tests required. |
| 29 | accept-mvp evidence source (D42 card P5-3) | **A** | Checked-in machine-readable manifest keyed by stable 21 checklist ids A1..G2; validate coverage/status/evidence paths; output tests for blocked and all-pass; never parse checklist wording (D24). |
| 30 | Android toolchain pinning and provisioning (D43 card P4-D1) | **A** | Pin Android SDK/NDK/Gradle/AGP versions in `android_versions.env`; install locally under `.tools/android-sdk` after checksum verification; existing SDK must match pins exactly or doctor is blocked; human license record mandatory; no unpinned/container route in Phase 4. |
| 31 | SharedRingBuffer v1 layout and capacity (D43 card P4-D2) | **A** | Fixed 64 KiB instruction-zone in-memory SPSC ring with 64-byte `OMRB` v1 header and length-prefixed frames; named overflow/corruption/version errors; data zone reserved; no capacity negotiation or OS shared memory in Phase 4; HMI L2 contract test-double only. |
| 32 | Worker L1 execution model (D43 card P4-D3) | **A** | Dedicated host thread + fresh engine instance per worker through `ScriptEngineFactory`; postMessage/onmessage API; no host storage/capability access (`WORKER_CAPABILITY_DENIED`); bounded queues, shutdown joins/rejects new messages; no per-worker OS process; L2/L3 bounded per D39. |
| 33 | Phase 4 closeout with blocked iOS items (D44) | **A** | Phase 4 may close/archive with iOS-dependent items explicitly blocked/unverified while Android/contracts/Worker/Android E2E are evidenced; B1/B2/B4/F2/R1 and iOS boxes stay unchecked; accept-mvp stays non-zero until real Mac re-verification. |

### Deferred pre-phase adjudications (explicit, not swallowed)

These are deliberately scheduled at the phase that needs them; each must be walked one by one before the listed task starts:

- **Phase 2 kickoff — RESOLVED 2026-12-17 (D37; 7 cards, all A)**: manifest v1 signed `appId`; sticky grants per (appId, word); host decision callback only, no built-in dialog and exclusion unchanged; launch supervisor attempt counting with ready marker; state file + JSON status + JSONL events + no-side-effect dry-run; relocatable tar.gz install tree + dependency manifest + optional deb; measured single-distro environment floor (Ubuntu 20.04 x86_64), others unmeasured.
- **Phase 3 kickoff — RESOLVED 2026-12-17 (D38; 7 cards, all A)**: local accounts + server sessions + fixed roles; single-node ops with `/healthz` + tested backup/restore, no HA/alerting; local sign-only service outside console with external private key, single active keyId, dual-key/cloud KMS deferred; mandatory human review with submitter != approver and locked approved bytes; allowlist + deterministic percentage manual canary and signed disable list, user/region/metrics deferred; filesystem object store + lightweight HTTP CDN test double with container HTTP download, production CDN/HTTPS unverified; append-only console audit table admin-read with no secrets, central audit bus deferred.
- **Phase 4 kickoff — RESOLVED 2026-12-17 (D39; 4 cards, all A; D40 supplement)**: L1 real plus L2 dual-channel contract verified with test-double consumers, L3 architecture-reserved only; native-view embedding (Android View + iOS UIView) with host Activity/VC lifecycle forwarding; minimal C ABI v1 with thin JNI/Objective-C++ glue plus D40 host-to-core `om_container_post_event`; local official Android SDK TL-1 emulator provider with human-accepted license, macOS resource unconfirmed so 4b stays blocked.
- **Phase 5 kickoff — RESOLVED 2026-12-17 (D42; 3 cards, all A)**: fixed Linux x86_64 G1 lite perf baseline with blocked platform gaps; checked-in JSON R3 golden whitelist with approval and bidirectional tests; accept-mvp stable-id machine-readable evidence manifest + output tests.
- **Track T kickoff — RESOLVED 2026-12-17 (D41; 2 cards, all A)**: Windows only user-provided licensed image or real/cloud Windows runner (no auto-download; Phase 1b blocked until supplied); macOS provider-neutral `apple-local`/`apple-remote`, no vendor commitment, no Mac resource confirmed so Phase 4b/JSC/R1 stay blocked (no Linux-VM macOS).

## Phase dependency graph

```text
Phase 0 (closeout + local CI + testlab TL-0)
   |
   v
Phase 1 (standard host B0 + UI/E2E base) --> Phase 2 (P3 + P2 + P1)
   |                                               |
   |                                               v
   |                                      Phase 3 (console + full-chain E2E)
   |
   +--> Phase 1b (Windows/macOS wry; requires TL-2 or documented real runner)
   |
   +--> Phase 4a (Android; requires TL-1 or documented device lane)
   |          |
   |          v
   |     Phase 4b (iOS; requires TL-3 and macOS resource)
   |
   +--> Phase 5 (performance, red-lines, MVP acceptance) <- fed by 1b, 2, 3, 4a, 4b
Track T (simulation lab providers feed Phase 1b, 4a, 4b, 5; TL-1/2/3 are prerequisites)
Track H (post-MVP HMI self-draw)
```

## Phase 0 — Closeout and baseline (S, ~0.5-1 week)

Goal: make the recorded state match measured reality and establish named local task aliases for automated acceptance.

Tasks:

- [x] 0.1 Close out `slice2-web-container` and `compile-slice1` bookkeeping: decide and record whether `slice2-web-container` is archived as delivered (when its acceptance commands and evidence satisfy its plan; list residual T4/manual items in the closeout commit) or remains active with named open items; keep `compile-slice1` active pending A1; update plan headers and `docs/plans/README.md` rows; do not tick unverified items.
- [x] 0.2 Sync `docs/acceptance/mvp-checklist.md` per entry without over-ticking: record existing headless A3 closed-loop evidence and A4 evidence only if criteria are met; keep A2 open (Chromium-only evidence; Chrome/Firefox/Safari/Edge matrix pending), C1 open (diff-format half pending), F1 open or explicitly scoped to local T1 commands until `.github/workflows/ci.yml` runs on a real runner; give every open entry a one-line reason.
- [x] 0.3 Resolved 2026-12-17: adjudication A, deletion of `untitled.gitgraph` committed as `f345606`; working tree clean.
- [x] 0.4 Create the first local acceptance aliases in `pixi.toml`: `test-unit` (`cargo test --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` + `pnpm -r test`), `test-int` (existing integration probes not covered by unit; record its initial non-empty membership in this task and grow it in later phases), and `test-ui-web` (existing Playwright compiler browser tier). Keep `test` unchanged. Add a test that asserts each new alias appears in `pixi task list`; do not add placeholder/stub tasks for future names (future names are documented contracts only, created by their owning tasks).
- [x] 0.5 Commit a reproducible clean-environment Linux gate recipe (Containerfile or script) and a `pixi run test-linux-clean` alias created by this task; it installs dependencies (pixi, Node, pnpm, Rust, Chromium/Playwright cache, CEF runtime libs, Xvfb) from a clean state, runs `pixi run ci-all`, `pixi run test`, and the compiler browser tier, and saves logs to tracked `docs/plans/mvp-roadmap/evidence/phase0/`. Add an evidence-path check/test rejecting evidence paths outside tracked `docs/plans/<slug>/evidence/`, and prove the clean-env gate with one planted-red sample.
- [x] 0.6 Write the `scripts/testlab` TL-0 scaffold (`doctor` + schema only): JSON capability report covering KVM/qemu/adb/emulator availability, CPU/RAM/disk, provider/profile states and explicit blockers; no image downloads yet. Add doctor JSON unit tests: with no qemu/adb/emulator the output is valid JSON with non-empty blockers and never reports ready/pass (missing provider = explicit blocker).
- [x] 0.7 Add the `T3-sim` sub-tier vocabulary to `docs/contracts/test-matrix.md` (definition: VM/emulator simulation evidence, sub-label under T3, never ticks T4) and sync plan/status wording; add a test/lint check if the prose gate covers it.

Acceptance:

```bash
pixi run ci-all
pixi run test
pixi run pnpm --dir compiler exec playwright test
pixi run test-linux-clean   # created by Task 0.5; clean-env run
pixi run testlab doctor     # created by Task 0.6; JSON blockers
```

Exit criteria: green commands above; created aliases exist in `pixi task list`; plan/index/checklist/status consistent; T3-sim documented in the test matrix; evidence logs tracked; CI runner status explicitly stated (working or blocked with evidence).

## Phase 1 — Standard-mode window host B0 and UI/E2E base (M, ~2-4 weeks)

Goal: a real desktop host that opens a signed package visibly, with an automated way to assert screen content, DOM/state, clicks, screenshots, and failures.

### Task 1.0: Window-form spike (timebox <= 1 day)

- [x] Implement a throwaway spike comparing (A) existing OSR frame path + Rust window blit, and (B) CEF native window mode.
- [x] Run the same five probes for both: open + resize + clean close; render a compiled counter package; read page state via debug channel; simulate click + assert state; save a screenshot under a virtual display (Xvfb).
- [x] Pre-registered decision rule: choose B only if all five probes pass with no blocking platform unknowns and no more custom host glue than A; otherwise choose A. Record measurements, lines/glue notes, and the verdict in `docs/plans/mvp-roadmap/evidence/phase1/window-spike.md`.
- [x] Record the losing option's failure/measurement reason; if A wins, register a follow-up item for production-grade GPU compositing performance review (Phase 5 / MVP G2).

Acceptance: spike evidence file exists with all five probe results and the explicit verdict; no production code depends on the losing branch.

### Task 1.1: Windowed Linux host (B0)

- [x] Implement the winning window path in `crates/omnilet-container`: open a real window, present frames, forward resize and input, clean shutdown; keep the existing headless `--dir` proof lane intact.
- [x] Support loading a signed package with the same fail-closed verification as the headless lane; add a clearly separated development flag for unpacked directories and an explicit failure message/exit code for bad signatures, missing manifests, and engine boot failures.
- [x] Add B0 dev-shell features from `docs/contracts/devtools-spec.md` §1: watch/hot-reload on file change (bounded, debounced) and a local-only debugging port (default loopback, disabled or explicit opt-in otherwise).
- [x] Add unit tests for argument parsing, watch debounce/state, error mapping; keep CEF process-launch ordering untouched (CEF-01).

### Task 1.2: Container UI/E2E harness (testlab `linux-host` provider + scenarios)

- [x] Build the container E2E driver inside `scripts/testlab/` as the single scenario/provider owner: add a `linux-host` provider (launch the real binary with a compiled+signed fixture, wait readiness, read state, click, screenshot, collect logs, tear down) and shared scenario manifests; do not create a duplicate `scripts/e2e/container` harness.
- [x] Use the debug port via Playwright `connectOverCDP` if the Task 1.0 probe proves stable; otherwise use the CDP protocol directly for DOM/state evaluation and screenshots. Never assume `backend.eval` returns a value (the current eval result channel returns null); if native eval return is needed, add an explicit task to extend that channel.
- [x] Add screenshot baselines (first frame + counter state) with documented viewport/font/scale/clock setup and a pixel-diff threshold; verify deterministic repeated runs (3-5 identical runs) before accepting the baseline.
- [x] Add failure-injection cases: tampered package rejected, missing manifest rejected, engine boot failure exits non-zero with a named error, missing provider reports `status: "blocked"` with non-zero exit, headless fallback works without `DISPLAY`.
- [x] Add the `pixi run test-e2e-container` alias and an existence test; wire it into the Phase 1 acceptance script.
- [x] Add a windowed signed-package scenario proving the real compiler output loads in the container host (windowed A3 evidence).

Acceptance for Phase 1:

```bash
pixi run ci-all
pixi run test-unit
pixi run test-int
pixi run test-ui-web
pixi run test-e2e-container
```

Exit criteria: B0 evidenced; windowed signed-package run (A3 window evidence) covered; Linux host window + reproducible UI/E2E harness are green; Windows/macOS wry status is tracked under Phase 1b (verified on real machines or explicitly blocked). One human visual check of the real window is recorded as T4/manual evidence, not conflated with automated tests.

**Phase 1 status (2026-12-17): delivered** — all machine gates green (`docs/plans/mvp-roadmap/evidence/phase1/task-1.1.log`, `task-1.2.log`, `e2e/report.json`) and the T4 human visual check passed (`t4-manual.md`); Phase 1b stays blocked/UNVERIFIED.

## Phase 1b — Windows/macOS wry host (conditional, blocked on platform machines and TL-2)

### Task 1.3: Windows/macOS wry host

- [ ] Reuse the existing `container-core-wry` design, narrowed to Windows/macOS only per D18 (Linux stays CEF).
- [ ] Implement the wry-backed `WebViewBackend`/window host on Windows (WebView2) and macOS (WKWebView); verified on the corresponding real machine/runner only.
- [ ] Add the same scenario set (open signed package, render counter, click, storage, failure cases) behind the platform-agnostic E2E driver.
- [ ] Prerequisite gate: TL-2 Windows provider (or an explicitly documented real Windows machine/runner provider) and a macOS build/run environment must exist before this task can be marked complete. If unavailable, mark the task and platform boxes *UNVERIFIED* / `status: "blocked"` rather than done.

**Task 1.3 status (2026-12-17): BLOCKED / UNVERIFIED** — no Windows/macOS build/run environment or TL-2 provider on this host; no platform claim made.

Acceptance for Phase 1b: `pixi run test-e2e-container --profile windows` and `--profile macos` return pass only on real machines/runners; unavailable platforms return non-zero with `status: "blocked"`. Phase 1b does not gate Phase 1 exit.

## Phase 2 — Security, update, and distribution closure (L, ~3-6 weeks)

Goal: make the standard-mode product safely shippable: verified capabilities, fail-closed updates with rollback, and a distributable Linux runtime.

**Phase 2 status (2026-12-17): delivered** — Tasks 2.0-2.4 complete; acceptance green (ci-all 0/22, test-int 24, permissions 4/4, update 14/14, sandbox 5/5, test-dist 12/12); plan archived at `docs/plans/_archive/mvp-phase2/PLAN.md`; evidence under `docs/plans/mvp-roadmap/evidence/phase2/`.

### Task 2.0: Pre-phase adjudications

- [x] Walk and record the deferred P3/P2/P1 cards listed above before writing code for them; update this plan's adjudication table with the results (2026-12-17: cards 1-7 all A, D37; Phase 2 execution gate still closed).
- [x] Sync rev 4: reflect D37 cards 1-7 in Tasks 2.1-2.4, acceptance, exit criteria, risk register, and open items.

### Task 2.1: P3 permission lane

- [x] Implement manifest v1 signed `appId` per D37 card 1: add required non-empty `appId` to the manifest schema and compiler envelope emitter (stable project identity, not derived from path or version), enforce it fail-closed in the container verifier with a named missing/empty error, and re-sign the demo and all test fixtures.
- [x] Implement an out-of-package grant store keyed by signed `appId` + capability word per D37 cards 1-2: persist decisions across process restarts; grants are sticky across update, rollback, downgrade, and remove-then-re-add; explicit deny/revoke remains until re-granted; semantic expansion of a capability word requires a new word (vocabulary governance).
- [x] Add first-use interception at the single native bridge dispatch point (D8-3/D29): accept declarations only from the signed package declaration, low-sensitivity default silent grant + audit record, higher sensitivity routes through the minimal host callback and defaults to deny until allowed; denied/revoked calls fail closed.
- [x] Implement the minimal prompt-channel mechanism per D37 card 3: host decision callback only (no built-in runtime dialog; MVP exclusion list unchanged) without widening the frozen `WebViewBackend` ten-method surface; add structured audit logging (local JSONL first, console-compatible schema later).
- [x] Tests: manifest `appId` presence/fail-closed and fixture re-sign tests; grant state-machine unit tests (persistence, rollback/downgrade, remove-then-re-add, deny/revoke); permission matrix integration tests; host-callback allow/deny/revoke contract tests; identity isolation across directories; audit-log regression; no detailed prompt UI E2E.

### Task 2.2: P2 update slice

- [x] Implement directory-level diff apply (manifest `files[]` unit) and atomic local update application: staging and verification complete before switch; any failure discards staging and leaves the current version untouched.
- [x] Implement the full local chain per D37 cards 4-5: release fixture -> local object-store/CDN stub -> download -> verify signature/hash -> switch -> launch with the lightweight launch supervisor (attempt record + ready marker; 3 consecutive pre-ready failures trigger rollback) -> per-app state file as single truth + JSON status query command + append-only local JSONL events + named error/exit codes.
- [x] Implement dry-run per D37 card 5: share the real verification and decision path, skip state writes, pointer switch and counter mutations, report the planned apply/reject/rollback, and clean temporary artifacts.
- [x] Implement remaining D8-5 failure semantics in the local chain: server-signed version-disable list refusal (local signed fixture) and storage-full/failed-update diagnosable named error with the current version untouched.
- [x] Fault injection E2E: corrupted diff, wrong hash, truncated package, storage-full failure, disabled version refusal, switch interruption, startup crash loop triggers rollback, dry-run zero side effects, audit/log evidence.
- [x] Wire update/rollback scenarios into `test-e2e-container`; keep R2 tamper refusal green.

### Task 2.3: P1 distribution slice

- [x] Implement release-time CEF runtime resolution (rpath `$ORIGIN` or install-tree layout) and parameterized resource/locale paths; remove dev-only path assumptions.
- [x] Generate machine-checkable runtime dependency fields and install manifest from the `ldd` closure; build the adjudicated Linux package form (relocatable tar.gz install tree primary + optional deb from the same tree, D37 card 6).
- [x] Measure and record the single-distro environment floor (Ubuntu 20.04 x86_64; CPU/RAM/GPU for standard headless and windowed modes, software-rendering note; other distros/architectures explicitly unmeasured, D37 card 7); emit floor fields in the install manifest and fail install/startup preflight with a named missing-dependency error.
- [x] Add a clean-environment smoke: extract/install from the produced tar.gz into a temporary prefix without root, open/verify a re-signed fixture (headless and window if available), uninstall/cleanup; validate deb metadata/dependency fields and contents from the same tree.
- [x] Create the `pixi run test-dist` alias and an existence test covering the clean-environment install/open/uninstall smoke, including one planted-red missing-dependency sample.

### Task 2.4: D2 sandbox isolation

- [x] Implement storage isolation: each signed `appId` (D37 card 1) gets an out-of-package storage root; cross-app reads/writes are denied with tests.
- [x] Implement the fail-closed network allowlist at the cage/filter path and a host-sensitive-data access-path denial; record audit lines for denials.
- [x] Tests: cross-package storage isolation, denied network host/audit line, host-sensitive path read denial, and no host filesystem escape; wire into `test-int` and `test-e2e-container` where applicable.

Acceptance:

```bash
pixi run ci-all
pixi run test-unit
pixi run test-int
pixi run test-e2e-container --scenario permissions   # created by Task 2.1
pixi run test-e2e-container --scenario update        # created by Task 2.2
pixi run test-e2e-container --scenario sandbox       # created by Task 2.4
pixi run test-dist                                  # created by Task 2.3, clean-env smoke
```

Exit criteria: C1 complete and the local C2 chain verified only through the local object-store/CDN stub (C2 ticks in Phase 3 after the full-chain E2E); D1, D2, and P1 complete with evidence; G6 single-distro floor measured and recorded; manifest v1 `appId` migration and fixture re-sign evidence tracked; permission, sandbox, and rollback scenarios pass under the Phase 1 container harness; every new gate has a planted-red proof.

## Phase 3 — Console and full-chain E2E (E1/E2 + T3, L, ~4-6 weeks)

Goal: replace the console stub with a usable TS full-stack management surface and prove the release-to-container flow end to end.

**Phase 3 status (2026-12-17): delivered** — Tasks 3.0-3.3 complete; acceptance green (`test-e2e-console` Playwright 5/5 + chain 25/25; `test-e2e-container --scenario full-release-chain` 25/25; console 22/22); E1/E2/C2 ticked; plan archived at `docs/plans/_archive/mvp-phase3/PLAN.md`; evidence under `docs/plans/mvp-roadmap/evidence/phase3/`.

### Task 3.0: Pre-phase adjudications

- [x] Walk O1 (operations/auth), KMS/signing-key handling, release/canary/review rules, and storage/CDN test-double cards; record results. (2026-12-17: D38, 7 cards all A; Phase 3 delivered 2026-12-17.)

### Task 3.1: Console backend

- [x] Implement TS backend (Node + PostgreSQL per D6): schema/migrations, app/version/manifest/release/canary/review/audit domains, authenticated API, signing call-out reusing the existing signing implementation, audit event stream.
- [x] Integration tests with an isolated test database and deterministic fixtures; no mock API in E2E.

### Task 3.2: Console frontend

- [x] Build the management UI flows: app/version management, release/canary/review, key/KMS settings, error/empty/loading states, permission-gated actions.
- [x] Add Playwright E2E covering login, CRUD, release/canary/review main flows, failure states; include accessibility checks for critical flows and screenshot baselines.

### Task 3.3: Full-chain E2E

- [x] Chain: console publish -> local storage/CDN -> container update -> signature verify -> apply -> launch -> DOM/screenshot probe -> rollback.
- [x] Reuse the Phase 1 container driver and Phase 2 update fixtures; one command runs the chain.

Acceptance:

```bash
pixi run test-e2e-console
pixi run test-e2e-container --scenario full-release-chain
pixi run ci-all
```

Exit criteria: E1/E2 evidenced; C2 ticked only after the console-to-container full-chain E2E passes (local stub chain in Phase 2 is preliminary evidence only); console UI and full-chain E2E green in isolated environments; no secrets in fixtures/logs.

## Phase 4 — Mobile hosts, engine matrix, channels, and workers (XL, ~6-10 weeks)

Goal: deliver B1-B4 with automated mobile simulation plus explicit real-device sign-off.

### Task 4.0: Pre-phase adjudications

- [x] Walk Worker L1/L2/L3 boundary, mobile embedding forms, and C ABI surface cards. (2026-12-17: D39, 4 cards all A; execution gate still closed.)
- [ ] Before 4b: confirm a macOS build/test resource exists; if not, mark 4b blocked rather than silently manual. (D39 card 4: no macOS resource confirmed yet; 4b remains closed/blocked.)

### Task 4a: Android first

- [x] Add the Android container SDK embedding and a demo host app (open / background / foreground / destroy lifecycle); C ABI bridge boundary. (D39 cards 2-3: Android View embedding with host Activity lifecycle forwarding; minimal C ABI v1 with thin JNI glue. Task 4.2 landed: shared core lib, ABI v1 + D40 post_event, JNI glue, demo APK install smoke passed on AVD.)
- [ ] Integrate V8 as the Android logic engine; build and run the rquickjs lite-flavor demo on a supported target recorded explicitly (Android emulator target if supported; otherwise record the blocker and do not claim a demo). (2026-12-18 Task 4.7 closeout: rquickjs lite demo/E2E verified on AVD; Android standard V8 blocked `V8_PREBUILT_UNAVAILABLE`; no Android V8 claim.)
- [x] Implement the standard-mode StructuredChannel and the HMI SharedRingBuffer contract/implementation boundary with a unified setData API; worker L1 first (and L2/L3 per ruling). (D39 card 1: L1 real on all platforms; L2 contract tested over both envelopes with test-double consumers; L3 architecture-reserved only. 2026-12-18 Task 4.4/4.5/4.7 landed: dual envelopes, unified setData, Worker L1/L2 contracts, Android E2E frame evidence; B3 ticked.)
- [x] Prerequisite gate: TL-1 Android emulator provider (or an explicitly recorded alternative Android device/emulator lane) must be available; the mobile E2E cannot silently skip. (D39 card 4: local official Android SDK headless AVD provider; human-accepted license recorded in evidence. Task 4.1 provider green.)
- [x] Emulator E2E via `pixi run test-e2e-mobile --platform android` (created by this task): install APK, launch, open a signed offline package, assert page text/state, tap, storage, lifecycle; collect logcat/screenshots. (2026-12-18 Task 4.5/4.7: 21/21 steps passed on lite/rquickjs AVD; evidence `docs/plans/mvp-roadmap/evidence/phase4/e2e/android/report.json`.)
- [x] Mark T4 real-device sampling as pending until actually run. (Recorded `t4_real_device: pending` in `phase4/e2e/android/report.json`; no real-device pass is claimed.)

### Task 4b: iOS second

- [ ] Prerequisite gate: TL-3 `apple-local`/`apple-remote` provider and a confirmed macOS build/test resource must exist before this task starts; if unavailable, return `status: "blocked"` non-zero rather than silently manual. (2026-12-18 Task 4.7 closeout: blocked `APPLE_PROVIDER_UNAVAILABLE`; no macOS resource.)
- [ ] Add the iOS container embedding and demo host (WKWebView standard path; Swift/ObjC glue); integrate JSC.
- [ ] Reuse the same scenario manifest as Android through the macOS testlab adapter (xcodebuild + simctl/XCTest) on real macOS hardware/runner.
- [x] R1: run the same business-API test set across JSC/V8/rquickjs and assert the engine-consistency diff is empty; include a planted-bad probe. (2026-12-18 Task 4.7 landed runner/consistency; 2026-12-18 D49 added host Linux JSC C-API backend: rquickjs/V8/JSC diff empty, planted-bad exits 1; iOS JSC OC glue/platform evidence still blocked under D44.)
- [ ] Record T4 real-device smoke separately.

Acceptance:

```bash
pixi run ci-all
pixi run test-int
pixi run test-e2e-mobile --platform android
pixi run test-e2e-mobile --platform ios   # macOS runner only; non-zero status:"blocked" when absent
```

Exit criteria: B1-B4 evidenced to the ruled boundary; F2 mapped and ticked only when permission matrix + Worker cases + R1 are all running with evidence; R1 green with bidirectional proof; Android emulator E2E green; iOS either verified on macOS or explicitly blocked/unverified. (2026-12-18 Task 4.7 closeout: Android/contracts/Worker/Android E2E evidenced and Phase 4 archived with D44 blocked items; B1/B2/B4/F2/R1 and iOS boxes stay unchecked; `accept-mvp` remains non-zero.)

## Phase 5 — Performance, red-lines, and MVP acceptance (M, ~3-5 weeks)

Goal: turn features into measurable, release-gated MVP acceptance.

Tasks:

- [x] Build automated measurement harness for cold start, memory baseline, package size, first-frame time; fixed environment metadata in outputs.
- [x] G1 lite flavor: measure cold start <50ms, memory <15MB, size delta <5MB; record actual numbers and gaps without moving thresholds.
- [x] G2 standard flavor: measure and backfill `docs/tech-whitepaper.md` §9 standard column through the required document/decision path. (2026-12-18 D47: V8 C-ABI probe standard baseline 6.319ms cold start, 17.223MB memory, 50312032B size delta; gaps recorded; evidence `docs/plans/mvp-roadmap/evidence/phase5/perf/g2-standard.json`.)
- [x] F3 red-lines: wire R1 (engine consistency), R2 (signature fail-closed), R3 (compiler golden whitelist) into one release gate; keep bidirectional red/green evidence for each.
- [x] R3 whitelist process: document the intentional artifact-change whitelist mechanism and add tests proving an unwhitelisted diff fails the release gate while a whitelisted change passes.
- [ ] A1 renderer-level performance benchmark (repurposed by D51 from the retired WeChat DevTools sign-off); A2 browser matrix (Chrome/Firefox/Safari/Edge; automate what is possible in Playwright, list the rest as T4); Windows/macOS/Linux real-desktop and install smoke; mobile real-device sampling.
- [x] Security review (`security-hardening` checklist) and known-risk register (including the yanked transitive lock warning) before release candidate.
- [x] `accept-mvp` script prints the 21-entry checklist with status (pass / unverified / blocked) and evidence pointers; it returns 0 and prints pass only when all 21 entries pass with evidence, otherwise non-zero with open/blocked list and one-line reasons; it must never fabricate a pass.
- [x] Add an `accept-mvp` output test: fixture with one open/blocked entry returns non-zero and never prints pass; all-pass fixture returns zero.
- [x] Create the `pixi run release-gate` alias (exists test) that runs the required automated acceptance surface (`test-unit`, `test-int`, `test-ui-web`, `test-e2e-container`, console/mobile suites when applicable, F3 red-lines) plus `accept-mvp`; missing platform suites return the blocked contract.

Acceptance:

```bash
pixi run ci-all
pixi run release-gate
pixi run accept-mvp
```

Exit criteria: all 21 MVP entries pass with evidence (any open/blocked entry blocks release exit, not satisfies it); release candidate built, installed/upgraded/rolled back in a clean environment; gates, perf baselines, and release-gate green.

## Track H — Post-MVP HMI self-draw renderer (post-MVP per adjudication 1 A)

Scope is deferred by ruling; the MVP checklist is unchanged. When opened (new decision if MVP scope changes):

1. DisplayList v1 minimal-op contract + deterministic headless renderer proof (layout via taffy, wgpu/skia-safe backend), golden PNG comparison and input-injection tests.
2. Compiler HMI target emitting DisplayList and the shared semantic test set against standard mode.
3. HMI host surface/input/IME/accessibility basics and local WebView OSR (WPE on Linux, WebView2 Composition on Windows) as a separate slice.

## Track T — Multi-platform simulation test lab (VM / emulator / AI agent scaffolding)

### Analysis and feasibility

The goal is a repo-owned scaffold that can fetch/prepare platform environments, build/deploy, run the same scenario, collect evidence, and expose a machine-readable interface for AI agents. It must not pretend simulation equals a real device.

Measured local capability (2026-12-17): `/dev/kvm` exists, host is x86_64 with 12 CPUs, ~11 GiB RAM and ~373 GiB free disk; `qemu-system-x86_64`, `adb`, and `emulator` are not installed yet.

**Adopted architecture (optimal solution, D36 ruling 5): one scenario layer + target-native provider adapters.** The operational split is two tiers (Tier 1 general non-Apple providers: Linux/KVM and Windows lanes; Tier 2 Apple-hardware lane), but the boundary is by provider, not "everything non-Apple is QEMU". Each target uses its native tooling: containers for fast Linux checks, QEMU/KVM for clean Linux VMs, the host process for Phase 1 container E2E, Android's official emulator (not hand-rolled generic QEMU), QEMU-Windows or a native Windows runner as interchangeable providers, and real Mac hardware (or a remote/cloud Mac runner) for macOS/iOS. A scenario manifest never contains provider-specific shell commands; providers translate the same build/deploy/act/assert steps, and evidence records the provider identity and image digest.

```text
                 +--------------------------------------+
                 |  scenarios/*.json  (one contract)    |
                 |  build -> deploy -> act -> assert    |
                 +------------------+-------------------+
                                    |
                 +------------------v-------------------+
                 |  testlab CLI (JSON output)           |
                 |  optional MCP wrapper for AI agents  |
                 |  doctor / image / up / run / evidence|
                 +------------------+-------------------+
                                    |
        +---------------------------+---------------------------+
        |                                                       |
+-------v------------------------------------+    +-------------v-------------------+
| Tier 1: general non-Apple providers        |    | Tier 2: Apple-hardware lane     |
|  linux-host        (Phase 1 container E2E)  |    |  apple-local  (real Mac)        |
|  linux-container   (fast, local/CI)        |    |  apple-remote (SSH/cloud Mac)   |
|  qemu-linux        (cloud-init, snapshots) |    |  Xcode/simctl, WKWebView, JSC   |
|  android-emulator  (official AVD + adb)    |    |  no Linux-QEMU macOS path       |
|  windows providers (swap without scenario):|    +---------------------------------+
|    qemu-windows (BYO licensed image)       |
|    windows-runner (native/cloud Windows)   |
+--------------------------------------------+
                                    |
                 +------------------v-------------------+
                 |  Evidence collector                  |
                 |  logs + screenshots + JSON report    |
                 |  provider/image/commit recorded      |
                 |  T3-sim never ticks T4 real device   |
                 +--------------------------------------+
```

| Target | Provider(s) | Mechanism | Legal / licensing | Limits |
|---|---|---|---|---|
| Linux host process | `linux-host` | Current Linux host binary process for Phase 1 container UI/E2E scenarios | No guest OS license | Not an isolated clean-OS test; host tooling required |
| Linux (fast) | `linux-container` | Container/current Linux environment for unit, compiler, Vite/vitest, quick CEF checks | No guest OS license | Not a clean-OS install test; no real desktop GPU |
| Linux (clean/desktop) | `qemu-linux` | QEMU/KVM + Ubuntu cloud image + cloud-init + qcow2 overlay snapshot | Free cloud image; pin URL + sha256 | No real GPU; CEF software GL/OSR; nested virtualization performance |
| Android | `android-emulator` | Android SDK `sdkmanager`/`avdmanager` x86_64 image, headless emulator, adb + UI Automator/Maestro | SDK license accepted by a human and recorded in evidence (never automated by an agent); system images freely downloadable | Emulator WebView/GPU not vendor-device parity; T4 real-device sampling stays mandatory |
| Windows | `qemu-windows` or `windows-runner` | QEMU/KVM with user-supplied licensed image/VHDX (WinRM/OpenSSH, WebView2/MSVC) OR native/cloud Windows runner; swap without changing scenarios | Windows license required; never auto-download/ship Windows images | QEMU provisioning heavy; native/cloud runner preferred when available; GUI automation less stable than Linux |
| macOS desktop | `apple-local` or `apple-remote` | Real Mac with Xcode/Swift or SSH/cloud Mac runner; optional clean-install macOS guest VM on Apple hardware only if later justified | Apple hardware/EULA; no macOS image download | No Linux-QEMU macOS path; hardware/cloud cost |
| iOS simulator/device | `apple-local` or `apple-remote` | Real Mac with `xcrun simctl`/XCTest; real device via T4 | Apple tooling/licensing; simulator is not a real device | Cannot run on Linux; real-device smoke stays T4 |

### Proposed scaffold (future paths; created at Track T implementation)

```text
scripts/testlab/
  testlab.py                 # stdlib-oriented CLI: doctor, image, up, down, run, evidence, gc
  providers/                 # adapters: linux-host, linux-container, qemu-linux,
                             #           android-emulator, qemu-windows / windows-runner,
                             #           apple-local / apple-remote
  profiles/                  # declarative env profiles bound to a provider + image/digest
  scenarios/                 # shared scenario manifests (JSON); no provider-specific commands
  provisioning/              # cloud-init seeds, Android AVD setup, Windows/macOS bring-up notes
  README.md                  # image sourcing, licensing, security, evidence layout
```

Provider contract: each provider declares supported capabilities (build, deploy, run, screenshot, input, device-log, snapshot/reset) and maps the shared scenario actions to its native tooling. A missing capability blocks the scenario explicitly; it never falls back silently to another provider.

CLI contract for both humans and AI agents (JSON output on stdout, logs/artifacts in files):

- `testlab doctor` -> availability matrix (KVM, qemu, adb, emulator, images, disk/RAM, platform adapters) and blockers.
- `testlab image fetch <id>` -> only pinned free images (Linux cloud image, Android SDK images; Android SDK license acceptance is a human-run step recorded in evidence, never accepted by an agent); fail closed with a license notice for Windows/macOS entries (bring-your-own image/machine).
- `testlab up <profile>` / `down` / `status` -> create/reset a qcow2 overlay snapshot, boot, wait for readiness, isolate network, clean teardown.
- `testlab run <scenario> --profile <name>` -> execute build/deploy/assert steps; capture logs, screenshots, video where available, and a pass/fail report.
- `testlab evidence` -> collect durable selected artifacts into the active plan's `evidence/` directory; VM disks and caches stay gitignored.
- Optional later thin MCP/LSP-style wrapper around the same CLI for AI agents; the CLI remains the contract (no separate behavior).

AI-agent integration rules:

- Agents call the CLI/MCP wrapper only; they never fabricate an image URL, license acceptance, or a pass result.
- Scenarios are versioned in-repo; every run records profile/image digest, commit, command, exit status, and artifact paths.
- No host credentials/personal files inside guests; mount only the repo via sync/copy or read-only share; VM network is restricted; machines are disposable snapshots.
- A run without collected evidence is not a pass; a T3-sim result never ticks a T4 real-device box.

### Staged milestones

Each milestone has an owning phase task and explicit acceptance command; a missing prerequisite blocks the dependent phase rather than silently downgrading to manual:

- **TL-0 (Phase 0 Task 0.6; S)**: `doctor` + profile/scenario schema + JSON report; measure current machine; document image licensing and security boundaries. Acceptance: `pixi run testlab doctor` JSON tests (missing providers = non-empty blockers).
- **TL-1 (Track T implementation task opened in Phase 1; M; prerequisite gate for Task 4a; does not gate Phase 1 exit)**: `linux-host`, `linux-container`, `qemu-linux`, and `android-emulator` providers; prove a pinned Linux cloud VM boots, an Android emulator boots headless, both run one shared smoke scenario and reset from snapshot. Acceptance: tracked TL-1 smoke evidence + `pixi run testlab run --profile ...` results.
- **TL-2 (Track T implementation task opened in Phase 1; M; prerequisite gate for Task 1.3/Phase 1b)**: Windows provider lane: `windows-runner` (native/cloud preferred) or `qemu-windows` consuming a user-provided licensed base image; boots, syncs repo, builds wry host, installs WebView2, runs one UI/E2E scenario with screenshot. Alternative if a documented real Windows machine/runner provider exists, record it and use the same scenario contract.
- **TL-3 (Track T implementation task opened before Phase 4b; M; prerequisite gate for Task 4b)**: `apple-local` / `apple-remote` providers on a real Mac or cloud Mac runner; builds host, runs simctl/XCTest scenario; explicitly no Linux-QEMU macOS path. Alternative: direct SSH to a real Mac using the same scenario contract, recorded as provider.
- **TL-4 (continuous across all phases)**: agent-facing wrapper, scenario library shared across lanes, parallel runs, cleanup/garbage collection, evidence bundles.

Acceptance for Track T: `pixi run testlab doctor` returns valid JSON with blockers; missing/unavailable providers return `status: "blocked"` and non-zero exit; TL-1 smoke evidence is tracked; TL-2/TL-3 are either verified on real machines or explicitly reported blocked. Risk: virtualized GPU/WebView behavior differs from real hardware; real-device T4 acceptance remains mandatory.

## Proposed test/acceptance task surface

These names are a contract, not today's `pixi.toml`: Task 0.4 creates `test-unit`, `test-int`, and `test-ui-web` now; each later owning task creates its own entry with an existence test before accepting it. Existing today: `pixi run ci-all`, `pixi run test`, `pixi run pnpm --dir compiler exec playwright test`.

| Task | Purpose | Created by |
|---|---|---|
| `pixi run test-unit` | `cargo test --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` + `pnpm -r test` (existing vitest unit/golden/behavior suites) | Phase 0 Task 0.4 |
| `pixi run test-int` | integration suites separate from unit: initial existing integration probes (non-empty), then signature tamper matrix, permission/update/diff matrices, R1 when available | Phase 0 Task 0.4 (grows) |
| `pixi run test-ui-web` | Playwright browser tests on compiled web artifacts | Phase 0 Task 0.4 |
| `pixi run test-linux-clean` | clean-environment Linux gate recipe: install deps from clean state + `ci-all` + `test` + browser tier + tracked evidence | Phase 0 Task 0.5 |
| `pixi run testlab doctor` / `testlab run ...` | multi-platform VM/emulator provider lane | Phase 0 Task 0.6 / Track T TL-0+ |
| `pixi run test-e2e-container` | real container process via testlab `linux-host`: open, assert DOM/state, click, screenshots, failure injection, scenarios (`permissions`, `update`, `full-release-chain`) | Phase 1 Task 1.2 (scenarios grow in Phase 2/3) |
| `pixi run test-dist` | clean-environment tar.gz package install/open/uninstall smoke + deb metadata/dependency check + planted-red missing-dependency preflight | Phase 2 Task 2.3 |
| `pixi run test-e2e-console` | Playwright console UI + API + full release chain | Phase 3 Task 3.2/3.3 |
| `pixi run test-e2e-mobile --platform android / ios` | emulator/simulator E2E (blocked contract when platform absent) | Phase 4 Task 4a/4b |
| `pixi run accept-mvp` | checklist verdict with evidence pointers; non-zero unless all 21 pass | Phase 5 |
| `pixi run release-gate` | aggregate release acceptance surface + red-line gates + `accept-mvp` | Phase 5 |

## Risk register

| Risk | Impact | Mitigation |
|---|---|---|
| KVM/VM resources or nested virtualization unavailable in CI | Linux VM/Android emulator lanes fail or slow | `testlab doctor` blocks early; snapshot reuse; keep headless Linux gates as fallback; dedicated machine requirements explicit per phase |
| Windows licensing/image supply | Phase 1b blocked | D41 T1: user-provided licensed base image or Windows runner only; no unlicensed auto-download; missing resource stays blocked |
| macOS hardware absent | Phase 4b blocked; WKWebView/JSC unverified | D41 T2: provider-neutral `apple-local`/`apple-remote`, user supplies Mac/cloud runner; unconfirmed as of 2026-12-17, 4b/JSC/R1 blocked; never claim Linux-VM macOS |
| Virtualized GPU/WebView differs from real device | False confidence, device-only bugs | Separate T3-sim vs T4 labels; real-device smoke mandatory |
| New UI/E2E tests flaky | Slow feedback, ignored failures | deterministic fixtures, fixed viewport/clock, bounded waits, repeat-run check, evidence capture |
| Plan/state drift (seen with slice2) | Stale status misleads decisions | Phase closeout task in every phase; index update and evidence in same commit |
| Phase 4/Track T pre-phase rulings delayed | Phase 4/Track T blocked | Cards scheduled at each phase kickoff; Phase 2 resolved by D37; Phase 3 resolved by D38; Phase 4 resolved by D39; Track T Windows image sourcing/macOS resource confirmation remain open |
| Manifest v1 `appId` rollout rejects older packages/fixtures | Fail-closed load errors, broken demos/tests | Re-sign demo and fixtures in Task 2.1; named missing-appId error; record migration evidence |
| Capability word semantic expansion under an old grant | New privilege without a prompt | Vocabulary governance requires a new word; review and tests on capability-word registry changes |
| Bare window host has no built-in prompt dialog | High-sensitivity calls denied by default in demos | Host callback defaults to deny; testlab scenario supplies allow/deny callback; document host integration requirement |
| Single-distro floor blocks untested hosts | Confusion or friction on other distros | Named missing-dependency preflight error; CEF-13 stays explicit about unmeasured rows; add rows only after measurement |

## Open items

- Phase 4 pre-phase adjudications resolved by D39/D40 and detail rulings by D43 (2026-12-17); Track T kickoff policies resolved by D41 (2026-12-17); Phase 5 pre-phase adjudications resolved by D42 (2026-12-17); D51 positioning revision (2026-12-23) retired external mini-program targets and repurposed A1 to the renderer-level performance benchmark. Phase 4 delivered; Phase 5 execution gate opened 2026-12-18 and Tasks 5.1-5.4 executed; closeout remains blocked. Open prerequisites: user-supplied Mac/cloud Mac resource before 4b; user-supplied licensed Windows image/runner before TL-2/Phase 1b; A1 renderer-benchmark evidence and T4 real-device sampling remain open.
- G6 single-distro floor measured in Task 2.3 (Ubuntu 20.04 x86_64, 1 CPU, 182/201 MiB peak); other distros/architectures/Wayland/HMI GPU remain explicitly unmeasured.
- Track T Windows image sourcing/licensing policy and macOS hardware/cloud-runner choice.
- `.github/workflows/ci.yml` runner availability after the conditional-host ruling (C): local Linux is the immediate gate; platform machines are gates by phase.
- A1 renderer-level performance benchmark (repurposed by D51; WeChat DevTools gate retired) and T4 real-device checklist remain open evidence gates until executed.

## Independent review record (2026-12-17)

A fresh read-only reviewer checked the plan against the user ask, repo conventions, and actual repo state: verdict **Approve with fixes**, no blocking findings. Rev 3 closes all 17 should-fix items and the applicable nits: D36 recorded and cited; index/status summaries synced; D2 added as Task 2.4; C2 ticks only in Phase 3 after the full chain; D29 first-use prompt reconciled with the MVP dialog exclusion via a Phase 2 pre-adjudication; Phase 5 exits only when all 21 entries pass via `release-gate`/`accept-mvp` with an output test; Task 0.2 has per-entry dispositions with reasons; F2 mapped in Phase 4 exit; Review Focus pins added to owning tasks; blocked JSON/non-zero contract defined; committed clean-env gate `test-linux-clean`; Track T milestones have owners and phase gates; single `scripts/testlab` harness owner; eval-return caveat recorded; Phase 2 acceptance commands named; Phase 1b separated with corrected dependency graph; R3 whitelist process and tests added; Tier 1 wording, Android license handling, table pipe, and prose nits fixed.

## Self-review record (rev 3, 2026-12-17)

| writing-plans check | Result | Confirmation |
|---|---|---|
| Every spec requirement maps to a task or a non-goal | Pass | MVP checklist A-G entries map to Phases 0-5 and Track H/T; D2 is Task 2.4, F2 maps to Phase 4 exit, R3 whitelist to Phase 5, C2 ticks in Phase 3; HMI full renderer is explicitly post-MVP by ruling 1A. |
| Every task has a test that fails first | Pass with program-level note | This file defines phase acceptance tests and owning tasks; each phase opens its own PLAN.md with concrete RED/GREEN steps and files/interfaces before execution (header Scope note). |
| Every Produces name appears in a later Consumes | Pass with program-level note | Program-level contracts are named (testlab CLI, provider capabilities, phase acceptance commands); exact signatures belong in each phase PLAN.md. |
| Every verification command is a real pixi task | Pass with explicit staging | Existing commands are real today; future commands are marked as created by Task 0.4 or the owning phase task, which must add an existence test (Global Constraints + Proposed task surface). |
| No step decides nothing; plan does not write code | Pass | Tasks state outcomes, tests, evidence, and decision boundaries; no implementation bodies are written. |
| Global Constraints carry exact values | Pass | D11 pixi, D33/C4 English-only, C2 glyph ban, T1/T2/T3/T3-sim/T4 labels, PIT-17/PIT-21, C9 are quoted. |
| Review Focus lines each pinned to an owning test | Pass | Six Review Focus items name Task 0.4, 0.5, 1.2, 2.1-2.3, Phase 5, and Track T TL-0 tests. |

## Re-review record (rev 4, 2026-12-17)

- **Scope**: re-reviewed this plan against D37 cards 1-7 after the Phase 2 pre-phase walkthrough and against the delivered Phase 0/1 state.
- **Fixes landed in rev 4**: header, ruling line, revision history, and baseline updated (Phase 0/1 delivered; slice2 archived); Task 2.1 now owns manifest v1 `appId`, fixture re-sign, identity-scoped sticky grant store, signed-declaration interception and host callback constraints; Task 2.2 now owns launch supervisor + ready marker, state file/JSON status/JSONL events, dry-run zero side effects, version-disable list and storage-full failure; Task 2.3 now owns tar.gz primary + optional deb, single-distro floor measurement, install-manifest floor fields and missing-dependency preflight; Task 2.4 storage keyed by signed `appId`; Phase 2 acceptance adds `test-unit` and `sandbox` scenario; exit criteria add G6 floor evidence and `appId` migration evidence; risk register and open items drop the resolved Phase 2 blocker and add D37-specific risks; Review Focus adds the resolved-ruling implementation check.
- **Verification**: Phase 2 execution gate remains **NOT opened**; all future commands remain contracts created by their owning tasks with existence tests.
