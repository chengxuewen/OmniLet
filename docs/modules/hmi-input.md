# HMI Input — Track H D7 (input controls, focus/keyboard/IME logical model, Web/HMI parity)
**Status**: delivered 2026-12-25 (D55 Track H; adjudications 1-6 and re-review 1-6 A/A/A/A/A/A each; execution gate opened 2026-12-25) | **Evidence**: `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log`
D7 adds one controlled single-line input control to the Web and dynamic HMI
targets, a host-local logical focus/keyboard/IME editor on the fixed Linux X11
baseline, and shared semantic parity with a fixed-X11 `EDIT_SMOKE` proof. It
does not add real OS IME or keyboard event-loop wiring, AT-SPI, clipboard,
selection, undo/redo, multiline controls, or DisplayList v4.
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
Fixed-X11 `window_smoke` output order (seven lines; supersedes D6's six):
```text
INPUT_SMOKE active=2 ime_bytes=2
A11Y_SMOKE nodes=2
FONT_SMOKE font=default
DYNAMIC_SMOKE taps=1 patches=1
PARTIAL_SMOKE partial=1 empty=0 full=0
EDIT_SMOKE focus=3 first=abc input=4 confirm=1 ime=1
WINDOW_SMOKE frames=2 resized=true size=360x240
```
`EDIT_SMOKE` drives tap first input, insert `ab`, preedit `ni`, IME commit,
Backspace, insert `c`, Tab, Enter; it asserts focused uid 3, first value `abc`,
four input calls, one confirm call, one IME commit, and CPU partial input
pixels equal to full raster while the GPU partial submission succeeds without a
full fallback.
## Verification (2026-12-25, D7 delivered)
`omnilet-displaylist` 33 tests; `omnilet-render` 2; `omnilet-hmi-render` 69
(63 D6 + 6 `dynamic_input`); `omnilet-hmi-host` 61 default + 15 ignored
(50 D6 + 11 D7); compiler 267 tests in 31 files; explicit adapter preflight 1
and GPU 14 pass on llvmpipe Vulkan; workspace clippy `-D warnings` clean;
`check-goldens` pass with D1-D6 hashes unchanged; `test-unit` pass; `ci-all`
0 red / 23 tasks; `accept-mvp` pass; fixed-X11 smoke exact seven lines; memory
budget <= 18000 tokens. Full commands and outputs are in
`docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log`.
## Non-goals (D7)
Real OS IME candidate windows, winit keyboard/IME event-loop wiring, AT-SPI,
system clipboard, global shortcuts, text selection/drag selection, word
movement, undo/redo, multiline editing, `textarea`/`select`/`checkbox`/`radio`,
`v-model`, input types/validation/maxlength, DisplayList v4 or new ops,
multi-page navigation, non-X11/Wayland/Windows/macOS hosts, local WebView OSR,
CSS/font manifest changes, complex shaping/ligature/bidi caret accuracy,
performance thresholds or WebView comparisons, OS-level partial presentation,
and D6 full-surface-damage optimization remain out of scope. MVP entries and
T4/runner/backlog items are unchanged.
