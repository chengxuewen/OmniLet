# Track H D8 — Real Host Input Wiring (winit/X11 keyboard, IME, focus) Implementation Plan

> Status: ✅ delivered 2026-12-27 | opened 2026-12-27 | archived 2026-12-27 at `docs/plans/_archive/track-h-d8-host-input/PLAN.md` | evidence `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`
> Goal: wire real winit/X11 pointer, keyboard, modifier, IME, and window-focus events into the existing D7 logical input editor through a platform-neutral host adapter, with fixed-X11 XTEST smoke proof.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs); D7 delivered input editor/session contracts (`docs/modules/hmi-input.md`); Adjudications 1-6, panel finding adjudications 1-8, and panel re-review adjudications 1-3 (2026-12-27, user-adjudicated one by one; A/A/A/A/A/A, A/A/A/A/A/A/A/A, and A/A/A; see Adjudication record).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D Task D8; delivered dependency `docs/plans/_archive/track-h-d7-input-text-edit/PLAN.md`.
> Adjudicated decisions (2026-12-27, A/A/A/A/A/A): (1) next round is real host input integration on the fixed Linux X11 baseline; (2) scope is the complete minimal input loop (pointer click focus/tap/blur, keyboard keys/text, modifiers, IME events, window focus loss); (3) the adapter is a platform-neutral pure module in `omnilet-hmi-host` and winit conversion is a thin edge; (4) stateful full keyboard/IME mapping aligned with D7 `EditKey`, Enter confirm, Escape cancel, Tab/BackTab traversal, Ctrl/Alt/Super ignored, repeat filtering, and IME precedence; (5) IME is enabled only while an input and the window are focused, cursor area uses the focused input frame rect with change-only updates, and focus switches reset IME; (6) acceptance is pure adapter/bridge unit tests plus fixed-X11 XTEST-injected smoke appending `HOST_INPUT_SMOKE ...` after the unchanged seven lines, while real OS IME service/candidate window stays unverified.
> Execution gate: **OPENED 2026-12-27** — user authorized start of `track-h-d8-host-input`; Tasks 1-5 delivered and archived 2026-12-27.

## Adjudication record (2026-12-27, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | Track H next-round topic: real host input integration (A) | Fixed Linux X11 baseline; closes the largest D7 platform gap without new DSL API |
| 2 | Event coverage: complete minimal input loop (A) | Pointer click focus/tap/blur + keyboard + IME + window focus loss; no clipboard/selection/undo/multiline |
| 3 | Adapter boundary: platform-neutral pure module + thin winit edge (A) | Follows existing `window`/`input` no-winit-types precedent; winit conversion stays an edge |
| 4 | Keyboard/IME mapping: stateful full mapping (A) | D7 `EditKey` set, Enter confirm, Escape cancel, Tab/BackTab, Ctrl/Alt/Super ignored, repeat filtering, IME precedence |
| 5 | IME enable/disable and cursor area: focus-driven + input-frame rect (A) | Enable only with focused input and focused window; area from frame node rect; change-only updates; no new renderer geometry API |
| 6 | Verification: adapter/bridge unit tests + fixed-X11 XTEST smoke (A) | Existing seven lines unchanged; append `HOST_INPUT_SMOKE ...`; real OS IME service/candidate window marked unverified |

### Panel finding adjudications (2026-12-27, user-adjudicated one by one; expert-panel-review findings 1-8)

| # | Finding | Decision (all A) |
|---|---|---|
| 1 | CRITICAL: unguarded XTEST injection into shared `DISPLAY=:0` | Pre-injection `has_focus()` + `XGetInputFocus` window-id + `XQueryPointer` target guard and per-event focus recheck; guard failure aborts with zero XTEST calls; document `focus_window` focus-steal residual |
| 2 | HIGH: missing window-origin/scale contract | Assert `scale_factor() == 1.0` fail-closed on fixed baseline; XTEST absolute coords = `window.inner_position()` + node center; IME area stays viewport/physical pixels; coords verified inside client rect |
| 3 | MEDIUM: "layout-independent key names" is false | Validate active keymap before injection: nonzero `XKeysymToKeycode`, reverse `XkbKeycodeToKeysym` match at unmodified level; mismatch aborts naming the key |
| 4 | MEDIUM: `Ime::Enabled/Disabled` vs desired allow state | Focus state is sole authority for desired allow; `Disabled` cancels preedit/clears area marker with no allow action; `Enabled` re-emits desired area only; `ime_allowed()` means last requested state |
| 5 | MEDIUM: blur failure error atomicity | Physical facts (`modifiers`, `window_focused`) always update; derived state/actions commit only on `Ok`; `Err` returns no actions, fail-closed disables IME/clears area, session rolls back; next successful/focus event re-syncs |
| 6 | MEDIUM: Task 4 golden claim exceeds commands | Task 4 adds `pixi run cargo test -p omnilet-hmi-render` and records it before claiming existing goldens unchanged |
| 7 | MEDIUM: Task 5 doc sweep incomplete | Sweep all living module docs plus `docs/modules/README.md`; grep stale wording; mark historical measured results as superseded; archive untouched |
| 8 | LOW: lifecycle early exit not explicit | Task 4 explicitly modifies `submit_size`/`main`: stay alive after seven lines, enter host stage, prevent fixture resubmit overwrite, exit only on eighth-line success or timeout/error |

### Panel re-review adjudications (2026-12-27, user-adjudicated one by one; re-review findings R1-R3)

| # | Finding | Decision (all A) |
|---|---|---|
| R1 | HIGH: XTEST target/focus guard algorithm and helper inputs not closed | Main thread polls `window.has_focus()` bounded retry then spawns helper with expected X11 XID + absolute target coords; helper before any `XTestFake*` validates XTEST/keymap, `XTranslateCoordinates` bounds, `XGetInputFocus == XID`, then `XWarpPointer` to first target and `XQueryPointer` verifies target's topmost root child is the smoke window or an ancestor of it; re-check focus/bounds/topmost before each event; any mismatch aborts zero XTest calls |
| R2 | MEDIUM: helper thread failure signaling to event loop undefined | Use winit `EventLoopProxy<HostSmokeEvent>` + `ApplicationHandler::user_event`: helper sends `HostSmokeEvent::Failed(message)` on guard/keymap/XTest errors; main prints specific `WINDOW_SMOKE_ERROR host_input ...`, fails immediately and exits; keep 5s deadline as fallback |
| R3 | LOW: shared-desktop side effects incompletely documented | Plan and Task 5 living docs record focus steal, pointer movement/events from `XWarpPointer`/XTEST, pointer residue after pre-click guard failure, tiny check-to-event race, and dedicated/quiescent desktop prerequisite; no isolated virtual display in baseline |

Open items: none skipped. Follow-up items intentionally outside D8: exact caret-x IME cursor geometry, real OS IME service/candidate window automation, system clipboard, text selection/drag selection, undo/redo, multiline controls, non-X11 hosts, local WebView OSR.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); compiler diagnostic copy stays Chinese product data; no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate; evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12); format only touched files with `rustfmt --edition 2024 <file>`.
- No new runtime dependency. Task 4 adds exactly one dev-dependency, `x11-dl = "=2.21.0"` (already resolved in `Cargo.lock` at line 4284 and used transitively by winit); the manifest change ships with `Cargo.lock`; `deny.toml` is never edited or waived; `pixi run gate-cargo-deny` must pass.
- Fixed Linux X11 baseline remains the only host target (Ubuntu 20.04 x86_64, `DISPLAY=:0`, `XAUTHORITY=/run/user/1000/gdm/Xauthority` passed explicitly in commands, never hardcoded in source). Adapter/display/XTest absence fails closed as a recorded error, never a fake pass.
- Scope boundary: no real OS IME service/candidate-window integration, no AT-SPI, no system clipboard, no global shortcuts, no text selection/drag selection/word movement, no undo/redo, no multiline editing, no `textarea`/`select`/`checkbox`/`radio`, no `v-model`/input types/validation/maxlength, no DisplayList v4 or new ops, no compiler/Web runtime/golden changes, no multi-page navigation, no Wayland/Windows/macOS hosts, no local WebView OSR, no CSS/font manifest changes, no performance thresholds or WebView comparisons, no OS-level partial presentation, no D6 full-surface-damage optimization.
- Existing D1-D7 golden hashes, parity goldens, and the existing seven fixed-X11 smoke lines stay byte-identical in content and order. The new eighth line is appended after `WINDOW_SMOKE frames=2 resized=true size=360x240`: `HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1`. Failure/timeout prints a `WINDOW_SMOKE_ERROR ...` line to stderr and exits nonzero; no partial fake pass.
- Winit bridge contract: `CursorMoved` only tracks the latest cursor position; a left `MouseInput` press then release pair emits one `PointerTap` at the release cursor position (other buttons ignored); `KeyboardInput` only handles `Pressed` state; logical key and `KeyEvent.text` are used (physical scancodes are not used for text); Enter's `"\r"` text is never inserted; control characters are filtered; a `Preedit` cursor range `(start, end)` maps to its start byte offset because D7 has a single composition cursor; `ModifiersChanged` tracks shift/control/alt/super; `Focused(bool)` forwards window focus; unrelated events are ignored.
- Adapter mapping contract: initial state has window focused, default modifiers, IME not allowed, no cursor area, not composing. `Modifiers` updates state only. Any `Key` with Ctrl/Alt/Super held is ignored. While composing, only `EditKey::Escape` is allowed from `Key`; all other keys/text are ignored defensively. Repeat is ignored for Enter/Escape/Tab/BackTab and allowed for text and other editing keys. Text must be non-empty, contain no control characters, and is inserted only when no `EditKey` is present. Non-empty `Preedit` calls `ime_preedit`, empty `Preedit` calls `ime_cancel`; `Commit` calls `ime_commit`. `Focused(false)` blurs a focused input through `DynamicSession::blur_input()`; `Focused(true)` alone does not restore focus.
- IME notification policy (panel finding 4): focus state is the sole authority for the desired allow state; `Ime::Enabled`/`Disabled` are platform notifications only. `Enabled` changes no logical focus and re-emits the current desired cursor area only if desired and not currently sent; `Disabled` cancels preedit (`ime_cancel`), clears the last-area marker, emits neither `SetImeAllowed` nor `SetImeCursorArea`, and does not alter desired allow state. `ime_allowed()` reports the last host-requested allow state, not platform-observed readiness; external disable with no later focus event is a documented known limitation until the real IME-service round.
- Adapter IME actions: desired allow state is `window_focused && focused_uid.is_some()`. Enabling emits `SetImeAllowed(true)`; losing focus emits `SetImeAllowed(false)`; switching directly between two focused inputs while allowed emits `SetImeAllowed(false)` then `SetImeAllowed(true)` to reset the input method context and re-emits the new area. Cursor area is the focused input's frame node rect `{x, y, width, height}` in viewport pixels, emitted only when the rect changes (or after re-enable/focus change/`Ime::Enabled` when desired), and cleared when IME becomes disallowed or `Ime::Disabled` arrives. Dispatch order in `HostWindowAction` lists is significant and the host applies it in order.
- Error atomicity (panel finding 5): physical host facts (`modifiers`, `window_focused`) always update even when an event fails; derived/session-bound state (`focused_uid`, `composing`, `ime_allowed`, `last_area`, action list) commits only after successful session calls. Any `DynamicError` from session/editor calls propagates as `Err` with no returned actions; the session keeps its D7 transactional rollback (e.g., a failed `blur_input` leaves focus/value/frame intact), while the adapter marks IME disallowed and clears its area marker fail-closed. The next successful event or focus transition re-syncs actions from actual session focus/window-focus state (e.g., after a failed `Focused(false)` blur, `Focused(true)` emits `SetImeAllowed(true)` + area for the still-focused input because focus was never lost).
- Fixed-X11 coordinate, scale, and injection-safety contract (panel findings 1-3, re-review R1): the smoke asserts `window.scale_factor() == 1.0` after window creation/resize and fails closed (`WINDOW_SMOKE_ERROR ...`) if not. Viewport/layout coordinates are physical pixels; XTEST absolute target coordinates are `window.inner_position()` client origin + node center, and injection aborts if any target lies outside the client area. The main thread polls `window.has_focus()` via bounded retry in `about_to_wait` until true (or deadline failure) and only then spawns the injection helper with the expected X11 window id (from winit's raw X11 window handle via `HasWindowHandle`), absolute target coordinates, and an `EventLoopProxy<HostSmokeEvent>`; the helper does not receive the winit window object. Before calling any `XTestFake*` function, the helper checks the XTEST extension, validates the active keymap, uses `XTranslateCoordinates` to confirm targets lie inside the smoke client rect, checks `XGetInputFocus` equals the expected XID, uses `XWarpPointer` (not an XTest event) to position the pointer at the first target, then uses `XQueryPointer` from the root window to verify the root child at that position is the smoke window or an ancestor of the smoke window (walking the parent chain via `XQueryTree`, allowing a window-manager frame), proving the click target belongs to the smoke window and is topmost; before each injected event it re-checks `XGetInputFocus` and target containment/topmost ownership. Any mismatch aborts with no further `XTestFake*` calls. Key injection validates the active keymap before any event: each target keysym (`a`, `b`, `c`, `d`, `BackSpace`, `Tab`, `Return`) must resolve to a nonzero `XKeysymToKeycode` and `XkbKeycodeToKeysym` must reverse-map it at the unmodified level; any mismatch aborts naming the key. Guard/validation/injection failure from the helper is reported via `EventLoopProxy::send_event(HostSmokeEvent::Failed(message))`; the main loop's `user_event` immediately prints `WINDOW_SMOKE_ERROR host_input ...`, marks failed, and exits nonzero without printing the eighth line; the 5s `WaitUntil` deadline remains a fallback timeout. Residual risks recorded in plan and living docs: `focus_window()` steals desktop focus; `XWarpPointer` and `XTestFakeMotionEvent` move the real pointer and emit pointer events; a guard failure after `XWarpPointer` may leave the pointer moved (though no click/key is sent); a small race remains between each guard check and event; the shared `DISPLAY=:0` smoke requires a dedicated or quiescent X11 desktop (no isolated virtual display in the fixed baseline).
- Execution notes (2026-12-27, measured on the fixed desktop): the GNOME composite overlay window is an override-redirect full-screen window returned by `XQueryPointer` as the root child but omitted from `XQueryTree`; the guard accepts that child only when it matches the override-redirect full-screen overlay shape and then verifies the topmost normal `XQueryTree` root child under the target is the smoke window or an ancestor, still aborting on any normal occluder. The helper sends `HostSmokeEvent::Completed` after the final key release and event delay so the smoke exits only after every press/release pair lands (no stuck key in the shared X server).
- Host smoke contract and lifecycle (panel finding 8): uses the existing `EDIT_SCRIPT` two-input page (uid 2 first input, uid 3 second input; root 360x240). `window_smoke.rs` `submit_size` must not exit after printing the second-frame seven lines; it transitions into a host-input stage: loads a fresh `DynamicSession` for that script, submits one full initial frame, focuses the window, and a background XTEST helper injects the exact sequence: move to first input center, left click, keys `a`, `b`, BackSpace, `c`, Tab, `d`, Return. During the host stage, `Resized`/`RedrawRequested` handling must not resubmit the old fixture through `submit_size` and overwrite the host session frame; only successful host-stage completion (sets `done = true` after printing the eighth line) or timeout/guard/error exits the event loop, and `main` completion checks include host-stage state. Assertions require focused uid `3`, first value `ac`, second value `d`, `inputCalls == 5`, `confirmCalls == 1`, `lastConfirm == "d"`, session pixels equal full raster, and bounded completion within 5 seconds. The XTEST helper uses `x11_dl::xlib` (`XGetInputFocus`, `XQueryPointer`, `XTranslateCoordinates`, `XStringToKeysym`, `XKeysymToKeycode`, `XkbKeycodeToKeysym`, `XFlush`, ...) and `x11_dl::xtest` (`XTestQueryExtension`, `XTestFakeMotionEvent`, `XTestFakeButtonEvent`, `XTestFakeKeyEvent`), checks the XTEST extension before injecting, and resolves validated keysyms to keycodes on the active display connection.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- Keep `.agents/memorys/status.md` under `gate-memory-budget` (18000 tokens); compress replaced text if needed.

## Review Focus

1. **Modifier, repeat, Enter-text, and IME priority edge cases** — Ctrl/Alt/Super chords never insert or trigger keys, Enter's `"\r"` never becomes input, Shift+Tab becomes `BackTab`, repeats are filtered for Enter/Escape/Tab/BackTab but allowed for text and editing keys, and preedit composition ignores ordinary keys except Escape while empty preedit clears composition; pinned by `crates/omnilet-hmi-host/tests/host_input.rs` and `src/winit_input.rs` unit tests.
2. **Pointer/focus/window-blur/IME lifecycle stays consistent** — click focus/tap/outside blur, Tab focus switch resets IME `false` then `true` and re-emits the new area, window focus loss blurs and disables IME/cancels preedit, subsequent focus gain does not restore focus by itself, repeated identical state emits no duplicate actions, and `Ime::Disabled` cancels preedit/clears area with no allow action while `Ime::Enabled` only re-emits the desired area; pinned by `crates/omnilet-hmi-host/tests/host_input.rs` and `tests/input_session.rs`.
3. **Session failure does not corrupt adapter or emit stale actions** — invalid preedit cursor/NUL/overlong text and a throwing blur handler on `Focused(false)` return `DynamicError` with no actions, session state/frame/seq remain unchanged (existing D7 transaction rules), physical facts stay updated while derived state fails closed, and subsequent valid/focus events re-sync correctly; pinned by `crates/omnilet-hmi-host/tests/host_input.rs`.
4. **Real winit/X11 delivery path works end to end** — winit `Ime`/focus/mouse/modifier conversion, scale=1 assertion, `inner_position()` origin translation, main-thread `window.has_focus()` gate, helper XTEST/keymap/`XTranslateCoordinates`/`XGetInputFocus`/`XWarpPointer`+`XQueryPointer` topmost-target guard and active-keymap validation abort safely on failure without calling XTestFake*, helper failures arrive via `EventLoopProxy`/`user_event` immediately with specific errors (not masked by timeout), real XTEST click and key sequence across the winit event loop produce the exact `HOST_INPUT_SMOKE` state, and timeout/failure exits nonzero without printing a fake smoke line; pinned by `src/winit_input.rs` unit tests and the fixed-X11 smoke.
5. **Regression surface and closeout stay intact** — D1-D7 goldens/parity unchanged (Task 4 runs both `check-goldens` and `omnilet-hmi-render` tests), existing seven smoke lines unchanged in order with the eighth appended, workspace tests/clippy/`ci-all`/`accept-mvp`/`language-gate`/memory budget pass, all living module docs/index rows swept with historical results marked superseded, residual shared-desktop side effects documented, docs and archive/index headers match; pinned by Task 4/5 commands and evidence log.

---

### Task 1: Session blur operation for window focus loss

**Files:**
- Modify: `crates/omnilet-hmi-host/src/session.rs`
- Modify: `crates/omnilet-hmi-host/tests/input_session.rs`

**Interfaces:**
- Consumes: existing `InputEditor::blur(&DynamicNode)`, `DynamicSession::editor`, `Self::render_state`, `finish_local_or_noop`, `execute_grouped`, `PendingCall::Editor`, `InputOutcome`.
- Produces: `DynamicSession::blur_input(&mut self) -> Result<InputOutcome, DynamicError>`.

- [ ] **Step 1: Write failing session tests**
Add tests in `crates/omnilet-hmi-host/tests/input_session.rs`:
- `blur_input_emits_handler_and_local_damage`: load a two-input dynamic page with a `blur` handler that records `{type,value}` into state; focus the first input, type `ab`, call `blur_input()`; assert focused is `None`, value is `None`, the blur handler observed `{"type":"blur","value":"ab"}`, damage rects are non-empty, and the rendered pixels equal full raster.
- `blur_input_without_focus_is_noop`: load the same page with no focused input; call `blur_input()` twice; assert focused is `None`, no damage rects, no error, and channel seq/patches are unchanged.
Run: `pixi run cargo test -p omnilet-hmi-host --test input_session blur_input`
Expected: FAIL — `blur_input` does not exist (compile failure).

- [ ] **Step 2: Implement `blur_input`**
Clone the editor and render state; call `candidate_editor.blur(&self.tree)`; convert transition calls to `PendingCall::Editor`; use `finish_local_or_noop(None, &prev_editor, &prev_state, candidate_editor)` when there are no calls, otherwise `execute_grouped(None, &prev_state, candidate_editor, calls)`. Keep the exact pointer-tap outside-input blur semantics for handler invocation, reconciliation, rollback, damage, and channel seq.

- [ ] **Step 3: Run tests and watch them pass**
Run: `pixi run cargo test -p omnilet-hmi-host --test input_session blur_input`
Expected: PASS (both tests).

- [ ] **Step 4: Commit**
```bash
git add crates/omnilet-hmi-host/src/session.rs crates/omnilet-hmi-host/tests/input_session.rs
git commit -m "feat(hmi-host): add session blur for window focus loss"
```

---

### Task 2: Platform-neutral host input adapter

**Files:**
- Create: `crates/omnilet-hmi-host/src/host_input.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Create: `crates/omnilet-hmi-host/tests/host_input.rs`

**Interfaces:**
- Consumes: `DynamicSession::{pointer_tap, handle_key, insert_text, ime_preedit, ime_commit, ime_cancel, blur_input, editor, frame, tree}`, `InputEditor` getters, `EditKey`, `DynamicError`, `InputOutcome`.
- Produces:
```rust
pub use crate::editor::EditKey;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HostModifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub super_key: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostImeEvent {
    Enabled,
    Preedit { text: String, cursor: Option<usize> },
    Commit(String),
    Disabled,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HostInputEvent {
    PointerTap { x: f32, y: f32 },
    Modifiers(HostModifiers),
    Key { key: Option<EditKey>, text: Option<String>, repeat: bool },
    Ime(HostImeEvent),
    Focused(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImeCursorArea {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostWindowAction {
    SetImeAllowed(bool),
    SetImeCursorArea(ImeCursorArea),
}

#[derive(Debug, Clone, PartialEq)]
pub struct HostInputOutcome {
    pub input: Option<InputOutcome>,
    pub actions: Vec<HostWindowAction>,
}

#[derive(Debug)]
pub struct HostInputAdapter { /* private state */ }

impl HostInputAdapter {
    pub fn new() -> Self;
    pub fn handle(
        &mut self,
        session: &mut DynamicSession,
        event: HostInputEvent,
    ) -> Result<HostInputOutcome, DynamicError>;
    pub fn ime_allowed(&self) -> bool;
    pub fn composing(&self) -> bool;
    pub fn modifiers(&self) -> HostModifiers;
}
```
Also implement `Default` for `HostInputAdapter` and `WinitInputState` (Task 3) delegating to `new()`.

- [ ] **Step 1: Write failing adapter tests**
Create `crates/omnilet-hmi-host/tests/host_input.rs` with a shared dynamic script/fixture matching `EDIT_SCRIPT` semantics (two `<input>` nodes, input/confirm/focus/blur handler echoes, state exposes values and call counts) and tests covering:
- pointer tap on first input center returns `input` with focused uid `"2"` and actions ending in `SetImeAllowed(true)` plus `SetImeCursorArea` equal to that input node's frame rect; tapping outside returns focused `None` and `SetImeAllowed(false)`;
- typing `HostInputEvent::Key { key: None, text: Some("ab"), repeat: false }`, Backspace, Left/Right/Home/End, Delete, Enter confirm, Escape cancel preedit via direct events matches D7 session semantics;
- `Modifiers` state makes Ctrl/Alt/Super key/text events no-ops; Shift+Tab is represented as `EditKey::BackTab` and cycles focus; repeat `true` is ignored for Enter/Escape/Tab/BackTab and allowed for text/Backspace/Left;
- IME lifecycle: `Ime::Enabled` changes no focus and emits no allow action; non-empty `Preedit { text: "ni", cursor: None }` sets `composing() == true` and leaves committed value/input counts unchanged; `Key` events other than Escape ignored while composing; empty `Preedit { text: String::new(), cursor: None }` cancels preedit; `Commit("\u{4f60}")` inserts text, emits one input event, and sets `composing() == false`; `Ime::Disabled` cancels preedit, clears the tracked area marker, and emits no `SetImeAllowed`/`SetImeCursorArea` action (`ime_allowed()` unchanged as last requested state); a later `Ime::Enabled` while focused re-emits the current desired cursor area without changing allow state;
- focus switch: focus first then Tab to second emits `SetImeAllowed(false)`, `SetImeAllowed(true)`, and a new area for second input (no duplicate actions when area/focus unchanged); repeated identical event emits no new area action;
- window focus loss: `Focused(false)` blurs the focused input, emits `SetImeAllowed(false)`, clears the tracked area, and a later `Focused(true)` alone keeps focus `None` and IME disallowed;
- blur failure error policy: use a page whose blur handler throws; focus an input, call `Focused(false)` and assert it returns `Err(DynamicError)` with no actions, session value/focus/frame remain rolled back (focus still on that input), adapter records window unfocused with `ime_allowed() == false` and no area, and a later `Focused(true)` returns `Ok` emitting `SetImeAllowed(true)` plus area for the still-focused input without restoring or changing focus;
- error propagation: `Preedit` with invalid cursor or text NUL, and text exceeding D7 limits returns `Err(DynamicError)` with no actions, leaves session value/focus/frame unchanged, preserves physical host facts (`modifiers`, `window_focused`), and a following valid event still works with consistent adapter state/actions;
- `HostInputOutcome.input` is `None` for `Modifiers` and `Ime::Enabled`; `HostWindowAction` ordering is asserted as a vector where multiple actions are expected.
Run: `pixi run cargo test -p omnilet-hmi-host --test host_input`
Expected: FAIL — module/types do not exist.

- [ ] **Step 2: Implement `host_input.rs` and export it**
Add `pub mod host_input;` to `src/lib.rs`. Implement event handling per Global Constraints: default state, modifier tracking, key/text/repeat rules, IME state sync from `session.editor().preedit().is_some()`, pointer/focus/window-blur session calls, `Ime::Enabled`/`Disabled` notification policy, and `sync_ime` producing `SetImeAllowed` / `SetImeCursorArea` actions by comparing desired state, previous focus uid, and last area against the focused input node rect in `session.frame().nodes`. Clear last area when disallowed or `Disabled`; force area re-emission after focus change, re-enable, or `Enabled` when desired and not sent. Apply the error atomicity rule: update physical facts (`modifiers`, `window_focused`) regardless, commit derived/session-bound state and actions only on `Ok`, and on `Err` return no actions while marking IME disallowed and clearing the area marker fail-closed so the next successful/focus event re-syncs from actual session state.

- [ ] **Step 3: Run tests and clippy**
Run: `pixi run cargo test -p omnilet-hmi-host --test host_input`
Run: `pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings`
Expected: PASS and clippy clean.

- [ ] **Step 4: Commit**
```bash
git add crates/omnilet-hmi-host/src/host_input.rs crates/omnilet-hmi-host/src/lib.rs crates/omnilet-hmi-host/tests/host_input.rs
git commit -m "feat(hmi-host): add platform-neutral host input adapter"
```

---

### Task 3: Thin winit event conversion edge

**Files:**
- Create: `crates/omnilet-hmi-host/src/winit_input.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs` (unit tests live in the new module)

**Interfaces:**
- Consumes: `HostInputEvent`, `HostImeEvent`, `HostModifiers`, `EditKey` from Task 2; `winit::event::{ElementState, Ime, MouseButton, WindowEvent}`, `winit::keyboard::{Key, ModifiersState, NamedKey}`, `winit::dpi::PhysicalPosition`.
- Produces:
```rust
pub struct WinitInputState { /* private modifiers/cursor/left_pressed state */ }

impl WinitInputState {
    pub fn new() -> Self;
    pub fn translate(&mut self, event: &WindowEvent) -> Option<HostInputEvent>;
}
```
And internal helper `fn map_key(logical_key: &Key, text: Option<&str>, state: ElementState, repeat: bool, modifiers: ModifiersState) -> Option<HostInputEvent>` (private, unit-tested in-module).

- [ ] **Step 1: Write failing bridge unit tests**
Add unit tests in `crates/omnilet-hmi-host/src/winit_input.rs` covering:
- `map_key` returns `None` for `ElementState::Released`;
- `Key::Named(Enter)` with `text: Some("\r")` maps to `HostInputEvent::Key { key: Some(EditKey::Enter), text: None, repeat: ... }`; `Tab` maps to `Tab`, `Tab` with `ModifiersState::SHIFT` maps to `BackTab`, `Backspace`/`Delete`/`ArrowLeft`/`ArrowRight`/`Home`/`End`/`Escape` map to their `EditKey`;
- `Key::Character("a")` with text `Some("a")` maps to text `Some("a")`, `key: None`; `Key::Named(Space)` with text `Some(" ")` still yields text `Some(" ")`; control characters (e.g. `"\t"`, `"\u{0}"`) are filtered;
- Ctrl/Alt/Super modifier key presses return `None`; repeat flag is preserved for text and editing keys;
- `WinitInputState::translate` on `WindowEvent::CursorMoved` updates cursor and returns `None`; left press then release returns one `PointerTap` at the release position; release without press returns `None`; non-left button returns `None`;
- `ModifiersChanged` updates state and emits `HostInputEvent::Modifiers`; `Ime::{Enabled, Disabled, Commit}` map to corresponding `HostImeEvent`; `Ime::Preedit("ab", Some((1, 2)))` maps to `Preedit { text: "ab", cursor: Some(1) }` (start offset); `Focused(bool)` maps to `Focused(bool)`.
Run: `pixi run cargo test -p omnilet-hmi-host winit_input`
Expected: FAIL — module/types do not exist.

- [ ] **Step 2: Implement the winit conversion edge**
Export `pub mod winit_input;`. Implement `WinitInputState` with modifiers/cursor/left_pressed state without adding platform-neutral logic (mapping rules for modifiers/repeat/IME precedence stay in `HostInputAdapter`). Use logical key plus `KeyEvent.text`; pass `HostInputEvent::Key { key, text, repeat }` through to the adapter; do not add DOM/winit event fields to the adapter.

- [ ] **Step 3: Run tests and clippy**
Run: `pixi run cargo test -p omnilet-hmi-host winit_input`
Run: `pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings`
Expected: PASS and clippy clean.

- [ ] **Step 4: Commit**
```bash
git add crates/omnilet-hmi-host/src/winit_input.rs crates/omnilet-hmi-host/src/lib.rs
git commit -m "feat(hmi-host): add thin winit-to-host input conversion"
```

---

### Task 4: Fixed-X11 XTEST smoke and 8th line

**Files:**
- Modify: `crates/omnilet-hmi-host/Cargo.toml`
- Modify: `Cargo.lock`
- Modify: `crates/omnilet-hmi-host/examples/window_smoke.rs`
- Create: `crates/omnilet-hmi-host/examples/support/x11_inject.rs`
- Create: `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`

**Interfaces:**
- Consumes: `HostInputAdapter::{new, handle}`, `HostInputEvent`, `HostWindowAction`, `ImeCursorArea`, `WinitInputState::{new, translate}`, existing `Smoke`, `EDIT_SCRIPT`, `DynamicSession`, `submit_edit_partial`/renderer helpers, `winit::event_loop::{EventLoop, EventLoopProxy}`, `winit::raw_window_handle::{HasWindowHandle, RawWindowHandle}`, `x11-dl = "=2.21.0"` (`xlib`, `xtest`).
- Produces: `enum HostSmokeEvent { Failed(String), Completed }` (support module, re-exported into `window_smoke.rs`); `Smoke` implements `ApplicationHandler<HostSmokeEvent>` with `user_event`; helper signature receives `EventLoopProxy<HostSmokeEvent>`, expected X11 XID, and absolute target coordinates; fixed-X11 smoke eighth line `HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1` printed after the unchanged seven lines; evidence `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`.

- [ ] **Step 1: Add dev-dependency, lifecycle transition, and failing host-input smoke stage**
Add `[dev-dependencies] x11-dl = "=2.21.0"` to `crates/omnilet-hmi-host/Cargo.toml`; regenerate/update `Cargo.lock` (expect only the `omnilet-hmi-host` dependency list edge, no new package version; verify with `git diff Cargo.lock`). Create `examples/support/x11_inject.rs` (included from `window_smoke.rs` via `#[path = "support/x11_inject.rs"] mod x11_inject;`) with a helper signature receiving `EventLoopProxy<HostSmokeEvent>`, expected window XID, and absolute root coordinates. The helper opens the current `DISPLAY` via `x11_dl::xlib::Xlib`, checks `XTestQueryExtension` via `x11_dl::xtest::Xtest`, validates the active keymap for keysyms `a`, `b`, `c`, `d`, `BackSpace`, `Tab`, `Return` (nonzero `XKeysymToKeycode`, reverse `XkbKeycodeToKeysym` match at unmodified level; mismatch aborts naming the key), then before any `XTestFake*` call uses `XTranslateCoordinates` to confirm targets lie inside the client rect, `XGetInputFocus` to confirm expected XID, `XWarpPointer` to position the pointer at the first target (guard positioning), and `XQueryPointer` from the root window plus `XQueryTree` parent-chain walk to verify the root child at that target is the smoke window or an ancestor of it (allowing WM reparenting); it re-checks `XGetInputFocus` and target containment/topmost ownership before each injected event and aborts with no further `XTestFake*` calls on any mismatch. On any guard/keymap/XTest error it sends `HostSmokeEvent::Failed(message)` through the proxy and does not call further `XTestFake*`; on success it sends the exact sequence from Global Constraints using `XTestFakeMotionEvent`, `XTestFakeButtonEvent`, `XTestFakeKeyEvent`, and `XFlush` (all unsafe FFI calls have safety comments). Modify `window_smoke.rs` lifecycle per Global Constraints: create the event loop with a user event type (`EventLoop::<HostSmokeEvent>::with_user_event().build()`) and implement `ApplicationHandler<HostSmokeEvent>` with `user_event`; in `submit_size`, after printing the existing seven lines, do **not** set `done = true`/call `event_loop.exit()`; switch to a host-input stage flag, load fresh `DynamicSession::load(EDIT_SCRIPT, ViewportSize { width: 360, height: 240 })`, submit one full initial frame, call `window.focus_window()`, set a 5-second deadline via `ControlFlow::WaitUntil`/`about_to_wait`, poll `window.has_focus()` in `about_to_wait` with bounded retry before spawning the injection helper (passing `event_loop.create_proxy()`, expected XID from the raw X11 handle, and absolute root coordinates computed after asserting `window.scale_factor() == 1.0` and reading `window.inner_position()`), and prevent host-stage `Resized`/`RedrawRequested` from resubmitting the fixture through `submit_size` and overwriting the host session frame; `main` completion checks account for the host stage. Do **not** wire winit events yet; leave the stage asserting the expected final state (`focused == "3"`, first `"ac"`, second `"d"`, `inputCalls == 5`, `confirmCalls == 1`).
Run: `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke`
Expected: FAIL nonzero with `WINDOW_SMOKE_ERROR host_input ...` timeout/missing state after the existing seven lines (proves stage is live and fails before wiring; guard/keymap failures arrive via `user_event` and exit nonzero with no injection and a specific stderr error).

- [ ] **Step 2: Wire real winit events through bridge and adapter**
Extend `Smoke` to hold `WinitInputState`, `HostInputAdapter`, and the host-input `DynamicSession`. In `window_event`, translate incoming `WindowEvent` with `WinitInputState::translate`, pass `HostInputEvent` to `HostInputAdapter::handle(&mut session, event)`, apply returned `actions` in order (`SetImeAllowed` -> `window.set_ime_allowed(allowed)`; `SetImeCursorArea` -> `window.set_ime_cursor_area(PhysicalPosition::new(area.x as i32, area.y as i32), PhysicalSize::new(area.width, area.height))`), and when `outcome.input` has non-empty `damage_rects` or an `outcome`, submit the updated display list through the existing `submit_edit_partial`/renderer path. Keep unrelated events (`Resized`, `RedrawRequested`, `CloseRequested`) behavior unchanged except for the host-stage fixture-overwrite guard from Step 1. Implement `user_event` so `HostSmokeEvent::Failed(message)` immediately prints `WINDOW_SMOKE_ERROR host_input {message}` to stderr, sets `failed = true`, and calls `event_loop.exit()`, with no further events/injection; keep the 5-second deadline as fallback timeout. At deadline or any error, print `WINDOW_SMOKE_ERROR ...` to stderr and exit nonzero; on success assert the exact final state, assert session pixels equal full raster, print `HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1` after the existing seven lines, set `done = true`, and exit 0. Do not print the eighth line on timeout/failure.
Run: `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke`
Expected: exit 0 with exactly eight lines in the order pinned in Global Constraints (existing seven unchanged, `HOST_INPUT_SMOKE` appended).

- [ ] **Step 3: Run owning tests, render golden tests, clippy, and record evidence**
Run:
```bash
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run gate-cargo-deny
pixi run check-goldens
```
Expected: hmi-host tests pass (including the new Task 1-3 tests), hmi-render tests pass with D1-D7 golden PNG assertions unchanged, clippy clean, deny gate pass, `check-goldens` pass; create `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log` with the exact commands above and the full fixed-X11 smoke stdout/stderr (eight lines in order) plus test summary counts.

- [ ] **Step 4: Commit**
```bash
git add Cargo.toml Cargo.lock crates/omnilet-hmi-host/Cargo.toml crates/omnilet-hmi-host/examples/window_smoke.rs crates/omnilet-hmi-host/examples/support/x11_inject.rs docs/plans/_archive/track-h-d8-host-input/evidence/d8.log
git commit -m "test(hmi-host): prove real X11 input wiring with XTEST smoke"
```

---

### Task 5: Living docs, full gates, and archive closeout

**Files:**
- Modify: `docs/modules/hmi-input.md`
- Modify: `docs/modules/hmi-host.md`
- Modify: `docs/modules/hmi-dynamic.md`
- Modify: `docs/modules/hmi-partial.md`
- Modify: `docs/modules/README.md`
- Modify: `docs/plans/mvp-long-range/PLAN.md`
- Modify: `docs/plans/README.md`
- Modify: `docs/plans/_archive/track-h-d8-host-input/PLAN.md`
- Modify: `.agents/memorys/status.md`
- Modify (append): `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log` (then archive directory to `docs/plans/_archive/track-h-d8-host-input/`)

**Interfaces:**
- Consumes: Task 1-4 code/tests/smoke/evidence; `docs/modules/hmi-input.md` D7 contract; `docs/modules/*.md` living module docs; `docs/plans/README.md` index; long-range Phase D Task D8 row.
- Produces: delivered/archived D8 record and synced living contracts.

- [ ] **Step 1: Update living module docs, index, and plan status**
Run `grep -rn "winit keyboard\|seven lines\|seven-line" docs/modules/` to enumerate living stale wording. Update `docs/modules/hmi-input.md` with a "Host input adapter (D8)" section documenting `HostInputAdapter`, `HostInputEvent`, `HostModifiers`, `HostImeEvent`, `HostWindowAction`, `ImeCursorArea`, `WinitInputState`, focus-driven IME enable/area rules, `Enabled`/`Disabled` notification policy (including the external-disable known limitation), mapping/repeat/IME precedence, error atomicity, focus guard/keymap/coordinate validation, window-focus blur behavior, and the fixed-X11 XTEST smoke contract; sync non-goals (remove winit keyboard/IME event-loop wiring from D7 non-goals, keep real OS IME candidate window/service, AT-SPI, clipboard, selection/undo/redo, multiline, non-X11 hosts, local WebView OSR out of scope). Update `docs/modules/hmi-host.md` status/summary/test counts and smoke block to eight lines with the same existing seven lines plus appended `HOST_INPUT_SMOKE ...`, and update its non-goals accordingly. Update `docs/modules/hmi-dynamic.md` to remove `winit keyboard routing` from living non-goals and mark D7 seven-line smoke statements as D7 historical/superseded by D8; update `docs/modules/hmi-partial.md` historical seven-line statement as superseded; update `docs/modules/README.md` hmi host and hmi input rows with D8 status/summary. Record the shared-desktop residual side effects in the D8 adapter/smoke sections of `hmi-input.md`/`hmi-host.md`: `focus_window()` focus steal, `XWarpPointer`/XTEST pointer movement and pointer events, pointer residue if a guard fails after `XWarpPointer`, small check-to-event race, and the dedicated/quiescent X11 desktop prerequisite. Archive `docs/plans/_archive/` remains untouched; historical measured sections in living docs keep their numbers but are explicitly labeled D7 historical/superseded rather than silently rewritten. Update the plan header to `✅ delivered 2026-12-27` with archival line, update long-range Phase D Task D8 status to delivered/archived with evidence path and dependency graph line, update `docs/plans/README.md` D8 row to delivered/archived, and update `.agents/memorys/status.md` minimally (compress elsewhere if needed to stay <= 18000 tokens).

- [ ] **Step 2: Run full verification gates**
Run:
```bash
grep -rn "winit keyboard\|seven lines\|seven-line" docs/modules/
pixi run cargo test --workspace
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run check-goldens
pixi run test-unit
pixi run ci-all
pixi run accept-mvp
pixi run language-gate
python3 scripts/check-memory-budget.py
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: grep hits remaining only historical sections explicitly marked D7 historical/superseded; workspace tests/clippy pass; check-goldens pass with D1-D7 hashes unchanged; test-unit pass; ci-all 0 red / 23 tasks; accept-mvp pass; language-gate pass; memory budget <= 18000 tokens; fixed-X11 smoke exit 0 with the exact eight lines. Append exact commands and outputs (including test counts, smoke output, golden/hash status, ci-all table) to `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`.

- [ ] **Step 3: Archive and commit**
```bash
git mv docs/plans/<slug> docs/plans/_archive/track-h-d8-host-input
git add docs .agents/memorys/status.md
git commit -m "docs(hmi): close Track H D8 real host input round"
```
Ensure no stale active plan path remains in `docs/`/`.agents/`/`AGENTS.md` after the move, and the final working tree is clean.
