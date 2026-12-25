# HMI Text — Track H D4 (real fonts, shaping, and multilingual text)

**Status**: delivered 2026-12-25 (D55 Track H; adjudications 1-5 A/A/C/A/A); D5 reuses the bundled default font in dynamic layout with no font-contract change — see [hmi-dynamic.md](hmi-dynamic.md) | **Evidence**: `docs/plans/_archive/track-h-d4-font-shaping/evidence/d4.log`

D4 replaces the placeholder 5x7-only text path on the HMI track with a real
font pipeline: additive DisplayList v3 styled UTF-8 text, a bundled pinned
Open Font License default font plus explicit caller-registered fonts (no system
font discovery), cosmic-text shaping over an explicit font database, and Skia
CPU raster glyph drawing. The compiler HMI target emits v3 text and the host
presentation path carries it through wgpu and the fixed Linux X11 smoke.

## DisplayList v3 wire addition

`crates/omnilet-displaylist` keeps v1/v2 bytes unchanged and adds
`VERSION_V3 = 3`, `MAX_FONT_ID_BYTES = 64`, `MAX_V3_TEXT_BYTES = 1024`, and
`DEFAULT_FONT_ID = "default"`.

- `Op::DrawTextV3 { rect, color, font_size, font, text }` uses wire tag 9.
- Payload after tag: rect (4 x f32 LE), color (4 RGBA bytes), font_size (f32
  LE), font_len (u32 LE) + ASCII font id bytes, text_len (u32 LE) + UTF-8 text
  bytes.
- Version selection: any v3 op selects version 3; otherwise v2 when v2-only ops
  exist; otherwise v1. Decode accepts versions 1, 2, and 3; tags 6-8 require
  version >= 2; tag 9 requires version 3 and is rejected in v1/v2 payloads.
- Validation: font id 1..=64 bytes over `[A-Za-z0-9._-]`
  (`is_valid_font_id`, `DisplayListError::InvalidFontId`); v3 text 1..=1024
  UTF-8 bytes with no NUL (`InvalidText`); rect finite with positive
  width/height; `font_size` finite in `(0, 128]`. Decode validates lengths before
  allocation.
- v2 `DrawText` remains the legacy 5x7 ASCII fallback and is still accepted in
  mixed v2/v3 lists; existing D1/D2 golden bytes are unchanged.
- `accessibility::snapshot` treats `DrawTextV3` like `DrawText` for subtree
  bounds union and top-frame text concatenation.

## Bundled default font and explicit font policy

- Asset: `crates/omnilet-hmi-render/assets/fonts/NotoSansCJKsc-Regular.otf`
  (CFF OpenType, 16,437,364 bytes, sha256
  `2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b`), from
  `googlefonts/noto-cjk` main `Sans/OTF/SimplifiedChinese/NotoSansCJKsc-Regular.otf`.
- License: SIL Open Font License 1.1 at
  `crates/omnilet-hmi-render/assets/fonts/LICENSE-NotoSansCJK.txt` (sha256
  `6a73f9541c2de74158c0e7cf6b0a58ef774f5a780bf191f2d7ec9cc53efe2bf2`).
- No system font discovery: shaping builds an explicit `fontdb::Database::new()`
  containing only bundled/explicitly registered bytes; `load_system_fonts()` is
  never called. Explicit fonts are registered by id through renderer/host APIs.
- `FontRegistry` (`crates/omnilet-hmi-render/src/font.rs`) starts with the
  bundled font under `"default"`; `register(id, data)` rejects invalid ids,
  duplicates, and unparseable font data without mutating the registry;
  `contains` reports registrations. `FontRegistry` is `Send`.

## Shaping and Skia glyph drawing

- Pinned dependencies: `cosmic-text =0.19.0`, `fontdb =0.23.0` (cosmic-text's
  font database type), `skia-safe =0.159.0`.
- `shape_text(registry, font, text, font_size, max_width)` requires a registered
  font id (`FontError::UnknownFont` otherwise), uses
  `FontSystem::new_with_locale_and_db` with only registered faces, metrics
  `(font_size, font_size * 1.2)`, buffer width `max_width`, and `Shaping::Advanced`
  with a registered family name. It returns `ShapedGlyph { font, glyph_id, x, y,
  font_size }` with finite positions relative to the text box plus
  `ShapedText { glyphs, width, height }`; empty text yields zero size. Repeated
  calls are deterministic.
- `rasterize_with_fonts` / `HeadlessRenderer::with_fonts` render `DrawTextV3` by
  shaping with the registry, clipping to the op rect, and drawing positioned
  glyphs on the existing Skia raster N32 surface with anti-alias enabled.
  `FontMgr::custom_empty()` (falling back to `FontMgr::empty()`) builds
  typefaces from registry bytes without scanning system fonts. `rasterize` and
  `HeadlessRenderer::new` use a fresh default registry; v1/v2 rendering is
  byte-identical to D1/D2.
- Errors map to `RenderError::CommandsRejected("text font unknown")` for unknown
  ids and `RenderError::CommandsRejected("text shaping failed")` for other
  shaping failures.

## Compiler HMI target v3 emission

- `compiler/src/codegen/displaylist.ts` exports `DisplayList`, `encodeDisplayList`,
  `drawTextV3`, `HMI_VERSION_V1/V2/V3`, `HMI_MAX_FONT_ID_BYTES = 64`,
  `HMI_MAX_TEXT_BYTES = 1024`, and `HMI_DEFAULT_FONT_ID = "default"`. It
  reproduces v1/v2 bytes exactly, writes tag 9 for `drawTextV3`, selects the
  version by the matrix above, and rejects invalid font ids/text deterministically.
- `hmi-layout.ts` emits `drawTextV3` with `font: "default"` for every text node.
  `hmi.ts` accepts trimmed UTF-8 text of 1..=1024 bytes with no NUL; NUL or
  oversized UTF-8 fails with diagnostic 218 (message/hint updated in `diag.ts`).
- `hmi-semantic.ts` accepts DisplayList versions 2 and 3; tag 9 parses font id
  charset/length, UTF-8 text length 1..=1024 without NUL, and applies `text`,
  `color`, and `fontSize` to the semantic node. Tag 9 in version 2, bad field
  values, truncation, and unknown tags throw.
- HMI golden packages regenerated for `hmi-static-card-dev` and
  `semantic-nested-dev` (binaries now v3; manifest hashes/sizes and
  `manifest.sig` updated). Rust cross-language decode expects version 3 and
  collects `DrawTextV3` text. Deterministic recompile diffs empty.

## Host integration and smoke

- `GpuRenderer::with_fonts(fonts)` and
  `GpuRenderer::register_font(id, data)` wire the explicit registry into both
  offscreen and window submit paths (`rasterize_with_fonts`); `GpuRenderer::new`
  uses the default registry. Offscreen readback matches CPU raster bytes for v3
  text and for an explicitly registered `"alt"` font id.
- `window_smoke` renders a v3 default-font multilingual text node and prints
  `FONT_SMOKE font=default` alongside the existing smoke lines on the fixed
  Linux X11 baseline:

```text
INPUT_SMOKE active=2 ime_bytes=2
A11Y_SMOKE nodes=2
FONT_SMOKE font=default
WINDOW_SMOKE frames=2 resized=true size=360x240
```

## Tests, commands, and measured results (2026-12-25)

```bash
pixi run cargo test -p omnilet-displaylist      # 33 tests (contract 12, v1_compat 4, v2_contract 9, v3_contract 6, compiler_golden 2)
pixi run cargo test -p omnilet-render           # 2 tests
pixi run cargo test -p omnilet-hmi-render       # 47 tests (lib 2, preflight 1, font_preflight 1, font_shaping 6, compiler_v3 1, frozen 1, input 3, layout 4, lifecycle 10, renderer 7, renderer_v2 5, renderer_v3 6)
pixi run cargo test -p omnilet-hmi-host         # 22 default tests
pixi run cargo test -p omnilet-hmi-host --test preflight -- --ignored
pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored   # 9 tests (llvmpipe Vulkan)
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run pnpm --dir compiler test               # 241 tests (26 files)
pixi run check-goldens                          # pass
pixi run test-unit
pixi run ci-all                                 # 23/23 checks green
pixi run accept-mvp                             # pass
pixi run gate-cargo-deny                        # ok (licenses/advisories/bans/sources)
```

- Adapter evidence: `PROBE adapter=llvmpipe (LLVM 12.0.0, 256 bits) backend=Vulkan`.
- Tool versions: rustc/cargo 1.97.1, node 26.10.0, pnpm 11.24.0.
- New golden hashes:
  - `crates/omnilet-hmi-render/tests/golden/d4-multilingual.png`:
    `651648f3602ef69ac61e51958d9c49270a40b5d7acf5f4589f485848f92dd0e1`
  - `crates/omnilet-hmi-render/tests/golden/d4-compiler-card.png`:
    `720b47e50f0003347248be9a68c45aefdb96054841ba1d1e470c172eaedd937a`
  - `compiler/tests/golden-output/hmi-static-card-dev/pages/index/index.hmi.bin`:
    `4edcb349b58e4dbd961a36f75ca7adc8f1d150c9e4668c3077a31231d015ad44`
  - `compiler/tests/golden-output/semantic-nested-dev/pages/index/index.hmi.bin`:
    `7b79d811097462cc17df2359abb3c02d5d8365428d49ffa560e2b583a3f117ca`
- Unchanged D1/D2 goldens: `d1-headless.png`
  `c65c5d523263e538afe048a9876406a3c4169120cc05091c174d49a57c6b650b`,
  `d2-text.png` `7e5d076271904ecafc3b515f85ee3dd7d1d08588bcf278a520736f2607304f10`.

## Non-goals (D4 adjudications 1-5)

- CSS `font-family`, `@font-face`, package-manifest font registration, remote or
  downloadable fonts, system font/fontconfig discovery, or named weight/style
  matching beyond explicit font-file ids (explicit fonts load by id through
  renderer/host APIs).
- Font subsetting/binary-size reduction, fallback beyond explicitly registered
  fonts, complex-script fixture coverage beyond the bundled font's coverage, or
  hinting/rendering-quality claims.
- Real OS IME/AT-SPI integration, local WebView OSR (WPE/WebView2 Composition),
  Wayland/Windows/macOS host surfaces, native wgpu primitives/Skia GPU, or
  DisplayList v4; dynamic HMI semantics landed in D5
  ([hmi-dynamic.md](hmi-dynamic.md)) without changing font contracts.
- MVP checklist changes, T4 real-device sampling, screenshot pixel check,
  Windows runner/`ci.yml` verification, backlog G3/G5/G7/P1-P3 items, or
  performance claims.
