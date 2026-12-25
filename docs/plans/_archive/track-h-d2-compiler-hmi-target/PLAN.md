# Track H D2 — Compiler HMI Target and Shared Semantic Fixtures Implementation Plan

> Status: ✅ delivered 2026-12-25 | opened 2026-12-24 | adjudications 1-5 and re-review 1-3 ruled 2026-12-25 | execution gate: **OPENED** by explicit user start instruction to execute track-h-d2-compiler-hmi-target, 2026-12-25; Tasks 1-5 delivered: displaylist 27 tests, hmi-render 23 tests, compiler 232 tests (25 files), clippy workspace clean, test-unit green, ci-all 23/23, accept-mvp pass; HMI goldens hmi-static-card sha256 `984c4cbf...09faa1` and semantic-nested `cad37310...c64b03`; archived.
> Goal: add an `hmi` compiler target that emits validated DisplayList v2 binaries for a static template/style subset, extend DisplayList/headless rendering with structural node ops and deterministic ASCII text, and prove shared static scene parity against the standard web target on fixed fixtures.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened with Task D1 only; D2 is the next round; new DisplayList ops need a new version or later ruling; text shaping/wgpu/lifecycle slots remain D3/later); Adjudications 1-5 and re-review adjudications 1-3 (2026-12-25, user-adjudicated one by one; see Adjudication record); anchors D3 (DisplayList mapping), D5 (table-driven compiler + lite flavor), D9 (file override routing), D28 (plan shape), D33/C4 (English-only), D51 (B/C/D positioning). Round-planning instruction: user, 2026-12-24.
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D Task D2 (depends on delivered D1 `docs/plans/_archive/track-h-displaylist-v1/PLAN.md`).
> Adjudicated decisions (2026-12-25): reuse existing `webTables` and `g-web-*` golden volumes (no HMI rule table, no `g-hmi-*`); static-only subset with diagnostics 215-219 and existing TS/template/capability gates; additive DisplayList v2 node/ASCII text ops with built-in 5x7 bitmap fallback; integer-pixel non-overflow fixed-box TS layout; static scene parity with roles/text/styles, explicit template-block extraction, separate geometry oracle, no browser runtime comparison.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); no circled-number glyphs (C2). Product diagnostic copy in `compiler/src/diag.ts` / new HMI diagnostics may stay Chinese only under the existing product-data class; docs/tests remain English.
- Never weaken, skip, or bypass a gate (always-on constraint 2); evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12).
- Cargo manifest changes ship with `Cargo.lock`; TypeScript changes ship with `pnpm-lock.yaml` if dependencies change (none planned).
- DisplayList v1 decode/encode bytes and the existing D1 golden PNG remain unchanged; v2 is additive and selected only when a v2-only op is present.
- Frozen `Renderer` three ops (`attach`, `submit`, `report_damage`) do not change; structural node ops are validated by decode and are drawing no-ops; lifecycle extension slots stay D3.
- HMI target is static-only in D2: no `v-if`, `v-for`, interpolation, event attributes, or script-driven state computation; unsupported constructs fail closed with diagnostics 215-219, never silently dropped. The HMI path still runs existing page/app TS, template, rewrite, capability and manifest gates (emitted JS is validated then discarded).
- HMI target reuses existing `webTables` via `loadTables(webTables)`; no `compiler/rules/hmi.ts`, no `g-hmi-*` golden volumes, no edits to `compiler/tests/gates.test.ts` P5.
- HMI layout is the fixed-box subset restricted to integer-pixel, non-overflowing boxes mirroring D1 `omnilet-hmi-render::layout` on that subset (explicit integer px sizes after rpx conversion, flex row/column, integer padding/gap; child main-axis extent + gaps <= container content extent); fractional px or overflow fails with diagnostic 219. No percent/auto sizing, margins, wrapping, or text shaping.
- Text in D2 is ASCII printable (0x20..=0x7E, 1..=256 bytes) rendered by the deterministic 5x7 bitmap fallback; non-ASCII or too-long text fails with diagnostic 218; real fonts/shaping and wgpu presentation are D3 (or a later ruling).
- Node ids are deterministic pre-order integers starting at 1; `PushNode` wire record is 6 bytes total (tag 1 + id 4 + role 1).
- HMI CSS selectors: reuse the web `classPrefixPolicy`/selector-prefix helper so template classes and CSS selectors share the same `omnilet-` prefix; accept only simple `tag`, `.class`, and `tag.class` selectors with deterministic cascade (source order; class overrides tag); other selectors (descendant, pseudo, universal, etc.) fail with 216.
- HMI CSS values are strict: colors only `#rgb` or `#rrggbb` (no alpha, `rgb()`, or named colors); `border` only `<int>px solid <hex-color>` or separate `border-width: <int>px` + `border-color: <hex-color>`, with width in `1..=min(width, height)` (else 216/219); `font-size` positive integer px; both semantic sides normalize colors to lowercase `#rrggbb` (binary alpha must be 255).
- HMI golden baselines (`compiler/tests/golden-output/hmi-static-card-dev/`, `semantic-nested`) are guarded by compiler vitest plus Rust cross-language decode (not by `scripts/check_goldens.py`, which stays web-only); golden compile tests scrub/isolate `RECORD_GOLDEN`, `OMNILET_SIGNING_KEY`, and `OMNILET_SIGNING_KEY_ID` and assert env-independent bytes.
- HMI viewport is fixed at 375 x 667 px (`HMI_VIEWPORT`); `rpx` conversion reuses `RPX_BASIS` (1rpx = 0.5px at 375 width, D22 card 3).
- Existing web target artifacts and `compiler/tests/golden-output/counter-web-dev/` bytes stay unchanged; all existing web tests stay green.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- T4 real-device sampling stays pending/unverified; D2 changes no MVP checklist entry or `accept-mvp` manifest status.

## Review Focus

1. **DisplayList v2 breaks v1 consumers or accepts malformed structural/text payloads** — v1 bytes/golden must stay identical; v2 node stack balance, role range, nonzero unique node ids, text length/ASCII, font bounds and finite geometry must fail with typed errors before allocation; pinned by `crates/omnilet-displaylist/tests/v2_contract.rs` and `tests/v1_compat.rs`.
2. **Compiler silently drops dynamic or unsupported constructs** — `v-if`, `v-for`, `{{ }}`, events, unsupported CSS declarations/selectors, missing fixed sizes, non-ASCII/overlong text, fractional pixels or overflowing fixed boxes, and invalid page/app TS must fail closed with codes 215/216/217/218/219 or existing TS diags, with zero emitted package files; pinned by `compiler/src/hmi-target.test.ts` and `compiler/src/d51-cleanup.test.ts`.
3. **TS layout drifts from D1 Rust layout or is non-deterministic** — on the integer-pixel non-overflow subset the same fixture tree must produce identical rects and pre-order ops via the TS layout oracle and the D1 Rust `layout_tree` numbers; two HMI compiles must produce byte-identical packages; pinned by `compiler/src/hmi-layout.test.ts` and cross-language decode `crates/omnilet-displaylist/tests/compiler_golden.rs`.
4. **Static scene parity suite can pass vacuously** — normalized trees must include roles, nesting, text order/content and supported static style fields (fill/stroke/color/font-size) and fail on planted text/role/style mismatches; standard-side extraction must read the compiled web package (template block extracted by `data-page` plus compiled CSS class styles), not the source template; pinned by `compiler/src/hmi-parity.test.ts` planted-bad cases.
5. **HMI packaging bypasses existing fail-closed gates or alters web output** — capability gate, TS/template/style validation, manifest hashing/signing must run for HMI; compile must fail with any diagnostic and emit nothing; web golden snapshot remains byte-identical; pinned by `compiler/src/hmi-target.test.ts`, `compiler/src/golden-whitelist.test.ts`, and `compiler/src/same-source.test.ts`.

---

### Task 1: DisplayList v2 contract (`PushNode` / `PopNode` / `DrawText`)

**Files:**
- Modify: `crates/omnilet-displaylist/src/lib.rs`
- Create: `crates/omnilet-displaylist/tests/v2_contract.rs`
- Create: `crates/omnilet-displaylist/tests/v1_compat.rs`

**Interfaces:**
- Consumes: existing v1 `DisplayList`, `Op`, `Color`, `Rect`, `DisplayListError`, `encode`, `decode`.
- Produces:
  - `pub const VERSION_V2: u16 = 2;`
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum NodeRole { Box, Text, Button }` with wire values `0`, `1`, `2`
  - `Op` gains: `PushNode { id: u32, role: NodeRole }`, `PopNode`, `DrawText { rect: Rect, color: Color, font_size: f32, text: String }`
  - `DisplayListError` gains: `UnbalancedNode`, `InvalidRole(u8)`, `InvalidText`, `InvalidNodeId`, `DuplicateNodeId`
  - version selection: `encode` writes version 2 iff the op list contains `PushNode`, `PopNode`, or `DrawText`; otherwise it writes version 1 bytes exactly as today; `decode` accepts versions 1 and 2 and returns the same `DisplayList` shape.

Wire layout for v2 (same 18-byte header with version field = 2): tag `6` = `PushNode { id: u32 LE, role: u8 }` (6 bytes total: 1 tag + 4 id + 1 role; `id` must be nonzero and unique among `PushNode` records in the list); tag `7` = `PopNode` (1 byte); tag `8` = `DrawText { rect: 4 x f32 LE, color: 4 x u8, font_size: f32 LE, text_len: u32 LE, text: text_len UTF-8 bytes }`. Validation: role byte in `{0,1,2}` else `InvalidRole`; node push/pop balanced with no pop at depth zero else `UnbalancedNode`; `id == 0` -> `InvalidNodeId`, duplicate nonzero id -> `DuplicateNodeId`; `DrawText` text length in `1..=256`, every byte printable ASCII `0x20..=0x7E` else `InvalidText`; finite rect/size, `rect.width > 0`, `rect.height > 0`, finite `font_size` in `(0, 128]` else `InvalidNumber`/`InvalidBounds`; version 1 payloads containing tags 6-8 reject as `InvalidOp(tag)`.

- [x] **Step 1: Write failing v1 compatibility and v2 contract tests**

```rust
#[test]
fn v1_encoding_stays_byte_identical() {
    let list = DisplayList { width: 16, height: 16, ops: vec![Op::Clear { color: Color { r: 1, g: 2, b: 3, a: 4 } }] };
    let bytes = encode(&list).unwrap();
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 1);
    assert_eq!(bytes.len(), 23);
    assert_eq!(decode(&bytes).unwrap(), list);
}

#[test]
fn v2_roundtrips_nodes_and_ascii_text() {
    let list = DisplayList {
        width: 64, height: 48,
        ops: vec![
            Op::PushNode { id: 1, role: NodeRole::Box },
            Op::DrawText {
                rect: Rect { x: 4.0, y: 4.0, width: 40.0, height: 14.0 },
                color: Color { r: 0, g: 0, b: 0, a: 255 },
                font_size: 14.0,
                text: "+1".into(),
            },
            Op::PopNode,
        ],
    };
    let bytes = encode(&list).unwrap();
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 2);
    assert_eq!(decode(&bytes).unwrap(), list);
}
```

Also add: `v1_decode_rejects_v2_only_tags`, `v2_rejects_unbalanced_nodes`, `v2_rejects_invalid_role_and_text` (empty, control byte, non-ASCII, 257 bytes), `v2_rejects_zero_and_duplicate_node_ids`, `v2_rejects_bad_font_size_and_rect`, `v2_rejects_every_truncation`, `v2_rejects_trailing_bytes`.

- [x] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-displaylist`
Expected: FAIL — new variants/constants do not exist yet.

- [x] **Step 3: Implement v2 encode/decode and validation**

Keep the v1 byte writer path unchanged for lists without v2 ops; add a single `contains_v2_op` version selector, v2 header version, tag arms, text length check before allocation (`text_len <= 256`), and extend shared validation with node-stack depth plus nonzero unique node-id tracking. Update body comments and keep zero dependencies.

- [x] **Step 4: Run it and watch it pass**

Run: `pixi run cargo test -p omnilet-displaylist` and `pixi run cargo clippy -p omnilet-displaylist --all-targets -- -D warnings`
Expected: PASS — all v1 + v2 contract tests green, clippy clean.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-displaylist
git commit -m "feat(displaylist): add v2 node and ASCII text ops"
```

---

### Task 2: Headless renderer v2 support and deterministic ASCII text fallback

**Files:**
- Create: `crates/omnilet-hmi-render/src/font5x7.rs`
- Modify: `crates/omnilet-hmi-render/src/renderer.rs`
- Modify: `crates/omnilet-hmi-render/src/lib.rs`
- Create: `crates/omnilet-hmi-render/tests/renderer_v2.rs`
- Create: `crates/omnilet-hmi-render/tests/golden/d2-text.png`

**Interfaces:**
- Consumes: Task 1 `Op::{PushNode, PopNode, DrawText}`, `NodeRole`, `DisplayList`; existing `HeadlessRenderer`, `Renderer`.
- Produces:
  - `pub(crate) fn glyph_rows(ch: u8) -> Option<[u8; 7]>` in `font5x7.rs` covering printable ASCII 0x20..=0x7E with 5-bit row masks; unit tests for `' '`, `'0'`, `'A'`, `'+'`, `'~'`.
  - `HeadlessRenderer::submit` accepts v1 and v2; `PushNode`/`PopNode` do not draw (validation already balanced); `DrawText` computes `scale = floor(font_size / 7.0).max(1.0) as f32`, draws each set glyph bit as a `scale x scale` filled pixel rect starting at `rect.x + col * 6 * scale`, `rect.y + row * scale`, clipped to `rect` (save/clip/restore), with the text color; the glyph advance is `6 * scale` per character.

- [x] **Step 1: Write failing v2 renderer tests**

```rust
#[test]
fn v2_text_renders_deterministically_and_matches_golden() {
    let list = DisplayList {
        width: 64, height: 24,
        ops: vec![
            Op::Clear { color: Color { r: 255, g: 255, b: 255, a: 255 } },
            Op::PushNode { id: 1, role: NodeRole::Text },
            Op::DrawText {
                rect: Rect { x: 4.0, y: 4.0, width: 48.0, height: 16.0 },
                color: Color { r: 0, g: 0, b: 0, a: 255 },
                font_size: 14.0,
                text: "+1".into(),
            },
            Op::PopNode,
        ],
    };
    let bytes = encode(&list).unwrap();
    let png = render_bytes(&bytes, 64, 24);
    assert_eq!(png, render_bytes(&bytes, 64, 24));
    assert_eq!(png.as_slice(), include_bytes!("golden/d2-text.png"));
}
```

Also add `v1_golden_remains_byte_identical` (render D1 fixture and compare `golden/d1-headless.png`), `truncated_text_box_clips_glyphs` (text rect smaller than advance), `ascii_space_draws_nothing`, and `invalid_v2_payload_returns_commands_rejected`.

- [x] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-hmi-render renderer_v2`
Expected: FAIL — v2 ops unhandled / golden missing.

- [x] **Step 3: Implement `font5x7.rs` and renderer op handling**

Add the 5x7 glyph table for printable ASCII as `const` arrays (or a match with row masks); render `DrawText` with `canvas.save()`, `clip_rect(rect)`, filled rectangles via existing `FillRect` paint style (anti-alias off), `canvas.restore()`. Keep all Skia objects local to `submit` (Send invariant).

- [x] **Step 4: Generate the v2 golden once, remove the writer, and verify**

Run `pixi run cargo test -p omnilet-hmi-render` (write golden once via a temporary writer as in D1 Task 3, remove the writer), then rerun and `pixi run cargo clippy --workspace --all-targets -- -D warnings`.
Expected: PASS — all D1 renderer tests unchanged + v2 tests green; clippy clean.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-render
git commit -m "feat(hmi): render DisplayList v2 ASCII text deterministically"
```

---

### Task 3: Compiler `hmi` target for the static subset

**Files:**
- Create: `compiler/src/codegen/displaylist.ts`
- Create: `compiler/src/codegen/hmi-layout.ts`
- Create: `compiler/src/codegen/hmi.ts`
- Modify: `compiler/src/compileProject.ts`
- Modify: `compiler/src/cli.ts`
- Modify: `compiler/src/diag.ts`
- Modify: `compiler/src/codegen/css.ts` (export/move shared selector prefix helper for HMI reuse)
- Modify: `compiler/src/d51-cleanup.test.ts` (CLI error text expectation)
- Create: `compiler/src/hmi-layout.test.ts`
- Create: `compiler/src/hmi-target.test.ts`
- Create: `compiler/tests/fixtures/hmi-static-card/{app.json,pages/index/index.html,pages/index/index.ts,pages/index/index.css,pages/index/index.json}`
- Create: `compiler/tests/golden-output/hmi-static-card-dev/...` (generated baseline)

**Interfaces:**
- Consumes: existing `ingest(root, { platform: 'hmi' })`, `buildTemplateAst`, `loadTables(webTables)` (existing web rule table; no HMI-specific table), `emitPageJsWeb`/`emitAppEntryJs` (validation only), `emitManifest`, `emitManifestEnvelope`, `emitManifestSignature`, `emitDts`, `loadCapabilities`/`checkCapabilities`, `RPX_BASIS`.
- Produces:
  - `export type CompileTarget = 'web' | 'hmi'`; `parseArgs` accepts `--target hmi` and rejects others with `--target takes web|hmi (got '<v>')`; `compileProject` defaults target to `'web'`.
  - No `compiler/rules/hmi.ts` and no `g-hmi-*` golden volumes: HMI target calls `loadTables(webTables)` and leaves `compiler/tests/gates.test.ts` P5 untouched; HMI-specific restrictions live in `compiler/src/codegen/hmi*.ts`.
  - `compiler/src/codegen/displaylist.ts` exports `HMI_MAGIC = 'OMDL'`, `HMI_VERSION = 2`, `NodeRole` values `Box=0, Text=1, Button=2`, and `encodeDisplayListV2(list): Buffer` (TS mirror of Task 1 wire format; `PushNode` 6 bytes with pre-order nonzero unique id starting at 1; floats little-endian f32; text UTF-8 length-prefixed; deterministic byte output).
  - `compiler/src/codegen/hmi-layout.ts` exports `HMI_VIEWPORT = { width: 375, height: 667 }`, `HmiStyle` (integer px width/height, flexDirection `'row'|'column'`, integer padding/gap, fill?, stroke?, textColor?, fontSize), `HmiNode` (`role`, `id`, `style`, `text?`, `children`), and `layoutHmi(root: HmiNode, viewport) -> { ops: HmiOp[], hits: Array<{id:number,x:number,y:number,width:number,height:number}> }` mirroring D1 only on the integer-pixel non-overflow subset: pre-order `PushNode`/fill/stroke/`DrawText`/children/`PopNode`, ids assigned pre-order from 1, fixed width/height required, padding/gap non-negative integers, row/column offsets accumulate parent padding + gap + preceding sizes; reject non-integer px or main-axis overflow (child extents + gaps > container content extent) with diagnostic `219`.
  - `compiler/src/codegen/hmi.ts` exports `compileHmiPage(page, tables, diagnostics) -> { file: string, bytes: Buffer } | null`: validates page TS with existing `emitPageJsWeb` (propagate diagnostics, discard JS) and app TS via existing app gate in `compileProject`; checks the original template AST/props for dynamic directives/interpolations/events before rewrite (and rejects surviving rewritten dynamic/event attrs) with diagnostic `215`; parses CSS with postcss, applies the shared `classPrefixPolicy`/selector-prefix helper so selectors match rewritten `omnilet-*` template classes, accepts only simple `tag`/`.class`/`tag.class` selectors (source order; class overrides tag) + declarations `display`, `flex-direction`, `width`, `height`, `padding`, `gap`, `background-color`, `color`, `font-size`, `border`, `border-width`, `border-color` with strict values (colors only `#rgb`/`#rrggbb`; `border` only `<int>px solid <hex>` or `border-width` int px + `border-color` hex with width `1..=min(w,h)`; `font-size` positive int px; integer px/rpx lengths) (else `216`/`219`), requires explicit positive integer `width`/`height` for every element except the root (root defaults to `HMI_VIEWPORT` when absent; else `217`), rejects non-ASCII/overlong text (1..=256 printable ASCII) with diagnostic `218`, maps rewritten `div`/`span`/`button` to `Box`/`Text`/`Button` roles and text nodes to `Text` children with `DrawText`; emits `pages/<name>.hmi.bin` containing version 2 DisplayList with header sized `HMI_VIEWPORT` (or root style size).
  - `compileProject` with target `hmi` validates `page.ts` and `app.ts` with existing script gates (propagate diagnostics, discard JS output), writes exactly: `manifest.json`, `manifest.sig`, `omnilet.manifest.json`, `omnilet.d.ts`, `pages/<page>.hmi.bin` (sorted artifacts); no JS/CSS/HTML/runtime vendor; any diagnostic sets `ok=false` and writes zero files; capabilities gate and manifest signing run as for web; `mode` does not alter bytes.
  - New diagnostics in `diag.ts`: `215` dynamic construct not supported by static HMI target; `216` HMI style/selector/declaration/value outside static subset; `217` HMI element missing explicit width/height; `218` HMI text must be 1..=256 printable ASCII bytes; `219` HMI layout requires integer px and no main-axis overflow or invalid stroke width; each gets a hint with the replacement.

- [x] **Step 1: Write failing HMI target and layout tests**

```ts
it('compiles the static fixture to exact HMI artifacts and is deterministic', async () => {
  const a = await compileProject({ root: HMI_FIXTURE, outDir: tmpA, target: 'hmi', appId: 'dev.omnilet.staticcard' })
  const b = await compileProject({ root: HMI_FIXTURE, outDir: tmpB, target: 'hmi', appId: 'dev.omnilet.staticcard' })
  expect(a.diagnostics).toEqual([])
  expect(a.ok).toBe(true)
  expect(a.artifacts).toEqual([
    'manifest.json', 'manifest.sig', 'omnilet.d.ts', 'omnilet.manifest.json',
    'pages/index/index.hmi.bin',
  ])
  expect(readFileSync(join(tmpA, 'pages/index/index.hmi.bin'))).toEqual(
    readFileSync(join(tmpB, 'pages/index/index.hmi.bin')),
  )
})
```

Also add: golden snapshot of the fixture (checked-in hex/bytes); `rejects dynamic constructs` (`v-if`, `v-for`, `{{count}}`, `@tap`, and `click` after rewrite) -> `[215]`, zero files; `rejects unsupported css` (percent width, margin, id selector, `transform`, descendant/pseudo selector) -> `[216]`; `rejects missing explicit size` -> `[217]`; `rejects non-ASCII and overlong text` -> `[218]`; `rejects fractional px/rpx, overflowing children, and out-of-range border widths` -> `[219]`; `rejects invalid page/app TS with existing script diagnostics` (e.g. enum -> 204, non-omnilet import -> 213); `class prefix/cascade` (`class="root"` with `.root` matches prefixed `omnilet-root`; multi-class class-over-tag precedence and source order pinned); `strict style values` (`#f0f0f0`/`#FFF` normalized to lowercase `#rrggbb`; reject `rgb()`, named colors, alpha, dashed border); `layout matches D1 fixture numbers` (`hmi-layout.test.ts` asserts the D1 320x240 row/column fixture geometry `(8,8,304,40)`, `(8,56,304,40)`, `(8,56,100,40)`, `(112,56,150,40)`, nested padding/gap numbers, and pre-order ops including pre-order ids 1..n); `CLI accepts --target hmi and rejects unknown target`; update `compiler/src/d51-cleanup.test.ts` expectation to the new web|hmi error text.

Fixture `hmi-static-card` template (exact, static only):
```html
<view class="root">
  <view class="header"><text class="title">Static Card</text></view>
  <view class="row">
    <view class="a"></view>
    <view class="b"></view>
  </view>
  <button class="action">+1</button>
</view>
```
Dynamic rejection cases (`v-if`, `v-for`, `{{count}}`, `@tap`) live in `hmi-target.test.ts` and use inline fixture strings, not this checked-in fixture.

Fixture CSS (exact): `.root { display: flex; flex-direction: column; width: 375px; height: 667px; padding: 8px; gap: 8px; background-color: #f0f0f0; }` plus fixed integer px sizes/colors/font-size/border for header/row/a/b/action (no fractional rpx, no overflow; text lengths within 1..=256 ASCII).

- [x] **Step 2: Run it and watch it fail**

Run: `pixi run pnpm --dir compiler exec vitest run src/hmi-layout.test.ts src/hmi-target.test.ts`
Expected: FAIL — target `hmi` and modules do not exist.

- [x] **Step 3: Implement target tables, layout, encoder, and compileProject branch**

Reuse `loadTables(webTables)` directly (no new table, no new golden dirs); keep HMI-specific gates in `codegen/hmi*.ts`. Run existing script gates on `page.ts`/`app.ts` and propagate diagnostics while discarding JS output. Export/reuse the shared selector-prefix helper so CSS selectors are prefixed with the same `omnilet-` policy as template classes; resolve simple `tag`/`.class`/`tag.class` selectors with source-order + class-overrides-tag cascade. Implement TS layout on the integer-pixel non-overflow subset (parent padding + gap + child order arithmetic matching D1 on that subset; reject fractional px/rpx and overflow with 219), implement v2 binary writer (header/ops exactly as Task 1 with pre-order ids from 1), parse CSS with postcss and strict value rules (colors `#rgb`/`#rrggbb` only; border `<int>px solid <hex>` or width+color with `1..=min(w,h)`; font-size positive integer px; reject others 216/219), check original AST for dynamic/event constructs before rewrite, require explicit size (`217`), validate ASCII/overlong text (`218`), walk `OutNode` to `HmiNode`, reject unknown shapes, emit package files via existing manifest envelope/signature helpers. Keep `compileProject` web path byte-identical and target branch inside one small helper.

- [x] **Step 4: Record the HMI golden, then verify green**

Generate `compiler/tests/golden-output/hmi-static-card-dev/` from a clean compile with `RECORD_GOLDEN`/`OMNILET_SIGNING_KEY`/`OMNILET_SIGNING_KEY_ID` unset (deterministic files incl. `manifest.sig` with the TEST-ONLY dev-1 key); add a self-check test that setting those env vars to a dummy/other value does not alter `hmi-static-card` bytes; rerun `pixi run pnpm --dir compiler exec vitest run src/hmi-layout.test.ts src/hmi-target.test.ts src/d51-cleanup.test.ts src/golden-whitelist.test.ts src/same-source.test.ts`, and `pixi run pnpm --dir compiler test`.
Expected: PASS — new HMI tests green; all existing compiler tests remain green; no web golden byte changes; `scripts/check_goldens.py` untouched and still green.

- [x] **Step 5: Commit**

```bash
git add compiler/src compiler/tests/fixtures/hmi-static-card compiler/tests/golden-output/hmi-static-card-dev
git commit -m "feat(compiler): add static HMI target emitting DisplayList v2"
```

---

### Task 4: Shared semantic parity suite and cross-language golden decode

**Files:**
- Create: `compiler/src/hmi-semantic.ts`
- Create: `compiler/src/hmi-parity.test.ts`
- Create: `compiler/tests/fixtures/semantic-card/{app.json,pages/index/index.html,pages/index/index.ts,pages/index/index.css,pages/index/index.json}`
- Create: `compiler/tests/fixtures/semantic-nested/{app.json,pages/index/index.html,pages/index/index.ts,pages/index/index.css,pages/index/index.json}`
- Create: `compiler/tests/golden-output/semantic-nested-dev/pages/index/index.hmi.bin` (and its deterministic baseline siblings from the HMI compile)
- Create: `crates/omnilet-displaylist/tests/compiler_golden.rs`

**Interfaces:**
- Consumes: Task 1 DisplayList v2 decoder semantics; Task 2 renderer; Task 3 `compileProject({target:'hmi'|'web'})` and v2 binary layout.
- Produces:
  - `compiler/src/hmi-semantic.ts` exports `type SemStyle = { fill?: string; stroke?: string; color?: string; fontSize?: number }` (colors canonical lowercase `#rrggbb`; binary alpha must be 255), `type SemNode = { role: 'box'|'text'|'button'; text?: string; style?: SemStyle; children: SemNode[] }`, `extractTemplateBlocks(html: string): Map<string, string>` (extracts the text inside each compiled `<script type="text/omnilet-template" data-page="...">` block before parsing; regex/slicing is sufficient because the emitter produces fixed wrappers), `snapshotWebPackage(pkgDir: string): SemNode[]` (reads compiled `index.html`, extracts blocks via `extractTemplateBlocks`, parses each block with `buildTemplateAst`/walk; maps `div`->box, `span`->text, `button`->button; resolves the supported static style declarations from the compiled web CSS class map (`pages/<page>/index.css`, prefixed class names) using the same simple-selector/prefix/cascade and strict-value resolver as Task 3, normalizes colors to lowercase `#rrggbb` onto each node's `style`; direct text becomes a text child; ignores comments/whitespace), and `snapshotHmiBinary(bytes: Buffer): SemNode[]` (parses v2 header/ops, builds tree from `PushNode`/`PopNode`; attributes `FillRect`/`StrokeRect`/`DrawText` inside a node's Push/Pop scope to that node's `style`/`text`; converts RGBA bytes to lowercase `#rrggbb`; rejects orphan draw ops, non-255 alpha, and unbalanced scopes). Both return canonical JSON-serializable trees with stable order.
  - `compiler/src/hmi-parity.test.ts` compiles each fixture to both targets, reads outputs from disk, asserts `snapshotHmiBinary(hmiBytes)` equals `snapshotWebPackage(webDir)`; asserts HMI package has no unexpected artifacts; planted-bad cases mutate one text, one role, and one style field (e.g. fill/fontSize) and must fail; asserts HMI binary golden bytes match checked-in baseline after both compiles; asserts geometry separately against literal fixture numbers (Task 3 oracle) and documents that browser runtime behavior/events are not compared.
  - `crates/omnilet-displaylist/tests/compiler_golden.rs` uses `include_bytes!("../../../compiler/tests/golden-output/hmi-static-card-dev/pages/index/index.hmi.bin")` and `include_bytes!("../../../compiler/tests/golden-output/semantic-nested-dev/pages/index/index.hmi.bin")`, decodes both with v2 `decode`, asserts header version 2, width 375, height 667, expected node roles/text (`Static Card`, `+1`), pre-order node ids 1..n, balanced node stack, and that the nested golden contains expected nested node count/text/ids.

`semantic-card` template CSS must use the D2 static integer-pixel subset (fixed integer px/rpx sizes with no overflow, flex row/column, padding/gap, colors, border, font-size) and include differing fills/strokes/text colors/font-sizes so the style snapshot is non-vacuous; `semantic-nested` adds three-level nesting and a row with gap to catch geometry/order drift.

- [x] **Step 1: Write failing parity and cross-language tests**

```ts
it('HMI and web targets produce the same semantic tree for semantic-card', async () => {
  const hmi = await compileProject({ root: CARD, outDir: hmiDir, target: 'hmi', appId: 'dev.omnilet.card' })
  const web = await compileProject({ root: CARD, outDir: webDir, target: 'web', appId: 'dev.omnilet.card' })
  expect([...hmi.diagnostics, ...web.diagnostics]).toEqual([])
  const hmiBytes = readFileSync(join(hmiDir, 'pages/index/index.hmi.bin'))
  expect(snapshotHmiBinary(hmiBytes)).toEqual(snapshotWebPackage(webDir))
})
```

Add planted-bad tests: mutate decoded text, role, and style (fill/fontSize) from HMI snapshot -> `expect(...).not.toEqual`; assert standard snapshot comes from `webDir/index.html` and its compiled CSS (not fixture source) by planting a changed template/style in compiled output or checking source-independence; add color-normalization cases (`#FFF`/`#FFFFFF` both -> `#ffffff`; `rgb(...)`/named/alpha rejected by compiler); generate and check in the `semantic-nested-dev` golden baseline with env scrubbed; add cross-language Rust test decoding both goldens; keep geometry assertions on the separate literal oracle/D1 fixture numbers.

- [x] **Step 2: Run it and watch it fail**

Run: `pixi run pnpm --dir compiler exec vitest run src/hmi-parity.test.ts`; `pixi run cargo test -p omnilet-displaylist compiler_golden`
Expected: FAIL — modules/golden decode not present.

- [x] **Step 3: Implement semantic snapshots and parity tests**

Implement static scene snapshots without reusing target-specific emitters; extract template blocks by `data-page` before parsing; resolve supported CSS class declarations into `SemStyle` on both sides (web compiled CSS file vs HMI decoded draw ops); reject malformed HMI binaries with explicit test errors; keep text whitespace normalization identical (trim leading/trailing, collapse inter-element whitespace to nothing per `condense` parse). Add golden binary path checks. Document parity scope in the test header: roles/nesting/text/styles, geometry via separate oracle, no browser runtime behavior/events.

- [x] **Step 4: Run it and watch it pass**

Run: `pixi run pnpm --dir compiler exec vitest run src/hmi-parity.test.ts`; `pixi run cargo test -p omnilet-displaylist`; `pixi run pnpm --dir compiler test`; `pixi run cargo clippy --workspace --all-targets -- -D warnings`
Expected: PASS — parity fixtures green, golden binary decodes in Rust, all existing tests green.

- [x] **Step 5: Commit**

```bash
git add compiler/src/hmi-semantic.ts compiler/src/hmi-parity.test.ts compiler/tests/fixtures/semantic-card compiler/tests/fixtures/semantic-nested compiler/tests/golden-output crates/omnilet-displaylist/tests/compiler_golden.rs
git commit -m "test(hmi): add web-hmi semantic parity and golden binary decode"
```

---

### Task 5: Module doc, evidence log, and closeout

**Files:**
- Create: `docs/modules/hmi-compiler-target.md`
- Modify: `docs/modules/README.md`
- Modify: `docs/contracts/dsl-spec.md` (HMI target static subset and target-specific diagnostics 215-219)
- Create: `docs/plans/track-h-d2-compiler-hmi-target/evidence/d2.log`
- Modify: `docs/plans/track-h-d2-compiler-hmi-target/PLAN.md`
- Modify: `docs/plans/README.md`
- Modify: `docs/plans/mvp-long-range/PLAN.md` (Task D2 outcome)
- Modify: `.agents/memorys/status.md`

**Interfaces:**
- Consumes: Tasks 1-4 crate/compiler artifacts, golden bytes, parity tests; D28/D55 closeout rules.
- Produces: living module doc with HMI target subset (reused `webTables`, static-only, integer px non-overflow, ASCII 1..=256, strict CSS prefix/selector/cascade/value rules, diagnostics 215-219), wire v2 op table (6-byte PushNode, nonzero unique ids), static scene snapshot shape and extraction rule, golden guard ownership (HMI baselines guarded by compiler vitest + Rust cross-language decode; `check-goldens` remains web-only) and signing env scrub, commands, explicit non-goals; `docs/contracts/dsl-spec.md` target-specific diagnostics section; tracked `evidence/d2.log` with actual outputs and golden hashes.

- [x] **Step 1: Run the full verification set and record actual output**

Run:
```bash
pixi run cargo test -p omnilet-displaylist
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run pnpm --dir compiler test
pixi run test-unit
pixi run ci-all
pixi run accept-mvp
```
Expected: all exit 0; record command outputs, golden binary hashes (`sha256sum compiler/tests/golden-output/hmi-static-card-dev/pages/index/index.hmi.bin`, `d2-text.png`), and tool versions in `evidence/d2.log`.

- [x] **Step 2: Write module doc and sync index/status**

Write `docs/modules/hmi-compiler-target.md`, add `docs/contracts/dsl-spec.md`'s HMI target static-subset/diagnostics 215-219 section, add the module row to `docs/modules/README.md`, flip `docs/plans/README.md` row to `✅ delivered` only after all tasks are ticked, update `docs/plans/mvp-long-range/PLAN.md` Task D2 outcome with evidence path, and update `.agents/memorys/status.md` with measured counts.

- [x] **Step 3: Archive and verify gates**

Run `git mv docs/plans/track-h-d2-compiler-hmi-target docs/plans/_archive/track-h-d2-compiler-hmi-target` after updating links, then `pixi run agent-sync`, `pixi run ci-all`, `pixi run accept-mvp` (must remain `pass`), and `git status --short` clean after commit.

- [x] **Step 4: Final commit**

```bash
git add compiler crates docs/modules docs/plans .agents/memorys Cargo.lock AGENTS.md
git commit -m "docs(hmi): close Track H D2 compiler HMI target round"
```

---

## Non-goals (D55 / adjudications 1-5)

- Dynamic template semantics (`v-if`, `v-for`, interpolation), runtime state/patch delivery, events/hit dispatch, or script execution in HMI mode.
- Real font loading/shaping/multilingual text and wgpu/windowed/OSR presentation (D3 or later ruling).
- CSS beyond the integer-px non-overflow fixed-box flex subset (percent/auto sizing, fractional pixels, overflowing children, margins, wrapping, grid, transforms, animations, pseudo-classes).
- Changing the web target artifacts, compiler diagnostic wording contract for existing codes, or the frozen `Renderer` three ops.
- MVP checklist/evidence status changes; T4 real-device sampling stays pending/unverified.
- Performance claims/thresholds; A1 remains record-only evidence.

## Adjudication record (2026-12-25, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | C | Reuse existing `webTables` and `g-web-*` golden volumes; no `compiler/rules/hmi.ts`, no `g-hmi-*`, no P5 gate edit; HMI-specific restrictions stay in `codegen/hmi*.ts`; add independent HMI table/goldens only when HMI-specific vocabulary appears. |
| 2 | A | Keep static-only target; diagnostics 215/216/217/218/219; HMI compile still validates page/app TS through existing script gates (discard JS output) and runs template/rewrite/capability/manifest gates; document target-specific diagnostics. |
| 3 | A | Additive DisplayList v2: `PushNode` (6 bytes, nonzero unique pre-order ids from 1), `PopNode`, `DrawText` (1..=256 printable ASCII) with built-in deterministic 5x7 bitmap fallback; v1 bytes/golden unchanged; real font shaping stays D3. |
| 4 | A | Restrict HMI layout to integer px, non-overflow fixed boxes; TS formula mirrors D1 only on that subset; fractional px or overflow fails with 219; add nested TS/D1 exact-number tests and rejection cases. |
| 5 | A | Static scene parity compares roles/nesting/text/supported style fields (fill/stroke/color/fontSize); standard side extracts `text/omnilet-template` blocks by `data-page` then parses compiled web CSS class styles; geometry verified by separate literal oracle/D1 numbers; browser runtime behavior/events explicitly out of scope. |

### Re-review follow-up adjudications (2026-12-25, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | A | HMI CSS parser reuses the shared `classPrefixPolicy`/selector-prefix helper (exported from `codegen/css.ts`) so template classes and CSS selectors share the `omnilet-` prefix; accept only simple `tag`/`.class`/`tag.class` selectors with source-order + class-overrides-tag cascade; reject complex selectors 216. |
| 2 | A | Strict CSS value subset: colors only `#rgb`/`#rrggbb` (no alpha/rgb()/named); `border` only `<int>px solid <hex>` or `border-width` int px + `border-color` hex with width in `1..=min(w,h)`; `font-size` positive integer px; both sides normalize colors to lowercase `#rrggbb` (binary alpha 255), other forms 216/219. |
| 3 | A | Keep `scripts/check_goldens.py` web-only; HMI baselines guarded by compiler vitest + Rust cross-language decode (both `hmi-static-card` and `semantic-nested`); golden tests scrub/isolate `RECORD_GOLDEN`/`OMNILET_SIGNING_KEY`/`OMNILET_SIGNING_KEY_ID` with an env-independence self-check; document guard ownership and future release-gate trigger. |

### Adjudication sources (executed web searches and opened pages, accessed 2026-12-25)

All cards ran web searches before presentation; queries executed across the walk:

- `Rust Cargo.lock commit dependency versions reproducible builds Cargo book`; `skia-safe Rust build requirements prebuilt binary Linux skia-bindings`; `skia-safe Surface Send Sync Rust thread safety raw pointer`
- `LLVM compiler test suite target specific golden tests separate directories shared test fixture best practice`; `TypeScript compiler test baselines per target separate baseline directory compiler testing`
- `compiler target-specific diagnostics unsupported feature stable error codes rustc TypeScript target`; `static code generation unsupported dynamic constructs fail closed compiler diagnostic best practice`
- `render engine display list binary command stream text draw op design Skia Flutter Lynx`; `bitmap font 5x7 deterministic headless renderer golden tests vs font shaping text rendering`
- `taffy rust layout compute_layout rounding flex_shrink default behavior`; `compiler layout engine single source of truth avoid duplicate layout implementation cross language wasm`
- `compiler multi-target semantic equivalence testing shared test fixtures output comparison`; `jsdom does not compute layout getBoundingClientRect playwright browser computed styles testing`
- `Vue scoped CSS compiler template and stylesheet same scope id prefix source of truth`; `compiler CSS class prefix transform template classes and CSS selectors together shared helper`
- `CSS color serialization canonical form computed style rgb hex browser normalization spec`; `CSS border shorthand syntax parser border-width border-style border-color grammar`
- `golden file tests CI gate commit baseline verify environment variables reproducibility compiler`; `snapshot tests environment sensitive deterministic disable env overrides test helper`

Opened/indexed primary pages (caliber: upstream source read unless noted):

- <https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html>; <https://github.com/rust-skia/rust-skia>; <https://docs.rs/skia-safe/latest/skia_safe/>
- <https://docs.rs/taffy/latest/taffy/fn.round_layout.html>; <https://docs.rs/taffy>; <https://github.com/almide/almide/blob/f5e2f138/crates/almide-mir/src/lib.rs>
- <https://github.com/microsoft/TypeScript/blob/main/.github/skills/compiler-and-fourslash-tests/SKILL.md>; <https://discourse.llvm.org/t/rfc-clang-tidy-organize-lit-tests-into-per-check-directories/92918>; <https://docs.rs/insta/1.46.3/insta>
- <https://github.com/flutter/flutter/blob/main/docs/engine/impeller/docs/faq.md>; <https://github.com/martinsbrezauckis/shellx-motion/blob/main/docs/public/rendering.md>; <https://arxiv.org/html/1810.02718v2>
- <https://hew.sh/blog/2026/04/making-the-compiler-fail-closed>; <https://github.com/fictjs/fict/blob/main/docs/diagnostic-codes.md>; <https://arxiv.org/html/2605.15238v2>
- <https://github.com/sveltejs/svelte/blob/4f9a260ab17a9d2a013a72a4bca3bf96947062c0/src/compiler/compile/css/Stylesheet.ts>; <https://vuejs.school/community/blog/scoped-styles-css-modules-and-v-bind-in-sfcs>
- <https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value>; <https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/border>
- <https://vitest.dev/guide/snapshot>; <https://pkg.go.dev/github.com/samibel/graphi@v0.13.0/internal/goldenfile>

Documented-not-read search snippets (not cited as spec): kindatechnical golden-test pages, CSS/jsdom testing blog, refpath text-reproducibility, W3C CSS color serialization issue, Sass color spec, auto-bem, Stellar/Jest snapshot docs.

Open items from the walk: none skipped or deferred. The execution gate was opened 2026-12-25 by the explicit user start instruction; Tasks 1-5 delivered (see header).
