# HMI Dynamic — Track H D5 (dynamic template, runtime facade, events, updates)

**Status**: D5 delivered 2026-12-25 (D55; adjudications 1-6 and re-review 1-6 A/A/A/A/A/A, execution gate opened 2026-12-25); D6 wires session pixels into partial raster and adds `PARTIAL_SMOKE` in [hmi-partial.md](hmi-partial.md); D7 adds the input control/editor/session/parity contract and `EDIT_SMOKE` in [hmi-input.md](hmi-input.md); D8 adds real host input adapter/winit wiring and the `HOST_INPUT_SMOKE` eighth line in [hmi-input.md](hmi-input.md); D9 adds real fixed-X11 ibus/libpinyin IME candidate/caret proof and the `IME_SMOKE` ninth line in [hmi-input.md](hmi-input.md); D10 adds selection/undo/redo editing closure and the tenth `EDIT_CLOSURE_SMOKE` line in [hmi-input.md](hmi-input.md) | **Evidence**: D5 `docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log`; D8 `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`; D9 `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`; D10 `docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log`

D5 turns the static HMI renderer into a reactive single-page surface on the fixed
Linux X11 baseline: a controlled dynamic template subset compiles to an HMI page
script, page TS runs in the existing rquickjs lite engine behind a minimal HMI
runtime facade, state changes travel as validated RFC 6901 patches through the
ordered channel, taps dispatch named methods with `view_seq` ordering, and every
update rebuilds DisplayList v3 while reporting deterministic damage rects. Any
runtime or candidate-validation failure fails closed and preserves the last good
frame and channel sequence.

## Compiler: dynamic template subset and artifacts

`compiler/src/codegen/hmi.ts` keeps static-only pages byte-for-byte on
`pages/<page>/index.hmi.bin`; any page using a dynamic construct emits
`pages/<page>/index.hmi.js` instead (never both). A shared structural gate in
`compiler/src/codegen/hmi-dynamic.ts` accepts exactly:

- text interpolation `{{ <expr> }}` using the existing expression whitelist;
- `v-if` on elements (no `v-else`/`v-else-if`);
- `v-for` in `item in expr` or `(item, index) in expr` form with a **mandatory
  explicit `:key`** using the existing `:key` vocabulary (`item`, `item.prop`,
  index, or property-name shorthand);
- `@tap` and `bindtap` whose value is a bare page method identifier (D7 adds
  the childless single-line `<input>` subset, event aliases, and input
  metadata rules in [hmi-input.md](hmi-input.md)).

Rejected with diagnostic 215 and zero artifacts: same-element `v-if` + `v-for`,
keyless or malformed `:key`, `:key` without `v-for`, malformed `v-for`,
`:class`, `:style`, `v-show`, `v-model`, `v-else`, `v-else-if`, components,
slots and `<template>`, event modifiers, inline handler expressions, and every
event other than tap. Expression grammar/operator escapes still use the
existing expression diagnostic (209). Static HMI pages and D1-D4 goldens remain
byte-identical.

`hmi-dynamic.ts` emits deterministic JS appended after the stripped page module:
the page head binds `require('omnilet-hmi-runtime.js')` and `createPage(config)`,
and `globalThis.__omniletRender(stateJson)` evaluates interpolations,
conditions, loops, and keys against the parsed host state and returns the
normalized tree JSON string. Stable `uid` is the pre-order template element id
in decimal followed, for each enclosing loop, by `/` + the percent-encoded key
segment (`%` -> `%25`, `/` -> `%2F`, `:` -> `%3A`). Runtime keys that resolve to
`undefined`/`null`, stringify to empty, or duplicate among siblings throw and
fail closed.

Normalized node schema: `{ uid, role: "box"|"text"|"button"|"input",
style: { width, height, flexDirection: "row"|"column", padding, gap, fill?,
stroke?, strokeWidth?, textColor?, fontSize? }, text?, tap?, input?,
children }`, with the existing fixed-box integer-px non-overflow CSS subset and
canonical lowercase `#rrggbb` colors. D7 `input` metadata is childless and
validated per [hmi-input.md](hmi-input.md).

## HMI JS runtime facade and API-removal table

`crates/omnilet-hmi-host/src/runtime_facade.js` is embedded via `include_str!`
and runs with no DOM/BOM globals. It defines `globalThis.require` for only
`'omnilet-hmi-runtime.js'`, exposes `reactive`, `ref`, `computed`, `watch`,
`createPage`, and the host contract `globalThis.__omniletInvoke(name, eventJson?)`,
`__omniletStateJson()`, `__omniletTakeDirtyJson()`,
`__omniletRestoreState(stateJson)` (plus internal load/has-method helpers).
One argument keeps zero-argument handler calls; two arguments require
`eventJson` to parse to a plain object and pass it as the single handler
argument (`DynamicRuntime::invoke_with_event` sends the normalized D7 payload);
invalid/non-object JSON or extra arguments throw explicit errors.

Minimal D5 semantics:

- `reactive` deep-proxies plain objects/arrays, records RFC 6901 dirty paths in
  last-write order, unwraps refs/computed values exposed in state, and
  normalizes array mutators (`push/pop/shift/unshift/splice/sort/reverse/fill/copyWithin`)
  to the array-root path.
- `ref` exposes `.value`; mutations on a ref registered inside state record its
  state path(s).
- `computed` is lazy, cached, read-only (setter throws), and invalidates on
  tracked target/key dependency change; exposed computed values record their
  state path and recompute for `__omniletStateJson`.
- `watch(() => source, (newValue, oldValue) => ...)` fires once per event tick
  after the handler returns; returns an unwatch function.
- `createPage` captures `state`, `methods`, optional `onLoad`/`onUnload`, and
  `__omniletRestoreState` restores the state object in place from the last good
  JSON snapshot, clears dirty paths, and invalidates computed caches without
  firing watchers.

API-removal table (out-of-scope use fails explicitly, never silently ignored):

| Unsupported API/option | D5 behavior |
|---|---|
| `watchEffect`, shallow/readonly reactive/ref/computed variants, extra facade words | absent from the facade object (`undefined`; calling throws) |
| extra arguments to `reactive`/`ref`/`computed`/`createPage` | throws explicit argument-count error |
| `computed(getter, options)` or non-function getter | throws explicit error |
| `watch` options (`deep`/`immediate`/scheduler), wrong arity, non-function source/callback | throws explicit error |
| `reactive` called on a primitive or non-object/array | throws explicit error |
| importing/requiring any module other than `omnilet-hmi-runtime.js` | `require` throws explicit error |
| DOM/BOM globals (`window`, `document`, storage/bridge expansion) | absent in the lite engine |
| `computed.value = ...` | throws read-only error |

## Patch bridge, channel ordering, and transactional session

`crates/omnilet-hmi-host/src/runtime.rs` defines `DynamicRuntime::new/load/state_json/
render_tree_json/take_patch/restore_state_json/invoke` plus `apply_patch_checked`
and typed `DynamicError`. It never owns an `omnilet-channel::Channel`.
`take_patch` reads dirty paths + new state and returns a validated
`omnilet-patch` schemaVersion 1 `Patch`:

- a dirty path whose deepest prefix is an array normalizes to one `Op::Set` at
  that nearest array root with the full new array; object fields stay per-path;
- missing paths become `Op::Delete`; repeated writes coalesce last-wins in
  last-write order;
- invalid paths/patch versions fail closed with typed errors.

`crates/omnilet-hmi-host/src/session.rs` defines `DynamicSession` as the sole
`Channel` owner. Hit mapping resolves `HitRegion.id` (frame-local pre-order id
`1..n`) to `nodes[id - 1].uid` at tap enqueue time; `UpEvent.target` is the
stable string uid. Draining holds events with `view_seq > last_applied_seq`
until their state is applied, then dispatches in `view_seq` order. A dispatch:

1. verifies the target node still has a tap binding and calls
   `DynamicRuntime::invoke` with the committed applied seq;
2. takes the validated patch and stages candidate host state via
   `apply_patch_checked`, renders/normalizes the candidate tree with
   `__omniletRender`, lays it out with `layout_dynamic`, rasterizes it with
   `rasterize_with_fonts`, and computes candidate damage rects;
3. only after all validation succeeds pushes the patch to `Channel`, flushes one
   `DownFrame` (next contiguous seq), commits state/tree/frame/hits/damage, and
   advances `last_applied_seq`;
4. on any failure discards the candidate, calls `__omniletRestoreState` with the
   committed state JSON, leaves committed frame/state/damage unchanged, burns no
   seq, and returns a typed `DynamicError`.

## Dynamic layout, DisplayList v3, and damage rects

`crates/omnilet-hmi-render/src/dynamic.rs` exports `DynamicNode`, `DynamicStyle`,
`RenderedNode`, `DynamicFrame`, `DynamicLayoutError`, `ViewportSize`,
`FlexDirection`, `layout_dynamic`, `parse_dynamic_tree`, `damage_rects`, and
`merge_damage_rects`; D7 adds `DynamicInput`, `InputRenderState`,
`layout_dynamic_with_input`, and `input_damage_rects` in
[hmi-input.md](hmi-input.md).

`layout_dynamic` mirrors the compiler fixed-box integer-px row/column
padding/gap layout, validates positive sizes, canonical lowercase colors,
stroke width `1..=min(width,height)`, font size `1..=128`, text 1..=1024 UTF-8
bytes without NUL, unique uids, and overflow fail-closed. It emits deterministic
DisplayList v3: white `Clear` first, pre-order `PushNode` ids `1..n` (one node
per `DynamicNode`, so `DynamicFrame.nodes[i].uid` is the identity for hit id
`i+1`), `FillRect`/`StrokeRect`, `DrawTextV3` with font `"default"`, and
`PopNode`; `HitRegion { id: i+1, rect }` matches each rendered node. The
required golden `crates/omnilet-hmi-render/tests/golden/d5-dynamic-frame.png`
sha256 is `4a215eeb8ce71b2edac6cc2b276fa493ed74c46fc68cc7942fa135bf41abbe8f`.

`damage_rects` takes old/new `RenderedNode` snapshots, unions old+new rects per
changed/added/removed uid, clamps to the surface dropping empty rects, merges
overlapping/touching rects deterministically, and sorts by `(x, y, width,
height)`. The session additionally includes rects of nodes whose text/style/tap
content changed at the same geometry. Normal updates report damage via
`report_damage_to` (`report_damage_rects` + `full_redraw = false`); D5 kept
full-frame CPU rasterization and present unchanged, and D6 replaces the session
CPU raster with the partial `PixelFrame` path in
[hmi-partial.md](hmi-partial.md).

## Web/HMI dynamic semantic parity

Fixture `compiler/tests/fixtures/dynamic-hmi-card` compiles for both targets.
`compiler/src/hmi-dynamic-parity.test.ts` runs the real compiled web
`index.js` + `omnilet-runtime.js` in jsdom 30.1.3 through the tap/add/remove
sequence and snapshots the DOM semantics; `crates/omnilet-hmi-host/tests/dynamic_parity.rs`
compiles the HMI script through the compiler CLI, runs `DynamicSession` through
the same sequence, and converts the committed tree via
`dynamic_tree_to_sem_json`. Both assert against the shared golden
`compiler/tests/golden-output/d5-dynamic-parity.json` (5 states; sha256
`67d3fa0886a221b1180e86262f39c1780475dd21afc293894f765e948ad6e009`);
record mode is `OMNILET_RECORD_D5_PARITY=1`. `scripts/check_goldens.py` and
`compiler/src/golden-whitelist.test.ts` stay web-only and unchanged.

## Fixed Linux X11 smoke and verification (2026-12-25; D7/D8/D9 smoke outputs historical/superseded by D10)

`crates/omnilet-hmi-host/examples/window_smoke.rs` embeds a minimal dynamic
page script and taps its button through `DynamicSession`, printing exact order:

```text
INPUT_SMOKE active=2 ime_bytes=2
A11Y_SMOKE nodes=2
FONT_SMOKE font=default
DYNAMIC_SMOKE taps=1 patches=1
PARTIAL_SMOKE partial=1 empty=0 full=0
EDIT_SMOKE focus=3 first=abc input=4 confirm=1 ime=1
WINDOW_SMOKE frames=2 resized=true size=360x240
```

D8 appended `HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1` as
the exact eighth line after the unchanged seven above (historical/superseded
by D9's nine-line and D10's ten-line output). D9 appended
`IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact` as the ninth line after
the unchanged D8 eight-line prefix, with one `IME_CANDIDATE` stderr metric line
(D9 nine-line output historical/superseded by D10). D10 appends
`EDIT_CLOSURE_SMOKE select_all=3 shift=2 drag=3 undo=ok redo=ok caret=exact` as
the exact tenth line after the unchanged D9 nine-line prefix, proving
selection/undo/redo editing closure on fixed X11 with zero edit errors.
Measured D7 results (historical, superseded by D8/D9): `omnilet-displaylist` 33,
`omnilet-render` 2, `omnilet-hmi-render` 69, `omnilet-hmi-host` 61 default
(+15 ignored adapter tests; preflight 1 and GPU 14 explicit pass), compiler 267
tests in 31 files, `check-goldens` pass, `test-unit` pass, workspace clippy
clean, `ci-all` 23/23, `accept-mvp` pass, X11 smoke exit 0 with the seven
lines. Measured D8 results (historical, superseded by D9): displaylist 33,
render 2, hmi-render 69, hmi-host 75 default + 15 ignored, compiler 267 tests,
`check-goldens` pass, `test-unit` pass, workspace clippy clean, `ci-all` 23/23,
`accept-mvp` pass, X11 smoke exit 0 with the eight lines. Measured D9 results (historical, superseded by D10): displaylist 33, render 2,
hmi-render 72, hmi-host 78 default + 15 ignored, compiler 267 tests, workspace
tests pass, `check-goldens` pass with D1-D8 hashes unchanged, `test-unit` pass,
workspace clippy clean, `ci-all` 23/23, `accept-mvp` pass, X11 smoke exit 0
with the nine lines and candidate metrics. Measured D10 results supersede those
counts: displaylist 33, render 2, hmi-render 77, hmi-host 91 default + 15
ignored, compiler 267 tests, workspace tests pass, `check-goldens` pass with
D1-D9 hashes unchanged, `test-unit` pass, workspace clippy clean, `ci-all`
23/23, `accept-mvp` pass, X11 smoke exit 0 with the exact ten lines, one
`IME_CANDIDATE` line, and zero edit errors.
D5 evidence is in `docs/plans/_archive/track-h-d5-dynamic-hmi/evidence/d5.log`;
D6 evidence is in `docs/plans/_archive/track-h-d6-partial-redraw/evidence/d6.log`;
D7 evidence is in `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log`;
D8 evidence is in `docs/plans/_archive/track-h-d8-host-input/evidence/d8.log`;
D9 evidence is in `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`;
D10 evidence is in `docs/plans/_archive/track-h-d10-input-edit-closure/evidence/d10.log`.

## Non-goals (D5)

Dynamic `:class`/`:style`, `v-else`/`v-else-if`, `v-show`, `v-model`,
components/slots/`<template>`, same-element `v-if`+`v-for`, keyless `v-for`,
multiple pages/navigation/page stack, full app lifecycle, event
bubbling/capture/modifiers/inline handlers, drag/press/hover events, preedit
internal composition-cursor geometry, exact candidate placement, direct
IBus D-Bus/custom candidate windows, AT-SPI (D7 delivers the logical
input/focus/IME editor, D8 the host input adapter/winit edge, D9 the fixed
X11 ibus/libpinyin IME candidate/caret proof, and D10 the selection/undo/redo
editing closure in [hmi-input.md](hmi-input.md)),
D5-only partial pixel rasterization or
performance thresholds (D6 delivers partial pixels/baseline but no thresholds),
DisplayList v4 or native GPU primitives, non-X11 host surfaces
(Wayland/Windows/macOS), local WebView OSR, CSS/manifest fonts and subsetting,
and facade APIs/options outside the D5 API-removal table remain out of scope.
