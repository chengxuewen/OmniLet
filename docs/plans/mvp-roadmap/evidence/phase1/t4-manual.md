# Phase 1 T4/manual visual check record

- **Tier**: T4 real-device/manual (human eye), explicitly not an automated test result.
- **Requirement**: a human confirms the real Linux native window opened and shows the compiled counter app visibly (initial `0 / a / b`, click increments to `1`).
- **Artifacts for inspection** (automated screenshots, not a substitute for the human pass):
  - `docs/plans/mvp-roadmap/evidence/phase1/task-1.1-windowed.png`
  - `docs/plans/mvp-roadmap/evidence/phase1/e2e/first-frame.png`
  - `docs/plans/mvp-roadmap/evidence/phase1/e2e/counter-state.png`
  - `docs/plans/mvp-roadmap/evidence/phase1/window-spike-b-initial.png`
- **How to check**: run `pixi run test-e2e-container` (opens the real CEF native X11 window on the host display, or start an Xvfb and run with `DISPLAY` set), observe the window and counter click.
- **Status (2026-12-17)**: **PASS** — the human operator performed the visual check and confirmed acceptance passed in the 2026-12-17 session. Automated artifacts above remain separate T3 evidence, not a substitute for this T4 sign-off. Phase 1 exit criterion is satisfied.
