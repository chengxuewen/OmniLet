# Track H D9 — Real X11 IME Service, Candidate Window, and Caret-x Geometry Implementation Plan

> Status: ⏳ planned | opened 2026-12-27
> Goal: close D8's remaining host-input gaps on the fixed Linux X11 baseline by connecting the existing winit XIM path to the system ibus/libpinyin service, verifying real preedit/commit and candidate-window presence, and replacing the D8 full-input-box IME cursor area with exact caret-x geometry from the renderer layout.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs); D8 delivered (`docs/plans/_archive/track-h-d8-host-input/PLAN.md`); Adjudications 1-6 (2026-12-27, user-adjudicated one by one; A/A/A/A/A/A; see Adjudication record).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D Task D9; delivered dependency `docs/plans/_archive/track-h-d8-host-input/PLAN.md`.
> Execution gate: **NOT opened** — detailed task breakdown, expert-panel review, and execution gate come after this adjudication record; nothing runs until the user says go.

## Adjudication record (2026-12-27, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | Real IME access path: keep winit's X11 XIM path and connect to system ibus + libpinyin (A) | No direct IBus D-Bus client or custom Xlib/XIM binding in D9; explicit `XMODIFIERS=@im=ibus`; accept winit X11 position-only cursor area and XIM spot limitations |
| 2 | Fixed-X11 environment: use system ibus on `DISPLAY=:0`; save/switch/restore the active engine through a command-level shell wrapper with trap (A) | Smoke stays pure test code; fail-closed when ibus/libpinyin unavailable; restore engine on success/failure/timeout; dedicated or quiescent desktop prerequisite remains |
| 3 | Caret-x geometry source: expose a pure caret-rect query in `omnilet-hmi-render` shared with the render path, with a thin session wrapper (A) | No `DynamicFrame` public field change, no DisplayList op or Renderer trait change; tests cover ASCII/CJK/preedit/cursor movement |
| 4 | IME cursor area semantics: caret marker `{x: rounded suffix_x, y: inner.y, width: 1, height: inner.height}`; recompute after each successful event and emit only on change (A) | Matches D7 rendered 1px caret; D7/D8 goldens and rendering unchanged; preedit internal composition-cursor geometry remains a follow-up non-goal |
| 5 | Service lifecycle/external disable: keep D8 focus-authority policy; do not auto-re-enable on `Ime::Disabled`; measure and document winit XIM service destroy/fallback behavior (A) | `Disabled` remains notification-only; automatic recovery is deferred to a later platform round with a real recovery signal; sync/async mode effects recorded |
| 6 | Verification contract: extend `window_smoke` keeping the eight lines unchanged and appending ninth `IME_SMOKE ...`; hard-assert real preedit/commit and exact caret-x actions, hard-assert candidate-window presence via before/during screenshot diff, record candidate bbox/offset without hard-asserting placement (A) | Do not lock a specific committed Hanzi (libpinyin frecency varies); fail-closed on missing ibus/engine/screenshot/preedit/commit/candidate; placeholder candidate position remains a documented XIM boundary |

Open items: none skipped. Follow-up items intentionally outside D9: preedit internal composition-cursor rendering/geometry, direct IBus D-Bus/custom candidate-window implementation, exact candidate-window placement assertion, non-X11 hosts, clipboard/selection/undo/multiline, local WebView OSR.

## Scope notes

- Fixed Linux X11 baseline remains the only host target: Ubuntu 20.04 x86_64,
  `DISPLAY=:0`, explicit `XAUTHORITY` and `XMODIFIERS=@im=ibus` passed at
  invocation, never hardcoded in source.
- Preserve D1-D8 contracts, golden hashes, frozen Renderer three ops, and the
  exact eight-line `window_smoke` prefix; D9 appends exactly one ninth
  `IME_SMOKE` line only after real IME assertions and candidate-window
  observation pass.
- No real OS input-method service work on Wayland/Windows/macOS yet, no
  AT-SPI, clipboard, selection/undo/redo, multiline controls, DisplayList v4 or
  new ops, compiler/Web runtime/golden changes, CSS/font manifest changes,
  performance thresholds, or OS-level partial presentation.
- Shared-desktop residual risks from D8 remain: `focus_window()` steals focus;
  `XWarpPointer`/XTEST move the pointer and emit pointer events; a guard failure
  after `XWarpPointer` may leave the pointer moved; a small check-to-event race
  remains; the temporary ibus engine switch must be restored even on failure;
  use a dedicated or quiescent X11 desktop.
- Next step before execution: write the detailed task plan (Tasks/files/
  interfaces/steps/commands), then run expert-panel review and adjudicate its
  findings before opening the execution gate.
