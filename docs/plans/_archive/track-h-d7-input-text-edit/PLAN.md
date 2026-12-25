# Track H D7 — Input Controls, Focus/Keyboard/IME Logical Model, and Web/HMI Parity Implementation Plan

> Status: ✅ delivered 2026-12-25 | opened 2026-12-25 | adjudications 1-6 ruled 2026-12-25 (A/A/A/A/A/A) | re-review findings F1-F6 and re-review adjudications 1-6 ruled 2026-12-25 (A/A/A/A/A/A) | execution gate: OPENED 2026-12-25 by explicit user instruction (D7 start command) | Archival: delivered and archived 2026-12-25 (`docs/plans/_archive/track-h-d7-input-text-edit/PLAN.md`; evidence `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log`)
> Goal: add a single-line controlled HMI input control with logical focus, keyboard editing, and IME composition on the fixed Linux X11 baseline, render it with the existing DisplayList v3 ops, and prove Web/HMI input semantic parity without adding real OS IME or AT-SPI integration.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs); D1-D6 delivered HMI contracts; Adjudications 1-6 (2026-12-25, user-adjudicated one by one; A/A/A/A/A/A; see Adjudication record); Re-review findings F1-F6 and adjudications 1-6 (2026-12-25, user-adjudicated one by one; A/A/A/A/A/A; see Re-review record).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D; delivered dependencies `docs/plans/_archive/track-h-displaylist-v1/PLAN.md`, `docs/plans/_archive/track-h-d2-compiler-hmi-target/PLAN.md`, `docs/plans/_archive/track-h-d3-hmi-host-surface/PLAN.md`, `docs/plans/_archive/track-h-d4-font-shaping/PLAN.md`, `docs/plans/_archive/track-h-d5-dynamic-hmi/PLAN.md`, and `docs/plans/_archive/track-h-d6-partial-redraw/PLAN.md`.
> Adjudicated decisions (2026-12-25, A/A/A/A/A/A): (1) D7 implements logical focus/keyboard/IME and editable input only on the fixed Linux X11 baseline; real OS IME, winit keyboard event wiring, AT-SPI, and OS shortcuts are deferred to later host integration rounds; (2) the control subset is a single-line `<input>` with one-way `value`/`placeholder` binding on Web and dynamic HMI pages, no `v-model`, `textarea`, `select`, `checkbox`, or `radio`; (3) input events are `@input`/`bindinput`, `@confirm`/`bindconfirm`, `@focus`/`bindfocus`, and `@blur`/`bindblur` with bare method names and a normalized first argument `{ type, value }`; (4) the logical editor supports focus order, UTF-8 char-boundary cursor movement, insert/backspace/delete, Left/Right/Home/End, Tab/BackTab focus traversal, Enter confirm, Esc cancellation of IME composition, and host-local IME preedit/commit/cancel without selection, clipboard, undo/redo, or multiline editing; (5) DisplayList v3 stays unchanged and inputs, caret, and preedit are rendered by composing existing FillRect/StrokeRect/DrawTextV3 ops from dynamic-tree input metadata and local render state; (6) acceptance uses a shared Web/HMI input fixture with jsdom semantic snapshots (tree/input values/focus) plus a fixed-X11 smoke line for the HMI logical edit path, keeping all D1-D6 goldens and existing smoke lines unchanged.
> Re-review decisions (2026-12-25, A/A/A/A/A/A): (F1) Web DOM adapter HTML-attribute-encodes all interpolated attrs and only maps fixed event attrs to handlers; (F2) Web focus restore uses a compiler-emitted stable input key plus restoration suppression, clearing focus when the key disappears; (F3) both Web and HMI accept `@*` and `bind*` aliases explicitly, including existing `bindtap` compatibility; (F4) dynamic placeholder expressions evaluating empty omit the field at emission, renderer skips empty text segments, and complex shaping/ligature/bidi caret accuracy is an explicit non-goal; (F5) Task 3 owns the evidence log and `OMNILET_RECORD_D7_GOLDEN=1` explicit golden recording, default tests read-only, Task 8 appends; (F6) `replace_fonts` re-layouts input frames with the new font registry and current editor state, leaving old state intact on failure.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); compiler diagnostic copy stays Chinese product data; no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate; evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12); format only touched files with `rustfmt --edition 2024 <file>`.
- No new dependencies are planned. If a manifest change happens, it ships with `Cargo.lock` and exact workspace-lock versions; `deny.toml` is never edited or waived; `pixi run gate-cargo-deny` must pass.
- Host boundary (Adjudication 1 A): logical focus/keyboard/IME only on the fixed Linux X11 baseline (Ubuntu 20.04 x86_64, `DISPLAY=:0`, `XAUTHORITY=/run/user/1000/gdm/Xauthority` passed explicitly in commands and never hardcoded in source). No winit keyboard/IME event loop wiring, no OS IME candidate window, no AT-SPI/screen-reader bridge, no system clipboard, and no global shortcuts. Adapter-dependent wgpu tests remain ignored by default and run explicitly; no adapter/display means record blocked, never fake a pass.
- Control subset (Adjudication 2 A): tags `view`/`text`/`button` stay unchanged; `<input>` is a childless single-line text control accepted by Web and dynamic HMI pages. Allowed `<input>` attributes are static `class`, `ol:requires`, optional `value`, optional `placeholder`, and event bindings `<input>` requires a bare `@input` or `bindinput` method. `value`/`placeholder` accept literal or `{{ expr }}` interpolation segments evaluated with the existing expression whitelist and string coercion, without trimming; missing `value` defaults to `""`, empty static `placeholder` is omitted, and a dynamic `placeholder` expression that evaluates to empty is omitted from the emitted tree (no `placeholder` key). `value` is 0..=1024 UTF-8 bytes without NUL; `placeholder` is 1..=1024 UTF-8 bytes without NUL when present. `@*` and `bind*` input events are accepted on both Web and HMI targets (`bindtap` keeps D5 compatibility). Dynamic HMI pages with `<input>` emit only `pages/<page>/index.hmi.js`, never `index.hmi.bin`; static-only HMI pages and existing goldens stay byte-identical.
- Rejected input forms (diagnostic 215 fail-closed, zero artifacts): `v-model`, `textarea`/`select`/`checkbox`/`radio` or any other tag, `<input>` missing `@input`/`bindinput`, children/text inside `<input>`, `@tap` on `<input>`, duplicate event binding, event modifiers, inline handler expressions, non-bare method names, unsupported attributes (`type`, `disabled`, `readonly`, `maxlength`, `name`, `id`, `style`, `:value`, `@change`, `@keydown`, and any other dynamic/event attribute), and malformed `value`/`placeholder` expressions. Existing `v-if`/`v-for`/`:key` rules still apply to `<input>` elements.
- Event contract (Adjudication 3 A, Re-review F3 A): `@input`/`bindinput`, `@confirm`/`bindconfirm`, `@focus`/`bindfocus`, and `@blur`/`bindblur` each name a bare page method and call it with one plain object `{ type, value }` (`type` is `"input"`, `"confirm"`, `"focus"`, or `"blur"`; `value` is the current single-line text). Both Web and HMI accept `@*` and `bind*` aliases explicitly, including existing `bindtap` compatibility; Web delegates fixed event attrs (`click`, `input`, `confirm`, `focus`, `blur`, `bindtap`, `bindinput`, `bindconfirm`, `bindfocus`, `bindblur`) and never guesses an event from an arbitrary attribute value. Web and HMI pass the same event shape; no raw DOM Event, no `target.value`/`detail.value` compatibility fields, no bubbling/modifiers/inline handlers. Existing `@tap` handlers remain zero-argument and unchanged. `@input` fires after every committed single-line value mutation (typing, IME commit, backspace/delete); `@confirm` on Enter; `@focus`/`@blur` on focus transitions; a multi-event host action (for example Tab blur-old then focus-new) invokes handlers in that order and commits one patch/frame/seq atomically.
- Web DOM adapter safety and focus identity (Re-review F1/F2 A): every interpolated HTML attribute value is HTML-attribute-encoded (`&` -> `&amp;`, `<` -> `&lt;`, `>` -> `&gt;`, `"` -> `&quot;`, `'` -> `&#x27;`) before concatenation; only the fixed event attrs above become delegated handlers (replacing, not duplicating, their source attrs). Compiler emits a deterministic `data-omnilet-input-key` on each Web input (pre-order static id, combined with `data-key` inside `v-for`); whole-region repaint records the focused input key and selection, restores focus/selection only when that key still exists, and suppresses delegated input/focus/blur/confirm dispatch while restoring; a disappeared focused key clears focus instead of focusing another input.
- Editor and IME model (Adjudication 4 A): focus order is pre-order over input nodes in the dynamic tree; Tab/Shift+Tab move to the next/previous input cyclically; pointer tap on an input focuses it (cursor at end on newly focused input), pointer tap outside inputs blurs the current input, and removing the focused input clears focus without calling a handler on the removed node. Cursor positions are UTF-8 byte offsets on char boundaries; Left/Right move one Unicode scalar, Home/End move to value bounds, Backspace deletes the scalar before the cursor, Delete deletes the scalar after the cursor, Enter emits `confirm` without mutating, Escape cancels an active IME composition and otherwise does nothing. `ImeState` keeps `IME_MAX_BYTES = 256`; preedit is host-local and never changes the committed value or emits `input`; `commit` inserts text at the cursor and emits one `input` event; `cancel` discards composition. Controlled-input reconciliation: after a committed update, if the rendered input value equals the edited value keep the cursor, otherwise adopt the rendered value and put the cursor at end; a handler/validation failure restores runtime state, editor snapshot, committed frame/state, and channel seq (no seq burned, no corrupt frame). No selection, clipboard, undo/redo, word movement, drag selection, bidirectional text, or multiline editing.
- Dynamic tree and rendering contract (Adjudication 5 A, Re-review F4 A): dynamic tree JSON adds optional `"input": { "value": string, "placeholder"?: string, "input": string, "confirm"?: string, "focus"?: string, "blur"?: string }` and `"role": "input"` for input nodes; Rust parses role `"input"` into `DynamicNode { role: NodeRole::Box, input: Some(DynamicInput { ... }), ... }`, requires empty children/no text/no tap, and emits `PushNode` with `NodeRole::Box` so DisplayList v3 and `NodeRole` stay unchanged. No DisplayList v4, no new op tags, no wire-format changes. Rendering composes existing v3 ops: `FillRect`/`StrokeRect` for style, `PushClip`/`PopClip` around the padded inner content rect, `DrawTextV3` (default font) for non-empty value/placeholder/preedit segments, and a 1px `FillRect` caret; empty prefix/preedit/suffix/placeholder segments emit no `DrawTextV3`. Placeholder color is `#888888`; value/text color defaults to `#000000`; font size defaults to 16; preedit is drawn inline between value prefix and suffix with a 1px underline; focused caret is at the shaped prefix end, after preedit when composing. Caret/preedit measurement uses prefix-segment `shape_text` with the default font; ASCII/CJK are acceptance scope, while complex shaping/ligature/bidi caret accuracy and font subsetting are explicit non-goals. Input padding must leave positive inner width/height or layout fails closed. All D1-D6 goldens stay byte-identical; new D7 goldens are the only new image/golden files.
- Font replacement and golden evidence (Re-review F5/F6 A): `DynamicSession::replace_fonts` keeps its existing signature; on success it re-layouts the current tree with the new `FontRegistry` and current editor/input render state, replaces fonts/frame/pixels, clears damage, and keeps editor focus/cursor/preedit; on layout/raster failure it leaves old fonts/frame/pixels/damage/editor unchanged without panicking. Task 3 creates `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log` and `OMNILET_RECORD_D7_GOLDEN=1` is the only write switch for `tests/golden/d7-input.png`; default Rust golden tests read and assert the checked-in PNG without writing, and Task 8 appends final verification to the existing log.
- Damage and session contract: local editor-only changes (focus, cursor, preedit, composition cancel) rebuild the frame from the same tree with the new `InputRenderState`, report damage for affected input node rects, partial-rasterize with full fallback, and burn no channel seq; handler-driven changes use the existing validated patch transaction plus input content damage and may emit one channel frame/seq. `InputOutcome` reports focused uid, current value, optional `FrameOutcome`, and damage rects; existing D5 `tap_at`/`tap_hit_id`/`apply_event` behavior stays unchanged.
- Acceptance contract (Adjudication 6 A): shared fixture `compiler/tests/fixtures/input-hmi-card` compiles for Web and HMI; `compiler/src/input-hmi-parity.test.ts` runs the real Web package in jsdom and `crates/omnilet-hmi-host/tests/input_parity.rs` runs `DynamicSession`, both asserting shared golden `compiler/tests/golden-output/d7-input-parity.json` for states `initial`, `after_focus_first`, `after_input_ascii`, `after_ime_commit`, `after_backspace`, `after_tab_second`, `after_input_second`, `after_confirm`, `after_blur`. Shared snapshots compare semantic tree (including input value/placeholder and visible event echo/counts) and focused input index; host-local caret/preedit geometry is proven by HMI input tests and fixed-X11 smoke, not by jsdom selection internals. Record mode is `OMNILET_RECORD_D7_PARITY=1`. `scripts/check_goldens.py` remains web-only and unchanged; existing D5 parity golden stays unchanged.
- Fixed X11 smoke exact order (supersedes D6's six lines with one additive line): `INPUT_SMOKE active=2 ime_bytes=2`, `A11Y_SMOKE nodes=2`, `FONT_SMOKE font=default`, `DYNAMIC_SMOKE taps=1 patches=1`, `PARTIAL_SMOKE partial=1 empty=0 full=0`, `EDIT_SMOKE focus=3 first=abc input=4 confirm=1 ime=1`, `WINDOW_SMOKE frames=2 resized=true size=360x240`. `EDIT_SMOKE` uses an embedded two-input dynamic page (root uid 1, first input uid 2, second input uid 3): tap first input, `insert_text("ab")`, `ime_preedit("ni", None)`, `ime_commit("\u{4f60}")`, Backspace, `insert_text("c")`, Tab, Enter; assertions require focused id 3, first value `abc`, four input calls, one confirm call, one IME commit, and a partial input frame submission equal to full raster.
- D7 explicitly does not add real OS IME/winit keyboard routing/AT-SPI, system clipboard, undo/redo, text selection, textarea/select/checkbox/radio, `v-model`, input types/validation/maxlength, DisplayList v4, new DisplayList ops, multi-page navigation, non-X11/Wayland/Windows/macOS hosts, WebView OSR, CSS/font manifest changes, complex-script shaping/ligature/bidi caret accuracy, performance thresholds, WebView comparisons, OS-level partial presentation, or the deferred full-surface-damage optimization. MVP checklist entries, T4 real-device sampling, screenshot pixel check, Windows runner/`ci.yml`, and backlog items stay unchanged.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- Keep `.agents/memorys/status.md` under `gate-memory-budget` (18000 tokens); compress replaced text if needed.

## Review Focus

1. **Input template subset leaks unsupported forms or changes static bytes** — `<input>` requires a bare input handler, rejects `v-model`/`textarea`/other tags/extra attrs/modifiers/children with 215 and zero artifacts, unsupported `value`/`placeholder` expressions fail closed, dynamic empty placeholder is omitted, aliases (`@*`/`bind*`) behave the same on Web/HMI, and static HMI/web goldens stay byte-identical; pinned by `compiler/src/input-hmi.test.ts` and `pixi run check-goldens`.
2. **Web DOM safety, event payload, or focus retention drifts** — attribute interpolation is HTML-escaped, only fixed event attrs (`click/input/confirm/focus/blur` + `bind*` aliases) become handlers, both targets pass exactly `{ type, value }`, stable input key + restoration suppression preserve focus/selection without duplicate handlers or wrong-input focus; pinned by `compiler/src/input-dom-adapter.test.ts`, `compiler/src/input-hmi-parity.test.ts`, `hmi-dynamic-parity.test.ts`, and `crates/omnilet-hmi-host/tests/input_parity.rs`.
3. **Editor/focus/IME failure corrupts state, frame, or seq** — UTF-8 cursor boundaries, text limits, controlled reconciliation, clicked/Tab focus transitions, node removal, and handler errors all follow the exact rules; failed grouped dispatch restores runtime/editor/frame/state and burns no seq; pinned by `crates/omnilet-hmi-host/tests/input_editor.rs` and `tests/input_session.rs`.
4. **Input layout, caret/preedit geometry, or local damage is wrong** — input nodes emit only DisplayList v3 ops with deterministic clip/non-empty text/caret/underline order, D1-D6 goldens remain unchanged, local focus/cursor/preedit damage repaints the input rect and partial pixels equal full raster, and `replace_fonts` re-layouts with the new metrics or preserves the old frame on failure; pinned by `crates/omnilet-hmi-render/tests/dynamic_input.rs` and `tests/input_session.rs`.
5. **Shared parity, fixed-X11 smoke, golden recording, or hashes drift** — shared fixture states compare equal, `EDIT_SMOKE` appears in the exact seven-line order after `PARTIAL_SMOKE`, default golden tests are read-only while explicit record mode writes only under `OMNILET_RECORD_D7_GOLDEN=1`, D1-D6 hashes stay unchanged, and evidence log creation/append order matches Task 3 -> Task 8; pinned by `input-hmi-parity.test.ts`, `input_parity.rs`, `dynamic_input.rs`, `window_smoke.rs`, and the evidence log.

---

### Task 1: Compiler input subset, Web rule rows, and dynamic HMI tree emission

**Files:**
- Modify: `compiler/rules/web.ts`
- Modify: `compiler/src/codegen/hmi-dynamic.ts`
- Modify: `compiler/src/rewrite.ts` (emit deterministic input key attrs for Web inputs)
- Modify: `compiler/src/tables.test.ts` / `compiler/src/primitives.test.ts` / `compiler/src/rewrite.test.ts` only where row counts or table expectations pin the new rows
- Create: `compiler/src/input-hmi.test.ts`

**Interfaces:**
- Consumes: existing `loadTables(webTables)`, `rewrite`, `buildTemplateAst`, `parseExpr`, `DynamicTextPart`/`DynamicStyle`/`DynamicTemplateNode`, expression whitelist, diagnostics 209/215/216/217/218/219, and `emitDynamicRenderJs`.
- Produces:
  - `webTables` rows: `tagMap` `{ kind: 'tagMap', s: 'input', t: 'input', primitive: 'passthrough', golden: 'g-web-g031' }`; `eventMap` rows `@input -> input`, `@confirm -> confirm`, `@focus -> focus`, `@blur -> blur` with new unique `g-web-g032..g-web-g035` golden ids. `bindtap`/`bindinput`/`bindconfirm`/`bindfocus`/`bindblur` remain explicit Web aliases handled by Task 2 (the rewrite keeps them as plain attrs).
  - `rewrite` emits a deterministic `data-omnilet-input-key="<pre-order-id>"` attr on Web `<input>` nodes (static pre-order id across template elements; `v-for` instances also carry existing `data-key` for Task 2 identity). Existing non-input template output stays byte-identical.
  - `DynamicTemplateNode` optional `input` field `{ value: DynamicTextPart[]; placeholder?: DynamicTextPart[]; input: string; confirm?: string; focus?: string; blur?: string }`; emitter emits JSON node `{ uid, role: "input", style, input: { value, placeholder?, input, confirm?, focus?, blur? }, children: [] }` where string-valued fields are JSON strings produced by the existing `__str`/literal expression emitter and no `.trim()` is applied to input value/placeholder; `placeholder` is omitted from the emitted `input` object when its runtime expression evaluates to empty.
  - `validateHmiTemplate` accepts `<input>` as a dynamic-only leaf, requires bare `@input`/`bindinput`, allows optional bare `@confirm`/`bindconfirm`/`@focus`/`bindfocus`/`@blur`/`bindblur`, allows `class`/`ol:requires`/`value`/`placeholder` (with existing expression parsing), and rejects every unsupported input form from Global Constraints with diagnostic 215 and zero artifacts.

- [ ] **Step 1: Write failing compiler tests**
Create `compiler/src/input-hmi.test.ts` covering:
- a dynamic HMI page with `<input class="field" value="{{ name }}" placeholder="Type" @input="onInput" @confirm="onConfirm" @focus="onFocus" @blur="onBlur"></input>` compiles for `--target hmi` to `pages/index/index.hmi.js` only (no `index.hmi.bin`), deterministic bytes, normalized tree JSON with `role:"input"`, input `value`/`placeholder` interpolation, all four handler names, and no folded text/children; `bindinput`/`bindconfirm`/`bindfocus`/`bindblur` aliases produce the same contract; `value` missing defaults to `""`; literal empty placeholder is omitted; a dynamic `placeholder="{{ hint }}"` with `hint: ""` emits no `placeholder` key while a non-empty hint does;
- `<input>` inside `v-if` and `v-for` with `:key` works and keeps stable uid rules; Web target template emits deterministic `data-omnilet-input-key` attrs on inputs and keeps `bind*` attrs available for Task 2;
- rejected cases (each fails with diagnostic 215 and writes zero files): missing input handler, `v-model`, `textarea`/`select`/`checkbox`/`radio`/custom tag, child element or text, `@tap` on input, duplicate `@input`+`bindinput`, event modifiers, inline handler expression, non-bare handler, `type`/`disabled`/`readonly`/`maxlength`/`name`/`id`/`:value`/`@change`/`@keydown` attributes, malformed `value`/`placeholder` interpolation;
- Web target compilation of the same fixture emits paired `<input ...></input>` template markup with rewritten `@*` event attrs, preserved `bind*` aliases, deterministic input keys, and preserves existing `counter-web-dev` golden bytes;
- table tests assert the new `input` tag row and four event rows without changing existing row meanings.
Run: `pixi run pnpm --dir compiler exec vitest run src/input-hmi.test.ts`
Expected: FAIL — `input` is rejected as an unknown tag/event and the dynamic emitter has no input role/metadata.

- [ ] **Step 2: Implement rule rows and dynamic HMI input compilation**
Add the `input` tag and four `@*` event rows to `compiler/rules/web.ts`; extend `validateHmiTemplate`, `buildDynamicTemplate`, `mappedTag`, `emitDynamicRenderJs`, and types in `hmi-dynamic.ts` to enforce/emit the input contract including conditional placeholder omission; add deterministic input-key emission in `rewrite.ts`. Keep static HMI `buildHmiNode` rejecting `<input>` outside dynamic pages; route any page containing a valid `<input>` through `index.hmi.js`. Keep existing `bind*` attrs untouched for Task 2 and do not alter existing `view`/`text`/`button` output bytes.

- [ ] **Step 3: Run compiler tests and golden guards**
```bash
pixi run pnpm --dir compiler exec vitest run src/input-hmi.test.ts
pixi run pnpm --dir compiler test
pixi run check-goldens
```
Expected: new tests pass; all existing compiler tests and web/HMI static golden checks pass unchanged.

- [ ] **Step 4: Commit**
```bash
git add compiler
git commit -m "feat(compiler): add single-line input template subset"
```

---

### Task 2: Web runtime input event delegation and focus retention

**Files:**
- Modify: `compiler/runtime/web/dom-adapter.ts`
- Create: `compiler/src/input-dom-adapter.test.ts`

**Interfaces:**
- Consumes: Task 1 rewritten template attrs `input`/`confirm`/`focus`/`blur` plus `@*` and `bind*` aliases with bare handler values; Task 1 `data-omnilet-input-key` attrs; existing `createPage`/`effect`/`renderTemplate`/`renderNodes`/`renderElement`; jsdom 30.1.3 in compiler tests.
- Produces:
  - `DocLike`/`ElLike`/`EvLike` structural types extended for `activeElement`, `querySelectorAll`, `value`, `selectionStart`, `selectionEnd`, `focus()`, `setSelectionRange(start, end)`, `key`, `preventDefault()`, and element target values as needed.
  - `renderElement` HTML-attribute-encodes every interpolated attribute value (`&`, `<`, `>`, `"`, `'`) before concatenating HTML; only fixed event attrs `click`/`input`/`confirm`/`focus`/`blur` and `bindtap`/`bindinput`/`bindconfirm`/`bindfocus`/`bindblur` become delegated handlers, replacing the source attr with `data-omnilet-event`/`data-omnilet-input`/`data-omnilet-confirm`/`data-omnilet-focus`/`data-omnilet-blur` (normalized event name + method); arbitrary attr values equal to a method name remain ordinary attributes; existing zero-argument click/tap path stays unchanged.
  - `createPage` root delegation listens for `input`, `keydown` (Enter -> confirm), `focusin`, and `focusout`, calling handlers with a fresh plain `{ type, value }` object; detach removes every delegated listener. Input/confirm calls use the input's live `value`; focus/blur calls use the target input's live `value`.
  - Whole-region repaint captures the focused input's stable key (`data-omnilet-input-key`, plus `data-key` inside `v-for`), `selectionStart`/`selectionEnd`; after `innerHTML` replacement it restores focus and clamped selection only when the same key exists. While restoring, delegated input/focus/blur/confirm handlers are suppressed; if the focused key disappears, focus is cleared without focusing another input.

- [ ] **Step 1: Write failing jsdom tests**
Create `compiler/src/input-dom-adapter.test.ts` using jsdom to mount a compiled/template page with two `<input>` elements and methods recording payloads and updating state. Assert:
- `input` event calls handler with an object whose keys are exactly `["type","value"]` and values `"input"`/current text; state update repaints and the edited input stays focused with its cursor position preserved;
- user values containing `"`, `&`, `<`, `>` and values equal to a method name render as literal input values (no markup injection, no accidental event binding); `placeholder` special characters round-trip safely;
- `focusin` and `focusout` call focus/blur handlers with `{ type: "focus"|"blur", value }`, moving focus between inputs then repainting keeps the new input focused, and the focus handler runs exactly once across a repaint (no recursive dispatch from `focus()` restore);
- `@*` and `bind*` aliases (including `bindtap`, `bindinput`, `bindconfirm`, `bindfocus`, `bindblur`) invoke the same normalized handlers and payloads; existing `dynamic-hmi-card` Web compilation/parity behavior still works;
- removing the focused input with `v-if` clears focus rather than focusing another input; reordering `v-for` inputs keeps focus with the same key;
- Enter `keydown` calls confirm handler with `{ type: "confirm", value }` and prevents default; non-Enter keys do not fire confirm;
- a click on a button still calls the zero-argument tap handler with the existing `data-omnilet-event` path;
- `detach()` removes input/focus/confirm listeners and clears the host.
Run: `pixi run pnpm --dir compiler exec vitest run src/input-dom-adapter.test.ts`
Expected: FAIL — no input/focus/confirm delegation, unsafe attr rendering, method-name collisions, and repaint drops focus/selection.

- [ ] **Step 2: Implement DOM adapter input events and focus preservation**
Extend the structural DOM types; add an attribute encoder and replace the generic method-name heuristic with the fixed event whitelist in `renderElement`; register/remove delegated listeners in `createPage`; implement stable-key pre/post-repaint focus+selection capture/restore with a suppression flag. Keep handler invocation errors consistent with existing click behavior; do not add DOM-event compatibility fields to the payload.

- [ ] **Step 3: Run tests and full compiler suite**
```bash
pixi run pnpm --dir compiler exec vitest run src/input-dom-adapter.test.ts
pixi run pnpm --dir compiler test
pixi run check-goldens
```
Expected: all pass; existing DOM adapter/click tests and goldens unchanged.

- [ ] **Step 4: Commit**
```bash
git add compiler/runtime/web/dom-adapter.ts compiler/src/input-dom-adapter.test.ts
git commit -m "feat(compiler): handle web input events and focus during repaint"
```

---

### Task 3: Dynamic input tree schema, layout, rendering, and local damage

**Files:**
- Modify: `crates/omnilet-hmi-render/src/dynamic.rs`
- Create: `crates/omnilet-hmi-render/src/dynamic_input.rs`
- Modify: `crates/omnilet-hmi-render/src/lib.rs`
- Create: `crates/omnilet-hmi-render/tests/dynamic_input.rs`
- Create: `crates/omnilet-hmi-render/tests/golden/d7-input.png`
- Create: `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log`

**Interfaces:**
- Consumes: Task 1 normalized tree JSON `role:"input"` + `input` object; existing `DisplayList` v3 ops, `layout_dynamic`, `shape_text`, `FontRegistry`, `rasterize_pixels_with_fonts`, `rasterize_damage_pixels_with_fonts`, `merge_damage_rects`, and existing D1-D6 goldens.
- Produces:
  - `#[derive(Debug, Clone, PartialEq, Eq)] pub struct DynamicInput { pub value: String, pub placeholder: Option<String>, pub input: String, pub confirm: Option<String>, pub focus: Option<String>, pub blur: Option<String> }`; `DynamicNode` gains `pub input: Option<DynamicInput>` (existing test constructors updated to `input: None`); `DynamicLayoutError` gains `InvalidInput(String)`.
  - `parse_dynamic_tree` accepts JSON role `"input"` only with an `input` object and maps it to `NodeRole::Box` + `input: Some`; rejects `input` metadata on non-input roles, unknown fields, empty/malformed handler names, missing required `input` handler, non-empty children/text/tap, value >1024 UTF-8 bytes or NUL, placeholder not 1..=1024 UTF-8 bytes or NUL; bare handler names follow the `[A-Za-z_$][A-Za-z0-9_$]*` rule.
  - `#[derive(Debug, Clone, PartialEq, Eq)] pub struct InputRenderState { pub focused_uid: Option<String>, pub cursor: usize, pub preedit: Option<String> }`.
  - `pub fn layout_dynamic_with_input(root: &DynamicNode, viewport: ViewportSize, input_state: Option<&InputRenderState>, fonts: Option<&FontRegistry>) -> Result<DynamicFrame, DynamicLayoutError>`; `layout_dynamic(root, viewport)` delegates with `None, None`. Input nodes are leaves in the existing row/column layout math, draw fill/stroke as usual, require padding to leave positive inner width/height, wrap inner content with `PushClip`/`PopClip`, draw placeholder `#888888` only when value is empty and no preedit, draw non-empty value/prefix/suffix/preedit segments with default font and existing `DrawTextV3` (empty segments emit no op), draw preedit inline between prefix and suffix with a 1px underline, and draw the focused 1px caret using prefix+preedit shaped width via `shape_text` (when focused state is present but `fonts` is `None`, return `InvalidInput`). Caret/preedit measurement scope is prefix segment shaping with the default font (ASCII/CJK acceptance; complex ligature/bidi accuracy is an explicit non-goal). No new op tags or DisplayList version are introduced.
  - `pub fn input_damage_rects(prev_state: Option<&InputRenderState>, next_state: Option<&InputRenderState>, prev_nodes: &[RenderedNode], next_nodes: &[RenderedNode], width: u32, height: u32) -> Vec<DamageRect>` returning merged/sorted rects for the old/new focused input uids when render state differs, empty when states are equal.
  - `input` metadata participates in node-content validation and D7 damage calculations; D1-D6 goldens and `layout_dynamic` output stay byte-identical.

- [ ] **Step 1: Write failing hmi-render tests**
Create `crates/omnilet-hmi-render/tests/dynamic_input.rs` covering:
- parse valid input node (including empty value, placeholder, all four handlers), reject empty placeholder fields and every invalid field/limit listed in Interfaces with `DynamicLayoutError` (no panic);
- `layout_dynamic` for existing input-free fixture stays unchanged; `layout_dynamic_with_input` emits only v3 tags (`Clear`, `FillRect`, `StrokeRect`, `PushClip`, `PopClip`, `PushNode`, `DrawTextV3`, `PopNode`), deterministic op order and node/hit ids, with exact ASCII and CJK caret/prefix/preedit geometry and clipping; empty value/prefix/suffix/preedit segments emit no invalid empty `DrawTextV3`;
- focused input without fonts fails closed; invalid cursor not on a char boundary fails closed;
- golden test default path reads and asserts checked-in `tests/golden/d7-input.png` byte-for-byte without writing; only `OMNILET_RECORD_D7_GOLDEN=1` may write the PNG, and a test asserts the default path does not create/modify the file; D1-D6 golden files are untouched;
- `input_damage_rects` covers old/new focused input rects on focus/cursor/preedit changes, returns empty for equal states, clamps/merges deterministically; partial raster with that damage equals full raster in RGBA;
- `DynamicNode` construction in existing tests compiles with `input: None` and no existing output changes.
Run: `pixi run cargo test -p omnilet-hmi-render --test dynamic_input`
Expected: FAIL — `DynamicInput`, `InputRenderState`, `layout_dynamic_with_input`, `input_damage_rects`, and role `"input"` parsing do not exist.

- [ ] **Step 2: Implement input parsing, layout/render composition, and damage helper**
Keep `dynamic.rs` under 800 lines by placing input types/parsing/render helpers in `dynamic_input.rs` and re-exporting the public types/functions from `dynamic.rs` or `lib.rs`. Reuse `shape_text` for prefix/preedit widths and existing raster/damage helpers; skip empty text segments and document the prefix-shaping caret scope. Add the explicit `OMNILET_RECORD_D7_GOLDEN=1` write branch in the golden test only; default test must never write. Do not add ops or alter existing `layout_dynamic` paths.

- [ ] **Step 3: Run hmi-render tests, golden checks, and clippy**
```bash
OMNILET_RECORD_D7_GOLDEN=1 pixi run cargo test -p omnilet-hmi-render --test dynamic_input
pixi run cargo test -p omnilet-hmi-render --test dynamic_input
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings
pixi run check-goldens
```
Expected: explicit record run writes `d7-input.png`; default run asserts the checked-in PNG without writing; all tests/clippy pass; existing D1-D6 golden hashes unchanged; new `d7-input.png` sha256 and record command recorded in `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log` (created in this task).

- [ ] **Step 4: Commit**
```bash
git add crates/omnilet-hmi-render docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log
git commit -m "feat(hmi-render): add dynamic input layout and v3 rendering"
```

---

### Task 4: Logical focus and single-line editor model

**Files:**
- Create: `crates/omnilet-hmi-host/src/editor.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Modify: `crates/omnilet-hmi-host/src/runtime.rs` (add `DynamicError::Input(String)`)
- Create: `crates/omnilet-hmi-host/tests/input_editor.rs`

**Interfaces:**
- Consumes: `DynamicNode`/`DynamicInput` from Task 3; existing `ImeState`/`ImeComposition`/`IME_MAX_BYTES` from `crate::ime`; existing `DynamicError` and handler-name validation style.
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum EditKey { Backspace, Delete, Left, Right, Home, End, Enter, Escape, Tab, BackTab }`.
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum InputEventType { Input, Confirm, Focus, Blur }` with `as_str() -> &'static str`.
  - `#[derive(Debug, Clone, PartialEq, Eq)] pub struct InputEvent { pub event_type: InputEventType, pub value: String }` with `pub fn to_json(&self) -> String` serializing exactly `{"type":"<type>","value":"<value>"}` (escaped via serde rules).
  - `#[derive(Debug, Clone, PartialEq, Eq)] pub struct EditorCall { pub uid: String, pub method: String, pub event: InputEvent }`.
  - `#[derive(Debug, Clone, PartialEq, Eq, Default)] pub struct EditorTransition { pub calls: Vec<EditorCall>, pub focus_changed: bool, pub value_changed: bool }`.
  - `#[derive(Debug, Clone)] pub struct InputEditor` with `new()`, `focused_uid() -> Option<&str>`, `value() -> &str`, `cursor() -> usize`, `preedit() -> Option<&ImeComposition>`, `focus_uid(&mut self, tree: &DynamicNode, uid: &str) -> Result<EditorTransition, DynamicError>`, `blur(&mut self, tree: &DynamicNode) -> EditorTransition`, `focus_next(&mut self, tree: &DynamicNode, backward: bool) -> EditorTransition`, `handle_key(&mut self, tree: &DynamicNode, key: EditKey) -> Result<EditorTransition, DynamicError>`, `insert_text(&mut self, tree: &DynamicNode, text: &str) -> Result<EditorTransition, DynamicError>`, `ime_preedit(&mut self, text: &str, cursor: Option<usize>) -> Result<(), DynamicError>`, `ime_commit(&mut self, tree: &DynamicNode, text: &str) -> Result<EditorTransition, DynamicError>`, `ime_cancel(&mut self) -> bool`, `reconcile(&mut self, tree: &DynamicNode) -> bool`.
  - Exact behavior per Global Constraints: focus pre-order cyclic; blur/focus calls ordered blur-old then focus-new with current/next values; newly focused cursor at end; focus/blur handlers optional; input handler required by tree validation; key/mutation rules and limits; Esc cancel composition only; preedit no input event; commit validates before clearing composition and inserts at cursor; failed mutations leave editor value/cursor/composition unchanged; `reconcile` clears focus when the focused node is missing/non-input, adopts rendered tree value if different (cursor end, cancel composition), otherwise clamps cursor to a valid char boundary; `reconcile` returns whether local editor state changed.

- [ ] **Step 1: Write failing editor tests**
Create `crates/omnilet-hmi-host/tests/input_editor.rs` covering:
- focus first input -> focus call `{type:"focus", value:initial}`; Tab/Shift+Tab cyclic through two/three input nodes with blur-old then focus-new calls and values; blur clears focus/value/cursor/preedit; focus on non-input/unknown uid returns `InvalidTarget`;
- insert ASCII/CJK/emoji text, left/right scalar movement across multibyte chars, Home/End, Backspace/Delete at boundaries, Enter confirm payload, Escape canceling composition without changing value, Tab/BackTab focus; max value 1024 bytes rejects overlong insert with no mutation; NUL rejected;
- IME preedit 256-byte/cursor char-boundary rules via existing `ImeState`; preedit produces no calls/state change; commit inserts at cursor and emits one input call; cancel discards; too-long commit leaves composition/value/cursor intact; no focused input is a no-op;
- controlled reconciliation: matching tree value preserves cursor; changed tree value adopts value/cursor at end and clears composition; removed/non-input focused node clears focus; helper `to_json` matches exact JSON shape and escaping;
- focus/value/call transitions are deterministic and contain no `unwrap()` in production code.
Run: `pixi run cargo test -p omnilet-hmi-host --test input_editor`
Expected: FAIL — `editor` module/`EditKey`/`InputEditor` and `DynamicError::Input` do not exist.

- [ ] **Step 2: Implement `editor.rs` and error variant**
Implement the pure state machine over `DynamicNode` input metadata and `ImeState`; keep UTF-8 boundary helpers local and small; add `DynamicError::Input(String)` with Display/Error wiring. Do not touch session/channel/rendering in this task.

- [ ] **Step 3: Run tests and clippy**
```bash
pixi run cargo test -p omnilet-hmi-host --test input_editor
pixi run cargo test -p omnilet-hmi-host
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
```
Expected: all pass; existing host tests unchanged.

- [ ] **Step 4: Commit**
```bash
git add crates/omnilet-hmi-host/src/editor.rs crates/omnilet-hmi-host/src/lib.rs crates/omnilet-hmi-host/src/runtime.rs crates/omnilet-hmi-host/tests/input_editor.rs
git commit -m "feat(hmi-host): add logical focus and single-line editor"
```

---

### Task 5: Runtime facade normalized event payload invocation

**Files:**
- Modify: `crates/omnilet-hmi-host/src/runtime_facade.js`
- Modify: `crates/omnilet-hmi-host/src/runtime.rs`
- Create: `crates/omnilet-hmi-host/tests/input_runtime.rs`

**Interfaces:**
- Consumes: Task 4 `InputEvent::to_json` contract; existing `DynamicRuntime::invoke`, `__omniletInvoke(name)`, `__omniletHasMethod`, `DynamicError`.
- Produces:
  - Facade `globalThis.__omniletInvoke(name, eventJson?)`: one argument keeps existing no-argument method invocation; two arguments parse `eventJson` as JSON and require a plain object, then call the page method with that object as its single argument; more than two arguments or invalid/non-object JSON throw explicit errors; existing `invoke` return JSON behavior and method-existence checks stay unchanged.
  - `DynamicRuntime::invoke_with_event(&mut self, target: &str, name: &str, view_seq: u64, event_json: &str) -> Result<(), DynamicError>` validating loaded state, target, bare method name, `view_seq`, method existence, and calling `__omniletInvoke(name, event_json)`; existing `invoke` keeps its exact signature/behavior for zero-argument handlers and passes no event argument.

- [ ] **Step 1: Write failing runtime tests**
Create `crates/omnilet-hmi-host/tests/input_runtime.rs` covering:
- a page method receives exactly one object with `type` and `value` from `invoke_with_event`, updates state, and `take_patch` returns the expected validated patch; the method is called without an event object through existing `invoke`;
- invalid event JSON, array/primitive JSON, over-arity call, unknown method, invalid target, stale `view_seq`, and not-loaded calls fail closed with typed `DynamicError`;
- facade still has no DOM/BOM globals and rejects extra arguments.
Run: `pixi run cargo test -p omnilet-hmi-host --test input_runtime`
Expected: FAIL — facade ignores the second argument and `invoke_with_event` does not exist.

- [ ] **Step 2: Implement facade optional payload and runtime method**
Update `runtime_facade.js` `invoke` arity/parse logic and add `invoke_with_event` in `runtime.rs` sharing validation with `invoke`; keep existing `invoke` tests green.

- [ ] **Step 3: Run tests and clippy**
```bash
pixi run cargo test -p omnilet-hmi-host --test input_runtime
pixi run cargo test -p omnilet-hmi-host
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
```
Expected: all pass.

- [ ] **Step 4: Commit**
```bash
git add crates/omnilet-hmi-host/src/runtime_facade.js crates/omnilet-hmi-host/src/runtime.rs crates/omnilet-hmi-host/tests/input_runtime.rs
git commit -m "feat(hmi-host): pass normalized input event payloads to page methods"
```

---

### Task 6: DynamicSession input orchestration, transactions, and local damage

**Files:**
- Modify: `crates/omnilet-hmi-host/src/session.rs`
- Create: `crates/omnilet-hmi-host/tests/input_session.rs`

**Interfaces:**
- Consumes: Task 3 `DynamicInput`/`InputRenderState`/`layout_dynamic_with_input`/`input_damage_rects`, partial raster APIs, `content_damage` helper, Task 4 `InputEditor`/`EditKey`/`EditorTransition`/`EditorCall`, Task 5 `DynamicRuntime::invoke_with_event`.
- Produces:
  - `#[derive(Debug, Clone, PartialEq)] pub struct InputOutcome { pub target: Option<String>, pub focused: Option<String>, pub value: Option<String>, pub outcome: Option<FrameOutcome>, pub damage_rects: Vec<DamageRect> }`.
  - `DynamicSession` gains `pub fn editor(&self) -> &InputEditor`, `pub fn pointer_tap(&mut self, x: f32, y: f32) -> Result<InputOutcome, DynamicError>`, `pub fn handle_key(&mut self, key: EditKey) -> Result<InputOutcome, DynamicError>`, `pub fn insert_text(&mut self, text: &str) -> Result<InputOutcome, DynamicError>`, `pub fn ime_preedit(&mut self, text: &str, cursor: Option<usize>) -> Result<InputOutcome, DynamicError>`, `pub fn ime_commit(&mut self, text: &str) -> Result<InputOutcome, DynamicError>`, and `pub fn ime_cancel(&mut self) -> Result<InputOutcome, DynamicError>`. Existing `tap_at`/`tap_hit_id`/`apply_event`/`submit_event`/`drain_event` behavior stays unchanged.
  - Transaction contract: snapshot editor and runtime state; collect editor calls (plus optional tap call when pointer hits a tappable non-input node after blurring an input); invoke each call in order with `invoke_with_event` (or existing zero-arg invocation for tap), take one patch, validate/layout candidate tree with candidate editor reconciled, rasterize candidate pixels with partial/full fallback, push/flush one channel frame/seq only on success, then commit state/tree/frame/pixels/router/damage/editor. On any error restore runtime state to committed state JSON, restore editor snapshot, leave committed state/frame/pixels/damage and channel seq untouched, return the error.
  - Local-only editor changes (focus/cursor/preedit/cancel with no patch) rebuild the frame through `layout_dynamic_with_input` using the current tree and new editor render state, compute damage via `input_damage_rects`, partial-rasterize/fallback, update frame/pixels/damage, and emit no channel frame/seq. Handler-driven refresh combines existing `damage_rects`/`content_damage` (extended for input metadata) with input damage, merges/clamps/sorts, and uses existing `report_damage_to`.
  - `replace_fonts(&mut self, fonts: FontRegistry)` keeps its existing signature; on success it re-layouts the current tree with the new font registry and current editor render state, updates `fonts`/`frame`/`pixel_frame` and clears damage, preserving editor focus/cursor/preedit; on layout or raster failure it leaves old fonts/frame/pixels/damage/editor unchanged without panicking.

- [ ] **Step 1: Write failing session tests**
Create `crates/omnilet-hmi-host/tests/input_session.rs` covering:
- pointer tap on first input focuses it (focus payload, no seq burn); tap outside blurs; tap on a button after focus blurs then invokes tap; pointer tap on another input emits blur then focus sequentially in one action; removing focused input clears editor focus;
- `insert_text("ab")` updates editor value/cursor and page state, emits one `input` call `{type:"input",value:"ab"}`, one channel seq/patch, damage covers input rect, and partial pixels equal full raster; `Backspace`/`Delete`/Left/Right/Home/End/Enter/Escape/Tab/BackTab match Task 4 rules and emit exact payloads;
- IME preedit updates only host preedit/caret frame/damage with no seq/patch and never dirty state; commit inserts at cursor and emits one input event; cancel discards; too-long commit fails closed and preserves committed frame/state/editor;
- handler that normalizes (e.g. uppercases) or rejects input reconciles editor value/cursor to rendered tree value; handler exception/type error restores committed runtime state, editor snapshot, frame/pixels/damage, and burns no seq; subsequent valid event still works;
- local cursor move/focus change rebuilds frame and returns damage for old/new input rects with partial raster bytes equal full; `report_damage_to` reports the latest damage with `full_redraw=false`;
- `replace_fonts` while an input is focused/edited re-layouts with the new font metrics (frame/ops/pixels match a fresh layout with the new fonts, caret moves with metrics, damage cleared) and a failure path leaves old fonts/frame/pixels/damage/editor intact;
- existing D5 `dynamic_events.rs`/`dynamic_session.rs`/`dynamic_partial.rs` tests stay green unchanged.
Run: `pixi run cargo test -p omnilet-hmi-host --test input_session`
Expected: FAIL — `InputOutcome` and session input methods do not exist.

- [ ] **Step 2: Implement grouped session dispatch, local refresh, damage integration, and font replacement re-layout**
Add editor field and input API methods to `session.rs`; factor grouped call dispatch/rollback and local frame rebuild helpers to keep `session.rs` under 800 lines (extract internal helper module if needed). Ensure candidate editor reconciliation happens before candidate layout so caret/preedit pixels match committed state. Update `replace_fonts` to re-layout via `layout_dynamic_with_input` with the new fonts/current editor state, handling failure atomically.

- [ ] **Step 3: Run host tests, clippy, and partial/golden guards**
```bash
pixi run cargo test -p omnilet-hmi-host --test input_session
pixi run cargo test -p omnilet-hmi-host
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
```
Expected: all pass; existing D5/D6 host tests green.

- [ ] **Step 4: Commit**
```bash
git add crates/omnilet-hmi-host/src/session.rs crates/omnilet-hmi-host/tests/input_session.rs
git commit -m "feat(hmi-host): wire logical input editing into dynamic sessions"
```

---

### Task 7: Shared Web/HMI input parity fixture, golden, and fixed-X11 smoke

**Files:**
- Create: `compiler/tests/fixtures/input-hmi-card/app.json`
- Create: `compiler/tests/fixtures/input-hmi-card/pages/index/index.html`
- Create: `compiler/tests/fixtures/input-hmi-card/pages/index/index.ts`
- Create: `compiler/tests/fixtures/input-hmi-card/pages/index/index.css`
- Create: `compiler/src/input-hmi-parity.test.ts`
- Create: `crates/omnilet-hmi-host/tests/input_parity.rs`
- Create: `compiler/tests/golden-output/d7-input-parity.json`
- Modify: `crates/omnilet-hmi-host/examples/window_smoke.rs`

**Interfaces:**
- Consumes: Task 1 compiler output, Task 2 web DOM adapter, Task 3 semantic rendering, Task 4/5/6 session APIs; existing D5 parity snapshot convention (`snapshotDom`/`dynamic_tree_to_sem_json`) and `window_smoke.rs` six-line output.
- Produces:
  - Fixture with root box and two inputs (`uid` `2` first, `3` second), one-way `value` from state, placeholders near-empty; first input uses `@input`/`@confirm`/`@focus`/`@blur` and second input uses `bindinput`/`bindconfirm`/`bindfocus`/`bindblur` so both alias families are proved on both targets; handlers update state counters/last-event echo text and input values; state includes `first`, `second`, `inputCount`, `confirmCount`, `focusCount`, `blurCount`, `lastEvent`, `lastValue` displayed/visible in semantic text so payload/event semantics are observable.
  - Shared golden `compiler/tests/golden-output/d7-input-parity.json` with states in exact order: `initial`, `after_focus_first`, `after_input_ascii`, `after_ime_commit`, `after_backspace`, `after_tab_second`, `after_input_second`, `after_confirm`, `after_blur`. Each state snapshot is `{ name, tree, focus }` where `tree` is the semantic tree (input nodes include `role:"input"`, `input.value`, `input.placeholder`, style and children) and `focus` is the 0-based input index or `null`; web test snapshots live DOM values/activeElement index, HMI test snapshots `DynamicSession` tree/editor focus index. Record mode `OMNILET_RECORD_D7_PARITY=1`; default asserts equality; existing `d5-dynamic-parity.json` unchanged.
  - Web test drives compiled Web package in jsdom through focus/input/keyboard events and microtask flushes; HMI test compiles fixture via CLI (`--target hmi --app-id dev.omnilet.inputcard`) and drives `pointer_tap`, `insert_text`, `ime_preedit`+`ime_commit`, `handle_key(Backspace/Tab/Enter)`, `pointer_tap` outside. The IME commit state on Web uses the equivalent input event with committed value `"ab\u{4f60}"`; host-local preedit/caret geometry is not compared in the shared golden.
  - `window_smoke.rs` embeds a two-input dynamic page and runs the exact `EDIT_SMOKE` sequence from Global Constraints, asserts its counts/values and partial input frame pixel parity, and prints the exact seven-line sequence with `EDIT_SMOKE focus=3 first=abc input=4 confirm=1 ime=1` after `PARTIAL_SMOKE` and before `WINDOW_SMOKE`.

- [ ] **Step 1: Write fixture, failing parity tests, and smoke assertions**
Create fixture files and both parity tests; write states/golden only via `OMNILET_RECORD_D7_PARITY=1` once. Add failing smoke assertions expecting `EDIT_SMOKE focus=3 first=abc input=4 confirm=1 ime=1` after the existing six lines (initially missing). Run:
```bash
pixi run pnpm --dir compiler exec vitest run src/input-hmi-parity.test.ts
pixi run cargo test -p omnilet-hmi-host --test input_parity
```
Expected: FAIL — fixture/parity golden or input runtime path missing; smoke output missing `EDIT_SMOKE`.

- [ ] **Step 2: Implement parity drivers and smoke input sequence**
Implement the shared snapshot mapping and event sequences, record/check the D7 golden, and extend `window_smoke.rs` without changing existing six lines or their order. Ensure the HMI compile test scrubs/isolates `RECORD_GOLDEN`, `OMNILET_SIGNING_KEY`, and `OMNILET_SIGNING_KEY_ID` like existing parity/golden tests.

- [ ] **Step 3: Run parity, compiler, host, golden guard, and X11 smoke**
```bash
pixi run pnpm --dir compiler exec vitest run src/input-hmi-parity.test.ts src/hmi-dynamic-parity.test.ts
pixi run cargo test -p omnilet-hmi-host --test input_parity
pixi run check-goldens
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 \
  pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: parity tests pass against `d7-input-parity.json`; smoke exits 0 printing exactly:
```text
INPUT_SMOKE active=2 ime_bytes=2
A11Y_SMOKE nodes=2
FONT_SMOKE font=default
DYNAMIC_SMOKE taps=1 patches=1
PARTIAL_SMOKE partial=1 empty=0 full=0
EDIT_SMOKE focus=3 first=abc input=4 confirm=1 ime=1
WINDOW_SMOKE frames=2 resized=true size=360x240
```

- [ ] **Step 4: Commit**
```bash
git add compiler/tests/fixtures/input-hmi-card compiler/src/input-hmi-parity.test.ts compiler/tests/golden-output/d7-input-parity.json crates/omnilet-hmi-host/tests/input_parity.rs crates/omnilet-hmi-host/examples/window_smoke.rs
git commit -m "test(hmi): add web and HMI input parity golden and smoke"
```

---

### Task 8: Module docs, evidence log, verification matrix, and round closeout

**Files:**
- Modify: `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log` (created in Task 3)
- Create: `docs/modules/hmi-input.md`
- Modify: `docs/contracts/dsl-spec.md` (§3.1 HMI input subset and event/payload table)
- Modify: `docs/modules/hmi-dynamic.md`, `docs/modules/hmi-host.md`, `docs/modules/hmi-renderer.md`, `docs/modules/hmi-compiler-target.md`, `docs/modules/hmi-partial.md`
- Modify: `docs/modules/README.md`
- Modify: `docs/plans/mvp-long-range/PLAN.md` (add Task D7 status/deliverables/verification, dependency graph)
- Modify: `docs/plans/README.md`, `.agents/memorys/status.md`
- Archived at delivery under `docs/plans/_archive/track-h-d7-input-text-edit`

**Interfaces:**
- Consumes: all task results, Task 3 golden hash, Task 7 parity/smoke outputs, existing module doc formats and D28 archival rules.
- Produces: living `docs/modules/hmi-input.md` contract (control subset, events/payload, logical editor/IME rules, DisplayList v3 composition, damage/session behavior, explicit non-goals); updated Phase D/Task D7 and plans index; tracked evidence log with commands and fresh output.

- [ ] **Step 1: Run the full verification matrix and record evidence**
Run and append exact commands/results to the existing `docs/plans/_archive/track-h-d7-input-text-edit/evidence/d7.log` (do not overwrite Task 3's golden record/hash):
```bash
pixi run pnpm --dir compiler test
pixi run cargo test -p omnilet-displaylist
pixi run cargo test -p omnilet-render
pixi run cargo test -p omnilet-hmi-render
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-host --test preflight -- --ignored
pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run check-goldens
pixi run test-unit
pixi run ci-all
pixi run accept-mvp
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 \
  pixi run cargo run -p omnilet-hmi-host --example window_smoke
python3 scripts/check-memory-budget.py
```
Expected: all commands exit 0; displaylist 33, render 2, hmi-render and hmi-host existing counts plus D7 additions; adapter preflight 1 and gpu 14 pass on llvmpipe Vulkan; workspace clippy clean; `check-goldens` pass; D1-D6 eight golden hashes unchanged (record `sha256sum -c` output); `test-unit` pass; `ci-all` 0 red / 23 tasks; `accept-mvp` pass; smoke seven exact lines; memory <=18000 tokens. No blocked/tested claim without fresh output; record any skipped adapter as blocked honestly.

- [ ] **Step 2: Write living module/contract docs and archive plan**
Write `docs/modules/hmi-input.md` with the D7 contract and record the D7 golden hash; update the listed module docs/README, `dsl-spec.md` §3.1, long-range Task D7/dependency graph, plans index row to archived delivered, and `status.md` with compressed wording to stay under budget. Move the plan/evidence with `git mv` to `docs/plans/_archive/track-h-d7-input-text-edit/` and update the archived plan header to delivered with evidence link (English-only, no Chinese command quotes). Run `pixi run language-gate`, `pixi run ci-all`, `pixi run accept-mvp`, and `python3 scripts/check-memory-budget.py` again after docs edits.

- [ ] **Step 3: Self-review and closeout commit**
Check `git diff --check`, file line counts (<800), no `unwrap()`/`dbg!`/`console.log` in changed production code, no stale active-plan paths, D1-D6 golden hashes, and evidence completeness. Commit the docs/archive/evidence and plan status:
```bash
git add docs .agents/memorys/status.md
git commit -m "docs(hmi): close Track H D7 input editing round"
```

---

## Adjudication record (2026-12-25, user-adjudicated one by one)

| # | Decision | Ruling | Key note |
|---|---|---|---|
| 1 | Host scope: logical input model vs real OS keyboard/IME/AT-SPI | **A** | Logical focus/keyboard/IME only on fixed Linux X11; no winit keyboard/IME wiring, OS IME candidate window, AT-SPI, system clipboard, or global shortcuts in D7; future host adapters own platform translation |
| 2 | Control subset and template syntax | **A** | Single-line `<input>` only, one-way `value`/`placeholder` bindings, HMI pages with input emit `index.hmi.js`; no `v-model`, `textarea`, `select`, `checkbox`, `radio`, or extra input attrs |
| 3 | Input event set and payload | **A** | `@input`/`bindinput`, `@confirm`/`bindconfirm`, `@focus`/`bindfocus`, `@blur`/`bindblur` with bare methods and normalized `{ type, value }` first argument; `@tap` remains zero-arg |
| 4 | Focus/keyboard/IME editor model | **A** | Pre-order focus + cyclic Tab/BackTab, UTF-8 scalar cursor/edit keys, Enter confirm, Esc cancel composition, host-local IME preedit/commit/cancel, 1024-byte value/256-byte preedit limits; no selection/clipboard/undo/redo/multiline |
| 5 | Rendering and DisplayList version | **A** | Dynamic tree input metadata + existing DisplayList v3 ops only; caret/preedit/placeholder composed from FillRect/StrokeRect/DrawTextV3; no v4 or new tags; D1-D6 goldens unchanged |
| 6 | Web/HMI acceptance and fixed-X11 smoke | **A** | Shared input fixture + jsdom/HMI semantic golden (`d7-input-parity.json`) + exact `EDIT_SMOKE` line after `PARTIAL_SMOKE`; host-local caret/preedit proven by HMI tests/smoke; old goldens unchanged |

Open items: none. Explicitly deferred (non-goals in Global Constraints): real OS IME/winit keyboard/AT-SPI, system clipboard/global shortcuts/selection/undo/redo, textarea/select/checkbox/radio, `v-model`, input types/validation/maxlength, DisplayList v4/new ops, multi-page, non-X11 hosts, WebView OSR, complex shaping/ligature/bidi caret accuracy, performance thresholds/comparisons, OS-level partial presentation, and the D6 full-surface-damage optimization.

## Re-review record (2026-12-25, user-adjudicated one by one)

Re-review findings F1-F6 and rulings, all folded into the sections above:

| # | Finding | Ruling | Folded change |
|---|---|---|---|
| F1 | Web DOM adapter concatenates interpolated attrs unescaped and treats any attr value matching a method name as a click event | **A** | HTML-attribute-encode all interpolated attrs; fixed event attr whitelist; special-char/method-name collision tests (Global Constraints, Task 2) |
| F2 | Web focus restore by input ordinal can recurse via `focus()` and focus the wrong input after condition/list changes | **A** | Compiler emits stable `data-omnilet-input-key` (+ `data-key` in `v-for`); keyed restore with delegated-event suppression; disappeared key clears focus (Global Constraints, Tasks 1/2) |
| F3 | `bind*` alias scope differed between Web and HMI and existing Web `bindtap` worked only by heuristic | **A** | Both targets explicitly accept `@*` and `bind*` aliases including `bindtap`; Web whitelist/tests + shared parity fixture alias coverage (Global Constraints, Tasks 2/7) |
| F4 | Dynamic empty placeholder could fail runtime validation; empty text segments risk invalid ops; caret shaping scope undocumented | **A** | Emitter omits empty evaluated placeholder; renderer skips empty DrawTextV3 segments; prefix-shaping/default-font scope and complex shaping/bidi non-goal documented (Global Constraints, Tasks 1/3) |
| F5 | Task 3 referenced evidence log not in its Files and had no explicit golden record mode; Task 8 claimed to create the same log | **A** | Task 3 creates log with `OMNILET_RECORD_D7_GOLDEN=1` write switch/default read-only assert; Task 8 modifies/appends existing log (Global Constraints, Tasks 3/8) |
| F6 | `replace_fonts` only re-rasterized old DisplayList, leaving focused input caret metrics stale | **A** | `replace_fonts` re-layouts with new fonts + editor state, updates fonts/frame/pixels/clears damage, preserves old state on failure; test added (Global Constraints, Task 6) |

## Self-review (writing-plans)

| Check | Result | Confirmation |
|---|---|---|
| Every spec requirement maps to a task or is named in a non-goal | Pass | Adjudications 1-6 map to Tasks 1-7 (compiler/Web/editor/render/session/parity/smoke) and docs/non-goals in Task 8/Global Constraints; OS IME/AT-SPI/shortcuts explicitly excluded by Adjudication 1 |
| Every task has a test that fails first | Pass | Tasks 1-7 each start with named failing vitest/cargo tests or missing smoke line; Task 8 is verification/docs only |
| Every "Produces" name appears in a later task's "Consumes" | Pass | Task 1 -> 2/3/7; Task 2 -> 7; Task 3 -> 4/6; Task 4 -> 5/6; Task 5 -> 6; Task 6 -> 7; Task 7 -> 8 |
| Every command in a verification step is a real task in `pixi.toml` | Pass | All commands use existing `pixi run` tasks/aliases verified in D1-D6 plans/evidence (`pnpm`, cargo, clippy, check-goldens, language-gate, test-unit, ci-all, accept-mvp) and the existing window smoke command |
| No step decides nothing; no plan section writes the code instead of specifying it | Pass | Interfaces pin types/signatures/payload/op composition/damage/smoke counts; bodies/helpers left to implementer; no TBD placeholders |
| The Global Constraints carry the exact values, copied, not summarized | Pass | Exact tags/attrs/events/payload/limits/ops/smoke lines/commands/golden rules are listed verbatim; existing D55/D51/D28/D33/C2 references carried |
| Review Focus lines each have a test pinned to an owning task | Pass | Review Focus 1 -> Task 1 `input-hmi.test.ts`/goldens; 2 -> Tasks 2/7 tests; 3 -> Tasks 4/6 tests; 4 -> Tasks 3/6 tests; 5 -> Task 7 parity/smoke/evidence |
| Re-review findings F1-F6 folded with owning tests | Pass | F1/F2/F3 -> Global Constraints + Tasks 1/2/7 tests; F4 -> Tasks 1/3 empty-placeholder/segment tests; F5 -> Tasks 3/8 golden-record/evidence ordering; F6 -> Task 6 `replace_fonts` re-layout test |
