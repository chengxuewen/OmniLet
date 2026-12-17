# Phase 1 T4/manual visual check record

- **Tier**: T4 real-device/manual (human eye), explicitly not an automated test result.
- **Requirement**: a human confirms the real Linux native window opened and shows the compiled counter app visibly (initial `0 / a / b`, click increments to `1`).
- **Artifacts for inspection** (automated screenshots, not a substitute for the human pass):
  - `docs/plans/mvp-phase1/evidence/task-1.1-windowed.png`
  - `docs/plans/mvp-phase1/evidence/e2e/first-frame.png`
  - `docs/plans/mvp-phase1/evidence/e2e/counter-state.png`
  - `docs/plans/mvp-phase1/evidence/window-spike-b-initial.png`
- **How to check**: run `pixi run test-e2e-container` (opens the real CEF native X11 window on the host display, or start an Xvfb and run with `DISPLAY` set), observe the window and counter click.
- **Status (2026-12-17)**: **PENDING** — automated CDP state/click/screenshot and X11 window measurements are green, but no human visual confirmation has been recorded yet. Do not mark T4 or Phase 1 exit as passed until a human records the observation here.
