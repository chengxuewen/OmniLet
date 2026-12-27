# HMI Input — Track H D7/D8 (input controls, logical editor, real host input wiring)
**Status**: D7 delivered 2026-12-25 (D55 Track H; adjudications 1-6 and re-review 1-6 A/A/A/A/A/A each); D8 delivered 2026-12-27 (real host input adapter + winit edge + fixed-X11 `HOST_INPUT_SMOKE`; adjudications 1-6 A/A/A/A/A/A, panel findings 1-8 A/A/A/A/A/A/A/A, re-review R1-R3 A/A/A) | **Evidence**: D7 `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log`; D8 `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`
D7 adds one controlled single-line input control to the Web and dynamic HMI
targets, a host-local logical focus/keyboard/IME editor on the fixed Linux X11
baseline, and shared semantic parity with a fixed-X11 `EDIT_SMOKE` proof. D8
wires real winit/X11 pointer, keyboard, modifier, IME, and window-focus events
through a platform-neutral adapter into that editor. Real OS IME service or
candidate windows, AT-SPI, clipboard, selection, undo/redo, multiline controls,
and DisplayList v4 remain out of scope.
## Control subset and compiler contract
- Template `<input>` is a childless single-line control accepted by Web and
  dynamic HMI pages. Allowed attributes: static `class`, `ol:requires`,
  optional `value`, optional `placeholder`, and event bindings. `<input>`
  requires one bare `@input` or `bindinput` method; optional events are
  `@confirm`/`bindconfirm`, `@focus`/`bindfocus`, `@blur`/`bindblur`.
- `value`/`placeholder` accept literal or `{{ expr }}` segments using the
  existing expression whitelist, without trimming. Missing `value` defaults to
  `""`; empty static `placeholder` is omitted; a dynamic placeholder expression
  that evaluates empty is omitted from the emitted tree.
- Rejected with diagnostic 215 and zero artifacts: missing input handler,
  `v-model`, `textarea`/`select`/`checkbox`/`radio`/other tags, children/text
  inside `<input>`, `@tap` on input, duplicate event bindings, event modifiers,
  inline/non-bare handlers, unsupported attributes (`type`, `disabled`,
  `readonly`, `maxlength`, `name`, `id`, `style`, `:value`, `@change`,
  `@keydown`, and other dynamic/event attributes), malformed `value`/
  `placeholder` interpolation. Existing `v-if`/`v-for`/`:key` rules apply.
- Dynamic HMI pages containing `<input>` emit only
  `pages/<page>/index.hmi.js` (never `index.hmi.bin`); static-only pages and
  D1-D6 goldens stay byte-identical. The compiler emits a deterministic
  `data-omnilet-input-key` pre-order id on Web inputs; `v-for` instances also
  carry `data-key` carrying the evaluated loop key at render time.
## Event contract and Web DOM adapter
- Both targets accept `@*` and `bind*` aliases explicitly, including existing
  `bindtap`. Input/confirm/focus/blur handlers are bare page methods called
  with exactly one plain object `{ type, value }` where `type` is `"input"`,
  `"confirm"`, `"focus"`, or `"blur"` and `value` is the current text. No raw
  DOM event or compatibility fields are passed; `@tap` remains zero-argument.
- Web `renderElement` HTML-attribute-encodes every interpolated attribute
  (`&`, `<`, `>`, `"`, `'`) and maps only fixed event attrs (`click`, `input`,
  `confirm`, `focus`, `blur`, `bindtap`, `bindinput`, `bindconfirm`,
  `bindfocus`, `bindblur`) to delegated hook attributes. Arbitrary attributes
  whose value matches a method name stay ordinary attributes.
- Whole-region Web repaint captures the focused input's stable key
  (`data-omnilet-input-key` plus `data-key` inside `v-for`) and selection,
  suppresses delegated input/focus/blur/confirm dispatch while restoring, and
  restores focus/selection only when the same key exists; a disappeared key
  clears focus instead of focusing another input.
## Logical focus, keyboard, and IME editor
`crates/omnilet-hmi-host/src/editor.rs` defines `EditKey`, `InputEventType`,
`InputEvent` (`to_json()` emits exactly `{"type":"...","value":"..."}`),
`EditorCall`, `EditorTransition`, and `InputEditor`:
- Focus order is pre-order over input nodes; `Tab`/`Shift+Tab` move cyclically
  to the next/previous input; pointer taps focus inputs (cursor at end on
  newly focused inputs), blur on outside taps, and removal of a focused input
  clears focus without calling a handler on the removed node. A focus switch
  emits blur-old then focus-new in order.
- Cursors are UTF-8 byte offsets on character boundaries; `Left`/`Right` move
  one Unicode scalar, `Home`/`End` move to value bounds, `Backspace` deletes
  the scalar before the cursor, `Delete` the scalar after it, `Enter` emits
  `confirm` without mutation, and `Escape` cancels an active IME composition.
- Values are 0..=1024 UTF-8 bytes without NUL; preedit uses the existing
  `ImeState` `IME_MAX_BYTES = 256` limit and char-boundary cursor rules.
  Preedit is host-local (no value change, no input event); commit validates
  before clearing composition and inserts text at the cursor emitting one
  input event; cancel discards composition. All failed mutations preserve
  value/cursor/composition.
- Controlled reconciliation keeps the cursor when the rendered input value
  matches, adopts the rendered value with cursor at end and composition
  cancelled when it differs, and clears focus when the focused node disappears
  or becomes non-input.
## Dynamic tree schema and DisplayList v3 composition
- Dynamic tree JSON adds role `"input"` and optional
  `"input": { "value": string, "placeholder"?: string, "input": string,
  "confirm"?: string, "focus"?: string, "blur"?: string }`. Rust parses role
  `"input"` into `DynamicNode { role: Box, input: Some(DynamicInput), ... }`
  requiring empty children, no text/tap, bare handler names, value 0..=1024
  bytes/no NUL, and placeholder 1..=1024 bytes/no NUL when present.
- `layout_dynamic_with_input(root, viewport, Some(&InputRenderState),
  Some(&fonts))` renders input leaves with only existing v3 ops: style
  `FillRect`/`StrokeRect`, `PushClip`/`PopClip` around the padded inner rect,
  `DrawTextV3` with `"default"` font for non-empty value/prefix/suffix/preedit
  segments, placeholder `#888888` only for empty value with no preedit, value
  color `#000000` by default (`textColor` override), font size 16 by default
  (`fontSize` override), inline preedit with a 1px underline, and focused 1px
  caret positioned after prefix+preedit shaped width. Empty segments emit no
  `DrawTextV3`; empty placeholder fields fail parsing; input padding must leave
  positive inner width/height. Focused layout without a default-capable
  `FontRegistry` or with an invalid cursor fails closed with `InvalidInput`.
- Caret/preedit measurement uses prefix-segment `shape_text` with the default
  font; ASCII/CJK are acceptance scope, while complex shaping/ligature/bidi
  caret accuracy is an explicit non-goal. DisplayList v3 and its op set stay
  unchanged; D7's golden is `crates/omnilet-hmi-render/tests/golden/d7-input.png`
  (sha256 `bc6c7af90f62c79eb086202430d9fc37cd129ebe0189f0d26e9ccf53f31276b6`,
  recorded only via `OMNILET_RECORD_D7_GOLDEN=1`; default tests read-only).
## Session transactions, damage, and font replacement
- `DynamicSession` owns an `InputEditor` (`editor()`), with
  `pointer_tap`, `handle_key`, `insert_text`, `ime_preedit`, `ime_commit`, and
  `ime_cancel` returning `InputOutcome { target, focused, value, outcome,
  damage_rects }`.
- Handler-driven changes run all collected calls in order (`invoke_with_event`
  with `{type,value}` for input calls, zero-arg `invoke` for tap calls), take
  one patch, reconcile the candidate editor against the candidate tree, layout
  with candidate render state, combine node/content/input damage, partial
  rasterize with full fallback, and push/flush one channel frame/seq only on
  success. Any handler/layout/render failure restores runtime state, editor
  snapshot, frame, pixels, damage, and leaves channel seq untouched.
- Local-only focus/cursor/preedit/cancel changes rebuild via
  `layout_dynamic_with_input` using `input_damage_rects` old/new focused input
  rects, partial-rasterize/fallback, update frame/pixels/damage, and emit no
  channel frame or seq. `report_damage_to` reports the latest damage with
  `full_redraw = false`.
- `replace_fonts` keeps its signature: success re-layouts the current tree with
  the new `FontRegistry` and current editor render state, updates fonts/frame/
  pixels, refreshes hits, and clears damage while preserving editor state;
  layout or raster failure leaves old fonts/frame/pixels/damage/editor intact.
## Host input adapter and winit edge (D8)
`crates/omnilet-hmi-host/src/host_input.rs` defines the platform-neutral
`HostInputAdapter` and `src/winit_input.rs` defines the thin winit conversion:
- `HostInputEvent::{PointerTap { x, y }, Modifiers(HostModifiers), Key { key:
  Option<EditKey>, text: Option<String>, repeat }, Ime(HostImeEvent),
  Focused(bool)}`; `HostImeEvent::{Enabled, Preedit { text, cursor },
  Commit(String), Disabled}`; `HostWindowAction::{SetImeAllowed(bool),
  SetImeCursorArea(ImeCursorArea)}`; `HostInputOutcome { input, actions }`.
  `HostModifiers` tracks shift/control/alt/super; adapter getters expose
  `ime_allowed()`, `composing()`, and `modifiers()`.
- Adapter rules: initial state is window-focused, default modifiers, IME not
  allowed, no cursor area, not composing. Ctrl/Alt/Super held ignores any
  `Key`; while composing only `EditKey::Escape` is allowed from `Key`; repeat
  is ignored for Enter/Escape/Tab/BackTab and allowed for text/editing keys;
  text must be non-empty/control-free and inserts only when no `EditKey` is
  present; `Focused(false)` blurs a focused input through
  `DynamicSession::blur_input()` and `Focused(true)` alone does not restore
  focus.
- IME policy: desired allow is `window_focused && focused_uid.is_some()`. Focus
  switches while allowed emit `SetImeAllowed(false)` then
  `SetImeAllowed(true)` and a new area; area is the focused input frame rect,
  re-emitted only on change/focus change/re-enable/`Ime::Enabled` when desired.
  `Ime::Enabled` emits no allow action and only the desired area when not sent;
  `Ime::Disabled` cancels preedit, clears the area marker, emits no actions,
  and does not alter desired allow (external disable with no later focus event
  is a known limitation until the real IME-service round).
- Error atomicity: physical host facts (`modifiers`, `window_focused`) always
  update; derived/session state and actions commit only on success. Any
  `DynamicError` returns no actions while fail-closed disables IME and clears
  the area marker; session D7 rollback remains intact and the next successful
  or focus event re-syncs from actual session focus/window state.
- `WinitInputState` tracks latest cursor/left-button/modifiers state:
  `CursorMoved` only updates position; a left press/release pair emits one
  `PointerTap` at the release cursor position (other buttons ignored);
  `KeyboardInput` handles only `Pressed`, uses logical key plus `KeyEvent.text`
  (physical scancodes not used for text), maps Enter/Tab/BackTab/Backspace/
  Delete/Left/Right/Home/End/Escape to `EditKey`, never inserts Enter's `"\r"`,
  and filters control characters; `ModifiersChanged` emits `HostModifiers`;
  `Ime::Preedit(text, Some((start, end)))` maps to `cursor: Some(start)`;
  `Focused(bool)` forwards window focus; unrelated events are ignored.
- Fixed-X11 `window_smoke` host stage: after the unchanged seven lines it loads
  a fresh session, submits one full frame, focuses the window, polls
  `window.has_focus()` with bounded retry, asserts `scale_factor() == 1.0`,
  computes XTEST root targets from `inner_position()` + node center, and spawns
  `crates/omnilet-hmi-host/examples/support/x11_inject.rs` with the expected XID and an
  `EventLoopProxy<HostSmokeEvent>`. The helper checks XTEST extension, active
  keymap (`a b c d BackSpace Tab Return`), target containment, X focus, and
  topmost target ownership before any `XTestFake*`; it warps the pointer and
  verifies the topmost normal window under the target is the smoke window or an
  ancestor (composite overlay windows omitted from `XQueryTree` are accepted
  only with the override-redirect full-screen shape), rechecks before each
  event, and reports guard/keymap/injection failures immediately through
  `HostSmokeEvent::Failed` to `user_event`. It sends `HostSmokeEvent::Completed`
  after the final key release so no synthetic key stays held; stdout appends
  `HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1` (exact eighth
  line) only on success. Residual shared-desktop effects: `focus_window()`
  steals desktop focus; `XWarpPointer`/XTEST move the real pointer and emit
  pointer events; a guard failure after `XWarpPointer` may leave the pointer
  moved without a click/key; a small check-to-event race remains; the shared
  `DISPLAY=:0` smoke requires a dedicated or quiescent X11 desktop.
## Web/HMI parity and fixed-X11 smoke
Shared fixture `compiler/tests/fixtures/input-hmi-card` has root uid 1, first
input uid 2 using `@*` events, second input uid 3 using `bind*` events, and text
nodes displaying last event/value and counters. Golden
`compiler/tests/golden-output/d7-input-parity.json` has states `initial`,
`after_focus_first`, `after_input_ascii`, `after_ime_commit`, `after_backspace`,
`after_tab_second`, `after_input_second`, `after_confirm`, `after_blur` (each
`{ name, tree, focus }` with input nodes carrying value/placeholder/style;
sha256 `1166d083754d2c106844b2b4f349bb75040e86ecbbf1615329c6bc7d43fc6075`).
Record mode is `OMNILET_RECORD_D7_PARITY=1`; default tests are read-only.
`compiler/src/input-hmi-parity.test.ts` drives the compiled Web package in
jsdom and `crates/omnilet-hmi-host/tests/input_parity.rs` drives the compiled
HMI session; host-local caret/preedit geometry is proven by HMI tests and
`window_smoke` rather than shared snapshots.
Fixed-X11 `window_smoke` output order (D8 delivered: eight lines; supersedes
D6's six; the D7 seven-line output is historical/superseded by D8):
```text
INPUT_SMOKE active=2 ime_bytes=2
A11Y_SMOKE nodes=2
FONT_SMOKE font=default
DYNAMIC_SMOKE taps=1 patches=1
PARTIAL_SMOKE partial=1 empty=0 full=0
EDIT_SMOKE focus=3 first=abc input=4 confirm=1 ime=1
WINDOW_SMOKE frames=2 resized=true size=360x240
HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1
```
`EDIT_SMOKE` drives tap first input, insert `ab`, preedit `ni`, IME commit,
Backspace, insert `c`, Tab, Enter; it asserts focused uid 3, first value `abc`,
four input calls, one confirm call, one IME commit, and CPU partial input
pixels equal to full raster while the GPU partial submission succeeds without a
full fallback. `HOST_INPUT_SMOKE` drives real XTEST pointer click on first input,
keys `a`, `b`, Backspace, `c`, Tab, `d`, Return through winit and the adapter;
it asserts focused uid 3, first `ac`, second `d`, `input=5`, `confirm=1`,
`lastConfirm="d"`, and session pixels equal to full raster.
## Verification (2026-12-27, D8 delivered)
D7 historical measurements (superseded by D8 counts): displaylist 33, render 2,
hmi-render 69, hmi-host 61 default + 15 ignored, compiler 267 tests in 31 files,
ci-all 23/23, accept-mvp pass, fixed-X11 smoke seven lines; commands and outputs
in `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log`.
D8 measured: `omnilet-displaylist` 33; `omnilet-render` 2; `omnilet-hmi-render`
69; `omnilet-hmi-host` 75 default + 15 ignored (61 D7 + 5 winit unit + 7
host_input adapter + 2 blur session tests); compiler 267 tests; workspace
clippy `-D warnings` clean; `check-goldens` pass with D1-D7 hashes unchanged;
`test-unit` pass; `ci-all` 0 red / 23 tasks; `accept-mvp` pass; `language-gate`
pass; memory budget <= 18000 tokens; fixed-X11 smoke exact eight lines. Full
commands and outputs are in
`docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`.
## Non-goals (D7/D8)
Real OS IME service/candidate windows, AT-SPI, system clipboard, global
shortcuts, text selection/drag selection, word movement, undo/redo, multiline
editing, `textarea`/`select`/`checkbox`/`radio`,
`v-model`, input types/validation/maxlength, DisplayList v4 or new ops,
multi-page navigation, non-X11/Wayland/Windows/macOS hosts, local WebView OSR,
CSS/font manifest changes, complex shaping/ligature/bidi caret accuracy,
performance thresholds or WebView comparisons, OS-level partial presentation,
and D6 full-surface-damage optimization remain out of scope. MVP entries and
T4/runner/backlog items are unchanged.
