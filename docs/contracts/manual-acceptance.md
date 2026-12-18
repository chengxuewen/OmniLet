# Manual Acceptance Runbook (A1 / A2 / T4)

**Date**: 2026-12-18 | **Owner**: Phase 5 Task 5.4 | **Status**: unverified

This runbook defines the human acceptance gates that automated tests cannot
replace. Each gate stays `unverified` or `blocked` until a human executes it and
records evidence at the named path. T3-sim/emulator results never tick a T4
real-device gate. Checklist entries A1/T4 remain unverified in
`docs/acceptance/mvp-evidence.json` until the records exist; A2 was closed for
MVP by D50 ruling on automated matrix + documented unavailable hosts while this
runbook keeps its human record path for future host expansion.

## Gate A1 — WeChat DevTools sign-off

- **Status**: unverified
- **Execute**: from the repo root run `pixi run pnpm --dir compiler exec tsx src/cli.ts --dir compiler/tests/fixtures/counter --out /tmp/omnilet-a1-wechat --target wechat --mode dev`; import `/tmp/omnilet-a1-wechat` in WeChat DevTools with a test account; confirm initial text `0`, rows `a`/`b`, click `+1` three times to reach `3`, and check the console is clean. Record DevTools version, OS, operator, date and package artifact hash.
- **Evidence**: write the signed human record to `docs/plans/mvp-roadmap/evidence/phase5/manual/A1-wechat-devtools.md` including screenshots or paths to screenshots; only after that update A1 in `docs/acceptance/mvp-evidence.json` and the checklist.
- **Record format**: `- Date: YYYY-MM-DD`, `- Operator:`, `- DevTools/OS:`, `- Package sha256:`, `- Result: pass|fail`, `- Evidence:`, `- Notes:`.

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

A1 and T4 remain `unverified` on this Linux host; A2 was closed for MVP by
D50 ruling A as recorded above. Existing automated evidence (Playwright
Chromium/Chrome/Edge/Firefox/WebKit, CEF container, Android AVD lite, Phase 1
windowed T4 record) remains partial evidence for the open manual gates.
