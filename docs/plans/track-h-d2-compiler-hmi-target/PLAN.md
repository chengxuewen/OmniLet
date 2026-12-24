# Track H D2 — Compiler HMI Target and Shared Semantic Fixtures Implementation Plan

> Status: ⏳ planned | opened 2026-12-24 | execution gate: **NOT opened** — nothing below runs until the user says go; proposed contract/scope decisions require adjudication before the gate opens.
> Goal: add an `hmi` compiler target that emits validated DisplayList v2 binaries for a static template/style subset, extend DisplayList/headless rendering with structural node ops and deterministic ASCII text, and prove shared semantic parity against the standard web target on fixed fixtures.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened with Task D1 only; D2 is the next round; new DisplayList ops need a new version or later ruling; text shaping/wgpu/lifecycle slots remain D3/later); anchors D3 (DisplayList mapping), D5 (table-driven compiler + lite flavor), D9 (file override routing), D28 (plan shape), D33/C4 (English-only), D51 (B/C/D positioning). Round-planning instruction: user, 2026-12-24.
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D Task D2 (depends on delivered D1 `docs/plans/_archive/track-h-displaylist-v1/PLAN.md`).
> Proposed decisions (to walk one by one before gate): static-only HMI subset with diagnostic codes 215/216/217; DisplayList v2 adding PushNode/PopNode/DrawText with deterministic built-in 5x7 ASCII text and v1 compatibility; TypeScript fixed-box flex layout mirroring D1 rules; semantic parity defined as normalized role/text tree + literal geometry oracle + cross-language golden binary decode.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); no circled-number glyphs (C2). Product diagnostic copy in `compiler/src/diag.ts` / new HMI diagnostics may stay Chinese only under the existing product-data class; docs/tests remain English.
- Never weaken, skip, or bypass a gate (always-on constraint 2); evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12).
- Cargo manifest changes ship with `Cargo.lock`; TypeScript changes ship with `pnpm-lock.yaml` if dependencies change (none planned).
- DisplayList v1 decode/encode bytes and the existing D1 golden PNG remain unchanged; v2 is additive and selected only when a v2-only op is present.
- Frozen `Renderer` three ops (`attach`, `submit`, `report_damage`) do not change; structural node ops are validated by decode and are drawing no-ops; lifecycle extension slots stay D3.
- HMI target is static-only in D2: no `v-if`, `v-for`, interpolation, event attributes, or script-driven state computation; unsupported constructs fail closed with diagnostics, never silently dropped.
- HMI layout is the fixed-box subset mirroring D1 `omnilet-hmi-render::layout` rules (explicit px/rpx sizes, flex row/column, padding, gap); no percent/auto sizing, margins, wrapping, or text shaping.
- Text in D2 is ASCII printable (0x20..=0x7E) rendered by the deterministic 5x7 bitmap fallback; real fonts/shaping and wgpu presentation are D3 (or a later ruling).
- HMI viewport is fixed at 375 x 667 px (`HMI_VIEWPORT`); `rpx` conversion reuses `RPX_BASIS` (1rpx = 0.5px at 375 width, D22 card 3).
- Existing web target artifacts and `compiler/tests/golden-output/counter-web-dev/` bytes stay unchanged; all existing web tests stay green.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- T4 real-device sampling stays pending/unverified; D2 changes no MVP checklist entry or `accept-mvp` manifest status.

## Review Focus

1. **DisplayList v2 breaks v1 consumers or accepts malformed structural/text payloads** — v1 bytes/golden must stay identical; v2 node stack balance, role range, text length/ASCII, font bounds and finite geometry must fail with typed errors before allocation; pinned by `crates/omnilet-displaylist/tests/v2_contract.rs` and `tests/v1_compat.rs`.
2. **Compiler silently drops dynamic or unsupported constructs** — `v-if`, `v-for`, `{{ }}`, events, unsupported CSS declarations/selectors, or missing fixed sizes must fail closed with codes 215/216/217 and zero emitted package files; pinned by `compiler/src/hmi-target.test.ts`.
3. **TS layout drifts from D1 Rust layout or is non-deterministic** — the same fixture tree must produce identical rects and pre-order ops via the TS layout oracle and the D1 Rust `layout_tree` numbers; two HMI compiles must produce byte-identical packages; pinned by `compiler/src/hmi-layout.test.ts` and cross-language decode `crates/omnilet-displaylist/tests/compiler_golden.rs`.
4. **Semantic parity suite can pass vacuously** — normalized trees must include roles, nesting, text order/content and fail on a planted one-text/one-role mismatch; standard-side extraction must read the compiled web artifact, not the source template; pinned by `compiler/src/hmi-parity.test.ts` planted-bad cases.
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
  - `DisplayListError` gains: `UnbalancedNode`, `InvalidRole(u8)`, `InvalidText`
  - version selection: `encode` writes version 2 iff the op list contains `PushNode`, `PopNode`, or `DrawText`; otherwise it writes version 1 bytes exactly as today; `decode` accepts versions 1 and 2 and returns the same `DisplayList` shape.

Wire layout for v2 (same 18-byte header with version field = 2): tag `6` = `PushNode { id: u32 LE, role: u8 }` (13 bytes total); tag `7` = `PopNode` (1 byte); tag `8` = `DrawText { rect: 4 x f32 LE, color: 4 x u8, font_size: f32 LE, text_len: u32 LE, text: text_len UTF-8 bytes }`. Validation: role byte in `{0,1,2}` else `InvalidRole`; node push/pop balanced with no pop at depth zero else `UnbalancedNode`; `DrawText` text length in `1..=256`, every byte printable ASCII `0x20..=0x7E` else `InvalidText`; finite rect/size, `rect.width > 0`, `rect.height > 0`, finite `font_size` in `(0, 128]` else `InvalidNumber`/`InvalidBounds`; version 1 payloads containing tags 6-8 reject as `InvalidOp(tag)`.

- [ ] **Step 1: Write failing v1 compatibility and v2 contract tests**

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

Also add: `v1_decode_rejects_v2_only_tags`, `v2_rejects_unbalanced_nodes`, `v2_rejects_invalid_role_and_text` (empty, control byte, non-ASCII, 257 bytes), `v2_rejects_bad_font_size_and_rect`, `v2_rejects_every_truncation`, `v2_rejects_trailing_bytes`.

- [ ] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-displaylist`
Expected: FAIL — new variants/constants do not exist yet.

- [ ] **Step 3: Implement v2 encode/decode and validation**

Keep the v1 byte writer path unchanged for lists without v2 ops; add a single `contains_v2_op` version selector, v2 header version, tag arms, text length check before allocation (`text_len <= 256`), and extend shared validation with node-stack depth. Update body comments and keep zero dependencies.

- [ ] **Step 4: Run it and watch it pass**

Run: `pixi run cargo test -p omnilet-displaylist` and `pixi run cargo clippy -p omnilet-displaylist --all-targets -- -D warnings`
Expected: PASS — all v1 + v2 contract tests green, clippy clean.

- [ ] **Step 5: Commit**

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

- [ ] **Step 1: Write failing v2 renderer tests**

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

- [ ] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-hmi-render renderer_v2`
Expected: FAIL — v2 ops unhandled / golden missing.

- [ ] **Step 3: Implement `font5x7.rs` and renderer op handling**

Add the 5x7 glyph table for printable ASCII as `const` arrays (or a match with row masks); render `DrawText` with `canvas.save()`, `clip_rect(rect)`, filled rectangles via existing `FillRect` paint style (anti-alias off), `canvas.restore()`. Keep all Skia objects local to `submit` (Send invariant).

- [ ] **Step 4: Generate the v2 golden once, remove the writer, and verify**

Run `pixi run cargo test -p omnilet-hmi-render` (write golden once via a temporary writer as in D1 Task 3, remove the writer), then rerun and `pixi run cargo clippy --workspace --all-targets -- -D warnings`.
Expected: PASS — all D1 renderer tests unchanged + v2 tests green; clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-render
git commit -m "feat(hmi): render DisplayList v2 ASCII text deterministically"
```

---

### Task 3: Compiler `hmi` target for the static subset

**Files:**
- Create: `compiler/rules/hmi.ts`
- Create: `compiler/src/codegen/displaylist.ts`
- Create: `compiler/src/codegen/hmi-layout.ts`
- Create: `compiler/src/codegen/hmi.ts`
- Modify: `compiler/src/compileProject.ts`
- Modify: `compiler/src/cli.ts`
- Modify: `compiler/src/diag.ts`
- Create: `compiler/src/hmi-layout.test.ts`
- Create: `compiler/src/hmi-target.test.ts`
- Create: `compiler/tests/fixtures/hmi-static-card/{app.json,pages/index/index.html,pages/index/index.ts,pages/index/index.css,pages/index/index.json}`
- Create: `compiler/tests/golden-output/hmi-static-card-dev/...` (generated baseline)

**Interfaces:**
- Consumes: existing `ingest(root, { platform: 'hmi' })`, `buildTemplateAst`, `loadTables`/`webTables` validation behavior, `emitManifest`, `emitManifestEnvelope`, `emitManifestSignature`, `emitDts`, `loadCapabilities`/`checkCapabilities`, `RPX_BASIS`.
- Produces:
  - `export type CompileTarget = 'web' | 'hmi'`; `parseArgs` accepts `--target hmi` and rejects others with `--target takes web|hmi (got '<v>')`; `compileProject` defaults target to `'web'`.
  - `compiler/rules/hmi.ts` exports `hmiTables: RawTableSet` with the same DSL vocabulary rows as `webTables` using golden namespace `g-hmi-*` (validated through `loadTables`; no new tag/directive/event vocabulary).
  - `compiler/src/codegen/displaylist.ts` exports `HMI_MAGIC = 'OMDL'`, `HMI_VERSION = 2`, `NodeRole` values `Box=0, Text=1, Button=2`, and `encodeDisplayListV2(list): Buffer` (TS mirror of Task 1 wire format; floats little-endian f32; text UTF-8 length-prefixed; deterministic byte output).
  - `compiler/src/codegen/hmi-layout.ts` exports `HMI_VIEWPORT = { width: 375, height: 667 }`, `HmiStyle` (fixed px width/height, flexDirection `'row'|'column'`, padding, gap, fill?, stroke?, textColor?, fontSize), `HmiNode` (`role`, `id?`, `style`, `text?`, `children`), and `layoutHmi(root: HmiNode, viewport) -> { ops: HmiOp[], hits: Array<{id:number,x:number,y:number,width:number,height:number}> }` mirroring D1 rules: pre-order `PushNode`/fill/stroke/`DrawText`/children/`PopNode`, fixed width/height required, padding/gap non-negative finite, row/column flex with taffy-equivalent arithmetic for fixed boxes.
  - `compiler/src/codegen/hmi.ts` exports `compileHmiPage(page, tables, diagnostics) -> { file: string, bytes: Buffer } | null`: runs template parse + rewrite with `hmiTables`, rejects dynamic directives/interps/events with diagnostic `215`, parses CSS with postcss and accepts only class/tag selectors (existing style whitelist) + declarations `display`, `flex-direction`, `width`, `height`, `padding`, `gap`, `background-color`, `color`, `font-size`, `border`, `border-width`, `border-color` with fixed `px`/`rpx` lengths (else `216`), requires explicit positive `width`/`height` for every element except the root (root defaults to `HMI_VIEWPORT` when absent; else `217`), maps rewritten `div`/`span`/`button` to `Box`/`Text`/`Button` roles and text/interpolation-free text nodes to `Text` children with `DrawText`; emits `pages/<name>.hmi.bin` containing version 2 DisplayList with header sized `HMI_VIEWPORT` (or root style size).
  - `compileProject` with target `hmi` writes exactly: `manifest.json`, `manifest.sig`, `omnilet.manifest.json`, `omnilet.d.ts`, `pages/<page>.hmi.bin` (sorted artifacts); no JS/CSS/HTML/runtime vendor; any diagnostic sets `ok=false` and writes zero files; capabilities gate and manifest signing run as for web; `mode` does not alter bytes.
  - New diagnostics in `diag.ts`: `215` dynamic construct not supported by static HMI target; `216` HMI style/selector/declaration outside static subset; `217` HMI element missing explicit width/height; each gets a hint with the replacement.

- [ ] **Step 1: Write failing HMI target and layout tests**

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

Also add: golden snapshot of the fixture (checked-in hex/bytes); `rejects dynamic constructs` (`v-if`, `v-for`, `{{count}}`, `@tap`) -> `[215]`, zero files; `rejects unsupported css` (percent width, margin, id selector, `transform`) -> `[216]`; `rejects missing explicit size` -> `[217]`; `layout matches D1 fixture numbers` (`hmi-layout.test.ts` asserts the D1 320x240 row/column fixture geometry `(8,8,304,40)`, `(8,56,304,40)`, `(8,56,100,40)`, `(112,56,150,40)` and pre-order ops); `CLI accepts --target hmi and rejects unknown target`.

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

Fixture CSS (exact): `.root { display: flex; flex-direction: column; width: 375px; height: 667px; padding: 8px; gap: 8px; background-color: #f0f0f0; }` plus fixed px sizes/colors/font-size/border for header/row/a/b/action.

- [ ] **Step 2: Run it and watch it fail**

Run: `pixi run pnpm --dir compiler exec vitest run src/hmi-layout.test.ts src/hmi-target.test.ts`
Expected: FAIL — target `hmi` and modules do not exist.

- [ ] **Step 3: Implement target tables, layout, encoder, and compileProject branch**

Add `hmiTables` (copy `webTables` vocabulary with `g-hmi-` golden ids; `styleRules` rpx->px/class prefix same), implement TS layout with the same arithmetic as D1 (fixed boxes only: column/row offsets accumulate padding + gap in child order), implement v2 binary writer (header/ops exactly as Task 1), parse CSS with postcss and build style maps by class/tag, walk `OutNode` to `HmiNode`, reject unknown shapes, emit package files via existing manifest envelope/signature helpers. Keep `compileProject` web path byte-identical and target branch inside one small helper.

- [ ] **Step 4: Record the HMI golden, then verify green**

Generate `compiler/tests/golden-output/hmi-static-card-dev/` from a clean compile (deterministic files incl. `manifest.sig` with the TEST-ONLY dev-1 key), rerun `pixi run pnpm --dir compiler exec vitest run src/hmi-layout.test.ts src/hmi-target.test.ts src/d51-cleanup.test.ts src/golden-whitelist.test.ts src/same-source.test.ts`, and `pixi run pnpm --dir compiler test`.
Expected: PASS — new HMI tests green; all existing compiler tests remain green; no web golden byte changes.

- [ ] **Step 5: Commit**

```bash
git add compiler/src compiler/rules compiler/tests/fixtures/hmi-static-card compiler/tests/golden-output/hmi-static-card-dev
git commit -m "feat(compiler): add static HMI target emitting DisplayList v2"
```

---

### Task 4: Shared semantic parity suite and cross-language golden decode

**Files:**
- Create: `compiler/src/hmi-semantic.ts`
- Create: `compiler/src/hmi-parity.test.ts`
- Create: `compiler/tests/fixtures/semantic-card/...` and `compiler/tests/fixtures/semantic-nested/...` (static templates + CSS, same-shape two-page/additional fixtures)
- Create: `crates/omnilet-displaylist/tests/compiler_golden.rs`

**Interfaces:**
- Consumes: Task 1 DisplayList v2 decoder semantics; Task 2 renderer; Task 3 `compileProject({target:'hmi'|'web'})` and v2 binary layout.
- Produces:
  - `compiler/src/hmi-semantic.ts` exports `type SemNode = { role: 'box'|'text'|'button'; text?: string; children: SemNode[] }`, `snapshotWebPackage(pkgDir: string): SemNode[]` (reads compiled `index.html` `text/omnilet-template` blocks via `buildTemplateAst`/walk; maps `div`->box, `span`->text, `button`->button; direct text becomes a text child; ignores comments/whitespace), and `snapshotHmiBinary(bytes: Buffer): SemNode[]` (parses v2 header/ops, builds tree from `PushNode`/`PopNode`/`DrawText`; text role node's `text` is the DrawText text; asserts no orphan DrawText). Both return canonical JSON-serializable trees with stable order.
  - `compiler/src/hmi-parity.test.ts` compiles each fixture to both targets, reads outputs from disk, asserts `snapshotHmiBinary(hmiBytes)` equals `snapshotWebPackage(webDir)`; asserts HMI package has no unexpected artifacts; planted-bad cases mutate one text/role and must fail; asserts HMI binary golden bytes match checked-in baseline after both compiles.
  - `crates/omnilet-displaylist/tests/compiler_golden.rs` uses `include_bytes!("../../../compiler/tests/golden-output/hmi-static-card-dev/pages/index/index.hmi.bin")`, decodes with v2 `decode`, asserts header version 2, width 375, height 667, expected node roles/text (`Static Card`, `+1`), and balanced node stack.

`semantic-card` template CSS must use the D2 static subset (fixed px/rpx sizes, flex row/column, padding/gap, colors, border, font-size); `semantic-nested` adds three-level nesting and a row with gap to catch geometry/order drift.

- [ ] **Step 1: Write failing parity and cross-language tests**

```ts
it('HMI and web targets produce the same semantic tree for semantic-card', async () => {
  const hmi = await compileProject({ root: CARD, outDir: hmiDir, target: 'hmi', appId: 'dev.omnilet.card' })
  const web = await compileProject({ root: CARD, outDir: webDir, target: 'web', appId: 'dev.omnilet.card' })
  expect([...hmi.diagnostics, ...web.diagnostics]).toEqual([])
  const hmiBytes = readFileSync(join(hmiDir, 'pages/index/index.hmi.bin'))
  expect(snapshotHmiBinary(hmiBytes)).toEqual(snapshotWebPackage(webDir))
})
```

Add planted-bad tests: mutate decoded text/role from HMI snapshot -> `expect(...).not.toEqual`; assert standard snapshot comes from `webDir/index.html` (not fixture source) by planting a changed template in compiled output or checking source-independence; add cross-language Rust test as above.

- [ ] **Step 2: Run it and watch it fail**

Run: `pixi run pnpm --dir compiler exec vitest run src/hmi-parity.test.ts`; `pixi run cargo test -p omnilet-displaylist compiler_golden`
Expected: FAIL — modules/golden decode not present.

- [ ] **Step 3: Implement semantic snapshots and parity tests**

Implement structural snapshots without reusing target-specific emitters; reject malformed HMI binaries with explicit test errors; keep text whitespace normalization identical (trim leading/trailing, collapse inter-element whitespace to nothing per `condense` parse). Add golden binary path checks.

- [ ] **Step 4: Run it and watch it pass**

Run: `pixi run pnpm --dir compiler exec vitest run src/hmi-parity.test.ts`; `pixi run cargo test -p omnilet-displaylist`; `pixi run pnpm --dir compiler test`; `pixi run cargo clippy --workspace --all-targets -- -D warnings`
Expected: PASS — parity fixtures green, golden binary decodes in Rust, all existing tests green.

- [ ] **Step 5: Commit**

```bash
git add compiler/src/hmi-semantic.ts compiler/src/hmi-parity.test.ts compiler/tests/fixtures/semantic-card compiler/tests/fixtures/semantic-nested compiler/tests/golden-output crates/omnilet-displaylist/tests/compiler_golden.rs
git commit -m "test(hmi): add web-hmi semantic parity and golden binary decode"
```

---

### Task 5: Module doc, evidence log, and closeout

**Files:**
- Create: `docs/modules/hmi-compiler-target.md`
- Modify: `docs/modules/README.md`
- Create: `docs/plans/track-h-d2-compiler-hmi-target/evidence/d2.log`
- Modify: `docs/plans/track-h-d2-compiler-hmi-target/PLAN.md`
- Modify: `docs/plans/README.md`
- Modify: `docs/plans/mvp-long-range/PLAN.md` (Task D2 outcome)
- Modify: `.agents/memorys/status.md`

**Interfaces:**
- Consumes: Tasks 1-4 crate/compiler artifacts, golden bytes, parity tests; D28/D55 closeout rules.
- Produces: living module doc with HMI target subset, diagnostics 215/216/217, wire v2 op table, semantic snapshot shape, commands, explicit non-goals; tracked `evidence/d2.log` with actual outputs and golden hashes.

- [ ] **Step 1: Run the full verification set and record actual output**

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

- [ ] **Step 2: Write module doc and sync index/status**

Write `docs/modules/hmi-compiler-target.md`, add its row to `docs/modules/README.md`, flip `docs/plans/README.md` row to `✅ delivered` only after all tasks are ticked, update `docs/plans/mvp-long-range/PLAN.md` Task D2 outcome with evidence path, and update `.agents/memorys/status.md` with measured counts.

- [ ] **Step 3: Archive and verify gates**

Run `git mv docs/plans/track-h-d2-compiler-hmi-target docs/plans/_archive/track-h-d2-compiler-hmi-target` after updating links, then `pixi run agent-sync`, `pixi run ci-all`, `pixi run accept-mvp` (must remain `pass`), and `git status --short` clean after commit.

- [ ] **Step 4: Final commit**

```bash
git add compiler crates docs/modules docs/plans .agents/memorys Cargo.lock AGENTS.md
git commit -m "docs(hmi): close Track H D2 compiler HMI target round"
```

---

## Non-goals (D55 / D2-proposed)

- Dynamic template semantics (`v-if`, `v-for`, interpolation), runtime state/patch delivery, events/hit dispatch, or script execution in HMI mode.
- Real font loading/shaping/multilingual text and wgpu/windowed/OSR presentation (D3 or later ruling).
- CSS beyond the fixed-px flex subset (percent/auto sizing, margins, wrapping, grid, transforms, animations, pseudo-classes).
- Changing the web target artifacts, compiler diagnostic wording contract for existing codes, or the frozen `Renderer` three ops.
- MVP checklist/evidence status changes; T4 real-device sampling stays pending/unverified.
- Performance claims/thresholds; A1 remains record-only evidence.

## Adjudication record (pending)

No cards have been walked for D2 yet. The proposed decisions in the header are the walk list; the execution gate stays **NOT opened** until the user adjudicates them (expected next step: expert-panel review then one-by-one adjudication, mirroring D1).
