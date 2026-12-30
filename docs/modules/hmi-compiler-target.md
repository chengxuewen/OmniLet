# HMI Compiler Target and DisplayList v2 — Track H D2

**Status**: delivered 2026-12-25 (D55, adjudications 1-5 and re-review 1-3 A); D4 emits DisplayList v3 UTF-8 default-font text and regenerates goldens in [hmi-text.md](hmi-text.md); D5 adds the dynamic template subset and `index.hmi.js` emission in [hmi-dynamic.md](hmi-dynamic.md); D7 adds the normal `input` tag/event rows, dynamic input subset, and Web input key emission in [hmi-input.md](hmi-input.md); Canvas 2D subset (`canvas` tag, `@ready`/`bindready`, pointer bindings, Web canvas handoff) in [hmi-canvas.md](hmi-canvas.md) | **Evidence**: `docs/plans/_archive/track-h-d2-compiler-hmi-target/evidence/d2.log`

D2 adds a static `hmi` compiler target that emits DisplayList v2 binaries,
extends the DisplayList contract and deterministic headless renderer with
structural node ops and ASCII text (built-in 5x7 fallback), and proves static
scene parity against the standard web target on fixed fixtures.

## Compiler target

- `--target hmi` (CLI) / `compileProject({ target: 'hmi' })`; default remains `web`.
- Reuses existing `webTables` via `loadTables(webTables)`; there is no
  HMI-specific rule table and no `g-hmi-*` golden volume. HMI-specific subset
  gates live in `compiler/src/codegen/hmi*.ts`.
- Ingest uses `platform: 'hmi'`; capability gate (`ol:requires`), manifest
  envelope hashing/signing, and page/app TypeScript validation
  (`emitPageJsWeb`/`emitAppEntryJs`, emitted JS validated then discarded) run as
  for web. Any diagnostic fails closed and writes zero files.
- HMI package artifacts are `manifest.json`, `manifest.sig`,
  `omnilet.d.ts`, `omnilet.manifest.json`, and `pages/<page>.hmi.bin` for
  static-only pages or `pages/<page>.hmi.js` for dynamic pages (D5, D7 input
  pages); a page never emits both. `mode` (`dev|prod`) does not alter HMI bytes.

### Static template subset

- Tags map through web tables: `view -> div`, `text -> span`, `button -> button`;
  roles map `div -> box`, `span -> text`, `button -> button`.
- Allowed attributes: static `class`, `ol:requires`. Any dynamic directive
  (`v-if`, `v-for`, `:key`, `:class`, `:style`), interpolations (`{{ }}`), event
  bindings (`@tap`, `click`, `catch*`), or other attributes fail closed.
- Text (D2 rule superseded by D4): trimmed UTF-8 text of 1..=1024 bytes with no
  NUL; NUL or overlong UTF-8 fails with 218. Direct text becomes a semantic text
  child node and is emitted as DisplayList v3 `drawTextV3` with `font: "default"`.

### CSS subset and diagnostics

- Selectors: only simple `tag`, `.class`, or `tag.class`. CSS selectors are
  prefixed through the shared `prefixClasses` helper (`codegen/css.ts`) using
  the same `classPrefixPolicy` as template class rewriting, so `.root` matches
  rewritten `omnilet-root`. Complex selectors (descendant, pseudo, universal,
  id, multiple classes) fail with 216.
- Cascade: source order within the same specificity; class selectors (priority
  1) override tag selectors (priority 0) regardless of order.
- Strict values: colors only `#rgb`/`#rrggbb` normalized to lowercase
  `#rrggbb`; `border` only `<int>px solid <hex>` or `border-width: <int>px` plus
  `border-color: <hex>`; `font-size` positive integer px in 1..=128; lengths integer px or
  rpx where 1rpx = 0.5px at the 375px viewport (`RPX_BASIS = 750`). Other
  declarations/values fail with 216; fractional lengths, negative spacing,
  invalid strokes, and overflow fail with 219.
- Supported declarations: `display: flex`, `flex-direction: row|column`,
  `width`, `height`, `padding`, `gap`, `background-color`, `color`, `font-size`,
  `border`, `border-width`, `border-color`.
- Every non-root element requires explicit positive integer `width`/`height`
  (missing -> 217). Root defaults to the fixed 375 x 667 viewport.
- `color`/`font-size` apply to the element's own direct text child (defaults
  `#000000` / 16). CSS inheritance is not part of the D2 subset.

| Code | Meaning |
|---|---|
| 215 | dynamic directive/interpolation/event or event attribute outside the static HMI target |
| 216 | selector, declaration, attribute, tag, or value outside the static subset |
| 217 | non-root element missing explicit width/height |
| 218 | text not 1..=1024 UTF-8 bytes without NUL |
| 219 | fractional px/rpx, non-positive size, overflow, or invalid stroke width |

### Layout oracle

`codegen/hmi-layout.ts` mirrors D1 `omnilet-hmi-render::layout` only on the
integer-pixel fixed-box flex subset: root at `(0,0)`, parent padding plus
preceding child main-axis extents and gaps, column/row offsets, absolute rects.
It emits pre-order DisplayList ops with deterministic node ids `1..n`
(synthesized text children get ids in pre-order) and a `Clear` white op first;
op count is capped at 65536 and font sizes at 128. D2 emitted v2 `drawText`; D4
emits v3 `drawTextV3` with `font: "default"`, making every HMI golden package a
version-3 binary decodable by the Rust v3 contract ([hmi-text.md](hmi-text.md)).

## DisplayList v2 wire format

Version `2` is additive: `encode` writes version 1 bytes unchanged unless the
op list contains a v2-only op; `decode` accepts versions 1 and 2, and tags 6-8
in a version 1 payload are rejected as `InvalidOp(tag)`. v1 golden bytes are
unchanged.

| Tag | Op | Payload |
|---|---|---|
| 6 | `PushNode { id, role }` | id u32 LE + role u8 (0 box, 1 text, 2 button); 6 bytes total |
| 7 | `PopNode` | none |
| 8 | `DrawText { rect, color, font_size, text }` | rect 4xf32 LE + RGBA 4 bytes + font_size f32 LE + text_len u32 LE + ASCII bytes |

Validation errors add `UnbalancedNode`, `InvalidRole(u8)`, `InvalidText`,
`InvalidNodeId`, `DuplicateNodeId`. Node ids must be nonzero and unique; node
scopes must balance; `DrawText` text is 1..=256 printable ASCII bytes; font size
is finite in `(0, 128]`; rect width/height must be positive. Decode checks text
length before allocation.

D4 adds version 3 with `Op::DrawTextV3` (tag 9: rect, color, font_size,
font_len + ASCII font id, text_len + UTF-8 text) and `InvalidFontId`. v3 text is
1..=1024 UTF-8 bytes without NUL, font id 1..=64 bytes over `[A-Za-z0-9._-]`,
and tag 9 is rejected in v1/v2 payloads; v1/v2 bytes stay unchanged. Full v3
wire/validation rules live in [hmi-text.md](hmi-text.md).

## Headless renderer text fallback

- `font5x7.rs` holds a built-in 5x7 glyph table for printable ASCII
  `0x20..=0x7E` (5-bit row masks, bit 4 = leftmost column).
- `DrawText` scales by `floor(font_size / 7).max(1.0)`, advances `6 * scale`
  per character, and draws each set glyph bit as a `scale x scale` filled pixel
  rect clipped to the `rect`, using the text color with anti-alias off.
- `PushNode`/`PopNode` are drawing no-ops after decode validation. D1 golden
  `d1-headless.png` (`c65c5d52...b650b`) stays byte-identical; D2 golden
  `d2-text.png` sha256 is `7e5d076271904ecafc3b515f85ee3dd7d1d08588bcf278a520736f2607304f10`.

## Static semantic parity

`compiler/src/hmi-semantic.ts` defines canonical `SemNode` / `SemStyle` trees
(`style` fields: `fill`, `stroke`, `color`, `fontSize`; colors lowercase
`#rrggbb`, binary alpha must be 255).

- `extractTemplateBlocks(html)` slices each compiled
  `<script type="text/omnilet-template" data-page="...">` block by `data-page`.
- `snapshotWebPackage(pkgDir)` parses those blocks with `buildTemplateAst` and
  resolves styles from the compiled `pages/<page>/index.css` using the same
  strict selector/value resolver as the HMI target. It reads compiled package
  files, never fixture sources. Direct text becomes a text child node carrying
  `color`/`fontSize`.
- `snapshotHmiBinary(bytes)` decodes versions 2 and 3, builds the node tree
  from `PushNode`/`PopNode`, attaches `FillRect`/`StrokeRect` as element `fill`/
  `stroke`, and attaches `DrawText`/`DrawTextV3` (tag 9 validated for font id
  charset/length and UTF-8 text 1..=1024 without NUL) as text-child `text` +
  `color` + `fontSize`. Orphan draw ops, non-255 alpha, unknown roles, tag 9 in
  version 2, unbalanced scopes, truncation, and trailing bytes throw.
- Parity fixtures `semantic-card` and `semantic-nested` compile to both targets
  and compare equal; planted-bad text/role/style mutations fail. Geometry is
  verified separately by `compiler/src/hmi-layout.test.ts` against literal D1
  numbers. Browser runtime behavior/events are explicitly not compared.

## Golden guard ownership

- `scripts/check_goldens.py` remains web-only and untouched
  (`counter-web-dev` baseline).
- HMI baselines `compiler/tests/golden-output/hmi-static-card-dev/` and
  `semantic-nested-dev/` are guarded by compiler vitest snapshots plus Rust
  cross-language decode in
  `crates/omnilet-displaylist/tests/compiler_golden.rs`.
- Golden compile tests scrub/isolate `RECORD_GOLDEN`, `OMNILET_SIGNING_KEY`, and
  `OMNILET_SIGNING_KEY_ID` (with an env-independence self-check) before
  compiling with the repo's TEST-ONLY `dev-1` signing key.
- Future trigger: when an HMI package enters a release artifact or release
  acceptance gate, add the HMI baseline to `check_goldens.py`/release-gate in a
  separate task.

## Commands and measured results (2026-12-25, D4 current)

```bash
pixi run cargo test -p omnilet-displaylist      # 33 tests (contract 12, v1_compat 4, v2_contract 9, v3_contract 6, compiler_golden 2)
pixi run cargo test -p omnilet-hmi-render       # 47 tests (D4 adds font_preflight 1, font_shaping 6, compiler_v3 1, renderer_v3 6)
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run pnpm --dir compiler test               # 241 tests (26 files)
pixi run test-unit
pixi run ci-all                                 # 23/23 checks green
pixi run accept-mvp                             # pass
```

Golden hashes after D4:

- `crates/omnilet-hmi-render/tests/golden/d2-text.png` (unchanged):
  `7e5d076271904ecafc3b515f85ee3dd7d1d08588bcf278a520736f2607304f10`
- `compiler/tests/golden-output/hmi-static-card-dev/pages/index/index.hmi.bin`:
  `4edcb349b58e4dbd961a36f75ca7adc8f1d150c9e4668c3077a31231d015ad44`
- `compiler/tests/golden-output/semantic-nested-dev/pages/index/index.hmi.bin`:
  `7b79d811097462cc17df2359abb3c02d5d8365428d49ffa560e2b583a3f117ca`
- New D4 goldens: `d4-multilingual.png`
  `651648f3602ef69ac61e51958d9c49270a40b5d7acf5f4589f485848f92dd0e1`,
  `d4-compiler-card.png`
  `720b47e50f0003347248be9a68c45aefdb96054841ba1d1e470c172eaedd937a`.
- D7 current counts: compiler 267 tests in 31 files (D7 adds input subset,
  DOM adapter, Web/HMI parity tests and row goldens g031-g035); D1-D6 goldens
  remain unchanged and the D7 shared parity golden is documented in
  [hmi-input.md](hmi-input.md).

Tool versions: rustc/cargo 1.97.1, node 26.10.0, pnpm 11.24.0, pixi 0.77.1.

## Non-goals (D55 / adjudications)

- Dynamic template semantics, runtime state/patch delivery, events/hit dispatch,
  and script execution in HMI mode land in D5 ([hmi-dynamic.md](hmi-dynamic.md));
  D7 input subset/event aliases/validation land in [hmi-input.md](hmi-input.md);
  non-X11 hosts, components/slots, dynamic `:class`/`:style`, `textarea`/
  `select`/`checkbox`/`radio`/`v-model`, input types/maxlength, and performance
  thresholds remain out of scope.
- Real font loading/shaping/multilingual text (landed in D4, see
  [hmi-text.md](hmi-text.md)) and local WebView OSR presentation (WPE/WebView2
  Composition remain blocked).
- CSS beyond the integer-px non-overflow fixed-box flex subset; percent/auto
  sizing, fractional pixels, margins, wrapping, grid, transforms, animations,
  pseudo-classes, and CSS inheritance.
- Changing web target artifacts or web golden bytes, existing diagnostic
  wording for codes below 215, or the frozen `Renderer` three ops.
- `scripts/check_goldens.py` coverage of HMI baselines (separate trigger above).

## HMI gallery example (2026-12-28)
- `examples/hmi-gallery` is the same-source dual-target gallery project
  (7 sections: layout/text/buttons/lists/state/input/updates) compiled with
  the existing shared template/CSS/script subset to both web and HMI outputs
  with zero diagnostics and deterministic artifacts; no new compiler rules,
  opcodes, goldens or CSS/template capabilities were added.
- Added compiler test `compiler/tests/gallery-project.test.ts` (dual-target
  artifacts + deterministic build) and browser spec `tests/browser/gallery.spec.ts`;
  compiler tests now 269 (baseline 267 + 2). Existing fixture goldens unchanged.

## Web presentation reset and native parity gate (2026-12-28)
- Every web package shell (`compiler/src/codegen/html.ts`) carries a fixed reset:
  `html, body { margin:0; padding:0; width:100%; height:100%; overflow:hidden; background:#fff; }`,
  `*, *::before, *::after { box-sizing:border-box; }`,
  `body { font-family:"Noto Sans CJK SC","Noto Sans",sans-serif; line-height:1.3; }`,
  `#app { width:100%; height:100%; }`, and
  `button, input { font:inherit; margin:0; border:0; padding:0; background:transparent; color:inherit; text-align:left; outline:none; appearance:none; -webkit-appearance:none; }` (controls inherit the 1.3 line-height).
  This matches the HMI host contract: zero body margin, width/height border-box,
  left-aligned unstyled controls, and the bundled Noto Sans CJK SC family.
- Text inside padded nodes is inset by the node padding on both sides: HMI
  static (`compiler/src/codegen/hmi-layout.ts`) and dynamic
  (`crates/omnilet-hmi-render/src/dynamic.rs`) draw `DrawTextV3` in the padding
  content rect, matching the Web content box (`padding` adds 10/12px text inset
  instead of pinning button labels to the top-left corner).
- The shared `border: <n>px solid <hex>` shorthand is emitted in web CSS as
  `box-shadow: inset 0 0 0 <n>px <hex>` (`compiler/src/codegen/css.ts`). The HMI
  renderer draws `border` inside width/height without consuming padding space;
  an inset shadow preserves the same child geometry and visual stroke in Chromium.
- Automated contracts:
  - unit: `compiler/src/codegen/html.test.ts` (reset pins), `compiler/src/codegen/css.test.ts` (border mapping, 2 tests), `compiler/src/codegen.test.ts` and `compiler/src/golden-whitelist.test.ts` (updated measured web goldens);
  - E2E Chromium: `compiler/tests/browser/gallery.spec.ts` asserts reset computed styles, exact geometry (`root`/`menu`/`section`/`box-a`/`box-b`), zero overflow, and all section/input behaviors;
  - gate: `pixi run gate-gallery-parity` (`scripts/gallery_parity.py`) compiles both targets and compares native `DynamicSession` boxes/styles (`crates/omnilet-gallery/examples/layout_dump.rs`) against real Chromium computed boxes/styles (`compiler/tests/browser/gallery_web_layout.mjs`) across all 7 sections / 144 nodes: geometry tolerance <=1px, `text_rect` tolerance <=1px (catches padded text being pinned top-left), exact text/colors/borders/font-size, and full-frame pixel equality >=95% per section. Planted-red proofs: removing the reset fails with `layout.rect[0]: native=0 web=8`; dropping the native text padding inset fails with `text_rect[0]: native=16 web=26`; with both fixes it prints `GALLERY_PARITY ok sections=7 nodes=144 pixel_min=98.42% ...` (measured layout 98.91%, text 98.42%, buttons 99.12%, lists 99.14%, state 99.03%, input 99.01%, updates 99.12%; residual diff is glyph antialias only). Interactive-state regression uses the same gate across 10 fresh-session/page states (`buttons-increment`, `buttons-echo`, `buttons-reset`, `lists-add-toggle`, `state-reactive-ref`, `state-reset`, `input-focused`, `input-edited`, `updates-tick`, `updates-reset`): exact leaf markers/absent leaves, geometry/text_rect <=1px, exact text/colors/borders/font-size plus normalized `outline_width`/`outline_color` (Native 0/null), and full-frame pixel equality >=95% with native caret `mask_rects` excluded from both frames (`input-focused` non-empty mask; other states empty; Web screenshots `animations: 'disabled'`, `caret: 'hide'`). Measured `GALLERY_PARITY ok sections=7 nodes=144 states=10 state_nodes=202 pixel_min=98.42% state_pixel_min=98.98% ...`; planted-red state proofs: padding shift fails `state:buttons-increment/box:''[1]/box:''[1]/box:''[1]/button:'Increment'[0].text_rect[0]: native=224 web=232`; outline-only shift fails `outline_width: native=0 web=2` and `outline_color: native=None web='#ff0000'` while pixel diff stays under 5%.


## Canvas 2D subset (D68-D72)

`<canvas>` is a valid dynamic-template tag with `@ready="method"` / `bindready` and canvas-only pointer bindings (`@pointerenter`, `@pointerleave`, `@pointerdown`, `@pointermove`, `@pointerup` and `bindpointer*`). The compiler emits `__omniletCanvasFor(uid, handler, width, height)` for Native and `data-omnilet-canvas-ready` / `data-canvas-key` / `data-omnilet-pointer-*` attributes for Web; see [hmi-canvas.md](hmi-canvas.md).
