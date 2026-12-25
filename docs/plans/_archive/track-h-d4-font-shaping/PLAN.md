# Track H D4 — Real Fonts, Text Shaping, and Multilingual Text Implementation Plan

> Status: ✅ delivered 2026-12-25 | opened 2026-12-25 | adjudications 1-5 ruled 2026-12-25 (A/A/C/A/A) | execution gate: OPENED 2026-12-25 by user instruction (start D4).
> Goal: prove real font loading, deterministic text shaping and multilingual rendering on the fixed Linux X11 baseline: additive DisplayList v3 styled text op, bundled pinned Open Font License default font plus explicit caller-provided font registration with no system font discovery, cosmic-text shaping/layout drawn through the existing Skia CPU raster path, compiler HMI target emitting v3 text, and host X11/GPU smoke evidence.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops need a new version or later ruling; text shaping/wgpu/lifecycle slots remained D3/later); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); Adjudications 1-5 (2026-12-25, user-adjudicated one by one; A/A/C/A/A; see Adjudication record); D28 (plan shape), D33/C4 (English-only), D12-add4 (frozen Renderer ops), C2 (no circled glyphs). Round-planning instruction: user, 2026-12-25.
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D; delivered dependencies `docs/plans/_archive/track-h-displaylist-v1/PLAN.md`, `docs/plans/_archive/track-h-d2-compiler-hmi-target/PLAN.md`, and `docs/plans/_archive/track-h-d3-hmi-host-surface/PLAN.md`.
> Adjudicated decisions (2026-12-25, A/A/C/A/A): (1) D4 scope is the real-font, shaping, and multilingual-text slice on the fixed Linux X11 host; (2) add DisplayList v3 styled text op as an additive wire change while v2 `DrawText` stays the legacy 5x7 ASCII fallback; (3) bundle one pinned open-source default font and support explicit caller-provided font files by id, with no system font discovery; (4) use cosmic-text for shaping/layout with an explicit font database and draw positioned glyphs through existing Skia CPU raster, without cosmic-text rasterization; (5) D4 stays a single Track H slice; MVP unclosed items (T4, screenshot pixel check, Windows runner/ci.yml) and registered backlog stay outside D4.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); compiler diagnostic copy stays Chinese product data; no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate; evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12); format only touched files with `rustfmt --edition 2024 <file>`.
- Cargo manifest changes ship with `Cargo.lock`; new crates are pinned with `=` exact versions resolved from the registry, and APIs are confirmed from fetched crate sources before writing code; `deny.toml` is not edited or waived; `pixi run gate-cargo-deny` must pass.
- DisplayList v1/v2 encode/decode bytes and D1/D2 golden PNGs remain unchanged. D4 adds `VERSION_V3 = 3`; `encode` writes v3 only when a v3 op is present, else v2 when a v2 op is present, else v1. Decode accepts versions 1, 2, and 3; tags 6-8 require version >= 2; new tag 9 requires version 3.
- DisplayList v3 op: `Op::DrawTextV3 { rect: Rect, color: Color, font_size: f32, font: String, text: String }`, wire tag 9 payload `rect` (4 f32 LE), `color` (4 bytes), `font_size` (f32 LE), `font_len` (u32 LE) + font id bytes, `text_len` (u32 LE) + UTF-8 text bytes. Font id length `1..=64` bytes, ASCII `[A-Za-z0-9._-]`; reserved default id `DEFAULT_FONT_ID = "default"`; v3 text length `1..=1024` UTF-8 bytes with no NUL; `font_size` finite in `(0, 128]`; rect finite with positive width/height.
- Bundled default font asset is `crates/omnilet-hmi-render/assets/fonts/NotoSansCJKsc-Regular.otf` from `https://raw.githubusercontent.com/googlefonts/noto-cjk/main/Sans/OTF/SimplifiedChinese/NotoSansCJKsc-Regular.otf` with license text at `crates/omnilet-hmi-render/assets/fonts/LICENSE-NotoSansCJK.txt` from `https://raw.githubusercontent.com/googlefonts/noto-cjk/main/Sans/LICENSE`; Task 0 records the measured sha256 and access date in evidence. No system font discovery anywhere: `fontdb::Database::new()` receives only bundled/explicitly registered bytes; never call `load_system_fonts()`.
- Shaping dependency is `cosmic-text = "=0.19.0"` with `FontSystem::new_with_locale_and_db` (explicit database only) and `Attrs` family set to the registered face's family name recorded at registration; `cosmic_text`/swash rasterization is not enabled or used. Glyph drawing uses the existing `skia-safe = "=0.159.0"` CPU surface path.
- `GpuRenderer`, `HeadlessRenderer`, `rasterize`, and the frozen three `Renderer` ops keep their existing behavior for v1/v2 lists; v3 text renders identically through headless CPU and wgpu offscreen/window presentation. Adapter-dependent wgpu tests remain `#[ignore = "requires wgpu adapter (hardware or lavapipe)"]` with explicit `-- --ignored` runs; no adapter/display means record blocked, never fake a pass.
- Fixed Linux X11 baseline remains the only D4 host target (Ubuntu 20.04 x86_64, `DISPLAY=:0`, `XAUTHORITY=/run/user/1000/gdm/Xauthority` passed explicitly in commands, never hardcoded in source).
- D4 does not add CSS `font-family`/`@font-face`, package-manifest font registration, font subsetting, system font discovery, real OS IME/AT-SPI integration, local WebView OSR, non-Linux-X11 host surfaces, dynamic HMI semantics, or DisplayList v4; explicit font files are loaded through renderer/host API by id. Compiler emits `font: "default"` for all v3 text in D4.
- MVP checklist entries, `accept-mvp` manifest, T4 real-device sampling, screenshot pixel check, Windows runner/`ci.yml` verification, and backlog G3/G5/G7/P1-P3 are unchanged.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- Keep `.agents/memorys/status.md` under `gate-memory-budget` (18000 tokens); compress replaced text if needed.

## Review Focus

1. **DisplayList v3 breaks v1/v2 compatibility or accepts invalid text/font metadata** — v1/v2 bytes stay identical, v3 is selected only when tag 9 is present, and malformed UTF-8/font ids/lengths fail closed; pinned by `crates/omnilet-displaylist/tests/v3_contract.rs` plus existing v1/v2/compiler golden tests.
2. **Font registry silently reads system fonts or renders nondeterministically** — only bundled default plus `register` calls may be used, repeated shaping/rasterization is byte-identical, unknown/explicit ids behave deterministically, and a common system family name is not resolved; pinned by `crates/omnilet-hmi-render/tests/font_shaping.rs` and the font preflight test.
3. **v3 rendering drifts from CPU golden, silently keeps 5x7, or compiler output fails to decode/render** — v3 text differs from 5x7 fallback, default and explicitly registered identical bytes render the same frame, compiler golden v3 binaries decode and render to a pinned PNG, mixed v2/v3 lists render; pinned by `crates/omnilet-hmi-render/tests/renderer_v3.rs`, `crates/omnilet-hmi-render/tests/compiler_v3.rs`, and GPU ignored tests.
4. **Compiler still rejects non-ASCII or emits/parses the wrong wire version** — Chinese/multilingual text compiles, NUL/>1024-byte text fails with 218, layout emits `drawTextV3` with `font: "default"`, TS semantic snapshot accepts version 3 and both Rust/TS decode agree; pinned by `compiler/src/hmi-target.test.ts`, `compiler/src/hmi-layout.test.ts`, `compiler/src/hmi-parity.test.ts`, `compiler/src/codegen/displaylist.test.ts`, and `crates/omnilet-displaylist/tests/compiler_golden.rs`.
5. **Host path loses v3 text in accessibility or wgpu/smoke** — accessibility snapshot records v3 text/bounds, GPU offscreen parity covers v3, and X11 window smoke presents v3 text and prints the new `FONT_SMOKE` evidence line; pinned by `crates/omnilet-hmi-host/tests/accessibility.rs`, `crates/omnilet-hmi-host/tests/gpu.rs`, and `examples/window_smoke.rs`.

---

### Task 0: Dependency, font-asset, and shaping API preflight

**Files:**
- Modify: `crates/omnilet-hmi-render/Cargo.toml`
- Create: `crates/omnilet-hmi-render/assets/fonts/NotoSansCJKsc-Regular.otf`
- Create: `crates/omnilet-hmi-render/assets/fonts/LICENSE-NotoSansCJK.txt`
- Create: `crates/omnilet-hmi-render/tests/font_preflight.rs`
- Create: `docs/plans/_archive/track-h-d4-font-shaping/evidence/d4.log`

**Interfaces:**
- Consumes: nothing (third-party crates and the pinned font asset only).
- Produces: exact pinned `cosmic-text = "=0.19.0"` entry in `crates/omnilet-hmi-render/Cargo.toml` and `Cargo.lock`; vendored default font asset plus OFL license file; evidence log recording font asset sha256/source/access date, fetched-source API names for cosmic-text explicit `fontdb::Database` construction, `FontSystem::new_with_locale_and_db`, `Buffer::set_text`/`shape_until_scroll`/`layout_runs`, `LayoutRun`/`LayoutGlyph` fields (`font_id`, `glyph_id`, `x`, `y`, `x_offset`, `y_offset`), `fontdb` face mapping, Skia glyph drawing API, and build/clippy/deny results.

- [ ] **Step 1: Fetch the pinned font asset and license, and write the failing preflight test**

Download the exact upstream files into `crates/omnilet-hmi-render/assets/fonts/` and verify OTF signature plus license presence; record the measured sha256 and URLs in `evidence/d4.log`. Write `tests/font_preflight.rs` asserting the bundled bytes start with `OTTO`, an explicit `fontdb::Database::new()` loaded with those bytes exposes at least one face, and a cosmic-text `FontSystem::new_with_locale_and_db` buffer shapes both `"Hi"` and `"CJK"` into non-empty `LayoutGlyph` runs with finite positions.

Run: `pixi run cargo test -p omnilet-hmi-render --test font_preflight`
Expected: FAIL — `cosmic-text` dependency and font asset do not exist yet.

- [ ] **Step 2: Pin cosmic-text and verify APIs from fetched sources**

Add `cosmic-text = "=0.19.0"` to `crates/omnilet-hmi-render/Cargo.toml`, run the preflight test once to fetch sources, and confirm the exact API names and field types from the fetched crate source before finalizing code. Record versions and source URLs in `evidence/d4.log`.

- [ ] **Step 3: Pass the preflight and dependency gates**

Implement the preflight test using the confirmed APIs (explicit database only; no `load_system_fonts()` call).

Run:
```bash
pixi run cargo test -p omnilet-hmi-render --test font_preflight
pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings
pixi run gate-cargo-deny
```
Expected: all exit 0; if a dependency license/ban or API mismatch fails, record the exact error as blocked instead of editing `deny.toml` or changing versions unilaterally.

- [ ] **Step 4: Commit preflight**

```bash
git add crates/omnilet-hmi-render Cargo.lock docs/plans/_archive/track-h-d4-font-shaping/evidence/d4.log
git commit -m "feat(hmi): preflight cosmic-text and pinned default font asset"
```

---

### Task 1: DisplayList v3 additive styled text contract

**Files:**
- Modify: `crates/omnilet-displaylist/src/lib.rs`
- Create: `crates/omnilet-displaylist/tests/v3_contract.rs`
- Modify: `crates/omnilet-hmi-render/src/renderer.rs` (temporary v3 arm only so workspace compiles; real path lands in Task 3)
- Modify: `crates/omnilet-hmi-host/src/accessibility.rs` and `crates/omnilet-hmi-host/tests/accessibility.rs` (v3 text handling)

**Interfaces:**
- Consumes: existing `Rect`, `Color`, `DisplayList`, `DisplayListError`, `Op::DrawText`, `decode`/`encode`/`validate`.
- Produces:
  - `pub const VERSION_V3: u16 = 3;`
  - `pub const MAX_FONT_ID_BYTES: usize = 64;`
  - `pub const MAX_V3_TEXT_BYTES: usize = 1024;`
  - `pub const DEFAULT_FONT_ID: &str = "default";`
  - `pub fn is_valid_font_id(id: &str) -> bool`: 1..=64 bytes, every byte ASCII alphanumeric or `.`, `_`, `-`.
  - `pub enum Op` gains `DrawTextV3 { rect: Rect, color: Color, font_size: f32, font: String, text: String }`.
  - `pub enum DisplayListError` gains `InvalidFontId`.
  - Wire tag 9 encoding/decoding per Global Constraints; `validate` rejects invalid font ids with `InvalidFontId`, invalid text with `InvalidText`, invalid bounds/number as for v2; `contains_v3_op` drives version selection.
  - `accessibility::snapshot` treats `DrawTextV3` like `DrawText` for subtree bounds union and top-frame text concatenation.

- [ ] **Step 1: Write failing v3 contract and accessibility tests**

`crates/omnilet-displaylist/tests/v3_contract.rs` covers:
- `v3_styled_text_roundtrips_utf8_and_selects_version_3` (font `"default"`, text `"HMI CJK"`, decode equals original, header version bytes equal `3`);
- `v1_and_v2_bytes_are_unchanged_when_no_v3_op_present` (existing fixture lists still encode to versions 1/2 with identical bytes before/after by pinned byte arrays or existing v1/v2 tests);
- `v3_accepts_v1_and_v2_ops_without_version_downgrade` (list with `PushNode`/`DrawText` + `DrawTextV3` encodes as 3 and roundtrips);
- `tag_9_is_rejected_in_version_2_payload` (`InvalidOp(9)`);
- `v3_rejects_invalid_font_id_and_invalid_text` (empty, 65-byte, space/slash font ids -> `InvalidFontId`; empty, 1025-byte, NUL, invalid UTF-8-on-decode text -> `InvalidText`);
- `v3_rejects_bad_rect_and_font_size` (`InvalidBounds`/`InvalidNumber`).
`crates/omnilet-hmi-host/tests/accessibility.rs` adds `v3_draw_text_populates_text_and_bounds` (nested node with `DrawTextV3` Unicode text; rect union and direct text match).

Run: `pixi run cargo test -p omnilet-displaylist --test v3_contract` and `pixi run cargo test -p omnilet-hmi-host --test accessibility`
Expected: FAIL — `DrawTextV3`, constants, and `InvalidFontId` do not exist.

- [ ] **Step 2: Run them and watch them fail**

Confirmed by Step 1 command failure (compile errors naming missing types/variants).

- [ ] **Step 3: Implement v3 wire contract and exhaustive match updates**

Add constants/type/validation/encode/decode in `crates/omnilet-displaylist/src/lib.rs`; update `crates/omnilet-hmi-host/src/accessibility.rs` to handle `DrawTextV3`; update `crates/omnilet-hmi-render/src/renderer.rs` match arm only to draw v3 via the existing 5x7 text helper temporarily so the workspace compiles (Task 3 replaces it with real shaping; no new test pins this temporary fallback).

- [ ] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run cargo test -p omnilet-displaylist
pixi run cargo test -p omnilet-hmi-render
pixi run cargo test -p omnilet-hmi-host
pixi run cargo clippy -p omnilet-displaylist -p omnilet-hmi-render -p omnilet-hmi-host --all-targets -- -D warnings
```
Expected: PASS — all existing v1/v2 tests plus new v3/accessibility tests green, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-displaylist crates/omnilet-hmi-render crates/omnilet-hmi-host
git commit -m "feat(displaylist): add additive v3 styled text op"
```

---

### Task 2: Font registry and text shaping module

**Files:**
- Create: `crates/omnilet-hmi-render/src/font.rs`
- Modify: `crates/omnilet-hmi-render/src/lib.rs` (export `pub mod font;`)
- Create: `crates/omnilet-hmi-render/tests/font_shaping.rs`

**Interfaces:**
- Consumes: Task 0 pinned `cosmic-text = "=0.19.0"` and bundled font asset; `omnilet_displaylist::{DEFAULT_FONT_ID, is_valid_font_id}`.
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum FontError { InvalidFontId, DuplicateFont, InvalidFontData, UnknownFont }`
  - `pub struct FontRegistry` with `pub fn new() -> Self` (registers bundled default font under `DEFAULT_FONT_ID`), `pub fn register(&mut self, id: &str, data: Vec<u8>) -> Result<(), FontError>` (rejects invalid id, duplicate id including `"default"`, or unparseable font data without mutating state), and `pub fn contains(&self, id: &str) -> bool`.
  - `#[derive(Debug, Clone, PartialEq)] pub struct ShapedGlyph { pub font: String, pub glyph_id: u32, pub x: f32, pub y: f32, pub font_size: f32 }` (coordinates relative to text-box top-left with `y` baseline offset; `font` is the registered id actually used).
  - `#[derive(Debug, Clone, PartialEq)] pub struct ShapedText { pub glyphs: Vec<ShapedGlyph>, pub width: f32, pub height: f32 }`
  - `pub fn shape_text(registry: &FontRegistry, font: &str, text: &str, font_size: f32, max_width: f32) -> Result<ShapedText, FontError>`: unknown font id returns `UnknownFont`; empty text returns empty glyphs/zero size; otherwise shapes/wraps with cosmic-text using `FontSystem::new_with_locale_and_db` over an explicit database containing only registered fonts, metrics `Metrics::new(font_size, font_size * 1.2)`, buffer width `Some(max_width)`, attributes selecting the registered family with the requested id (falling back only among explicitly registered fonts via cosmic-text's database, never system fonts); returns glyphs in layout order with guaranteed finite positions and deterministic output.
  - `FontRegistry` is `Send` (asserted in test) so renderers remain `Renderer: Send`.

- [ ] **Step 1: Write failing font registry and shaping tests**

`crates/omnilet-hmi-render/tests/font_shaping.rs` covers:
- `default_registry_shapes_latin_and_cjk_deterministically` (`"Hi"` and `"CJK"` produce non-empty glyphs with finite positions; repeated calls equal);
- `explicit_font_registration_loads_bytes_and_matches_default` (`register("alt", bundled_bytes)` succeeds; shaping `"alt"` equals shaping `"default"` for same input);
- `unknown_font_and_system_family_are_not_resolved` (shaping `"DejaVu Sans"` or unregistered id returns `Err(FontError::UnknownFont)`);
- `invalid_duplicate_and_corrupt_fonts_are_rejected_without_mutating_registry` (invalid id -> `InvalidFontId`; duplicate `"default"`/`"alt"` -> `DuplicateFont`; garbage bytes -> `InvalidFontData`; registry still shapes default afterwards);
- `shape_text_wraps_at_max_width_and_is_empty_for_empty_text` (narrow max_width yields more lines/height than wide width; empty text yields empty glyphs and zero width/height);
- `font_registry_is_send` (`fn assert_send<T: Send>() {}`).

Run: `pixi run cargo test -p omnilet-hmi-render --test font_shaping`
Expected: FAIL — `font` module/types do not exist.

- [ ] **Step 2: Run it and watch it fail**

Confirmed by Step 1 compile failure.

- [ ] **Step 3: Implement `FontRegistry` and `shape_text`**

Implement using the Task 0 confirmed cosmic-text API; store bundled bytes and explicit font bytes plus `fontdb::ID` -> registered id mapping; build `FontSystem::new_with_locale_and_db("en-US".to_owned(), db)` for each shape call or keep a send-safe explicit representation if `FontSystem` is not `Send`; never call `load_system_fonts()`; no `unwrap()` in production.

- [ ] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run cargo test -p omnilet-hmi-render --test font_shaping
pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings
```
Expected: PASS — registry/shaping tests green, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-render
git commit -m "feat(hmi): add explicit font registry and cosmic-text shaping"
```

---

### Task 3: Skia glyph rendering for DisplayList v3 text and golden proof

**Files:**
- Modify: `crates/omnilet-hmi-render/src/renderer.rs`
- Create: `crates/omnilet-hmi-render/tests/renderer_v3.rs`
- Create: `crates/omnilet-hmi-render/tests/golden/d4-multilingual.png`

**Interfaces:**
- Consumes: Task 1 `Op::DrawTextV3`, Task 2 `FontRegistry`, `FontError`, `shape_text`, `ShapedGlyph`; existing Skia CPU raster helpers `rasterize`, `HeadlessRenderer`, `Frame`.
- Produces:
  - `pub fn rasterize_with_fonts(list: &DisplayList, fonts: &FontRegistry) -> Result<Frame, RenderError>`; `pub fn rasterize(list: &DisplayList) -> Result<Frame, RenderError>` delegates with a fresh default `FontRegistry::new()`.
  - `HeadlessRenderer::with_fonts(fonts: FontRegistry) -> Self`; `HeadlessRenderer::new()` keeps using a default registry; `HeadlessRenderer` stores its registry and delegates `submit` to `rasterize_with_fonts`.
  - v3 rendering: decode/validate; for each `DrawTextV3` call `shape_text(fonts, font, text, font_size, rect.width)`; map `FontError::UnknownFont` and other `FontError`s to `RenderError::CommandsRejected("text font unknown")` / `RenderError::CommandsRejected("text shaping failed")`; clip to `rect`; draw every glyph at baseline `(rect.x + glyph.x, rect.y + glyph.y)` using the registered font bytes' Skia typeface at `glyph.font_size` with anti-alias enabled and no blending changes; v2 `DrawText` still draws via the built-in 5x7 fallback unchanged.

- [ ] **Step 1: Write failing v3 rendering tests and record the golden**

`tests/renderer_v3.rs` fixture: `320 x 96` list with `Clear`, `PushNode` box, `FillRect`, and `DrawTextV3 { font: "default", font_size: 24.0, text: "HMI CJK", rect: 12x12 280x64, color: black }`. Tests:
- `v3_text_renders_real_font_golden_png` (PNG bytes equal `tests/golden/d4-multilingual.png`; add the golden in Step 3 via a temporary record path or write the generated PNG and verify determinism; commit the binary golden with its sha256 recorded);
- `v3_text_is_deterministic_and_differs_from_5x7_fallback` (two renders byte-equal; same ASCII string rendered with v2 `DrawText` differs from v3 PNG; v3 frame contains non-background pixels inside the rect);
- `v3_explicit_font_registration_matches_default_render` (`FontRegistry::register("alt", bundled_font_bytes())`, list uses `font: "alt"`, `rasterize_with_fonts` equals default frame);
- `v3_unknown_font_is_rejected` (`CommandsRejected(_)`, no frame stored);
- `mixed_v2_and_v3_text_renders_and_v2_golden_stays_unchanged` (list with both ops renders; existing `renderer_v2` golden test remains green);
- `headless_renderer_with_fonts_uses_custom_registry` (`HeadlessRenderer::with_fonts(fonts)` submit renders v3 using custom id).

Run: `pixi run cargo test -p omnilet-hmi-render --test renderer_v3`
Expected: FAIL — v3 shaping/drawing and `rasterize_with_fonts` do not exist.

- [ ] **Step 2: Run it and watch it fail**

Confirmed by Step 1 compile failure.

- [ ] **Step 3: Implement v3 shaping/glyph drawing and pin the golden**

Replace the temporary v3 arm from Task 1 with `shape_text` + Skia glyph drawing using the Task 0 confirmed Skia API (`Typeface::from_data`, `Font`, glyph draw call); create the golden PNG deterministically from the fixture and record its sha256 in `docs/plans/_archive/track-h-d4-font-shaping/evidence/d4.log`.

- [ ] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings
```
Expected: PASS — all existing tests plus v3 tests and golden green, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-render docs/plans/_archive/track-h-d4-font-shaping/evidence/d4.log
git commit -m "feat(hmi): render DisplayList v3 text with real fonts"
```

---

### Task 4: Host GPU/window v3 integration and smoke

**Files:**
- Modify: `crates/omnilet-hmi-host/src/gpu.rs`
- Modify: `crates/omnilet-hmi-host/tests/gpu.rs`
- Modify: `crates/omnilet-hmi-host/examples/window_smoke.rs`

**Interfaces:**
- Consumes: Task 2 `FontRegistry`/`FontError`, Task 3 `rasterize_with_fonts`, existing `GpuRenderer`/`GpuSurface`/wall-clock smoke fixture.
- Produces:
  - `GpuRenderer::with_fonts(fonts: FontRegistry) -> Result<Self, RenderError>` and `GpuRenderer::register_font(&mut self, id: &str, data: Vec<u8>) -> Result<(), FontError>`; `GpuRenderer::new()` uses a default `FontRegistry`; `submit` calls `rasterize_with_fonts(&list, &self.fonts)` so both offscreen and window paths use real fonts.
  - `window_smoke` fixture text node uses `Op::DrawTextV3 { font: DEFAULT_FONT_ID, text: "hi CJK", ... }`; after two frames it prints existing `INPUT_SMOKE`, `A11Y_SMOKE`, `WINDOW_SMOKE` lines plus `FONT_SMOKE font=default` before exiting.

- [ ] **Step 1: Write failing host v3 tests**

In `tests/gpu.rs` (all `#[ignore = "requires wgpu adapter (hardware or lavapipe)"]`, using the existing `GPU_TEST_LOCK`):
- `gpu_offscreen_matches_cpu_raster_for_v3_text`: build a `DrawTextV3` fixture using default font; compare `GpuRenderer::submit` readback bytes to `rasterize_with_fonts` CPU bytes;
- `gpu_offscreen_explicit_font_registration_matches_default`: register bundled font bytes under `"alt"` via `GpuRenderer::register_font`, submit with `font: "alt"`, expect byte parity with CPU default render.
Smoke expectation change: `window_smoke` must fail to compile until fixture moves to `DrawTextV3` and prints `FONT_SMOKE font=default`.

Run: `pixi run cargo test -p omnilet-hmi-host --test gpu gpu_offscreen_matches_cpu_raster_for_v3_text -- --ignored`
Expected: FAIL — `with_fonts`/`register_font` and v3 GPU path do not exist.

- [ ] **Step 2: Run it and watch it fail**

Confirmed by Step 1 compile/assertion failure.

- [ ] **Step 3: Implement host font wiring and smoke v3 text**

Wire `FontRegistry` into `GpuRenderer` (keep `GpuRenderer: Send` and existing offscreen/window behavior); update `window_smoke` fixture text node to v3 default font and print `FONT_SMOKE font=default` in the post-frame checks after a11y/input checks; keep the existing smoke line formats unchanged.

- [ ] **Step 4: Run tests and the X11 smoke on the fixed host**

Run:
```bash
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: tests PASS; smoke exits 0 and prints `INPUT_SMOKE active=2 ime_bytes=2`, `A11Y_SMOKE nodes=2`, `FONT_SMOKE font=default`, `WINDOW_SMOKE frames=2 resized=true size=360x240`; record actual output in `evidence/d4.log`. If display/adapter unavailable, record blocked and do not claim pass.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-host docs/plans/_archive/track-h-d4-font-shaping/evidence/d4.log
git commit -m "feat(hmi): wire real fonts through host GPU and X11 smoke"
```

---

### Task 5: TypeScript DisplayList v3 writer

**Files:**
- Modify: `compiler/src/codegen/displaylist.ts`
- Create: `compiler/src/codegen/displaylist.test.ts`

**Interfaces:**
- Consumes: Task 1 wire contract (tag 9 layout, version selection, constants).
- Produces:
  - `export const HMI_VERSION_V3 = 3`, `HMI_VERSION_V2 = 2`, `HMI_VERSION_V1 = 1`, `HMI_MAX_FONT_ID_BYTES = 64`, `HMI_MAX_TEXT_BYTES = 1024`, `HMI_DEFAULT_FONT_ID = 'default'`;
  - `export type HmiOp` gains `{ op: 'drawTextV3'; rect: HmiRect; color: Rgba; fontSize: number; font: string; text: string }`;
  - `export type DisplayList = { width: number; height: number; ops: HmiOp[] }` and `export function encodeDisplayList(list: DisplayList): Buffer`: emits version 3 iff any `drawTextV3`, else version 2 iff any v2 op (`pushNode`/`popNode`/`drawText`), else version 1; tag 9 writes rect, color, fontSize, u32 font byte length + ASCII bytes, u32 UTF-8 text byte length + UTF-8 bytes; validates font id `[A-Za-z0-9._-]{1,64}` and text `1..=1024` UTF-8 bytes without NUL by throwing a deterministic `Error` naming the invalid field.

- [ ] **Step 1: Write failing writer tests**

`compiler/src/codegen/displaylist.test.ts` covers v1/v2 exact byte arrays unchanged, v3 styled Unicode text roundtrip byte layout, version selection matrix (v1-only -> 1, v2-only -> 2, any v3 -> 3), and rejection of invalid font ids/text (empty, 65-byte font, space, empty text, 1025-byte UTF-8, NUL).

Run: `pixi run pnpm --dir compiler test -- src/codegen/displaylist.test.ts`
Expected: FAIL — `drawTextV3`/`encodeDisplayList` do not exist.

- [ ] **Step 2: Run it and watch it fail**

Confirmed by Step 1 failure.

- [ ] **Step 3: Implement v3 writer and version selection**

Replace `encodeDisplayListV2`/`DisplayListV2` usages with `encodeDisplayList`/`DisplayList` in `displaylist.ts`; keep v1/v2 output byte-identical; keep float little-endian helpers; do not change compiler emission yet (Task 6 updates `hmi.ts` import).

- [ ] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run pnpm --dir compiler test -- src/codegen/displaylist.test.ts
```
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add compiler/src/codegen/displaylist.ts compiler/src/codegen/displaylist.test.ts
git commit -m "feat(compiler): add DisplayList v3 styled text writer"
```

---

### Task 6: Compiler HMI target v3 emission, UTF-8 diagnostics, semantic parser, and goldens

**Files:**
- Modify: `compiler/src/codegen/hmi-layout.ts`
- Modify: `compiler/src/codegen/hmi.ts`
- Modify: `compiler/src/diag.ts`
- Modify: `compiler/src/hmi-semantic.ts`
- Modify: `compiler/src/hmi-layout.test.ts`, `compiler/src/hmi-target.test.ts`, `compiler/src/hmi-parity.test.ts`
- Modify: `compiler/tests/golden-output/hmi-static-card-dev/**` and `compiler/tests/golden-output/semantic-nested-dev/**` (regenerated golden package files including manifest/signature)
- Modify: `crates/omnilet-displaylist/tests/compiler_golden.rs`
- Create: `crates/omnilet-hmi-render/tests/compiler_v3.rs`
- Create: `crates/omnilet-hmi-render/tests/golden/d4-compiler-card.png`

**Interfaces:**
- Consumes: Task 5 `encodeDisplayList`, `HMI_DEFAULT_FONT_ID`, `drawTextV3`; Task 1 Rust v3 decode; Task 3 `rasterize`/default font.
- Produces:
  - `layoutHmi` text node emits `{ op: 'drawTextV3', rect, color, fontSize: style.fontSize ?? 16, font: HMI_DEFAULT_FONT_ID, text: node.text }`.
  - `compiler/src/codegen/hmi.ts` accepts UTF-8 text 1..=1024 bytes with no NUL (trimmed as before) and rejects NUL/oversized text with diagnostic 218; `diag.ts` 218 message/hint updated accordingly; `compileHmiPage` calls `encodeDisplayList`.
  - `snapshotHmiBinary` accepts DisplayList versions 2 and 3; parses tag 9 (`drawTextV3`) with font id validation 1..=64 allowed chars and UTF-8 text 1..=1024 bytes/no NUL, inserting `text`, `style.color`, `style.fontSize` into the semantic node; tag 9 in version 2 or unknown/invalid fields throw; existing version 2 parsing stays intact.
  - Rust `compiler_golden.rs` expects version 3, collects `DrawTextV3` texts (same expected strings/counts), and still verifies node roles/ids/balance.
  - `crates/omnilet-hmi-render/tests/compiler_v3.rs` includes the regenerated `hmi-static-card-dev/pages/index/index.hmi.bin`, rasterizes it with default fonts, and asserts PNG equals `tests/golden/d4-compiler-card.png` and repeated rendering is deterministic.

- [ ] **Step 1: Write failing compiler/parser/golden tests**

Update/add tests:
- `hmi-layout.test.ts`: text child emits `drawTextV3` with `font: HMI_DEFAULT_FONT_ID` and same rect/color/fontSize/text.
- `hmi-target.test.ts`: accepts Chinese text in `<text>` and preserves UTF-8 bytes; rejects NUL and >1024-byte UTF-8 text with diagnostic 218.
- `hmi-parity.test.ts`: version-3 snapshot parses and matches web semantic tree; malformed version/truncated/orphan v3 tag cases throw; baseline snapshot comparison passes after goldens regenerated.
- `compiler_golden.rs`: expects version 3 and DrawTextV3 counts/texts.
- `compiler_v3.rs`: renders card golden with real font PNG golden.

Run: `pixi run pnpm --dir compiler test` and `pixi run cargo test -p omnilet-displaylist --test compiler_golden`
Expected: FAIL — compiler still emits v2/ASCII, parser rejects v3, goldens are v2, `compiler_v3` missing.

- [ ] **Step 2: Run them and watch them fail**

Confirmed by Step 1 failures.

- [ ] **Step 3: Implement compiler emission, semantic parser, and regenerate goldens**

Update layout/emitter/diagnostics/parser; regenerate both HMI golden package directories by compiling their fixtures with pinned dev-1 signing settings, replacing all changed files (including `manifest.json` hash/size and `manifest.sig`); create `d4-compiler-card.png` deterministically via `rasterize` on the new card golden; record new golden hashes and commands in `evidence/d4.log`.

- [ ] **Step 4: Run it and watch it pass**

Run:
```bash
pixi run pnpm --dir compiler test
pixi run cargo test -p omnilet-displaylist
pixi run cargo test -p omnilet-hmi-render
pixi run check-goldens
```
Expected: PASS — compiler tests green (updated counts), displaylist decode tests green, hmi-render compiler_v3 golden green, check-goldens pass.

- [ ] **Step 5: Commit**

```bash
git add compiler crates/omnilet-displaylist crates/omnilet-hmi-render docs/plans/_archive/track-h-d4-font-shaping/evidence/d4.log
git commit -m "feat(compiler): emit DisplayList v3 text and update goldens"
```

---

### Task 7: Module docs, evidence log, and closeout

**Files:**
- Create: `docs/modules/hmi-text.md`
- Modify: `docs/modules/README.md`, `docs/modules/hmi-renderer.md`, `docs/modules/hmi-host.md`, `docs/modules/hmi-compiler-target.md`
- Modify: `docs/contracts/dsl-spec.md` §3.1 text line and diagnostic 218 meaning
- Modify: `docs/plans/_archive/track-h-d4-font-shaping/PLAN.md` (header/evidence links/outcome)
- Modify: `docs/plans/README.md`, `docs/plans/mvp-long-range/PLAN.md` (Task D4 status), `.agents/memorys/status.md`
- Append: `docs/plans/_archive/track-h-d4-font-shaping/evidence/d4.log`

**Interfaces:**
- Consumes: Tasks 0-6 crate/compiler artifacts, goldens, test results, font asset sha256/license, cosmic-text version/API evidence, smoke output.
- Produces: living module doc for D4; tracked evidence log with measured counts, adapter/display, font asset hash/license, golden hashes, smoke lines, gates; updated contract/module/long-range/status docs; plan archived.

- [ ] **Step 1: Run the full verification set and record actual output**

Run:
```bash
pixi run cargo test -p omnilet-displaylist
pixi run cargo test -p omnilet-render
pixi run cargo test -p omnilet-hmi-render
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-host --test preflight -- --ignored
pixi run cargo test -p omnilet-hmi-host --test gpu -- --ignored
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run pnpm --dir compiler test
pixi run check-goldens
pixi run test-unit
pixi run ci-all
pixi run accept-mvp
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 pixi run cargo run -p omnilet-hmi-host --example window_smoke
```
Expected: all exit 0; record command outputs, tool versions, font asset sha256/LICENSE, cosmic-text version, adapter/backend, X11 probe, smoke lines (`INPUT_SMOKE active=2 ime_bytes=2`, `A11Y_SMOKE nodes=2`, `FONT_SMOKE font=default`, `WINDOW_SMOKE frames=2 resized=true size=360x240`), and unchanged D1/D2 PNG golden hashes plus new D4/compiler golden hashes in `evidence/d4.log`. If any required command or explicit ignored test fails, stop and record exact failure; do not archive as delivered.

- [ ] **Step 2: Write module doc and sync living docs**

Write `docs/modules/hmi-text.md` covering DisplayList v3 tag 9 and validation, bundled default font asset and OFL license, explicit font registry/no-system-scan policy, cosmic-text explicit-database shaping/fallback and Skia glyph drawing, compiler UTF-8 emission/diagnostics, host GPU/smoke integration, test/golden evidence (use final archived evidence path `docs/plans/_archive/track-h-d4-font-shaping/evidence/d4.log`), commands, and explicit non-goals. Update module index and the renderer/host/compiler target docs; update `docs/contracts/dsl-spec.md` §3.1 text rule and 218 wording; update `docs/plans/mvp-long-range/PLAN.md` Task D4 status; update `.agents/memorys/status.md` concisely within memory budget.

- [ ] **Step 3: Archive and verify gates**

Update the plan header to delivered and move it with `git mv docs/plans/_archive/track-h-d4-font-shaping docs/plans/_archive/track-h-d4-font-shaping`; update `docs/plans/README.md` row and every module/plan link to the archive path. Run `pixi run agent-sync`, `pixi run ci-all` (must be 0 red / 23 check tasks), `pixi run accept-mvp` (pass), and verify `git status --short` clean after commit.

- [ ] **Step 4: Final commit**

```bash
git add crates/omnilet-displaylist crates/omnilet-hmi-render crates/omnilet-hmi-host docs/modules docs/contracts docs/plans .agents/memorys/status.md Cargo.lock
git commit -m "docs(hmi): close Track H D4 real text round"
```

---

## Non-goals (D4 adjudications 1-5)

- CSS `font-family`, `@font-face`, package-manifest font registration, remote/downloadable fonts, system font discovery, fontconfig/system fontdir scanning, or named font weight/style matching beyond explicit font-file ids; explicit fonts load through renderer/host API by id only.
- Font subsetting, binary size reduction, font fallback across non-bundled scripts, complex-script fixture coverage beyond bundled font coverage, or font hinting/rendering quality claims.
- Real OS IME/AT-SPI integration, local WebView OSR (WPE/WebView2 Composition), Wayland/Windows/macOS host surfaces, native wgpu primitives/Skia GPU, dynamic HMI semantics/events/patches, DisplayList v4, or compiler changes beyond v3 text emission/UTF-8 diagnostics/semantic parity.
- MVP checklist changes, T4 real-device sampling, screenshot pixel check, Windows runner/`ci.yml` verification, or backlog G3/G5/G7/P1-P3 items.
- Performance claims; shaping/glyph cache optimization beyond deterministic correctness is out of scope.

## Adjudication record (2026-12-25, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | A | Scope D4 to the real-font, text-shaping, and multilingual-text slice on the fixed Linux X11 host; other Track H/MVP areas stay later rounds. |
| 2 | A | Add DisplayList v3 styled text op (`DrawTextV3`, tag 9) with v2 `DrawText` kept as legacy 5x7 ASCII fallback; v1/v2 bytes unchanged. |
| 3 | C | Bundle one pinned open-source default font and support explicit caller-provided font files by id; no system font discovery. |
| 4 | A | Use cosmic-text for shaping/layout with an explicit font database and draw positioned glyphs through existing Skia CPU raster; do not use cosmic-text/swash rasterization. |
| 5 | A | D4 stays a single Track H slice; MVP unclosed items and registered backlog remain outside D4 under their existing triggers. |

Open items (explicit): CSS `font-family`/`@font-face`, package-manifest font registration, font subsetting, and complex-script test fixtures beyond bundled font coverage are deferred to later rulings; real OS IME/AT-SPI, local WebView OSR, non-X11 surfaces, native GPU drawing, dynamic HMI semantics, and MVP/backlog items remain blocked/unchanged as listed in Non-goals.

## Self-review

- Every D4 requirement maps to a task or is named in Non-goals: real font loading (Tasks 0/2/3/4), shaping/multilingual (Tasks 2/3/4/6), additive v3 (Task 1), compiler path (Tasks 5/6), evidence/docs (Task 7).
- Every task has a RED step before its code step (Tasks 0-6; Task 7 is closeout verification).
- Every Produces name is consumed later: v3 contract by Tasks 2-6; registry/shaping by Tasks 3/4; `rasterize_with_fonts` by Task 4/6; host APIs by Task 4/6; TS writer by Task 6; docs/evidence by Task 7.
- Every verification command is a real `pixi` task or existing `cargo`/`pnpm` command used by the repo (`cargo test`, `cargo clippy`, `pnpm --dir compiler test`, `check-goldens`, `test-unit`, `ci-all`, `accept-mvp`, `gate-cargo-deny`).
- No TBD steps; measured values (font sha256, golden hashes, test counts) are recorded by explicit evidence steps.
- Global Constraints carry exact wire constants, font URLs, pinned dependency versions, adapter policy, and scope boundaries.
- Review Focus items each name an owning test file/test or smoke evidence line.
