# Track H D8 — Real Host Input Wiring (winit/X11 keyboard, IME, focus) Implementation Plan

> Status: ⏳ planned | opened 2026-12-27
> Goal: wire real winit/X11 pointer, keyboard, modifier, IME, and window-focus events into the existing D7 logical input editor through a platform-neutral host adapter, with fixed-X11 XTEST smoke proof.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs); D7 delivered input editor/session contracts (`docs/modules/hmi-input.md`); Adjudications 1-6 (2026-12-27, user-adjudicated one by one; A/A/A/A/A/A; see Adjudication record).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D Task D8; delivered dependency `docs/plans/_archive/track-h-d7-input-text-edit/PLAN.md`.
> Adjudicated decisions (2026-12-27, A/A/A/A/A/A): (1) next round is real host input integration on the fixed Linux X11 baseline; (2) scope is the complete minimal input loop (pointer click focus/tap/blur, keyboard keys/text, modifiers, IME events, window focus loss); (3) the adapter is a platform-neutral pure module in `omnilet-hmi-host` and winit conversion is a thin edge; (4) stateful full keyboard/IME mapping aligned with D7 `EditKey`, Enter confirm, Escape cancel, Tab/BackTab traversal, Ctrl/Alt/Super ignored, repeat filtering, and IME precedence; (5) IME is enabled only while an input and the window are focused, cursor area uses the focused input frame rect with change-only updates, and focus switches reset IME; (6) acceptance is pure adapter/bridge unit tests plus fixed-X11 XTEST-injected smoke appending `HOST_INPUT_SMOKE ...` after the unchanged seven lines, while real OS IME service/candidate window stays unverified.
> Execution gate: **NOT opened** — nothing below runs until the user says go.

## Adjudication record (2026-12-27, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | Track H next-round topic: real host input integration (A) | Fixed Linux X11 baseline; closes the largest D7 platform gap without new DSL API |
| 2 | Event coverage: complete minimal input loop (A) | Pointer click focus/tap/blur + keyboard + IME + window focus loss; no clipboard/selection/undo/multiline |
| 3 | Adapter boundary: platform-neutral pure module + thin winit edge (A) | Follows existing `window`/`input` no-winit-types precedent; winit conversion stays an edge |
| 4 | Keyboard/IME mapping: stateful full mapping (A) | D7 `EditKey` set, Enter confirm, Escape cancel, Tab/BackTab, Ctrl/Alt/Super ignored, repeat filtering, IME precedence |
| 5 | IME enable/disable and cursor area: focus-driven + input-frame rect (A) | Enable only with focused input and focused window; area from frame node rect; change-only updates; no new renderer geometry API |
| 6 | Verification: adapter/bridge unit tests + fixed-X11 XTEST smoke (A) | Existing seven lines unchanged; append `HOST_INPUT_SMOKE ...`; real OS IME service/candidate window marked unverified |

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
- Adapter mapping contract: initial state has window focused, default modifiers, IME not allowed, no cursor area, not composing. `Modifiers` updates state only. Any `Key` with Ctrl/Alt/Super held is ignored. While composing, only `EditKey::Escape` is allowed from `Key`; all other keys/text are ignored defensively. Repeat is ignored for Enter/Escape/Tab/BackTab and allowed for text and other editing keys. Text must be non-empty, contain no control characters, and is inserted only when no `EditKey` is present. `Ime::Enabled` changes no logical focus; non-empty `Preedit` calls `ime_preedit`, empty `Preedit` calls `ime_cancel`; `Commit` calls `ime_commit`; `Disabled` calls `ime_cancel`. `Focused(false)` blurs a focused input through `DynamicSession::blur_input()`; `Focused(true)` alone does not restore focus.
- Adapter IME actions: desired allow state is `window_focused && focused_uid.is_some()`. Enabling emits `SetImeAllowed(true)`; losing focus emits `SetImeAllowed(false)`; switching directly between two focused inputs while allowed emits `SetImeAllowed(false)` then `SetImeAllowed(true)` to reset the input method context and re-emits the new area. Cursor area is the focused input's frame node rect `{x, y, width, height}` in viewport pixels, emitted only when the rect changes (or after re-enable/focus change), and cleared when IME becomes disallowed. Dispatch order in `HostWindowAction` lists is significant and the host applies it in order.
- Any `DynamicError` from session/editor calls propagates as `Err` from the adapter; the adapter must not emit stale actions for a failed event and must keep its tracked IME/modifier/composition state consistent with the session state on the next event.
- Host smoke contract: uses the existing `EDIT_SCRIPT` two-input page (uid 2 first input, uid 3 second input; root 360x240). After the existing seven lines are printed, the smoke loads a fresh `DynamicSession` for that script, submits one full initial frame, focuses the window, and a background XTEST helper injects: move to first input center, left click, keys `a`, `b`, BackSpace, `c`, Tab, `d`, Return. Assertions require focused uid `3`, first value `ac`, second value `d`, `inputCalls == 5`, `confirmCalls == 1`, `lastConfirm == "d"`, session pixels equal full raster, and bounded completion within 5 seconds. The XTEST helper uses `x11_dl::xlib::{Xlib, XOpenDisplay, XStringToKeysym, XKeysymToKeycode, XFlush, ...}` and `x11_dl::xtest::{Xtest, XTestQueryExtension, XTestFakeMotionEvent, XTestFakeButtonEvent, XTestFakeKeyEvent}`, checks the XTEST extension before injecting, and maps layout-independent key names (`a`, `b`, `c`, `d`, `BackSpace`, `Tab`, `Return`) through keysyms/keycodes.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- Keep `.agents/memorys/status.md` under `gate-memory-budget` (18000 tokens); compress replaced text if needed.

## Review Focus

1. **Modifier, repeat, Enter-text, and IME priority edge cases** — Ctrl/Alt/Super chords never insert or trigger keys, Enter's `"\r"` never becomes input, Shift+Tab becomes `BackTab`, repeats are filtered for Enter/Escape/Tab/BackTab but allowed for text and editing keys, and preedit composition ignores ordinary keys except Escape while empty preedit clears composition; pinned by `crates/omnilet-hmi-host/tests/host_input.rs` and `src/winit_input.rs` unit tests.
2. **Pointer/focus/window-blur/IME lifecycle stays consistent** — click focus/tap/outside blur, Tab focus switch resets IME `false` then `true` and re-emits the new area, window focus loss blurs and disables IME/cancels preedit, subsequent focus gain does not restore focus by itself, and repeated identical state emits no duplicate actions; pinned by `crates/omnilet-hmi-host/tests/host_input.rs` and `tests/input_session.rs`.
3. **Session failure does not corrupt adapter or emit stale actions** — invalid preedit cursor/NUL/overlong text returns `DynamicError`, session state/frame/seq remain unchanged (existing D7 transaction rules), and subsequent valid events still produce correct state/actions; pinned by `crates/omnilet-hmi-host/tests/host_input.rs`.
4. **Real winit/X11 delivery path works end to end** — winit `Ime`/focus/mouse/modifier conversion, real XTEST click and key sequence across the winit event loop produce the exact `HOST_INPUT_SMOKE` state, window origin translation is correct, and timeout/failure exits nonzero without printing a fake smoke line; pinned by `src/winit_input.rs` unit tests and the fixed-X11 smoke.
5. **Regression surface and closeout stay intact** — D1-D7 goldens/parity unchanged, existing seven smoke lines unchanged in order with the eighth appended, workspace tests/clippy/`ci-all`/`accept-mvp`/`language-gate`/memory budget pass, docs and archive/index headers match; pinned by Task 4/5 commands and evidence log.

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
- IME lifecycle: `Ime::Enabled` no focus change; non-empty `Preedit { text: "ni", cursor: None }` sets `composing() == true` and leaves committed value/input counts unchanged; `Key` events other than Escape ignored while composing; empty `Preedit { text: String::new(), cursor: None }` cancels preedit; `Commit("\u{4f60}")` inserts text, emits one input event, and sets `composing() == false`; `Disabled` cancels preedit;
- focus switch: focus first then Tab to second emits `SetImeAllowed(false)`, `SetImeAllowed(true)`, and a new area for second input (no duplicate actions when area/focus unchanged); repeated identical event emits no new area action;
- window focus loss: `Focused(false)` blurs the focused input, emits `SetImeAllowed(false)`, clears the tracked area, and a later `Focused(true)` alone keeps focus `None` and IME disallowed;
- error propagation: `Preedit` with invalid cursor or text NUL, and text exceeding D7 limits returns `Err(DynamicError)`, leaves session value/focus/frame unchanged, and a following valid event still works with consistent adapter state/actions;
- `HostInputOutcome.input` is `None` for `Modifiers` and `Ime::Enabled`; `HostWindowAction` ordering is asserted as a vector where multiple actions are expected.
Run: `pixi run cargo test -p omnilet-hmi-host --test host_input`
Expected: FAIL — module/types do not exist.

- [ ] **Step 2: Implement `host_input.rs` and export it**
Add `pub mod host_input;` to `src/lib.rs`. Implement event handling per Global Constraints: default state, modifier tracking, key/text/repeat rules, IME state sync from `session.editor().preedit().is_some()`, pointer/focus/window-blur session calls, and `sync_ime` producing `SetImeAllowed` / `SetImeCursorArea` actions by comparing desired state, previous focus uid, and last area against the focused input node rect in `session.frame().nodes`. Clear last area when disallowed; force area re-emission after focus change or re-enable. Propagate `DynamicError` before mutating adapter tracked state beyond what the event itself changed (or restore it on error so subsequent events remain consistent).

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
- Create: `docs/plans/track-h-d8-host-input/evidence/d8.log`

**Interfaces:**
- Consumes: `HostInputAdapter::{new, handle}`, `HostInputEvent`, `HostWindowAction`, `ImeCursorArea`, `WinitInputState::{new, translate}`, existing `Smoke`, `EDIT_SCRIPT`, `DynamicSession`, `submit_edit_partial`/renderer helpers, `x11-dl = "=2.21.0"` (`xlib`, `xtest`).
- Produces: fixed-X11 smoke eighth line `HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1` printed after the unchanged seven lines; evidence `docs/plans/track-h-d8-host-input/evidence/d8.log`.

- [ ] **Step 1: Add dev-dependency and failing host-input smoke stage**
Add `[dev-dependencies] x11-dl = "=2.21.0"` to `crates/omnilet-hmi-host/Cargo.toml`; regenerate/update `Cargo.lock` (expect only the `omnilet-hmi-host` dependency list edge, no new package version; verify with `git diff Cargo.lock`). Create `examples/support/x11_inject.rs` (included from `window_smoke.rs` via `#[path = "support/x11_inject.rs"] mod x11_inject;`) with a helper that opens the current `DISPLAY` via `x11_dl::xlib::Xlib`, checks `XTestQueryExtension` via `x11_dl::xtest::Xtest`, and sends the exact sequence from Global Constraints using `XTestFakeMotionEvent`, `XTestFakeButtonEvent`, `XTestFakeKeyEvent`, `XStringToKeysym`, `XKeysymToKeycode`, and `XFlush` (all unsafe FFI calls have safety comments). Extend `Smoke` so after the existing seven lines it enters a host-input stage: load fresh `DynamicSession::load(EDIT_SCRIPT, ViewportSize { width: 360, height: 240 })`, submit one full initial frame, call `window.focus_window()`, set a 5-second deadline via `ControlFlow::WaitUntil`/`about_to_wait`, spawn the injection helper in a background thread after a short initial delay (150 ms; 40 ms between events), and do **not** wire winit events yet; leave the stage asserting the expected final state (`focused == "3"`, first `"ac"`, second `"d"`, `inputCalls == 5`, `confirmCalls == 1`).
Run: `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke`
Expected: FAIL nonzero with `WINDOW_SMOKE_ERROR host_input ...` timeout/missing state after the existing seven lines (proves stage is live and fails before wiring).

- [ ] **Step 2: Wire real winit events through bridge and adapter**
Extend `Smoke` to hold `WinitInputState`, `HostInputAdapter`, and the host-input `DynamicSession`. In `window_event`, translate incoming `WindowEvent` with `WinitInputState::translate`, pass `HostInputEvent` to `HostInputAdapter::handle(&mut session, event)`, apply returned `actions` in order (`SetImeAllowed` -> `window.set_ime_allowed(allowed)`; `SetImeCursorArea` -> `window.set_ime_cursor_area(PhysicalPosition::new(area.x as i32, area.y as i32), PhysicalSize::new(area.width, area.height))`), and when `outcome.input` has non-empty `damage_rects` or an `outcome`, submit the updated display list through the existing `submit_edit_partial`/renderer path. Keep unrelated events (`Resized`, `RedrawRequested`, `CloseRequested`) behavior unchanged. At deadline or error, print `WINDOW_SMOKE_ERROR ...` to stderr and exit nonzero; on success assert the exact final state, assert session pixels equal full raster, print `HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1` after the existing seven lines, set `done = true`, and exit 0. Do not print the eighth line on timeout/failure.
Run: `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke`
Expected: exit 0 with exactly eight lines in the order pinned in Global Constraints (existing seven unchanged, `HOST_INPUT_SMOKE` appended).

- [ ] **Step 3: Run owning tests, clippy, and record evidence**
Run:
```bash
pixi run cargo test -p omnilet-hmi-host
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run gate-cargo-deny
pixi run check-goldens
```
Expected: hmi-host tests pass (including the new Task 1-3 tests), clippy clean, deny gate pass, existing goldens unchanged. Create `docs/plans/track-h-d8-host-input/evidence/d8.log` with the exact commands above and the full fixed-X11 smoke stdout/stderr (eight lines in order) plus test summary counts.

- [ ] **Step 4: Commit**
```bash
git add Cargo.toml Cargo.lock crates/omnilet-hmi-host/Cargo.toml crates/omnilet-hmi-host/examples/window_smoke.rs crates/omnilet-hmi-host/examples/support/x11_inject.rs docs/plans/track-h-d8-host-input/evidence/d8.log
git commit -m "test(hmi-host): prove real X11 input wiring with XTEST smoke"
```

---

### Task 5: Living docs, full gates, and archive closeout

**Files:**
- Modify: `docs/modules/hmi-input.md`
- Modify: `docs/modules/hmi-host.md`
- Modify: `docs/plans/mvp-long-range/PLAN.md`
- Modify: `docs/plans/README.md`
- Modify: `docs/plans/track-h-d8-host-input/PLAN.md`
- Modify: `.agents/memorys/status.md`
- Modify (append): `docs/plans/track-h-d8-host-input/evidence/d8.log` (then archive directory by `git mv` to `docs/plans/_archive/track-h-d8-host-input/`)

**Interfaces:**
- Consumes: Task 1-4 code/tests/smoke/evidence; `docs/modules/hmi-input.md` D7 contract; `docs/plans/README.md` index; long-range Phase D Task D8 row.
- Produces: delivered/archived D8 record and synced living contracts.

- [ ] **Step 1: Update living module docs and plan status**
Update `docs/modules/hmi-input.md` with a "Host input adapter (D8)" section documenting `HostInputAdapter`, `HostInputEvent`, `HostModifiers`, `HostImeEvent`, `HostWindowAction`, `ImeCursorArea`, `WinitInputState`, focus-driven IME enable/area rules, mapping/repeat/IME precedence, window-focus blur behavior, and the fixed-X11 XTEST smoke contract; sync non-goals (remove winit keyboard/IME event-loop wiring from D7 non-goals, keep real OS IME candidate window/service, AT-SPI, clipboard, selection/undo/redo, multiline, non-X11 hosts, local WebView OSR out of scope). Update `docs/modules/hmi-host.md` status/summary/test counts and smoke block to eight lines with the same existing seven lines plus appended `HOST_INPUT_SMOKE ...`, and update its non-goals accordingly. Update the plan header to `✅ delivered 2026-12-27` with archival line, update long-range Phase D Task D8 status to delivered/archived with evidence path and dependency graph line, update `docs/plans/README.md` D8 row to delivered/archived, and update `.agents/memorys/status.md` minimally (compress elsewhere if needed to stay <= 18000 tokens).

- [ ] **Step 2: Run full verification gates**
Run:
```bash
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
Expected: workspace tests/clippy pass; check-goldens pass with D1-D7 hashes unchanged; test-unit pass; ci-all 0 red / 23 tasks; accept-mvp pass; language-gate pass; memory budget <= 18000 tokens; fixed-X11 smoke exit 0 with the exact eight lines. Append exact commands and outputs (including test counts, smoke output, golden/hash status, ci-all table) to `docs/plans/track-h-d8-host-input/evidence/d8.log`.

- [ ] **Step 3: Archive and commit**
```bash
git mv docs/plans/track-h-d8-host-input docs/plans/_archive/track-h-d8-host-input
git add docs .agents/memorys/status.md
git commit -m "docs(hmi): close Track H D8 real host input round"
```
Ensure no stale active plan path remains in `docs/`/`.agents/`/`AGENTS.md` after the move, and the final working tree is clean.
