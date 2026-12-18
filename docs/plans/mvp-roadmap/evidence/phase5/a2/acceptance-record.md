# A2 acceptance record (2026-12-18, D50 card A)

**Status**: satisfied for MVP by user ruling D50 (not a fabricated human
browser-operator signature). Corresponding `../manual/manual-gates.json` A2
status is `closed_by_ruling` with `executed: false`.

## Basis

- User ruling D50 card A scoped A2 to the automated browser matrix plus Linux
  desktop evidence, with unavailable hosts documented explicitly.
- Automated matrix: the same compiled counter web artifact passed 6/6 Playwright
  behavior tests (initial `0 / a / b`, tap `+1 x3 -> 3` plus same-tick double
  tap, detach freeze, localStorage, container closed loop, no store leak) on:
  - Chromium 136.0.7103.25
  - Google Chrome for Testing 159.0.8154.112
  - Microsoft Edge 159.0.4402.70
  - Mozilla Firefox 137.0
  - WebKit 18.4 (Playwright WebKit Linux build; UA Safari/605.1.15)
- Linux desktop evidence: signed counter package opened in the standard
  windowed CEF host with CDP click state `0 -> 1` and the human T4 visual check
  recorded in `../phase1/t4-manual.md`; automated log `../phase1/task-1.1.log`.
- Evidence logs: `browser-matrix.log`, `browser-versions.log`, `chromium.log`,
  `chrome-for-testing.log`, `edge.log`, `firefox.log`, `webkit.log`.

## Documented unavailable hosts and limitations

- Branded macOS Safari was not executed; Playwright WebKit is the
  Safari-engine proxy derived from WebKit main branch, not branded Safari
  (Playwright official browsers documentation).
- Windows/macOS desktop and install-tree smoke were not executed; no licensed
  Windows/macOS host exists here and the distribution slice is not available.
- These limitations remain recorded in `docs/governance/known-risk-register.md`;
  future branded Safari or Windows/macOS desktop verification can extend or
  re-open A2 evidence.
