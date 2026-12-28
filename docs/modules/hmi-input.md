# HMI Input — Track H D7/D8/D9/D10/D11 (input controls, logical editor, real host input, IME, editing closure, editing follow-up)
**Status**: D7 delivered 2026-12-25 (D55 Track H; adjudications 1-6 and re-review 1-6 A/A/A/A/A/A each); D8 delivered 2026-12-27 (real host input adapter + winit edge + fixed-X11 `HOST_INPUT_SMOKE`; adjudications 1-6 A/A/A/A/A/A, panel findings 1-8 A/A/A/A/A/A/A/A, re-review R1-R3 A/A/A); D9 delivered 2026-12-27 (real fixed-X11 winit XIM + system ibus/libpinyin IME, screenshot-diff candidate proof, caret-x IME cursor area; adjudications 1-6 A/A/A/A/A/A, panel findings F1-F6 A/A/A/A/A/A); D10 delivered 2026-12-27 (editing closure: keyboard + pointer click/live-drag selection, per-input coalesced bounded undo/redo, minimal editing shortcuts, v3 selection highlight, tenth fixed-X11 `EDIT_CLOSURE_SMOKE` line; adjudications 1-5 A/B/A/A/A, panel re-review pass); D11 delivered 2026-12-27 (editing follow-up: internal/system clipboard, word movement/deletion, configurable keybinding layer, eleventh fixed-X11 `EDIT_FOLLOWUP_SMOKE` line; adjudications 1-2 A/A, review pass) | **Evidence**: D7 `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log`; D8 `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`; D9 `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`; D10 `docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log`; D11 `docs/plans/_archive/track-h-d11-scope/evidence/d11.log`
D7 adds one controlled single-line input control to the Web and dynamic HMI
targets, a host-local logical focus/keyboard/IME editor on the fixed Linux X11
baseline, and shared semantic parity with a fixed-X11 `EDIT_SMOKE` proof. D8
wires real winit/X11 pointer, keyboard, modifier, IME, and window-focus events
through a platform-neutral adapter into that editor. D9 connects the fixed-X11
winit XIM path to the system ibus/libpinyin service, proves real preedit/commit
and candidate-window presence through a before/during screenshot diff, and
replaces D8's full input-box IME cursor area with a renderer-derived caret
marker. D10 closes the single-line editing loop with selection, pointer
click/live-drag selection, per-input coalesced undo/redo, minimal editing
shortcuts, selection highlighting via existing v3 ops, and a tenth fixed-X11
smoke line. D11 completes the input-editing follow-up with internal/system
clipboard copy/cut/paste, deterministic word movement/deletion, a configurable
programmatic keybinding layer, Chord-based winit routing, and an eleventh
fixed-X11 smoke line. Multiline controls, AT-SPI, preedit internal
composition-cursor geometry, exact candidate-window placement, direct IBus
D-Bus/custom candidate windows, non-X11 hosts, and DisplayList v4 remain out of
scope.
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
  to the next/previous input; pointer taps focus inputs (D8 set the cursor at
  end on newly focused inputs; D10 supersedes tap caret placement by mapping
  click x to the nearest UTF-8 offset while preserving focus/blur/tap-handler
  behavior), blur on outside taps, and removal of a focused input clears focus
  without calling a handler on the removed node. A focus switch emits blur-old
  then focus-new in order.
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
  or becomes non-input. D10 extends mismatch reconciliation to clear that
  input's selection/history and same-value reconciliation to clamp/collapse
  invalid selection state (see the D10 section).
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
- `DynamicSession` owns an `InputEditor` (`editor()`), with D7/D8
  `pointer_tap`, `handle_key`, `insert_text`, `ime_preedit`, `ime_commit`, and
  `ime_cancel`, plus D10 `select_all`, `undo`, `redo`, `handle_key_extend`, and
  `pointer_drag`, D11 `paste_text` (with `InputEditor::selected_text` and
  `InputEditor::paste_text`), all returning `InputOutcome { target, focused,
  value, outcome, damage_rects }`.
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
  Focused(bool)}` is the D8 baseline; D10 adds `PointerDrag { start_x, start_y,
  x, y }` and `Shortcut { shortcut: HostShortcut, repeat }` with
  `HostShortcut::{SelectAll, Undo, Redo}` and `DRAG_THRESHOLD_PX = 4.0`.
  `HostImeEvent::{Enabled, Preedit { text, cursor }, Commit(String), Disabled}`;
  `HostWindowAction::{SetImeAllowed(bool), SetImeCursorArea(ImeCursorArea)}`;
  `HostInputOutcome { input, actions }`. `HostModifiers` tracks
  shift/control/alt/super; adapter getters expose `ime_allowed()`,
  `composing()`, and `modifiers()`. D11 adds `HostInputEvent::Chord { chord,
  repeat }` plus `with_keybindings`, `with_clipboard_backend`, `keybindings()`
  and `clipboard_internal()`; legacy `Shortcut` events remain accepted and
  legacy control/alt/super `Key` events remain no-ops (see D11 section).
- Adapter rules: initial state is window-focused, default modifiers, IME not
  allowed, no cursor area, not composing. Ctrl/Alt/Super held ignores any
  `Key`; while composing only `EditKey::Escape` is allowed from `Key`; repeat
  is ignored for Enter/Escape/Tab/BackTab and allowed for text/editing keys;
  text must be non-empty/control-free and inserts only when no `EditKey` is
  present; `Focused(false)` blurs a focused input through
  `DynamicSession::blur_input()` and `Focused(true)` alone does not restore
  focus.
- IME policy (D8 historical baseline; D9 supersedes only the area shape): desired
  allow is `window_focused && focused_uid.is_some()`. Focus switches while
  allowed emit `SetImeAllowed(false)` then `SetImeAllowed(true)` and a new caret
  marker area (D8's full focused-input frame rect is historical/superseded by
  D9), re-emitted only on change/focus change/re-enable/`Ime::Enabled` when
  desired. `Ime::Enabled` emits no allow action and only the desired area when
  not sent; `Ime::Disabled` cancels preedit, clears the area marker, emits no
  actions, and does not alter desired allow (external disable with no later
  focus event remains a known limitation; D9 measured winit XIM service
  restart behavior and does not auto-re-enable).
- Error atomicity: physical host facts (`modifiers`, `window_focused`) always
  update; derived/session state and actions commit only on success. Any
  `DynamicError` returns no actions while fail-closed disables IME and clears
  the area marker; session D7 rollback remains intact and the next successful
  or focus event re-syncs from actual session focus/window state.
- `WinitInputState` tracks latest cursor/left-button/modifiers state (D8
  baseline; D10 adds drag tracking and shortcut mapping below): `CursorMoved`
  updates position; a left press/release pair below the drag threshold emits
  one `PointerTap` at the release cursor position; movement at/above 4 px while
  held emits live `PointerDrag` on cursor moves and on release; other buttons
  ignored; `KeyboardInput` handles only `Pressed`, uses logical key plus
  `KeyEvent.text` (physical scancodes not used for text), maps
  Enter/Tab/BackTab/Backspace/Delete/Left/Right/Home/End/Escape to `EditKey`,
  never inserts Enter's `"\r"`, and filters control characters;
  `ModifiersChanged` emits `HostModifiers`; `Ime::Preedit(text,
  Some((start, end)))` maps to `cursor: Some(start)`; `Focused(bool)` forwards
  window focus; unrelated events are ignored.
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
  `HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1` (D8's exact
  eighth line; D9 keeps it unchanged as the eighth of nine lines) only on
  success. Residual shared-desktop effects: `focus_window()`
  steals desktop focus; `XWarpPointer`/XTEST move the real pointer and emit
  pointer events; a guard failure after `XWarpPointer` may leave the pointer
  moved without a click/key; a small check-to-event race remains; the shared
  `DISPLAY=:0` smoke requires a dedicated or quiescent X11 desktop. Because D9
  runs this stage with real ibus/libpinyin active, `HostStage` intentionally
  leaves window IME disabled (adapter `SetImeAllowed` actions are still
  computed in tests); `ImeStage` owns applying window IME actions.
## Real X11 IME, candidate window, and caret-x geometry (D9)
D9 targets the fixed Linux X11 baseline only: winit 0.30.13's XIM path connects
to the system `ibus` service with the `libpinyin` engine. The Task 0/1 probe and
its tracked evidence (`evidence/task0-probe.log`) measured non-empty
`Ime::Preedit`, non-empty non-ASCII `Ime::Commit`, and a before/during
screenshot diff outside the empty probe input rect. The probe's baseline
candidate metric was `outside_pixels=20177`, bbox `[168,166,463,246]`. The
`--restart-service` probe measured `ibus restart --type=direct` (rc 0, 20 ms):
winit produced two empty `Preedit` events and no `Enabled`/`Disabled`/non-empty
preedit/commit during the 4 s observation window; post-restart `n,i,space`
gave `recovery_preedit=no`, `recovery_commit=no`. Winit XIM did not
automatically recover its context; the D8 focus-authority policy remains
unchanged and the default smoke never restarts ibus. Source-read boundary:
winit XIM destroy/fallback internals were inspected in source, not instrumented
beyond the measured event trace; preedit internal composition-cursor
rendering/geometry, exact candidate placement assertions, direct IBus D-Bus or
custom candidate windows, and non-X11 hosts remain follow-up non-goals.

`scripts/run_fixed_x11_ime.sh <example> [args...]` requires caller-provided
`DISPLAY` and `XAUTHORITY` (never hardcoded in source), exports
`XMODIFIERS=@im=ibus` and `IBUS_ENABLE_SYNC_MODE=1`, prechecks `ibus`,
`libpinyin`, `gnome-screenshot`, and `python3` with Pillow before mutation,
captures/switches/verifies/restores the active engine through `EXIT`/`INT`/`TERM`
traps, passes the Pillow-capable interpreter via `OMNILET_IME_PYTHON`, keeps
stdout for example output only, writes diagnostics to stderr, and propagates
the example exit code. Measured desktop quirk: `ibus engine libpinyin` returned
rc 1 while the active engine became `libpinyin`; the wrapper logs that rc and
verifies the active engine instead of treating rc alone as failure, then
restores the original engine (`xkb:us::eng` in evidence). Engine switching and
the controlled lifecycle restart are side effects on a shared desktop; use a
dedicated or quiescent X11 desktop and fail closed on restore failure.

`scripts/ime_screenshot_diff.py --before PATH --during PATH --input-rect X,Y,W,H`
loads both PNGs with Pillow, requires identical dimensions and a valid
non-negative in-bounds rect (zero width/height allowed), computes changed
pixels (any channel difference > 0), and prints one JSON object with `bbox`,
`outside_bbox`, `inside_pixels`, `outside_pixels`; errors exit nonzero with
stderr diagnostics. The smoke captures `before` before IME key injection and
`during` synchronously on the first non-empty `Ime::Preedit`, asserts unchanged
`window.inner_position()`, passes the focused input node root rect
(`inner_position + node.rect`), requires non-null `outside_bbox` and
`outside_pixels >= 16`, and records one stderr `IME_CANDIDATE` line containing
input rect, bbox, outside bbox, inside/outside pixel counts, and offset relative
to the input rect. Candidate placement is recorded, never asserted; temp PNGs
are `omnilet-d9-ime-<pid>-before/during.png`, removed after success and kept in
failure diagnostics.

Caret geometry is single-source in `omnilet-hmi-render::dynamic`:
`InputCaretRect { x, y, width, height }`, `InputCaretPixels { x, y, width,
height }`, `input_caret_rect(tree, frame, state, fonts)`, and
`input_caret_pixels(caret)`. The shared private caret metrics helper feeds both
the rendered 1 px `FillRect` caret and the query; geometry is `x = inner.x +
prefix_width + preedit_width`, `y = inner.y`, `width = 1.0`, `height =
inner.height`, and no focused input returns `Ok(None)`. Integer conversion
starts with `round()` and rejects negative/NaN/overflow/non-positive dimensions
with `DynamicLayoutError::InvalidInput`; the rasterized 1 px caret pixel-column
test is authoritative (it matched round()). `DynamicSession::input_caret()`
wraps the query using current editor/tree/frame/fonts; `HostInputAdapter`
verifies every cursor area against it in both `Ime::Enabled` and `resync`,
emits `SetImeCursorArea` only on change, and keeps D8 focus-authority and error
atomicity. D7 rendering, DisplayList ops, and goldens are unchanged.

`window_smoke` keeps the D8 eight-line prefix and transitions in the same event
loop from `HostStage` to a fresh 8 s `ImeStage` (fresh `EDIT_SCRIPT` session
360x240, full initial frame). The guarded XTEST IME sequence clicks the first
input center (moving one pixel off-target first so winit emits `CursorMoved`),
waits 250 ms, injects `n`, `i` (40 ms between events), waits 800 ms, injects
`space`, and reports completion only after the final key release. `ImeStage`
processes events through `WinitInputState`/`HostInputAdapter`, applies
`SetImeAllowed`, verifies each `SetImeCursorArea` equals `session.input_caret()`
before applying it, submits partial frames, captures the candidate diff on the
first non-empty preedit, and requires a non-empty non-ASCII commit inserted into
focused uid 2 with `inputCalls == 1`, final focused uid 2, matching final caret
area, and session pixels equal to full raster. Success prints exactly
`IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact` as line nine; any
timeout/helper/guard/diff/caret failure prints `WINDOW_SMOKE_ERROR ime ...` to
stderr (with temp paths) and exits nonzero without the ninth line. The D9
nine-line output is historical/superseded by D10's ten-line output, which keeps
the ninth line byte-identical. Shared
desktop pointer/focus/engine side effects from D8 and the wrapper remain.

## Editing closure: selection, pointer drag, undo/redo, shortcuts (D10)
D10 keeps DisplayList v3 and the frozen three `Renderer` ops unchanged; all
editing-closure behavior is single-line and host-local.
- **Selection render state and highlight**: `InputRenderState` gains `pub
  selection: Option<(usize, usize)>` of normalized UTF-8 byte offsets into the
  focused input value. Validation rejects selection without a focused input,
  non-boundary or out-of-range offsets, `start >= end`, and selection on a
  non-input focus with `DynamicLayoutError::InvalidInput`; existing constructors
  use `selection: None`. Focused input rendering inserts one existing
  `Op::FillRect` inside the input clip and before all text ops with pinned
  `Color { r: 0xB3, g: 0xD4, b: 0xFF, a: 255 }` and rect `{ x: inner.x +
  measure_width(value[..start]), y: inner.y, width:
  measure_width(value[start..end]), height: inner.height }`. No selection
  emits no highlight; the default `d7-input.png` golden is unchanged and
  partial damage pixels equal full rasterization.
- **Hit-test query**: `omnilet_hmi_render::dynamic` exports
  `input_offset_at_x(tree, frame, state, fonts, x) ->
  Result<Option<usize>, DynamicLayoutError>`. With no focused input it returns
  `Ok(None)`; otherwise it clamps x to the focused input inner rect and returns
  the nearest UTF-8 character boundary of the input value (ties choose the
  lower/left offset; preedit width does not move the click mapping). Missing
  focused frame node or invalid state returns `InvalidInput`; non-finite x is
  rejected. Caret geometry/query (`input_caret_rect`, `input_caret_pixels`,
  `DynamicSession::input_caret`) is unchanged and stays exact with selection and
  preedit active.
- **Pointer click and live drag**: `pointer_tap` keeps D8 focus/blur/tap-handler
  semantics, maps the click x through `input_offset_at_x` to place the caret,
  clears selection, and cancels preedit; tapping the already focused input
  updates caret without a focus callback. `DynamicSession::pointer_drag(start_x,
  start_y, x, y)` acts only when the start point lies inside a rendered input
  node: it focuses that input if needed, cancels preedit, maps start/current x
  to clamped offsets, and updates anchor/head selection live on every drag
  event (same-offset drag collapses to caret). Drags starting outside an input
  are no-ops; every frame update uses partial damage with full-raster equality.
  `WinitInputState` tracks left press/cursor/release and emits `PointerTap`
  below `DRAG_THRESHOLD_PX = 4.0`, or `PointerDrag` on `CursorMoved` once the
  threshold is reached and again on release after a drag; right/middle buttons
  are ignored. `HostInputAdapter` routes drags through `pointer_drag` and
  resyncs caret actions; every `SetImeCursorArea` action equals
  `session.input_caret()` and is change-only.
- **Selection-aware editing and IME**: insertion and IME commit replace an
  active selection; Backspace/Delete remove the selected range; non-shift
  Left/Right/Home/End collapse selection to its start/end or corresponding
  boundary; Shift+Left/Right/Home/End extend/shrink an anchored selection
  without splitting UTF-8. Ctrl+A selects `(0, value.len())` (empty value clears
  selection). Non-empty IME preedit and cancel preserve value/cursor/selection;
  commit replaces an active selection; preedit/commit/cancel events break edit
  coalescing. Failed invalid edits (NUL, 1024-byte cap, invalid offsets) leave
  value/cursor/selection/history unchanged; 1024-byte replacement capacity
  subtracts the selected range.
- **Per-input history**: undo/redo stacks are keyed by input uid and store
  `{ value, cursor, selection }` snapshots, preserving selection anchor/head
  orientation (cursor at selection start vs end). `MAX_HISTORY_ENTRIES = 64`
  and `MAX_HISTORY_BYTES = 64 * 1024` bound total entries and total snapshot
  value bytes across both stacks per input; eviction removes the oldest undo
  entries first, then oldest redo entries if needed, and a new edit clears
  redo. Consecutive non-empty plain `insert_text` calls coalesce into one undo
  group only while no selection and no IME preedit are active, on the same uid,
  and the active group is plain insertion. Coalescing breaks on cursor/selection
  movement, selection replacement, any deletion, any IME preedit/commit/cancel,
  focus/blur, undo/redo, pointer tap/drag, and external reconcile. Focus
  switches preserve per-input stacks but break the active group and clear
  selection/ime; blur preserves stacks and clears selection/ime; undo/redo
  restore value/cursor/selection and emit one input callback with the restored
  value only when the value changes; external value mismatch in `reconcile`
  clears that input's history and selection (same-value reconcile clamps and
  collapses invalid selection); no-op edits add no history. Session errors roll
  back state/frame/pixels/history/selection atomically.
- **Shortcut allowlist and no-op policy (D10 historical; D11 supersedes the
  winit edge and clipboard/word parts)**: D10's winit edge mapped exactly
  Ctrl+A (select all), Ctrl+Z (undo), Ctrl+Y and Ctrl+Shift+Z (redo) to
  `Shortcut` events and swallowed every other Ctrl combination, including
  Ctrl+C/X/V; Alt or Super with a character/key was swallowed. D11 replaces
  that edge with `Chord { chord, repeat }` emission and configurable
  keybindings (see D11 section), so Ctrl+C/X/V perform copy/cut/paste and word
  chords work. Legacy `Shortcut` events stay accepted; legacy `Key` events
  while control/alt/super is held remain no-ops; repeated shortcuts and
  shortcuts during preedit remain ignored (only non-repeat Escape cancels
  preedit); Shift+Left/Right/Home/End still extend selection; unbound chords
  and keys stay no-ops.
- **Fixed-X11 tenth line**: after D9 `ImeStage` succeeds, the same event loop
  transitions to a fresh 8 s `EditClosureStage` (`EDIT_SCRIPT` 360x240) that
  explicitly calls `window.set_ime_allowed(false)`, ignores `SetImeAllowed`
  actions during deterministic XTEST editing, and still verifies every
  `SetImeCursorArea` action against `session.input_caret()`. The guarded helper
  (`run_edit_closure_sequence`) validates XTEST and keymap
  `a,b,c,y,z,Left,Right,Control_L,Shift_L`, focus, target containment, and
  topmost window ownership; it seeds off-target pointer motion before clicking
  the first input center, waits 250 ms, types `a`,`b`,`c`, injects Ctrl+Z,
  Ctrl+Y, Ctrl+A, Left, Shift+Right twice, then drags from the first input's
  right inner edge to its left inner edge with intermediate motion steps,
  releasing all keys/buttons before `Completed`. The stage verifies value
  `abc`, drag selection `(0,3)` (cursor at start), observed Shift selection
  length 2, observed Ctrl+A selection length 3, undo empty/redo restored,
  focused uid 2, `inputCalls == 5`, exact final caret, partial updates observed,
  and session pixels equal to full raster. Success prints the exact tenth line
  `EDIT_CLOSURE_SMOKE select_all=3 shift=2 drag=3 undo=ok redo=ok caret=exact`;
  any stage/helper/guard/timeout/caret/state failure prints
  `WINDOW_SMOKE_ERROR edit_closure ...` to stderr, exits nonzero, and emits no
  tenth line. The first nine lines remain byte-identical.
- **Parity boundary and residual side effects**: selection highlight, history,
  shortcuts, and pointer drag are HMI-local D10 behavior; the shared Web/HMI
  parity fixture/golden is unchanged (no D10 parity regeneration). Fixed-X11
  residual shared-desktop side effects from D8/D9 remain (`focus_window()`
  steals focus, XTEST/XWarpPointer move the real pointer and synthesize keys,
  ibus engine switch/restore touches the desktop, and the smoke requires a
  dedicated or quiescent X11 display); the helper attempts key/button release
  cleanup on failure as well as explicit releases before `Completed`.

## Editing follow-up: keymaps, word editing, clipboard (D11)
D11 keeps DisplayList v3, the frozen `Renderer` ops, and the shared Web/HMI
parity fixture/golden unchanged; all D11 behavior is single-line and
HMI-local.
- **Configurable keybinding layer**: `crates/omnilet-hmi-host/src/keymap.rs`
  defines `BindingKey::{Char(char), Named(EditKey)}`, `KeyChord { key,
  modifiers }` (`KeyChord::new` accepts ASCII alphabetic chars normalized to
  lowercase and named keys; non-ASCII/non-letter chars fail with
  `KeybindingError::InvalidKey`), `EditAction::{SelectAll, Undo, Redo, Copy,
  Cut, Paste, WordLeft, WordRight, DeleteWordLeft, DeleteWordRight}`, and
  `KeybindingSet::{empty, default_editing, bind, unbind, action_for}`. Exact
  modifiers are matched (Ctrl+Alt+Z is not Ctrl+Z; unbound Alt/Super chords
  are no-ops); binding an existing chord fails with
  `KeybindingError::DuplicateChord`. `default_editing` binds Ctrl+A select
  all, Ctrl+Z undo, Ctrl+Y and Ctrl+Shift+Z redo, Ctrl+C copy, Ctrl+X cut,
  Ctrl+V paste, Ctrl+Left/Right word movement, Ctrl+Backspace/Delete word
  deletion. Configuration is programmatic only (`HostInputAdapter::
  with_keybindings`); no persisted keybinding file/manifest is added. Any
  bound action with `repeat=true` is ignored, any bound action while a
  non-empty preedit exists is ignored (only non-repeat Escape cancels
  preedit), and unbound chords never insert text, delete, or alter selection.
- **Winit chord edge and adapter**: `WinitInputState` emits `HostInputEvent::
  Chord { chord, repeat }` for pressed non-modifier keys while control/alt/
  super is held: ASCII alphabetic characters become lowercase `Char`, named
  Left/Right/Home/End/Backspace/Delete/Enter/Tab(BackTab with shift)/Escape
  become `Named(EditKey)`; unknown/non-ASCII chords are swallowed;
  shift-only text/key paths are unchanged; repeat is preserved. The adapter
  resolves bound chords through its `KeybindingSet` and routes all actions;
  legacy `HostInputEvent::Shortcut` remains accepted with repeat/alt/super/
  preedit gates, and legacy `Key` events with control/alt/super remain no-ops.
- **Word movement and deletion**: `EditKey` gains `WordLeft`, `WordRight`,
  `DeleteWordLeft`, `DeleteWordRight`; helpers live in
  `src/editor/word.rs`. Deterministic segmentation: a word is a run of ASCII
  alphanumeric/`_`; each non-ASCII Unicode scalar is its own word unit; ASCII
  whitespace/punctuation are separators; offsets stay on UTF-8 boundaries.
  `WordLeft` collapses selection to its start or scans backward over
  separators then word units; `WordRight` collapses selection to its end or
  moves to the current/next word end. Deletions remove the selection or the
  computed left/right word span, record one history snapshot, clear redo and
  selection, cancel preedit, emit one input callback, and leave
  value/cursor/selection/history unchanged on invalid/no-op calls. Movement
  and deletion break coalescing; no-op edits produce no callback.
- **Clipboard contract**: `src/clipboard.rs` defines `ClipboardBackend`
  (`Send`, `read_text`, `write_text`), `ClipboardError::{Unavailable, Io}` and
  `HostClipboard`. Internal clipboard is authoritative and updated on every
  successful Copy/Cut; an optional system backend is a best-effort mirror
  (mirror errors never fail/roll back actions). Paste prefers non-empty
  readable system text, otherwise falls back to internal clipboard; both
  absent/empty is a no-op. Copy requires a non-empty selection, preserves
  value/cursor/selection and emits no callback/history; Cut captures the
  selection, deletes it through one session transaction (one callback, one
  history step, frame/pixels/damage atomic), then updates internal and mirror
  clipboard only after deletion succeeds; Paste validates NUL and the
  1024-byte result cap fail-closed, replaces a selection or inserts at the
  cursor as one history step, breaks coalescing, clears selection, cancels
  preedit, emits one callback, and leaves state/frame/pixels/history/clipboard
  unchanged on validation or handler error. `DynamicSession::paste_text` uses
  the same grouped transactional path; `paste` uses edit origin `Paste`.
- **X11 system clipboard backend**: pinned `x11-dl = "=2.21.0"` is promoted
  from dev-dependency to dependency (no new crate/version) and
  `src/x11_clipboard.rs` implements `ClipboardBackend` over X11 `CLIPBOARD`/
  `UTF8_STRING`. A dedicated worker thread owns the selection, serves
  `SelectionRequest` (UTF8_STRING and TARGETS), reads via
  `XConvertSelection`/`SelectionNotify` with bounded timeout/size checks,
  replaces text and releases ownership on Drop; errors map to
  `ClipboardError`. The fixed-X11 stage wires it through
  `HostInputAdapter::with_clipboard_backend` with a custom
  Ctrl+Shift+C -> Copy binding.
- **Fixed-X11 eleventh line**: after D10 `EditClosureStage` prints its tenth
  line, the same event loop transitions without exiting to a fresh 8 s
  `InputFollowupStage` (`EDIT_SCRIPT` 360x240). The stage clears the system
  clipboard, disables window IME (`set_ime_allowed(false)`), ignores
  `SetImeAllowed`, verifies every `SetImeCursorArea` equals
  `session.input_caret()`, and submits partial updates with full-raster pixel
  equality. The guarded XTEST helper (`run_input_followup_sequence`) validates
  XTEST and keymap `a,b,c,d,v,x,space,Left,Right,Home,End,BackSpace,Delete,
  Control_L,Shift_L`, focus, target containment and topmost ownership, then:
  click first input center; type `a,b,space,c,d`; Ctrl+Left, Ctrl+Right,
  Ctrl+Backspace; Home; Ctrl+Delete; Ctrl+A + Backspace; type `a,b,space,c,d`;
  Ctrl+A; custom Ctrl+Shift+C copy; End; Ctrl+V paste; Ctrl+A; Ctrl+X cut;
  Ctrl+V paste; release every key and button before `Completed`. Observed
  states require word-left cursor 3, word-right cursor 5, delete-left value
  `ab `, delete-right value ` `, cleared value empty, copy followed by paste
  value `ab cdab cd`, cut to empty, final paste value `ab cdab cd`, focused
  uid 2, final cursor 10, selection none, `inputCalls == 16`, exact final
  caret, partial updates observed, final pixels equal to full raster, and
  internal plus independently probed system clipboard equal `ab cdab cd`.
  Success prints exactly `EDIT_FOLLOWUP_SMOKE word=ok copy=ok cut=ok
  paste=ok keymap=ok caret=exact` as the eleventh line; any stage/helper/
  guard/timeout/caret/state/clipboard failure prints `WINDOW_SMOKE_ERROR
  input_followup ...` to stderr, exits nonzero, and emits no eleventh line.
  The first ten lines remain byte-identical. Residual shared-desktop side
  effects: the stage clears then leaves the system clipboard at `ab cdab cd`,
  briefly owns the X11 CLIPBOARD selection (released on Drop), and still
  requires a dedicated or quiescent X11 desktop; the worker timeout/cleanup is
  proven through this fixed-X11 stage, not a separate failure harness.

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
Fixed-X11 `window_smoke` output order (D11 delivered: eleven lines; D10's
ten-line output is the byte-identical historical prefix preserved by D11,
while D9's nine-line, D8's eight-line, and D6/D7 six/seven-line outputs are
historical/superseded):
```text
INPUT_SMOKE active=2 ime_bytes=2
A11Y_SMOKE nodes=2
FONT_SMOKE font=default
DYNAMIC_SMOKE taps=1 patches=1
PARTIAL_SMOKE partial=1 empty=0 full=0
EDIT_SMOKE focus=3 first=abc input=4 confirm=1 ime=1
WINDOW_SMOKE frames=2 resized=true size=360x240
HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1
IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact
EDIT_CLOSURE_SMOKE select_all=3 shift=2 drag=3 undo=ok redo=ok caret=exact
EDIT_FOLLOWUP_SMOKE word=ok copy=ok cut=ok paste=ok keymap=ok caret=exact
```
`EDIT_SMOKE` drives tap first input, insert `ab`, preedit `ni`, IME commit,
Backspace, insert `c`, Tab, Enter; it asserts focused uid 3, first value `abc`,
four input calls, one confirm call, one IME commit, and CPU partial input
pixels equal to full raster while the GPU partial submission succeeds without a
full fallback. `HOST_INPUT_SMOKE` drives real XTEST pointer click on first input,
keys `a`, `b`, Backspace, `c`, Tab, `d`, Return through winit and the adapter;
it asserts focused uid 3, first `ac`, second `d`, `input=5`, `confirm=1`,
`lastConfirm="d"`, and session pixels equal to full raster. `IME_SMOKE` drives
the D9 `ImeStage`: XTEST click/focus on first input, real ibus/libpinyin
`n`,`i`,`space`, verified preedit/commit/caret actions and before/during
screenshot candidate proof, then the exact ninth line above.
`EDIT_CLOSURE_SMOKE` drives the D10 `EditClosureStage`: XTEST `a,b,c`, Ctrl+Z,
Ctrl+Y, Ctrl+A, Left, Shift+Right twice, and live pointer drag right-inner to
left-inner, with exact caret-action verification and full-vs-partial pixel
equality, then the exact tenth line above. `EDIT_FOLLOWUP_SMOKE` drives the
D11 `InputFollowupStage`: guarded XTEST word editing, custom Ctrl+Shift+C copy,
system/internal clipboard paste/cut/paste and full-raster/caret checks, then
the exact eleventh line above.
## Verification (2026-12-27, D11 delivered)
D7 historical measurements (superseded by D8 counts): displaylist 33, render 2,
hmi-render 69, hmi-host 61 default + 15 ignored, compiler 267 tests in 31 files,
ci-all 23/23, accept-mvp pass, fixed-X11 smoke seven lines; commands and outputs
in `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log`.
D8 historical measurements (superseded by D9 counts): `omnilet-displaylist` 33;
`omnilet-render` 2; `omnilet-hmi-render` 69; `omnilet-hmi-host` 75 default + 15
ignored; compiler 267 tests; clippy clean; `check-goldens` pass with D1-D7
hashes unchanged; `ci-all` 23/23; `accept-mvp` pass; fixed-X11 smoke exact eight
lines; evidence `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`.
D9 historical measurements (superseded by D10 counts): `omnilet-displaylist`
33; `omnilet-render` 2; `omnilet-hmi-render` 72; `omnilet-hmi-host` 78 default
+ 15 ignored; compiler 267 tests; workspace tests pass; workspace clippy
`-D warnings` clean; `check-goldens` pass with D1-D8 hashes unchanged;
`test-unit` pass; `ci-all` 0 red / 23 tasks; `accept-mvp` pass;
`language-gate` pass; memory budget <= 18000 tokens; fixed-X11 smoke exact nine
lines with one `IME_CANDIDATE` line; evidence
`docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`.
D10 historical measurements (superseded by D11 counts): `omnilet-displaylist`
33; `omnilet-render` 2; `omnilet-hmi-render` 77 (D9 72 + 5
input_selection); `omnilet-hmi-host` 91 default + 15 ignored
(D9 78 + 4 input_editor_d10 + 4 input_session_d10 + 3 host_input_d10 + 2 winit
lib); compiler 267 tests; workspace tests pass; workspace clippy `-D warnings`
clean; `check-goldens` pass with D1-D9 goldens unchanged and `d7-input.png`
unchanged; `test-unit` pass; `ci-all` 0 red / 23 tasks; `accept-mvp` pass;
`language-gate` pass; memory budget <= 18000 tokens; fixed-X11 smoke exact ten
lines with one `IME_CANDIDATE` line and zero edit errors (three repeated runs
exact); evidence
`docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log`.
D11 measured: `omnilet-displaylist` 33; `omnilet-render` 2; `omnilet-hmi-render`
77; `omnilet-hmi-host` 110 default + 15 ignored (D10 91 + 4 keymap_d11 + 5
input_word_d11 + 5 input_session_d11 + 5 host_input_d11); compiler 267 tests;
workspace 334 passed + 15 ignored; workspace clippy `-D warnings` clean;
`check-goldens` pass with D1-D10 goldens unchanged; `test-unit` pass; `ci-all`
0 red / 23 tasks; `accept-mvp` pass; `language-gate` pass; memory budget <=
18000 tokens; fixed-X11 smoke exact eleven lines with one `IME_CANDIDATE`
line and zero input_followup/edit_closure errors (three repeated runs exact);
evidence `docs/plans/_archive/track-h-d11-scope/evidence/d11.log`.
## Non-goals (D7/D8/D9/D10/D11)
Preedit internal composition-cursor rendering/geometry, exact candidate-window
placement assertion, direct IBus D-Bus client or custom candidate window, AT-SPI,
persisted keybinding configuration file/manifest, Shift+Ctrl word selection,
Primary-selection middle-click paste, rich clipboard formats/images/HTML,
global shortcuts beyond the D11 keybinding layer, multiline editing,
`textarea`/`select`/`checkbox`/`radio`, `v-model`, input types/validation/
maxlength, DisplayList v4 or new ops, multi-page navigation, non-X11/Wayland/
Windows/macOS hosts, local WebView OSR, CSS/font manifest changes, complex
shaping/ligature/bidi caret accuracy, performance thresholds or WebView
comparisons, OS-level partial presentation, and D6 full-surface-damage
optimization remain out of scope. MVP entries and T4/runner/backlog items are
unchanged.

## HMI gallery demo input routing (2026-12-28)
- The gallery native view reuses `DynamicSession` + `HostInputAdapter` +
  `WinitInputState` (D8-D11 paths preserved: focus/blur, IME preedit/commit,
  confirm, selection/undo/redo/word move/clipboard/keymap); body events are
  routed only to the active view with top-bar (56 px) coordinate translation.
- Mode switches release active focus, cancel preedit and clear tracked
  modifiers/held keys (`HostInputEvent::Focused(false)` plus default modifiers;
  CEF `set_focus(false)`/`was_hidden(true)`/IME cancel on the web side), and
  independent per-mode state survives round trips without cross-mode sync.
- CEF OSR input forwarding lives in `omnilet-cef/src/osr.rs` (`OsrFrame`
  BGRA->RGBA, mouse move/click, key press, IME preedit/commit/cancel,
  focus/hidden, pump) with pure mapping tests; `xtest_smoke.rs` drives real
  fixed-X11 clicks on top-bar mode buttons and both-mode left menu with
  focus/topmost/coordinate guards and button/key release cleanup.
- Evidence: `docs/plans/_archive/hmi-gallery-demo/evidence/gallery.log`
  (`--check`, 3x `--smoke` exact line, per-enabled-backend smoke, metal
  rejection, D11 11-line regression unchanged).
