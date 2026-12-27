# Track H D10 — Input Editing Closure (selection, pointer drag, undo/redo) Implementation Plan

> Status: ✅ delivered 2026-12-27 | opened 2026-12-27 | archived 2026-12-27 at `docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md` | evidence `docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log`
> Goal: close the single-line input editing loop on the fixed Linux X11 baseline with keyboard and pointer (click-to-caret + live drag) selection, per-input coalesced undo/redo, minimal editing shortcuts, selection highlighting through existing DisplayList v3 ops, and a tenth fixed-X11 smoke line proving selection and undo/redo end to end.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs); D9 delivered (`docs/plans/_archive/track-h-d9-real-ime-caret/PLAN.md`); Adjudications 1-5 (2026-12-27, user-adjudicated one by one; A/B/A/A/A; see Adjudication record).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D Task D10; delivered dependency `docs/plans/_archive/track-h-d9-real-ime-caret/PLAN.md`.
> Execution gate: **OPENED 2026-12-27** — user authorized start of `track-h-d10-input-edit-closure` after panel re-review; Tasks 0-5 delivered and archived 2026-12-27; evidence `docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log`.

## Adjudication record (2026-12-27, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | D10 scope: editor core only — selection + undo/redo; system clipboard deferred to a separate future round (A) | No new Cargo dependency or clipboard transport in D10; Ctrl+C/X/V stay no-op; internal clipboard not added |
| 2 | Selection interaction: keyboard selection plus full pointer click-to-caret and drag selection on fixed X11 (B) | Requires pure x-to-text-offset hit-test geometry, pointer drag state, XTEST drag proof; D8 click/tap behavior and eight-line prefix preserved |
| 3 | Undo/redo history: per-input stacks with coalesced consecutive plain typing, bounded stacks, external value updates clear that input's history (A) | Cursor/selection snapshots restored with history; cursor/selection moves, IME commits, deletions, selection replacement and external updates break coalescing |
| 4 | Shortcut/modifier scope: minimal editing shortcuts only — Ctrl+A, Ctrl+Z, Ctrl+Y / Ctrl+Shift+Z, Shift+Left/Right/Home/End (A) | Other Ctrl combos (including C/X/V), Alt/Super stay ignored; word movement/deletion and a generic configurable keybinding layer deferred |
| 5 | Rendering and verification: reuse existing DisplayList v3 FillRect selection highlight through input render state; keep frozen Renderer ops; append tenth `EDIT_CLOSURE_SMOKE ...` line after D9 nine-line prefix (A) | No DisplayList op/version change; default goldens unchanged; smoke proves real pointer drag, Shift selection, Ctrl+A/Z/Y end to end; failure prints WINDOW_SMOKE_ERROR and no tenth line |

Open items: none skipped. Follow-up items intentionally outside D10: system clipboard (copy/cut/paste across apps), word movement/deletion, internal clipboard, generic configurable keybinding table, multiline editing, AT-SPI, preedit internal composition-cursor geometry, exact candidate-window placement, direct IBus D-Bus/custom candidate windows, non-X11 hosts, local WebView OSR, DisplayList v4/new ops, CSS/font manifest changes.

## Panel review findings addressed (2026-12-27)

The first expert-panel review produced six findings; the detailed plan below folds all of them in, with explicit automated acceptance below.

| # | Finding | Plan response |
|---|---|---|
| F1 | Missing task breakdown and automated test acceptance matrix | Tasks 0-5 below include failing-first steps, exact commands and an Automated Test Acceptance matrix; every task records owned tests and full gates |
| F2 | Tenth smoke line and failure path under-specified | Task 4 pins exact tenth line, stage timeout, XTEST sequence/guards, placeholder fail-closed proof, and evidence requirements |
| F3 | Pointer drag/hit-test contract missing | Task 0 defines `input_offset_at_x`; Task 1 defines selection/editor semantics; Task 2 defines session pointer APIs; Task 3 defines winit drag/live updates and tests |
| F4 | History coalescing/eviction/reconcile under-specified | Task 1 pins constants, coalescing break rules, per-input isolation, eviction, external reconcile clearing, and automated tests |
| F5 | Shortcut/modifier no-op acceptance missing | Task 3 pins the exact allowlist, swallowing/no-op behavior for Ctrl+C/X/V/Alt/Super, repeat rules, and tests |
| F6 | Selection rendering/InputRenderState/IME/golden/parity acceptance missing | Task 0 pins selection validation/rendering/color/order; Task 2 tests IME/caret/damage interactions; Task 4/5 verify ten-line smoke, goldens, parity and docs |

## Global Constraints

- All commands run through `pixi run` (D11); every task ends with one reviewable commit. Tracked docs/source comments are English-only (D33/C4); no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate; evidence is tracked (PIT-17). Format only touched files with `pixi run rustfmt --edition 2024 <file>`; do not run broad `cargo fmt` (edit-safety section 12).
- No new runtime or Cargo dependency. Existing `winit = "=0.30.13"` and dev-only `x11-dl = "=2.21.0"` are the only host dependencies used; no clipboard crates or external clipboard tools.
- Files stay under 800 lines; no `unwrap()` outside tests; clippy `-D warnings`; edition 2024. Commit snapshots must compile and keep the working tree clean.
- Fixed Linux X11 baseline only: Ubuntu 20.04 x86_64, caller-provided `DISPLAY` and `XAUTHORITY` (never hardcoded in source); `scripts/run_fixed_x11_ime.sh` supplies `XMODIFIERS=@im=ibus`, `IBUS_ENABLE_SYNC_MODE=1`, switches to libpinyin, and restores the original engine. Use a dedicated or quiescent X11 desktop; default smoke never restarts ibus.
- D1-D9 invariants: existing golden hashes and parity goldens stay byte-identical; frozen `Renderer` three ops stay unchanged; DisplayList stays v3 with no new ops; the D9 fixed-X11 prefix of exactly eight D8 lines plus `IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact` remains byte-identical in content and order. D10 appends only a tenth line on success:
  `EDIT_CLOSURE_SMOKE select_all=3 shift=2 drag=3 undo=ok redo=ok caret=exact`
  Failure/timeout/helper error prints `WINDOW_SMOKE_ERROR edit_closure ...` to stderr and exits nonzero without the tenth line; the first nine lines may already be on stdout.
- Execution gate stays NOT opened until a user start confirmation after panel re-review; implementation never begins from this plan automatically.

### D10 contract pins

- **Selection render state**: `InputRenderState` gains `pub selection: Option<(usize, usize)>` containing normalized UTF-8 byte offsets `start < end` into the focused input value. `validate_input_state` rejects selection without a focused input, non-boundary offsets, out-of-range offsets, `start >= end`, and selection on non-input focus with `DynamicLayoutError::InvalidInput`. Existing constructors gain `selection: None`; no `DynamicFrame` public field change.
- **Selection highlight**: use existing `Op::FillRect` inside the input clip and before text ops; rect is `{ x: inner.x + measure_width(value[..start]), y: inner.y, width: measure_width(value[start..end]), height: inner.height }` with pinned color `SELECTION_BACKGROUND = Color { r: 0xB3, g: 0xD4, b: 0xFF, a: 255 }`. No DisplayList op/version change; no selection emits no fill rect; default `d7-input.png` golden stays unchanged; full and partial raster must match.
- **Hit-test query**: `omnilet-hmi-render` exports
  `pub fn input_offset_at_x(tree: &DynamicNode, frame: &DynamicFrame, state: &InputRenderState, fonts: &FontRegistry, x: f32) -> Result<Option<usize>, DynamicLayoutError>`.
  `Ok(None)` when no input is focused; otherwise clamp x to the focused input's inner rect and return the nearest UTF-8 character boundary of `input.value` (ties choose the lower/left offset). Preedit width does not move the click mapping; missing focused frame node or invalid state returns `InvalidInput`.
- **Selection editing**: insertion and IME commit replace an active selection; Backspace/Delete remove the selected range; Left/Right/Home/End without Shift collapse selection to its start/end or the corresponding boundary; Shift variants extend/shrink the selection anchored at the original cursor; repeated Shift operations never split UTF-8; Ctrl+A selects `(0, value.len())` (empty value yields `None`). Non-empty IME preedit preserves value/cursor/selection, IME cancel preserves value/cursor/selection, and IME commit replaces an active selection; all IME preedit/commit/cancel events break coalescing. Click-to-caret clears selection and cancels preedit; pointer drag starts only on an input node, focuses it if needed, cancels preedit, maps start/end x offsets clamped to that input, and updates the selection live while moving (same-offset drag collapses to caret).
- **History**: per-input bounded undo/redo stacks keyed by uid; snapshot `{ value, cursor, selection }`; `MAX_HISTORY_ENTRIES = 64`, `MAX_HISTORY_BYTES = 64 * 1024` total snapshot value bytes counted across both stacks per input (evict oldest undo entries first, then oldest redo entries if needed; redo is cleared on new edit). Coalesce only consecutive non-empty `insert_text` calls while no selection is active, no IME preedit is active, same focused uid, and the last edit group is plain insertion; break coalescing on cursor/selection movement, selection replacement, any deletion, any IME preedit/commit/cancel, focus/blur, undo/redo, pointer tap/drag, and external `reconcile`. Focus switching preserves per-input stacks but breaks the active group and clears selection/ime; blur preserves stacks and clears selection/ime; undo/redo restores value/cursor/selection and emits an input callback with restored value only when value changes; external value mismatch in `reconcile` clears that input's history. No new history on no-op edits or invalid operations.
- **Shortcuts**: allowlist exactly Ctrl+A (select all), Ctrl+Z (undo), Ctrl+Y and Ctrl+Shift+Z (redo), Shift+Left/Right/Home/End (selection extensions). Winit edge swallows all other Ctrl combinations (including Ctrl+C/X/V) and adapter independently ignores Copy/Cut/Paste and Alt/Super; unsupported keys never insert text, delete, or alter selection. While IME preedit exists, only Escape cancel remains allowed (D8 precedence); shortcut events with `repeat=true` are ignored. Word movement/deletion keys stay no-op in D10.
- **Pointer drag edge**: `WinitInputState` tracks left press/cursor/release; emits existing `PointerTap { x, y }` when release movement is below `DRAG_THRESHOLD_PX = 4.0`, or `HostInputEvent::PointerDrag { start_x, start_y, x, y }` on CursorMoved while left-held once threshold is reached and on release after a drag; right/middle buttons ignored. `HostInputAdapter` routes drag through `DynamicSession::pointer_drag`, then `resync` so caret area actions stay change-only and verified against `session.input_caret()`.
- **Smoke stage**: `EditClosureStage` runs after D9 `ImeStage` in the same event loop with a fresh `EDIT_SCRIPT` 360x240 session; it explicitly disables window IME (`set_ime_allowed(false)`) and does not apply `SetImeAllowed(true)` during deterministic XTEST editing while still verifying every `SetImeCursorArea` action against `session.input_caret()`. XTEST sequence: click first input center, 250 ms settle, type `a`,`b`,`c`, Ctrl+Z, Ctrl+Y, Ctrl+A, Left, Shift+Right twice, drag from right inner edge to left inner edge with intermediate motion steps, release all keys/buttons, then Completed. Guard/keymap checks include `a,b,c,y,z,Control_L,Shift_L` and pointer/focus/topmost/containment; deadline `EDIT_CLOSURE_TIMEOUT = 8 s`; final state requires value `abc`, drag selection `(0, 3)`, observed shift selection length 2, Ctrl+A length 3, undo empty/redo restored, focused uid 2, full-vs-partial pixels equal, and `caret=exact` before printing the exact tenth line. Failure prints `WINDOW_SMOKE_ERROR edit_closure ...`, exits nonzero and emits no tenth line.
- **Scope boundary**: no system clipboard/copy/cut/paste, internal clipboard, word movement/deletion, configurable keybinding layer, multiline editing, AT-SPI, preedit internal cursor geometry, exact candidate placement, direct IBus/custom candidate, non-X11 hosts, WebView OSR, DisplayList v4/new ops, CSS/font manifest changes, performance thresholds, or WebView comparisons. Web/HMI parity fixture/golden stays unchanged unless a test proves a deliberate same-semantic update; selection highlight is HMI-local and documented as such.
- **Memory/plan state**: keep `.agents/memorys/status.md` under the 18,000-token instruction budget; plan state authority is the header line plus `docs/plans/README.md` row (D28), never checkbox counts.

## Review Focus

1. **Automated acceptance is executable** — every D10 behavior has a failing-first test in a named file, an exact `pixi run` command, and explicit pass/fail criteria; no task claims success from unexecuted tests. Pinned by the Automated Test Acceptance matrix and each Task's Step 1/Step 3 commands.
2. **Selection geometry and rendering stay single-source and contract-safe** — `InputRenderState` selection validation, `FillRect` highlight, `input_offset_at_x`, caret-x/IME area, default golden, partial pixels, and D9 contracts agree. Pinned by Task 0/2/3/4 tests and `check-goldens`.
3. **History semantics are predictable and atomic** — per-input coalesced stacks, eviction bounds, selection replacement/deletion, IME/focus/external boundaries, undo/redo callbacks, and error rollback are covered. Pinned by Task 1/2 tests.
4. **Adapter edge never surprises** — pointer click/drag threshold, live drag updates, minimal shortcut allowlist, Ctrl+C/X/V and Alt/Super no-op, repeat/preedit precedence, and caret action verification. Pinned by Task 3 tests plus fixed-X11 smoke.
5. **Ten-line smoke and closeout are honest** — first nine lines unchanged, exact tenth line only on success, failure proof with no tenth line, full gates/evidence tracked, docs/modules and plan index synced, archive moved cleanly. Pinned by Task 4/5 commands and `evidence/d10.log`.

## Panel re-review record (2026-12-27, sequential 3-role re-review)

Second independent sequential panel review (Correctness officer, Evidence officer, Contract/API officer) of the revised detailed plan: verdict **pass with no CRITICAL/HIGH/MEDIUM blocking findings**. All five adjudications map to named tasks, failing-first tests, exact commands and explicit expected outputs; D9/D1-D8 invariants and ten-line smoke failure semantics are preserved. One LOW residual was folded while finalizing: Task 1 now explicitly asserts selection anchor/head orientation survives undo/redo. Non-blocking boundary note: the automated fail-closed proof is the placeholder stage run in Task 4 Step 1 plus shared fail-path verification; timeout/helper failure paths reuse that same path and are not separately scripted. Execution gate remains NOT opened pending explicit user start confirmation.

## Automated Test Acceptance matrix

| Requirement | Test file / test focus (failing first) | Exact command | Pass criteria |
|---|---|---|---|
| D9 render regression + selection highlight/order/color | `crates/omnilet-hmi-render/tests/input_selection.rs`: `selection_highlight_*`, golden default unchanged | `pixi run cargo test -p omnilet-hmi-render --test input_selection` | selected ops use v3 `FillRect` before text inside clip; default `d7-input.png` unchanged; full==partial pixels |
| Selection validation and hit-test geometry | `input_selection.rs`: `selection_validation_rejects_invalid_ranges`, `input_offset_at_x_*` | `pixi run cargo test -p omnilet-hmi-render --test input_selection` | invalid ranges/state -> `InvalidInput`; ASCII/CJK/empty/bounds/ties exact offsets; unfocused -> `None` |
| D9 caret/IME area remains exact with selection | `crates/omnilet-hmi-render/tests/input_caret.rs`, `crates/omnilet-hmi-host/tests/host_input_caret.rs`, `input_session_d10.rs` | `pixi run cargo test -p omnilet-hmi-render --test input_caret` and `pixi run cargo test -p omnilet-hmi-host --test host_input_caret --test input_session_d10` | caret pixels and `SetImeCursorArea` equal `session.input_caret()` for selected/undo states |
| Editor selection model + selection-aware edit/deletion/IME | `crates/omnilet-hmi-host/tests/input_editor_d10.rs`: `selection_*`, `ime_commit_replaces_selection_*` | `pixi run cargo test -p omnilet-hmi-host --test input_editor_d10` | selection ranges valid UTF-8; insert/delete/IME replace; cursor/events exact; no history on no-op |
| History per-input/coalescing/bounds/reconcile/rollback | `input_editor_d10.rs`: `history_*`, `reconcile_*`, `undo_redo_*` | `pixi run cargo test -p omnilet-hmi-host --test input_editor_d10` | coalescing break/eviction/per-input isolation/redo clearing/external clear; undo restores value/cursor/selection; atomic errors |
| Session pointer tap/drag, shortcuts, undo/redo callbacks, partial pixels | `crates/omnilet-hmi-host/tests/input_session_d10.rs`: `pointer_*`, `session_*`, `history_callbacks_*` | `pixi run cargo test -p omnilet-hmi-host --test input_session_d10` | click-to-caret, live drag/clamp/outside ignore, handler calls on undo/redo, full==partial, frame pixels equal full raster |
| Winit/adapter shortcuts, no-op and pointer drag threshold/live updates | `crates/omnilet-hmi-host/src/winit_input.rs` unit tests + `crates/omnilet-hmi-host/tests/host_input_d10.rs` + existing `host_input.rs`/`host_input_caret.rs` | `pixi run cargo test -p omnilet-hmi-host` | allowlist events; Ctrl+C/X/V/Alt/Super no-op; composing precedence; repeat ignored; tap vs drag threshold; drag updates; caret actions exact |
| Fixed-X11 failure path: no tenth line | Task 4 Step 1 placeholder | `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke` | nonzero; nine unchanged stdout lines; `WINDOW_SMOKE_ERROR edit_closure ...`; no `EDIT_CLOSURE_SMOKE` |
| Fixed-X11 success: exact ten-line smoke | Task 4 Step 2 implementation | same wrapper command, repeated 3 times | exit 0; exact first nine lines + exact tenth line; one `IME_CANDIDATE` from D9; no edit error; engine restored to `xkb:us::eng`; temp cleanup/pointer state clean |
| Regression goldens/parity/workspace/full gates | existing tests + full gate commands | `pixi run cargo test --workspace`, `pixi run cargo clippy --workspace --all-targets -- -D warnings`, `pixi run check-goldens`, `pixi run test-unit`, `pixi run ci-all`, `pixi run accept-mvp`, `pixi run language-gate`, `python3 scripts/check-memory-budget.py` | all exit 0; D1-D9 golden/parity hashes unchanged; workspace tests >= baseline 297 passed/15 ignored; ci-all 0 red/23; accept-mvp pass; memory <= 18000; ten-line smoke passes |

Baseline counts at plan revision (2026-12-27): hmi-render 72 tests, hmi-host 78 default + 15 ignored, workspace 297 passed + 15 ignored, compiler 267 tests, ci-all 23/23. New D10 tests must be added to owned suites; no existing test may be removed or weakened to make this pass.

---

### Task 0: Renderer selection state, highlight, and x-to-offset query

**Files:**
- Modify: `crates/omnilet-hmi-render/src/dynamic_input.rs`
- Modify: `crates/omnilet-hmi-render/src/dynamic.rs` (re-exports)
- Modify: `crates/omnilet-hmi-render/tests/dynamic_input.rs` and `crates/omnilet-hmi-render/tests/input_caret.rs` (add `selection: None` / selection-aware assertions)
- Modify: `crates/omnilet-hmi-host/src/session.rs` and `crates/omnilet-hmi-host/tests/input_session.rs` (compile-site `InputRenderState` literal update)
- Create: `crates/omnilet-hmi-render/tests/input_selection.rs`

**Interfaces:**
- Consumes: existing `DynamicNode`, `DynamicFrame`, `InputRenderState`, `FontRegistry`, `measure_width`, `validate_input_state`, `emit_input_content`, `rasterize_pixels_with_fonts`, `d7-input.png` golden path.
- Produces: `InputRenderState { focused_uid, cursor, preedit, selection: Option<(usize, usize)> }`; `SELECTION_BACKGROUND` constant (private); `input_offset_at_x(tree, frame, state, fonts, x) -> Result<Option<usize>, DynamicLayoutError>` re-exported from `omnilet_hmi_render::dynamic`; selection validation/highlight/order; query behavior per Global Constraints.

- [ ] **Step 1: Write failing selection tests**
  Add tests in `input_selection.rs` (and adjust existing literals only after RED):
  - `selection_highlight_uses_v3_fill_rect_before_text`: focused input value with ASCII/CJK/mixed, selection start/mid/end; assert one selection `FillRect` inside clip before text with exact shaped x/width/y/height and pinned color; assert no new op kinds beyond v3.
  - `selection_default_golden_unchanged_and_partial_matches_full`: `selection: None` matches existing `d7-input.png` golden; selection frame full pixels equal partial damage rasterization.
  - `selection_validation_rejects_invalid_ranges`: no focused input with selection, start>=end, out-of-range, non-UTF8 byte boundary, missing frame node -> `Err(DynamicLayoutError::InvalidInput(_))`.
  - `input_offset_at_x_maps_ascii_cjk_bounds`: empty, ASCII, CJK, mixed values; x before/inner/after; boundary midpoint/ties; expected offsets computed from shaped prefix widths; unfocused -> `Ok(None)`; missing node/invalid state -> error.
  - `input_caret_still_matches_rendered_caret_with_selection`: D9 caret query/pixels unchanged with selection active, including selection rendered alongside IME preedit.
  Run: `pixi run cargo test -p omnilet-hmi-render --test input_selection`
  Expected: FAIL (new field/functions missing).

- [ ] **Step 2: Implement selection validation, highlight, and offset query**
  Extend `InputRenderState` and validation per D10 contract pins; factor inner rect/shaping helpers so render and query share `measure_width`; insert selection `Op::FillRect` after `PushClip` and before text when `selection` is present; implement `input_offset_at_x` with clamped inner rect and nearest UTF-8 boundary (ties lower); re-export from `dynamic.rs`; update every `InputRenderState` literal in the workspace to `selection: None`.
  Run: `pixi run cargo test -p omnilet-hmi-render --test input_selection`
  Expected: PASS.

- [ ] **Step 3: Owning crate tests, clippy, golden check**
  Run:
  ```bash
  pixi run cargo test -p omnilet-hmi-render
  pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings
  pixi run check-goldens
  ```
  Expected: PASS; D1-D9 golden hashes unchanged; default `d7-input.png` unchanged.

- [ ] **Step 4: Commit**
  ```bash
  git add crates/omnilet-hmi-render/src/dynamic_input.rs crates/omnilet-hmi-render/src/dynamic.rs crates/omnilet-hmi-render/tests/input_selection.rs crates/omnilet-hmi-render/tests/dynamic_input.rs crates/omnilet-hmi-render/tests/input_caret.rs crates/omnilet-hmi-host/src/session.rs crates/omnilet-hmi-host/tests/input_session.rs
  git commit -m "feat(hmi-render): add selection highlight and caret-x hit-test geometry"
  ```

---

### Task 1: Editor selection, selection-aware editing, and per-input undo/redo

**Files:**
- Modify: `crates/omnilet-hmi-host/src/editor.rs`
- Create: `crates/omnilet-hmi-host/tests/input_editor_d10.rs`
- Modify: `crates/omnilet-hmi-host/src/session.rs` (render_state selection field; compile integration in Task 2)

**Interfaces:**
- Consumes: existing `DynamicNode`, `InputEditor`, `EditKey`, `EditorTransition`, `InputEventType`, `ImeState`, `MAX_VALUE_BYTES`, `MAX_HISTORY_ENTRIES`, `MAX_HISTORY_BYTES`.
- Produces: `InputEditor::{selection, select_all, handle_key_extend, set_caret, set_selection, undo, redo}`; selection-aware `insert_text`, `ime_commit`, `Backspace`, `Delete`, `reconcile`, `focus_internal`, `clear_focus`; per-input history maps/snapshots/coalescing/eviction per D10 contract pins.

- [ ] **Step 1: Write failing editor tests**
  Add `input_editor_d10.rs` with:
  - `selection_keyboard_and_bounds`: Shift+Right/Left/Home/End from cursor/selection; non-shift collapse rules; CJK/mixed byte boundaries; empty value Ctrl+A -> None; invalid offsets rejected; selection normalization.
  - `selection_editing_replaces_and_deletes`: insert replaces selection and records one input event; Backspace/Delete delete selection; IME commit replaces selection; IME preedit/cancel preserve selection semantics; 1024-byte replacement boundary; NUL/max-byte errors leave state/history unchanged.
  - `history_coalesces_plain_typing_and_breaks`: consecutive text insertions merge into one undo step; cursor/selection move, Backspace/Delete, selection replacement, IME preedit/commit/cancel focus/blur, pointer/key boundary and undo/redo break coalescing; redo cleared by new edit.
  - `history_is_per_input_bounded_and_restores_snapshots`: focus switch preserves each uid stack; undo/redo restore value/cursor/selection including active anchor/head orientation (cursor at selection start vs end); eviction at `MAX_HISTORY_ENTRIES` and `MAX_HISTORY_BYTES`; no-op edits add no history; `reconcile` external value mismatch clears only that uid history and selection; same-value reconcile clamps/collapses invalid selection.
  Run: `pixi run cargo test -p omnilet-hmi-host --test input_editor_d10`
  Expected: FAIL (new methods/state missing).

- [ ] **Step 2: Implement editor state machine and history**
  Implement selection anchor/head state, normalized `selection()`, selection-aware insert/delete/IME/cursor handling, shortcut helpers (`select_all`, `handle_key_extend`, `set_caret`, `set_selection`), per-input `HashMap<uid, History>` with snapshot undo/redo, bounded eviction, coalescing flags, `reconcile`/focus/blur rules per Global Constraints; preserve existing `handle_key` API by delegating `extend=false`.
  Run: `pixi run cargo test -p omnilet-hmi-host --test input_editor_d10`
  Expected: PASS.

- [ ] **Step 3: Owning editor/IME tests and clippy**
  Run:
  ```bash
  pixi run cargo test -p omnilet-hmi-host --test input_editor --test input_ime --test input_editor_d10
  pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
  ```
  Expected: PASS; existing D7 editor/IME tests unchanged and green.

- [ ] **Step 4: Commit**
  ```bash
  git add crates/omnilet-hmi-host/src/editor.rs crates/omnilet-hmi-host/src/session.rs crates/omnilet-hmi-host/tests/input_editor_d10.rs
  git commit -m "feat(hmi-host): add selection-aware editor and per-input history"
  ```

---

### Task 2: Session selection/pointer/shortcut/undo APIs and pixel atomicity

**Files:**
- Modify: `crates/omnilet-hmi-host/src/session.rs`
- Create: `crates/omnilet-hmi-host/tests/input_session_d10.rs`
- Modify: `crates/omnilet-hmi-host/tests/input_session.rs` only if `InputRenderState` literal adjustments require it (from Task 0)

**Interfaces:**
- Consumes: Task 0 `input_offset_at_x`, `InputRenderState.selection`; Task 1 `InputEditor` selection/history methods; existing `DynamicSession::{commit_local_editor, finish_local_or_noop, execute_grouped, render_state, pointer_tap, ime_preedit, ime_commit, ime_cancel}`, `InputRouter`, `input_damage_rects`.
- Produces: `DynamicSession::{select_all, undo, redo, handle_key_extend, pointer_drag}`; selection-aware `pointer_tap`; `render_state` includes selection; exact caret area remains `input_caret()`; partial/full pixel and error-atomicity behavior.

- [ ] **Step 1: Write failing session tests**
  Add `input_session_d10.rs` with:
  - `pointer_tap_places_caret_and_clears_selection`: click left/middle/right of ASCII/CJK input sets cursor offset; tap same input updates caret without focus handler; tap outside blurs as D8; preedit canceled on pointer tap; focus handler called when entering input; caret area action equals `input_caret`.
  - `pointer_drag_selects_clamped_live_range`: drag starting on input focuses it, selects forward/backward, clamps end to inner bounds, ignores drag starting outside input, collapses same-offset drag, updates frame/damage during move events; full vs partial pixels equal.
  - `session_shortcuts_and_selection_keys`: Ctrl+A/Z/Y/Ctrl+Shift+Z via session helpers; Shift+Left/Right/Home/End; no-op on empty history; selection replacement/deletion + callbacks; D9 caret query unchanged for selected states.
  - `undo_redo_callbacks_and_atomic_errors`: undo/redo invoke input handler with restored value and update state JSON/tree; per-input history across focus switches; handler error/invalid state leaves state/frame/pixels/history/selection unchanged; partial damage equals full raster.
  Run: `pixi run cargo test -p omnilet-hmi-host --test input_session_d10`
  Expected: FAIL (new session methods/behavior missing).

- [ ] **Step 2: Implement session APIs and selection-aware pointer handling**
  Add methods and route through `commit_local_editor`/`execute_grouped` with rollback intact; make `pointer_tap` focus input then map x through `input_offset_at_x` and place caret/cancel preedit; implement `pointer_drag` using hit/start input, focus, end clamping, anchor/head selection updates; include selection in render_state and damage comparisons; ensure pointer drag starting outside input is no-op; preserve D8 focus/tap semantics and error atomicity.
  Run: `pixi run cargo test -p omnilet-hmi-host --test input_session_d10`
  Expected: PASS.

- [ ] **Step 3: Owning session/IME/caret tests and clippy**
  Run:
  ```bash
  pixi run cargo test -p omnilet-hmi-host --test input_session --test input_session_d10 --test input_ime --test host_input_caret
  pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
  ```
  Expected: PASS; D7/D8/D9 session and caret tests unchanged.

- [ ] **Step 4: Commit**
  ```bash
  git add crates/omnilet-hmi-host/src/session.rs crates/omnilet-hmi-host/tests/input_session_d10.rs
  git commit -m "feat(hmi-host): wire selection pointer editing into dynamic session"
  ```

---

### Task 3: Host input shortcuts, no-op policy, and pointer drag edge

**Files:**
- Modify: `crates/omnilet-hmi-host/src/host_input.rs`
- Modify: `crates/omnilet-hmi-host/src/winit_input.rs` (unit tests live in this file)
- Create: `crates/omnilet-hmi-host/tests/host_input_d10.rs`
- Modify: `crates/omnilet-hmi-host/tests/host_input.rs` / `host_input_caret.rs` only for behavior-preserving regression updates if needed

**Interfaces:**
- Consumes: Task 2 `DynamicSession::{select_all, undo, redo, handle_key_extend, pointer_drag}`; existing `HostInputEvent`, `HostInputAdapter`, `WinitInputState`, `ImeCursorArea`, `HostWindowAction`, `caret_area`.
- Produces: `HostShortcut { SelectAll, Undo, Redo }`; `HostInputEvent::{Shortcut { shortcut: HostShortcut, repeat: bool }, PointerDrag { start_x, start_y, x, y }}`; `DRAG_THRESHOLD_PX = 4.0`; exact shortcut allowlist/no-op behavior; live drag updates; exact caret action behavior.

- [ ] **Step 1: Write failing adapter/winit tests**
  Add inline tests in `winit_input.rs` and `host_input_d10.rs`:
  - `winit_shortcut_allowlist_and_ctrl_noop`: Ctrl+A/Z/Y/Ctrl+Shift+Z produce `Shortcut` events; Ctrl+C/X/V and other Ctrl combos are swallowed (`None`), never produce text/key insertion; Alt/Super behavior preserved; text/key mapping with Shift arrows still yields key events; repeat shortcut flagged.
  - `winit_pointer_tap_vs_live_drag`: left press/release below 4 px -> `PointerTap` at release; movement >=4 px while held emits `PointerDrag` on move and release; right button ignored; fresh state resets.
  - `adapter_shortcut_routing_and_preedit_precedence`: shortcut events invoke session select_all/undo/redo and resync caret area; repeat/shortcut ignored while preedit exists except Escape; Ctrl/Alt/Super key events no-op; Ctrl+C/X/V never change value/selection; shift arrows call selection extension; pointer drag routes to session and caret actions stay exact/change-only.
  - `adapter_regression_d8_tap_click`: tap/focus/tap-outside actions unchanged for non-drag; existing `host_input.rs` and `host_input_caret.rs` remain green.
  Run:
  ```bash
  pixi run cargo test -p omnilet-hmi-host winit_shortcut --lib
  pixi run cargo test -p omnilet-hmi-host --test host_input_d10
  ```
  Expected: FAIL (new event variants/handlers missing).

- [ ] **Step 2: Implement winit edge and host adapter**
  Add `HostShortcut`/new `HostInputEvent` variants, pointer press/cursor/release tracking with 4 px drag threshold and live drag emission on move/release; route shortcuts/drag in `HostInputAdapter` with preedit precedence, repeat ignore, no-op guards for Ctrl+C/X/V/Alt/Super, `handle_key_extend` for Shift arrows, `pointer_drag` + `resync`; verify every `SetImeCursorArea` remains derived from `session.input_caret()`; update unit tests for `winit_input.rs`; preserve `host_input.rs` expectations.
  Run:
  ```bash
  pixi run cargo test -p omnilet-hmi-host --test host_input --test host_input_d10 --test host_input_caret
  ```
  Expected: PASS.

- [ ] **Step 3: Owning tests and clippy**
  Run:
  ```bash
  pixi run cargo test -p omnilet-hmi-host
  pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
  ```
  Expected: PASS; hmi-host existing 78 default + 15 ignored plus new tests; no test deleted/weakened.

- [ ] **Step 4: Commit**
  ```bash
  git add crates/omnilet-hmi-host/src/host_input.rs crates/omnilet-hmi-host/src/winit_input.rs crates/omnilet-hmi-host/tests/host_input_d10.rs crates/omnilet-hmi-host/tests/host_input.rs crates/omnilet-hmi-host/tests/host_input_caret.rs
  git commit -m "feat(hmi-host): add editing shortcuts and pointer drag input"
  ```

---

### Task 4: Fixed-X11 EditClosureStage, tenth line, and automated smoke evidence

**Files:**
- Create: `crates/omnilet-hmi-host/examples/support/edit_closure_stage.rs`
- Modify: `crates/omnilet-hmi-host/examples/support/host_stage.rs` (extract free `start`/`process_event` helpers to keep `window_smoke.rs` under 800 lines, behavior unchanged)
- Modify: `crates/omnilet-hmi-host/examples/window_smoke.rs`
- Modify: `crates/omnilet-hmi-host/examples/support/x11_inject.rs`
- Create: `docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log` (moves with plan on archive)

**Interfaces:**
- Consumes: Task 0-3 APIs; existing `HostSmokeEvent`, `Tick`, `WinitInputState`, `HostInputAdapter`, `DynamicSession`, `HostStage`, `ImeStage`, `edit_helpers::submit_edit_partial`, `x11_inject` guard helpers, `scripts/run_fixed_x11_ime.sh`.
- Produces: `EditClosureStage::{new, tick, handle_window_event, mark_completed, paths}`; `x11_inject::run_edit_closure_sequence(proxy, window_xid, click_target, drag_from, drag_to)`; `window_smoke` three-stage lifecycle with exact ten-line success output and fail-closed tenth-line absence; `evidence/d10.log`.

- [ ] **Step 1: Refactor stage glue and add fail-closed placeholder**
  Extract HostStage glue (`start_host_stage`/`process_host_event`) into free helpers matching `ime_stage::{start, process_event}` so `window_smoke.rs` stays <=800 lines; add `EditClosureStage` placeholder returning an error after the D9 ninth line; wire `Smoke` to transition from `ImeStage` success to `EditClosureStage` without exiting, keeping D8/D9 output unchanged. Run the fixed-X11 wrapper smoke:
  ```bash
  DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke
  ```
  Expected: FAIL nonzero; exactly the unchanged D9 nine stdout lines; stderr contains `WINDOW_SMOKE_ERROR edit_closure ...`; no `EDIT_CLOSURE_SMOKE` line. Record this failure proof in `evidence/d10.log`.

- [ ] **Step 2: Implement EditClosureStage and XTEST sequence**
  Implement stage per D10 contract pins: fresh `EDIT_SCRIPT` session 360x240 + full initial frame; explicitly disable window IME while still checking adapter actions/caret exactness; focus gate/scale==1.0; compute click first-input center and drag endpoints from first input node inner rect; spawn guarded XTEST sequence (`a,b,c`, Ctrl+Z, Ctrl+Y, Ctrl+A, Left, Shift+Right x2, live pointer drag right-inner to left-inner with intermediate motions, all key/button releases before Completed); 8 s deadline; apply partial frames; verify every `SetImeCursorArea` equals `session.input_caret()`; assert value/selection/undo/redo/shift/drag results, final focused uid 2, full-vs-partial pixels equal. On success print exact tenth line:
  `EDIT_CLOSURE_SMOKE select_all=3 shift=2 drag=3 undo=ok redo=ok caret=exact`
  All failure modes (stage precondition/new error, focus timeout, helper guard/keymap failure, deadline timeout, final-state mismatch) route through the same fail-closed path: `WINDOW_SMOKE_ERROR edit_closure ...` to stderr, nonzero exit, no tenth line; Step 1 placeholder proof exercises this path. Extend `x11_inject.rs` with guards/keymaps for `a,b,c,y,z,Control_L,Shift_L`, pointer containment/topmost/focus checks, PIT-32 release-before-Completed behavior, and PIT-34 off-target pointer seed motion.
  Run:
  ```bash
  DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke
  ```
  Expected: PASS exit 0; stdout exactly ten lines (first nine unchanged + exact tenth); stderr exactly one D9 `IME_CANDIDATE` line and no edit_closure error; engine restored `xkb:us::eng`; repeat 3 times. Also verify `wc -l crates/omnilet-hmi-host/examples/window_smoke.rs` <= 800.

- [ ] **Step 3: Owning tests, workspace gates, and evidence log**
  Run:
  ```bash
  pixi run cargo test -p omnilet-hmi-host
  pixi run cargo test -p omnilet-hmi-render
  pixi run cargo clippy --workspace --all-targets -- -D warnings
  pixi run gate-cargo-deny
  pixi run check-goldens
  DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke
  ```
  Expected: all exit 0; D1-D9 goldens unchanged; workspace clippy clean; wrapper smoke ten lines; write `evidence/d10.log` with failure proof, exact commands, full ten-line stdout/stderr (including one `IME_CANDIDATE` and no edit error), test counts and repeat notes.

- [ ] **Step 4: Commit**
  ```bash
  git add crates/omnilet-hmi-host/examples/window_smoke.rs crates/omnilet-hmi-host/examples/support/edit_closure_stage.rs crates/omnilet-hmi-host/examples/support/host_stage.rs crates/omnilet-hmi-host/examples/support/x11_inject.rs docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log
  git commit -m "test(hmi-host): prove editing closure with tenth X11 smoke line"
  ```

---

### Task 5: Living docs, full automated gates, and archive closeout

**Files:**
- Modify: `docs/modules/hmi-input.md`, `docs/modules/hmi-host.md`, `docs/modules/hmi-dynamic.md`, `docs/modules/hmi-partial.md`, `docs/modules/README.md`
- Modify: `docs/plans/mvp-long-range/PLAN.md`, `docs/plans/README.md`, `docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md`, `.agents/memorys/status.md`, `.agents/memorys/pitfalls.md` (if new pitfalls)
- Modify (append): `docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log` (then archive by `git mv` to `docs/plans/_archive/track-h-d10-input-edit-closure/`)

**Interfaces:**
- Consumes: Task 0-4 code/tests/smoke/evidence; D9 living docs; plan index; long-range Phase D Task D10.
- Produces: documented D10 contract, synced indexes/status, tracked evidence, archived plan, clean working tree.

- [ ] **Step 1: Update living docs, index, status, and D10 plan status**
  Run `grep -rn "nine lines\|nine-line\|HOST_INPUT_SMOKE\|IME_SMOKE\|EDIT_CLOSURE_SMOKE\|selection\|undo/redo\|clipboard" docs/modules/` to find stale wording. Update `docs/modules/hmi-input.md` with a D10 section documenting selection state/validation, `input_offset_at_x`, selection highlight color/order, pointer click/live drag semantics, selection-aware editing, per-input history/coalescing/bounds/reconcile rules, exact shortcut allowlist and Ctrl+C/X/V no-op, IME/selection interactions, D9 caret-area preservation, exact tenth `EDIT_CLOSURE_SMOKE` line, failure semantics, Web/HMI parity boundary, and residual shared-desktop side effects. Update `hmi-input.md` smoke block to ten lines and mark D9 nine-line statements historical/superseded; update `hmi-host.md`/`hmi-dynamic.md`/`hmi-partial.md` nine-line references and counts as D9 historical/superseded by D10; update `docs/modules/README.md` hmi host/input rows; update long-range D10 status and dependency graph; update plans index row and PLAN header to delivered/archived with evidence path; update `.agents/memorys/status.md` within budget; append new pitfalls if discovered. Keep all tracked docs English-only.

- [ ] **Step 2: Run full automated verification gates**
  Run:
  ```bash
  grep -rn "nine lines\|nine-line\|HOST_INPUT_SMOKE\|IME_SMOKE\|EDIT_CLOSURE_SMOKE\|selection\|undo/redo\|clipboard" docs/modules/
  pixi run cargo test --workspace
  pixi run cargo clippy --workspace --all-targets -- -D warnings
  pixi run check-goldens
  pixi run test-unit
  pixi run ci-all
  pixi run accept-mvp
  pixi run language-gate
  python3 scripts/check-memory-budget.py
  DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke
  ```
  Expected: grep hits only historical/D10 context; workspace tests/clippy pass; goldens pass with D1-D9 hashes unchanged; test-unit pass; ci-all 0 red / 23 tasks; accept-mvp pass; language-gate pass; memory <=18000; fixed-X11 smoke exit 0 with exact ten lines and one `IME_CANDIDATE`; append exact commands/counts/smoke output/golden/ci-all table to `evidence/d10.log`.

- [ ] **Step 3: Archive and commit**
  ```bash
  git mv docs/plans/_archive/track-h-d10-input-edit-closure docs/plans/_archive/track-h-d10-input-edit-closure
  git add docs .agents/memorys/status.md .agents/memorys/pitfalls.md AGENTS.md
  git commit -m "docs(hmi): close Track H D10 input editing closure round"
  ```
  Run `pixi run agent-sync` after the status change (never hand-edit `AGENTS.md`) before staging generated projections; ensure no stale active plan path remains in `docs/`, `.agents/`, or `AGENTS.md`; final `git status --short` is clean.
