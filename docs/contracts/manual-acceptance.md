# Manual Acceptance Runbook (A1 / A2 / T4)

**Date**: 2026-12-23 | **Owner**: Phase 5 Task 5.4 (D51/Task 4 update) | **Status**: active (A1 record-only passed; A2 closed D50; T4 unverified)

This runbook defines acceptance gates that automated tests cannot fully replace.
Each gate stays `unverified` or `blocked` until its evidence record exists: A1 is
the automated record-only renderer benchmark (Adjudication 1 ruling A), while
A2/T4 require human execution records. T3-sim/emulator results never tick a T4
real-device gate. A1 is `pass` in `docs/acceptance/mvp-evidence.json` after the
2026-12-23 benchmark record; T4 remains `unverified`; A2 was closed for MVP by
D50 ruling on automated matrix + documented unavailable hosts while this runbook
keeps its human record path for future host expansion.

## Gate A1 — renderer-level performance benchmark (D51 replacement)

- **D51 note (2026-12-23)**: the former WeChat DevTools human sign-off criterion
  is retired with external mini-program compilation targets. A1 is repurposed to
  the renderer-level performance benchmark required before any performance
  positioning claim; the prebuilt WeChat artifact and old WeChat runbook remain
  historical evidence only and must not tick A1.
- **Adjudication 1 (2026-12-23, user ruled A)**: A1 is a **record-only pass** —
  the benchmark record must be complete/reproducible with explicit gaps; pass
  does not claim performance superiority, and a numeric threshold or superiority
  claim needs a later ruling.
- **Status**: pass
- **Execute**: on the fixed Linux reference host, render the same unified
  DSL/TS sample on the own runtime and record startup, memory, frame time, and a
  large-data chart or 3D scenario against at least one WebView/CEF baseline
  (Flutter/Qt optional); state exact fixture, engine/flavor, renderer mode,
  host/build metadata, warmup/run counts and raw samples. Do not treat the D47
  V8 C-ABI logic probe as renderer-level evidence (it runs without renderer/CEF).
- **Evidence**: recorded at
  `docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.json` and
  `docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.md`
  (harness `scripts/renderer_benchmark.py`); A1 in
  `docs/acceptance/mvp-evidence.json` and the checklist updated from that record.
- **Record format**: `- Date: YYYY-MM-DD`, `- Operator:`, `- Host/Build:`,
  `- Fixture/Scenario:`, `- Renderer/Engine:`, `- Baseline:`,
  `- Metrics: startup_ms / peak_mb / frame_ms / size_delta_b`,
  `- Result: pass|fail`, `- Evidence:`, `- Notes:`.

## Gate A2 — Browser matrix and desktop/install smoke

- **Ruling note (D50, 2026-12-18)**: checklist A2 was closed for MVP by user
  ruling A using the automated Linux browser matrix (Chromium/Chrome/Edge/Firefox/
  WebKit 6/6 each), Linux signed-package desktop evidence and documented
  unavailable hosts (`docs/plans/mvp-roadmap/evidence/phase5/a2/acceptance-record.md`);
  this runbook's human record path remains for any future branded Safari or
  Windows/macOS desktop expansion.
- **Status**: unverified
- **Execute**: compile the counter fixture with `--target web`; open the artifact in Chrome, Firefox, Safari and Edge (or document unavailable hosts) and verify initial `0 / a / b` plus `+1` to `3`, no console errors and `omnilet-` styles intact. Run the desktop/install smoke on Windows, macOS and Linux: load the unpacked package from the standard host, confirm the window opens, the counter renders and `probe=OK`/normal interaction works; for install-tree testing run the deliverable binary/install steps documented by the distribution slice if available. Record OS, browser/runtime versions, operator, date and artifact hashes.
- **Evidence**: write the signed human record to `docs/plans/mvp-roadmap/evidence/phase5/manual/A2-web-desktop.md` with browser/desktop logs or screenshots; only then update A2 in `docs/acceptance/mvp-evidence.json` and the checklist.
- **Record format**: table rows `Browser/OS | Version | Steps | Result | Evidence` plus `- Date:`, `- Operator:`, `- Package sha256:`, `- Notes:`.

## Gate T4 — Real-device sampling template

- **Status**: unverified
- **Execute**: run the release-candidate package on each available real device/platform sample: Windows WebView2 + V8, Linux WebKitGTK/Flatpak + V8 and lite where applicable, macOS/iOS WKWebView/JSC, Android WebView + V8 (and lite where applicable), and the Web artifact browser matrix. For each row verify package verification, open, unified `setData` update, foreground/background or lifecycle switch where supported, destroy, and record engine/flavor plus device build fingerprint. Sampling must include at least the vendor-fragmentation sample named in the checklist when available.
- **Evidence**: copy and fill `docs/plans/mvp-roadmap/evidence/phase5/manual/T4-real-device.md` with the completed row table and attach logs/screenshots paths; only then update the relevant checklist/manifest entries. Unavailable platforms stay `blocked` with reason.
- **Record format**: table columns `Platform/Device | OS/build | Engine/flavor | Package sha256 | Checks executed | Result | Operator/date | Evidence` plus a final `- Overall result:` and `- Blocker notes:` line.

## Current status

A1 is **pass (record-only, Adjudication 1 ruling A)** from the 2026-12-23
renderer benchmark record (standard CEF path, explicit gaps recorded). T4
real-device sampling remains `unverified` on this Linux host; A2 was closed for
MVP by D50 ruling A as recorded above. Existing automated evidence (Playwright
Chromium/Chrome/Edge/Firefox/WebKit, CEF container, Android AVD lite/standard V8,
Phase 1 windowed T4 record) remains partial evidence for the open T4 gate.
