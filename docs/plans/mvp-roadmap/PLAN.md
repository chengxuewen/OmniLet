# Plan — mvp-roadmap (MVP delivery roadmap and multi-platform test lab)

> Status: ⏳ planned (opened 2026-12-17; no phase executed yet)
> Goal: sequence the remaining MVP work into phase-gated vertical slices, each with automated unit / integration / UI / E2E acceptance and explicit manual gates, plus a staged multi-platform simulation test lab.
> Adjudications: 4 cards walked 2026-12-17, user-adjudicated one by one (table below).
> Attachments: each phase gets its own `docs/plans/<phase-slug>/PLAN.md` at open; this file is the program authority, not a substitute for per-task TDD steps.

## Baseline (measured 2026-12-17)

- Contract crates and Linux CEF backend (T1-T11) are green; package signing verifies six tamper shapes and rejects them (MVP C3).
- Compiler slice 1 (WeChat) machine tiers are green; A1 human review in WeChat DevTools is still open.
- Compiler slice 2 (web + container closed loop) is machine-green: vitest 235/235, Playwright real-Chromium browser tier 6/6, container `LOADED probe=OK`; its plan/index state still needs formal closeout.
- Gate chain: `pixi run ci-all` is 0 red / 22 check tasks. `.github/workflows/ci.yml` has never executed on a real runner; the remote is Gitee (`origin`), not GitHub.
- Not implemented: real windowed standard host (B0), permission grant/prompt lane (P3), hot-update apply/rollback chain (P2), distribution slice (P1), console (E1/E2), mobile hosts (B1/B2), channels/workers (B3/B4), full HMI renderer, performance measurement (G1/G2), three-engine consistency (R1), console/mobile UI and E2E suites.

## Global constraints

- All commands go through `pixi run` (D11 single environment source).
- Tracked docs are English-only (D33/C4); no circled-number glyphs (C2).
- Every task follows TDD (RED -> GREEN -> refactor) and ends with its layer tests green.
- A new gate or script must prove it can bite: one planted-red sample and one green sample recorded as evidence.
- Evidence belongs under `docs/plans/<slug>/evidence/` (never gitignored, PIT-17); ephemeral VM disks/caches stay in a gitignored cache directory.
- Platform claims carry a tier label: T1 unit, T2 integration, T3 E2E, T3-sim (VM/emulator simulation), T4 real-device/manual. T3-sim never ticks a T4 box.
- No feature is "done" because it compiles; it is done when its acceptance command and evidence exist.
- Memory write-back follows C9; no ledger is appended without checking headroom (PIT-21).

## User adjudications (2026-12-17, one by one)

| # | Decision | Ruling | Key effect |
|---|---|---|---|
| 1 | Full HMI self-draw renderer in the MVP gate? | **A** | Keep the 21-entry MVP checklist unchanged; full HMI becomes post-MVP Track H; only contracts/HMI channel work stays inside MVP. |
| 2 | Linux standard-mode first real window host + UI test surface | **C** | Run a timeboxed (<=1 day) spike with a pre-registered decision rule comparing OSR + Rust window vs CEF native window; implement the winner in Phase 1. |
| 3 | Mobile delivery order | **A** | Android first (4a), then iOS (4b); macOS build/test resource must be confirmed before Phase 4b starts. |
| 4 | Cross-platform and CI verification | **C** | Local containerized Linux gates are the immediate hard gate; platform-specific machines/runners are required before their phase's acceptance; no platform is marked verified without a real run. |

### Deferred pre-phase adjudications (explicit, not swallowed)

These are deliberately scheduled at the phase that needs them; each must be walked one by one before the listed task starts:

- **Phase 2 kickoff**: P3 grant-state semantics on rollback/downgrade, remove-then-re-add, capability-word semantic expansion, signed appId; permission prompt UI form and host callback ABI. P2 update failure semantics implementation details and rollback observation. P1 Linux distribution format and minimum environment floor (G6).
- **Phase 3 kickoff**: console O1 operations/auth model, KMS/signing-key handling, release/canary/review rules, object-storage/CDN test-double boundary.
- **Phase 4 kickoff**: Worker L1/L2/L3 implementation boundary; mobile host embedding forms and C ABI surface.
- **Track T kickoff**: Windows base-image sourcing/licensing workflow; macOS hardware or cloud-runner choice.

## Phase dependency graph

```text
Phase 0 (closeout + local CI + roadmap scaffold)
   |
   v
Phase 1 (standard host B0 + UI/E2E base) ----> Phase 2 (P3 permissions + P2 update + P1 distribution)
   |                                                       |
   |                                                       v
   |                                              Phase 3 (console + full-chain E2E)
   |
   +--> Phase 1b (Windows/macOS wry host, needs platform machines)
   |
   +--> Phase 4a (Android host/V8) ----> Phase 4b (iOS/JSC, needs macOS)
                                             |
                                             v
                                        Phase 5 (performance, red-lines, MVP acceptance)
Track H (post-MVP HMI self-draw)
Track T (multi-platform simulation test lab; feeds Phase 1b, 4a, 4b, 5)
```

## Phase 0 — Closeout and baseline (S, ~0.5-1 week)

Goal: make the recorded state match measured reality and establish one local entry for automated acceptance.

Tasks:

- [ ] 0.1 Close out `slice2-web-container` and `compile-slice1` bookkeeping: update the plan headers and `docs/plans/README.md` rows from measured evidence; record A1 as open manual/T4; do not tick unverified items.
- [ ] 0.2 Sync `docs/acceptance/mvp-checklist.md` with evidence already recorded (A2, A3, A4, C1/C3, F1 status only; leave truly unverified entries open with a one-line reason).
- [ ] 0.3 Confirm the `untitled.gitgraph` working-tree state with the user and leave unrelated files untouched.
- [ ] 0.4 Create the local acceptance task surface in `pixi.toml` (first aliases only): `test-unit`, `test-int`, `test-ui-web`, plus placeholders documented in this plan for later phases. Keep `test` unchanged for compatibility.
- [ ] 0.5 Make Linux verification reproducible in a container or clean environment: install dependencies (pixi, Node, pnpm, Rust, Chromium/Playwright cache, CEF runtime libs, Xvfb), run `pixi run ci-all`, `pixi run test`, and the compiler browser tier once; store logs in `docs/plans/mvp-roadmap/evidence/phase0/`.
- [ ] 0.6 Write the `scripts/testlab` scaffold (Track T, TL-0 only): `doctor` command reporting KVM/qemu/adb/emulator availability, CPU/RAM/disk, and planned profile states as JSON; no image downloads yet.

Acceptance:

```bash
pixi run ci-all
pixi run test
pixi run pnpm --dir compiler exec playwright test
pixi run testlab doctor
```

Exit criteria: green commands above; plan/index/checklist/status consistent; evidence logs tracked; CI runner status explicitly stated (working or blocked with evidence).

## Phase 1 — Standard-mode window host B0 and UI/E2E base (M, ~2-4 weeks)

Goal: a real desktop host that opens a signed package visibly, with an automated way to assert screen content, DOM/state, clicks, screenshots, and failures.

### Task 1.0: Window-form spike (timebox <= 1 day)

- [ ] Implement a throwaway spike comparing (A) existing OSR frame path + Rust window blit, and (B) CEF native window mode.
- [ ] Run the same five probes for both: open + resize + clean close; render a compiled counter package; read page state via debug channel; simulate click + assert state; save a screenshot under a virtual display (Xvfb).
- [ ] Pre-registered decision rule: choose B only if all five probes pass with no blocking platform unknowns and no more custom host glue than A; otherwise choose A. Record measurements, lines/glue notes, and the verdict in `docs/plans/mvp-roadmap/evidence/phase1/window-spike.md`.
- [ ] Record the losing option's failure/measurement reason; if A wins, register a follow-up item for production-grade GPU compositing performance review (Phase 5 / MVP G2).

Acceptance: spike evidence file exists with all five probe results and the explicit verdict; no production code depends on the losing branch.

### Task 1.1: Windowed Linux host (B0)

- [ ] Implement the winning window path in `crates/omnilet-container`: open a real window, present frames, forward resize and input, clean shutdown; keep the existing headless `--dir` proof lane intact.
- [ ] Support loading a signed package with the same fail-closed verification as the headless lane; add a clearly separated development flag for unpacked directories and an explicit failure message/exit code for bad signatures, missing manifests, and engine boot failures.
- [ ] Add B0 dev-shell features from `docs/contracts/devtools-spec.md` §1: watch/hot-reload on file change (bounded, debounced) and a local-only debugging port (default loopback, disabled or explicit opt-in otherwise).
- [ ] Add unit tests for argument parsing, watch debounce/state, error mapping; keep CEF process-launch ordering untouched (CEF-01).

### Task 1.2: Container UI/E2E harness

- [ ] Build `scripts/e2e/container` (or equivalent testlab driver): launch the real binary with a compiled+signed fixture, wait for readiness, assert page text/state, perform clicks, capture screenshots and logs, and tear down reliably.
- [ ] Use the debug port via Playwright `connectOverCDP` if the Task 1.0 probe proves stable; otherwise use the CDP protocol directly plus container eval/screenshot assertions. No hand-written HTML fixtures: consume real compiler output.
- [ ] Add screenshot baselines (first frame + counter state) with a documented viewport/font/scale setup and a pixel-diff threshold; verify deterministic repeated runs.
- [ ] Add failure-injection cases: tampered package rejected, missing manifest rejected, engine boot failure exits non-zero with a named error, headless fallback works without `DISPLAY`.
- [ ] Add tests to `pixi run test-e2e-container` and wire into the Phase 1 acceptance script.

### Task 1.3: Windows/macOS wry host (Phase 1b, blocked on platform machines)

- [ ] Reuse the existing `container-core-wry` design, narrowed to Windows/macOS only per D18 (Linux stays CEF).
- [ ] Implement the wry-backed `WebViewBackend`/window host on Windows (WebView2) and macOS (WKWebView); verified on the corresponding real machine/runner only.
- [ ] Add the same scenario set (open signed package, render counter, click, storage, failure cases) behind the platform-agnostic E2E driver.
- [ ] Prerequisite gate: a Windows and a macOS build/run environment must exist before this task can be marked complete. If unavailable, mark the task and platform boxes *UNVERIFIED* rather than done.

Acceptance for Phase 1:

```bash
pixi run ci-all
pixi run test-unit
pixi run test-int
pixi run test-ui-web
pixi run test-e2e-container
```

Exit criteria: B0 and A3 are evidenced; Linux host window + reproducible UI/E2E harness are green; Windows/macOS wry status is either verified on real machines or explicitly listed as blocked/unverified. One human visual check of the real window is recorded as T4/manual evidence, not conflated with automated tests.

## Phase 2 — Security, update, and distribution closure (L, ~3-6 weeks)

Goal: make the standard-mode product safely shippable: verified capabilities, fail-closed updates with rollback, and a distributable Linux runtime.

### Task 2.0: Pre-phase adjudications

- [ ] Walk and record the deferred P3/P2/P1 cards listed above before writing code for them; update this plan's adjudication table with the results.

### Task 2.1: P3 permission lane

- [ ] Implement an out-of-package grant store keyed by signed app identity + capability word; persist decisions across restarts; implement the adjudicated rollback/remove/re-add semantics.
- [ ] Add first-use interception at the single native bridge dispatch point (D8-3/D29): low-sensitivity default silence with audit record; higher sensitivity routes through the prompt channel; denied/revoked calls fail closed.
- [ ] Add the prompt channel/UI surface for the standard host (using the adjudicated host callback or overlay form); include structured audit logging (local JSONL first, console-compatible schema later).
- [ ] Tests: grant state-machine unit tests, permission matrix integration tests, UI prompt E2E (allow/deny/revoke), storage isolation and audit-log regression.

### Task 2.2: P2 update slice

- [ ] Implement directory-level diff apply (manifest `files[]` unit) and atomic local update application.
- [ ] Implement the full local chain: release fixture -> local object-store/CDN stub -> download -> verify signature/hash -> switch -> launch -> crash-loop rollback (dry-run included).
- [ ] Fault injection E2E: corrupted diff, wrong hash, truncated package, switch interruption, startup crash loop triggers rollback, audit/log evidence.
- [ ] Wire update/rollback scenarios into `test-e2e-container`; keep R2 tamper refusal green.

### Task 2.3: P1 distribution slice

- [ ] Implement release-time CEF runtime resolution (rpath `$ORIGIN` or install-tree layout) and parameterized resource/locale paths; remove dev-only path assumptions.
- [ ] Generate machine-checkable runtime dependency fields/install manifest from the `ldd` closure; build the adjudicated Linux package form (tar/deb per ruling).
- [ ] Add a clean-environment smoke: install from the produced artifact, open/verify a signed fixture (headless and window if available), then uninstall/cleanup.

Acceptance:

```bash
pixi run ci-all
pixi run test-int
pixi run test-e2e-container
# plus the Phase 2 distribution smoke script and permission/update matrices
```

Exit criteria: C1/C2, D1/D2, P1 complete with evidence; permission and rollback scenarios pass under the Phase 1 container harness; every new gate has a planted-red proof.

## Phase 3 — Console and full-chain E2E (E1/E2 + T3, L, ~4-6 weeks)

Goal: replace the console stub with a usable TS full-stack management surface and prove the release-to-container flow end to end.

### Task 3.0: Pre-phase adjudications

- [ ] Walk O1 (operations/auth), KMS/signing-key handling, release/canary/review rules, and storage/CDN test-double cards; record results.

### Task 3.1: Console backend

- [ ] Implement TS backend (Node + PostgreSQL per D6): schema/migrations, app/version/manifest/release/canary/review/audit domains, authenticated API, signing call-out reusing the existing signing implementation, audit event stream.
- [ ] Integration tests with an isolated test database and deterministic fixtures; no mock API in E2E.

### Task 3.2: Console frontend

- [ ] Build the management UI flows: app/version management, release/canary/review, key/KMS settings, error/empty/loading states, permission-gated actions.
- [ ] Add Playwright E2E covering login, CRUD, release/canary/review main flows, failure states; include accessibility checks for critical flows and screenshot baselines.

### Task 3.3: Full-chain E2E

- [ ] Chain: console publish -> local storage/CDN -> container update -> signature verify -> apply -> launch -> DOM/screenshot probe -> rollback.
- [ ] Reuse the Phase 1 container driver and Phase 2 update fixtures; one command runs the chain.

Acceptance:

```bash
pixi run test-e2e-console
pixi run test-e2e-container --scenario full-release-chain
pixi run ci-all
```

Exit criteria: E1/E2 evidenced; console UI and full-chain E2E green in isolated environments; no secrets in fixtures/logs.

## Phase 4 — Mobile hosts, engine matrix, channels, and workers (XL, ~6-10 weeks)

Goal: deliver B1-B4 with automated mobile simulation plus explicit real-device sign-off.

### Task 4.0: Pre-phase adjudications

- [ ] Walk Worker L1/L2/L3 boundary, mobile embedding forms, and C ABI surface cards.
- [ ] Before 4b: confirm a macOS build/test resource exists; if not, mark 4b blocked rather than silently manual.

### Task 4a: Android first

- [ ] Add the Android container SDK embedding and a demo host app (open / background / foreground / destroy lifecycle); C ABI bridge boundary.
- [ ] Integrate V8 as the Android logic engine; confirm rquickjs lite flavor build and demo on the supported target.
- [ ] Implement the standard-mode StructuredChannel and the HMI SharedRingBuffer contract/implementation boundary with a unified setData API; worker L1 first (and L2/L3 per ruling).
- [ ] Emulator E2E on Linux KVM (or testlab Android lane): install APK, launch, open a signed offline package, assert page text/state, tap, storage, lifecycle; collect logcat/screenshots.
- [ ] Mark T4 real-device sampling as pending until actually run.

### Task 4b: iOS second

- [ ] Add the iOS container embedding and demo host (WKWebView standard path; Swift/ObjC glue); integrate JSC.
- [ ] Reuse the same scenario manifest as Android through the macOS testlab adapter (xcodebuild + simctl/XCTest) on real macOS hardware/runner.
- [ ] R1: run the same business-API test set across JSC/V8/rquickjs and assert the engine-consistency diff is empty; include a planted-bad probe.
- [ ] Record T4 real-device smoke separately.

Acceptance:

```bash
pixi run ci-all
pixi run test-int
pixi run test-e2e-mobile --platform android
pixi run test-e2e-mobile --platform ios   # only on macOS runner; otherwise reported blocked
```

Exit criteria: B1-B4 evidenced to the ruled boundary; R1 green with bidirectional proof; Android emulator E2E green; iOS either verified on macOS or explicitly blocked/unverified.

## Phase 5 — Performance, red-lines, and MVP acceptance (M, ~3-5 weeks)

Goal: turn features into measurable, release-gated MVP acceptance.

Tasks:

- [ ] Build automated measurement harness for cold start, memory baseline, package size, first-frame time; fixed environment metadata in outputs.
- [ ] G1 lite flavor: measure cold start <50ms, memory <15MB, size delta <5MB; record actual numbers and gaps without moving thresholds.
- [ ] G2 standard flavor: measure and backfill `docs/tech-whitepaper.md` §9 standard column through the required document/decision path.
- [ ] F3 red-lines: wire R1 (engine consistency), R2 (signature fail-closed), R3 (compiler golden whitelist) into one release gate; keep bidirectional red/green evidence for each.
- [ ] A1 manual WeChat DevTools sign-off; A2 browser matrix (Chrome/Firefox/Safari/Edge; automate what is possible in Playwright, list the rest as T4); Windows/macOS/Linux real-desktop and install smoke; mobile real-device sampling.
- [ ] Security review (`security-hardening` checklist) and known-risk register (including the yanked transitive lock warning) before release candidate.
- [ ] `accept-mvp` script prints the 21-entry checklist with status (pass / unverified / blocked) and evidence pointers; it must never fabricate a pass.

Acceptance:

```bash
pixi run ci-all
pixi run accept-mvp
```

Exit criteria: all 21 entries pass with evidence or remain explicitly open; release candidate built, installed/upgraded/rolled back in a clean environment; gates and perf baselines green.

## Track H — Post-MVP HMI self-draw renderer (post-MVP per adjudication 1 A)

Scope is deferred by ruling; the MVP checklist is unchanged. When opened (new decision if MVP scope changes):

1. DisplayList v1 minimal-op contract + deterministic headless renderer proof (layout via taffy, wgpu/skia-safe backend), golden PNG comparison and input-injection tests.
2. Compiler HMI target emitting DisplayList and the shared semantic test set against standard mode.
3. HMI host surface/input/IME/accessibility basics and local WebView OSR (WPE on Linux, WebView2 Composition on Windows) as a separate slice.

## Track T — Multi-platform simulation test lab (VM / emulator / AI agent scaffolding)

### Analysis and feasibility

The goal is a repo-owned scaffold that can fetch/prepare platform environments, build/deploy, run the same scenario, collect evidence, and expose a machine-readable interface for AI agents. It must not pretend simulation equals a real device.

Measured local capability (2026-12-17): `/dev/kvm` exists, host is x86_64 with 12 CPUs, ~11 GiB RAM and ~373 GiB free disk; `qemu-system-x86_64`, `adb`, and `emulator` are not installed yet.

**Adopted architecture (optimal solution): one scenario layer + target-native provider adapters.** The operational split is two tiers (Tier 1 general Linux/KVM virtualization and emulation; Tier 2 Apple-hardware lane), but the boundary is by provider, not "everything non-Apple is QEMU". Each target uses its native tooling: containers for fast Linux checks, QEMU/KVM for clean Linux VMs, Android's official emulator (not hand-rolled generic QEMU), QEMU-Windows or a native Windows runner as interchangeable providers, and real Mac hardware (or a remote/cloud Mac runner) for macOS/iOS. A scenario manifest never contains provider-specific shell commands; providers translate the same build/deploy/act/assert steps, and evidence records the provider identity and image digest.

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
| Tier 1: general Linux/KVM virtualization   |    | Tier 2: Apple-hardware lane     |
|  linux-container   (fast, local/CI)        |    |  apple-local  (real Mac)        |
|  qemu-linux        (cloud-init, snapshots) |    |  apple-remote (SSH/cloud Mac)   |
|  android-emulator  (official AVD + adb)    |    |  Xcode/simctl, WKWebView, JSC   |
|  windows providers (swap without scenario):|    |  no Linux-QEMU macOS path       |
|    qemu-windows (BYO licensed image)       |    +---------------------------------+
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
| Linux (fast) | `linux-container` | Container/current Linux environment for unit, compiler, Vite/vitest, quick CEF checks | No guest OS license | Not a clean-OS install test; no real desktop GPU |
| Linux (clean/desktop) | `qemu-linux` | QEMU/KVM + Ubuntu cloud image + cloud-init + qcow2 overlay snapshot | Free cloud image; pin URL + sha256 | No real GPU; CEF software GL/OSR; nested virtualization performance |
| Android | `android-emulator` | Android SDK `sdkmanager`/`avdmanager` x86_64 image, headless emulator, adb + UI Automator/Maestro | SDK license accepted; system images freely downloadable | Emulator WebView/GPU not vendor-device parity; T4 real-device sampling stays mandatory |
| Windows | `qemu-windows` or `windows-runner` | QEMU/KVM with user-supplied licensed image/VHDX (WinRM/OpenSSH, WebView2/MSVC) OR native/cloud Windows runner; swap without changing scenarios | Windows license required; never auto-download/ship Windows images | QEMU provisioning heavy; native/cloud runner preferred when available; GUI automation less stable than Linux |
| macOS desktop | `apple-local` or `apple-remote` | Real Mac with Xcode/Swift or SSH/cloud Mac runner; optional clean-install macOS guest VM on Apple hardware only if later justified | Apple hardware/EULA; no macOS image download | No Linux-QEMU macOS path; hardware/cloud cost |
| iOS simulator/device | `apple-local` or `apple-remote` | Real Mac with `xcrun simctl`/XCTest; real device via T4 | Apple tooling/licensing; simulator is not a real device | Cannot run on Linux; real-device smoke stays T4 |

### Proposed scaffold (future paths; created at Track T implementation)

```text
scripts/testlab/
  testlab.py                 # stdlib-oriented CLI: doctor, image, up, down, run, evidence, gc
  providers/                 # adapters: linux-container, qemu-linux, android-emulator,
                             #           qemu-windows / windows-runner, apple-local / apple-remote
  profiles/                  # declarative env profiles bound to a provider + image/digest
  scenarios/                 # shared scenario manifests (JSON); no provider-specific commands
  provisioning/              # cloud-init seeds, Android AVD setup, Windows/macOS bring-up notes
  README.md                  # image sourcing, licensing, security, evidence layout
```

Provider contract: each provider declares supported capabilities (build, deploy, run, screenshot, input, device-log, snapshot/reset) and maps the shared scenario actions to its native tooling. A missing capability blocks the scenario explicitly; it never falls back silently to another provider.

CLI contract for both humans and AI agents (JSON output on stdout, logs/artifacts in files):

- `testlab doctor` -> availability matrix (KVM, qemu, adb, emulator, images, disk/RAM, platform adapters) and blockers.
- `testlab image fetch <id>` -> only pinned free images (Linux cloud image, Android SDK images); fail closed with a license notice for Windows/macOS entries (bring-your-own image/machine).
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

- **TL-0 (Phase 0)**: `doctor` + profile/scenario schema + JSON report; measure current machine; document image licensing and security boundaries.
- **TL-1 (Phase 0/1; prerequisite for Phase 4a)**: `linux-container`, `qemu-linux`, and `android-emulator` providers; prove a pinned Linux cloud VM boots, an Android emulator boots headless, both run one shared smoke scenario and reset from snapshot.
- **TL-2 (before Phase 1b)**: Windows provider lane: `windows-runner` (native/cloud preferred) or `qemu-windows` consuming a user-provided licensed base image; boots, syncs repo, builds wry host, installs WebView2, runs one UI/E2E scenario with screenshot.
- **TL-3 (before Phase 4b)**: `apple-local` / `apple-remote` providers on a real Mac or cloud Mac runner; builds host, runs simctl/XCTest scenario; explicitly no Linux-QEMU macOS path.
- **TL-4 (continuous)**: agent-facing wrapper, scenario library shared across lanes, parallel runs, cleanup/garbage collection, evidence bundles.

Acceptance for Track T: `pixi run testlab doctor` returns a valid JSON capability report; TL-1 smoke evidence is tracked; TL-2/TL-3 are either verified on real machines or explicitly reported blocked. Risk: virtualized GPU/WebView behavior differs from real hardware; real-device T4 acceptance remains mandatory.

## Proposed test/acceptance task surface

| Task | Purpose | Available from |
|---|---|---|
| `pixi run test-unit` | cargo test + pnpm -r test + clippy | Phase 0 |
| `pixi run test-int` | compiler golden/structure/behavior + signatures + permission/update integration + R1 when available | Phase 0 (grows) |
| `pixi run test-ui-web` | Playwright browser tests on compiled web artifacts | Phase 0 |
| `pixi run test-e2e-container` | real container process: open, assert DOM/state, click, screenshots, failure injection | Phase 1 |
| `pixi run testlab doctor` / `testlab run ...` | multi-platform VM/emulator lane | Track T TL-0+ |
| `pixi run test-e2e-console` | Playwright console UI + API + full release chain | Phase 3 |
| `pixi run test-e2e-mobile --platform android|ios` | emulator/simulator E2E | Phase 4 |
| `pixi run accept-mvp` | checklist verdict with evidence pointers | Phase 5 |

## Risk register

| Risk | Impact | Mitigation |
|---|---|---|
| KVM/VM resources or nested virtualization unavailable in CI | Linux VM/Android emulator lanes fail or slow | `testlab doctor` blocks early; snapshot reuse; keep headless Linux gates as fallback; dedicated machine requirements explicit per phase |
| Windows licensing/image supply | Phase 1b blocked | User-provided licensed base image or Windows runner; no unlicensed auto-download |
| macOS hardware absent | Phase 4b blocked; WKWebView/JSC unverified | Confirm Mac/runner before Phase 4b as ruled; use T4 real-device record, never claim Linux-VM macOS |
| Virtualized GPU/WebView differs from real device | False confidence, device-only bugs | Separate T3-sim vs T4 labels; real-device smoke mandatory |
| New UI/E2E tests flaky | Slow feedback, ignored failures | deterministic fixtures, fixed viewport/clock, bounded waits, repeat-run check, evidence capture |
| Plan/state drift (seen with slice2) | Stale status misleads decisions | Phase closeout task in every phase; index update and evidence in same commit |
| P3/P2/console pre-phase rulings delayed | Phase 2/3 blocked | Cards scheduled at each phase kickoff; this plan lists them explicitly as open |

## Open items

- Phase 2/3/4 pre-phase adjudications listed above.
- Track T Windows image sourcing/licensing policy and macOS hardware/cloud-runner choice.
- `.github/workflows/ci.yml` runner availability after the conditional-host ruling (C): local Linux is the immediate gate; platform machines are gates by phase.
- A1 WeChat DevTools manual acceptance and T4 real-device checklist remain external manual gates until executed.
