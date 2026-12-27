# Track H D10 — Input Editing Closure (selection, pointer drag, undo/redo) Implementation Plan

> Status: ⏳ planned | opened 2026-12-27
> Goal: close the single-line input editing loop on the fixed Linux X11 baseline: keyboard and pointer (click/drag) selection, per-input coalesced undo/redo, minimal editing shortcuts, selection highlighting using existing DisplayList v3 ops, and a tenth fixed-X11 smoke line proving selection and undo/redo end to end.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs); D9 delivered (`docs/plans/_archive/track-h-d9-real-ime-caret/PLAN.md`); Adjudications 1-5 (2026-12-27, user-adjudicated one by one; A/B/A/A/A; see Adjudication record).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D Task D10; delivered dependency `docs/plans/_archive/track-h-d9-real-ime-caret/PLAN.md`.
> Execution gate: **NOT opened** — topic adjudications recorded 2026-12-27; detailed task plan, panel review and execution gate remain pending explicit user confirmation.

## Adjudication record (2026-12-27, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | D10 scope: editor core only — selection + undo/redo; system clipboard deferred to a separate future round (A) | No new Cargo dependency or clipboard transport in D10; Ctrl+C/X/V stay no-op; internal clipboard not added |
| 2 | Selection interaction: keyboard selection plus full pointer click-to-caret and drag selection on fixed X11 (B) | Requires pure x-to-text-offset hit-test geometry, pointer drag state, XTEST drag proof; D8 click/tap behavior and eight-line prefix preserved |
| 3 | Undo/redo history: per-input stacks with coalesced consecutive plain typing, bounded stacks, external value updates clear that input's history (A) | Cursor/selection snapshots restored with history; cursor/selection moves, IME commits, deletions, selection replacement and external updates break coalescing |
| 4 | Shortcut/modifier scope: minimal editing shortcuts only — Ctrl+A, Ctrl+Z, Ctrl+Y / Ctrl+Shift+Z, Shift+Left/Right/Home/End (A) | Other Ctrl combos (including C/X/V), Alt/Super stay ignored; word movement/deletion and a generic configurable keybinding layer deferred |
| 5 | Rendering and verification: reuse existing DisplayList v3 FillRect selection highlight through input render state; keep frozen Renderer ops; append tenth `EDIT_CLOSURE_SMOKE ...` line after D9 nine-line prefix (A) | No DisplayList op/version change; default goldens unchanged; smoke proves real pointer drag, Shift selection, Ctrl+A/Z/Y end to end; failure prints WINDOW_SMOKE_ERROR and no tenth line |

Open items: none skipped. Follow-up items intentionally outside D10: system clipboard (copy/cut/paste across apps), word movement/deletion, internal clipboard, generic configurable keybinding table, multiline editing, AT-SPI, preedit internal composition-cursor geometry, exact candidate-window placement, direct IBus D-Bus/custom candidate windows, non-X11 hosts, local WebView OSR, DisplayList v4/new ops, CSS/font manifest changes.

## Detailed plan pending items

The detailed task plan and expert-panel review must settle the implementation details after these five topic rulings:
- Selection range representation in the input render state, selection highlight color/alpha using existing style tokens, and selection rendering order relative to clip/text/caret.
- Pure renderer geometry for x-to-text-offset hit testing across ASCII/CJK prefix shaping and bounds.
- Pointer press/move/release/drag event shape in `WinitInputState` and `HostInputAdapter`, click-to-caret behavior, and preserved tap/focus semantics for D8.
- Per-input bounded history entry shape, coalescing rules, cursor/selection restoration, IME/external-update boundaries.
- Minimal shortcut dispatch allowlist and no-op behavior for deferred Ctrl+C/X/V and deferred word movement keys.
- Exact tenth smoke line tokens, edit-closure stage deadline/XTest sequence, and failure semantics while keeping the D9 nine-line prefix unchanged.
