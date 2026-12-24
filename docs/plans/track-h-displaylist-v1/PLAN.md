# Track H D1 — DisplayList v1 and Deterministic Headless Renderer Implementation Plan

> Status: ⏳ planned | opened 2026-12-24 | execution gate: **NOT opened** — nothing below runs until the user says go.
> Goal: open Track H with Task D1 only: an append-only binary DisplayList v1 contract plus a deterministic headless renderer proof (taffy layout, skia-safe CPU raster, golden PNG, pointer hit-testing) behind the frozen three-op `omnilet-render::Renderer` trait.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: open Track H for Task D1 only; new zero-backend `omnilet-displaylist` contract crate; `omnilet-hmi-render` with taffy + skia-safe CPU raster implements frozen `Renderer`; text shaping, wgpu presentation, and Renderer lifecycle extension slots stay out of D1); anchors D3 (dual mode / DisplayList), D5 (lite flavor), D28 (plan shape), D33/C4 (English-only), D51 (B/C/D positioning), D12-add4 (frozen contract discipline).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D Task D1; D2 compiler HMI target and D3 host surface/OSR are later rounds after D1 exit.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate (always-on constraint 2); evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12); format only touched files with `rustfmt --edition 2024 <file>`.
- Cargo manifest changes ship with `Cargo.lock` (lockfile discipline).
- `crates/omnilet-displaylist` carries zero dependencies and zero backend types (invariant 3 / architecture DisplayList exchange format).
- Frozen `Renderer` ops (`attach`, `submit`, `report_damage`) in `crates/omnilet-render/src/lib.rs` do not change in this round; extension slots for resize/detach/device-lost/rect damage are D3 or a later ruling (D55).
- D1 renderer target is the skia-safe CPU raster surface for deterministic headless golden output; wgpu presentation is deferred to D3 (D55).
- DisplayList v1 is append-only: existing op tags and field layouts never change; new ops require a new version or a later ruling. Wire numbers are little-endian, floats are IEEE-754 `f32` bits.
- Golden PNGs are checked-in artifacts; tests compare bytes and never auto-rewrite goldens.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- T4 real-device sampling stays pending/unverified; D1 changes no MVP checklist entry or `accept-mvp` manifest status.

## Review Focus

1. **Malformed DisplayList bytes crash or allocate unbounded memory in the renderer** — truncated input, bad tag, non-finite float, unbalanced clip, or claims exceeding `MAX_OPS`/`MAX_DIMENSION` must return a typed error, never panic or allocate by attacker-controlled count; pinned by `crates/omnilet-displaylist/tests/contract.rs` and `crates/omnilet-hmi-render/tests/frozen_renderer.rs` (`CommandsRejected` cases).
2. **Layout coordinates drift from taffy after padding/gap/row order** — absolute display-list rects and hit regions must equal taffy's computed geometry, including parent-before-child paint order; pinned by `crates/omnilet-hmi-render/tests/layout.rs` fixed fixture asserting exact rects and emitted op order.
3. **Headless output is not deterministic across runs or clips leak across frames** — two fresh renderer instances rendering the same encoded bytes must produce byte-identical PNGs and clip pushes/pops must not leak to the next frame; pinned by repeat-run and clip-nesting assertions in `crates/omnilet-hmi-render/tests/renderer.rs`.
4. **Hit testing selects the wrong region at overlap or edges** — topmost (last-emitted) region wins; rects are half-open `[x, x+width) x [y, y+height)`; zero-size and outside points return `None`; pinned by `crates/omnilet-hmi-render/tests/input.rs`.
5. **The proof bypasses the frozen Renderer contract** — the golden path must go through `Box<dyn Renderer>` `attach` -> `submit(RenderCommands)` -> `report_damage`, with `submit` before `attach` and wrong surface payload rejected; pinned by `crates/omnilet-hmi-render/tests/frozen_renderer.rs`.

---

### Task 1: `omnilet-displaylist` v1 contract crate

**Files:**
- Create: `crates/omnilet-displaylist/Cargo.toml`
- Create: `crates/omnilet-displaylist/src/lib.rs`
- Create: `crates/omnilet-displaylist/tests/contract.rs`

**Interfaces:**
- Consumes: nothing (zero dependencies).
- Produces:
  - `pub const MAGIC: [u8; 4] = *b"OMDL";`
  - `pub const VERSION: u16 = 1;`
  - `pub const MAX_DIMENSION: u32 = 8192;`
  - `pub const MAX_OPS: u32 = 65536;`
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Color { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }`
  - `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Rect { pub x: f32, pub y: f32, pub width: f32, pub height: f32 }`
  - `#[derive(Debug, Clone, PartialEq)] pub enum Op { Clear { color: Color }, FillRect { rect: Rect, color: Color }, StrokeRect { rect: Rect, color: Color, width: f32 }, PushClip { rect: Rect }, PopClip }`
  - `#[derive(Debug, Clone, PartialEq)] pub struct DisplayList { pub width: u32, pub height: u32, pub ops: Vec<Op> }`
  - `#[derive(Debug, Clone, PartialEq, Eq)] pub enum DisplayListError { BadMagic, UnsupportedVersion(u16), Truncated, TrailingBytes, InvalidOp(u8), InvalidNumber, InvalidBounds, TooManyOps, UnbalancedClip }`
  - `pub fn encode(list: &DisplayList) -> Result<Vec<u8>, DisplayListError>`
  - `pub fn decode(bytes: &[u8]) -> Result<DisplayList, DisplayListError>`

Wire layout: header = magic 4 bytes + version `u16` LE + width `u32` LE + height `u32` LE + op count `u32` LE; op tags `Clear=1`, `FillRect=2`, `StrokeRect=3`, `PushClip=4`, `PopClip=5`; each op payload is fixed little-endian fields in enum order (`f32` as `to_bits().to_le_bytes()`); `PopClip` has an empty payload. Validation (both encode and decode): `width`/`height` in `1..=MAX_DIMENSION`, op count `<= MAX_OPS`, finite rect/width values, non-negative rect sizes, positive stroke width, clip push/pop balanced with no pop at depth zero.

- [ ] **Step 1: Write the failing contract tests**

```rust
#[test]
fn encode_header_and_ops_exact_bytes() {
    let list = DisplayList {
        width: 320,
        height: 240,
        ops: vec![
            Op::Clear { color: Color { r: 255, g: 255, b: 255, a: 255 } },
            Op::FillRect {
                rect: Rect { x: 8.0, y: 16.0, width: 100.0, height: 40.0 },
                color: Color { r: 0, g: 128, b: 255, a: 255 },
            },
            Op::PushClip { rect: Rect { x: 0.0, y: 0.0, width: 320.0, height: 240.0 } },
            Op::PopClip,
        ],
    };
    let bytes = encode(&list).expect("valid list encodes");
    assert_eq!(&bytes[..4], b"OMDL");
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 1);
    assert_eq!(u32::from_le_bytes(bytes[6..10].try_into().unwrap()), 320);
    assert_eq!(u32::from_le_bytes(bytes[10..14].try_into().unwrap()), 240);
    assert_eq!(u32::from_le_bytes(bytes[14..18].try_into().unwrap()), 4);
    assert_eq!(bytes[18], 1);
    assert_eq!(decode(&bytes).unwrap(), list);
}
```

Also add tests: `decode_rejects_bad_magic`, `decode_rejects_version_2`, `decode_rejects_every_truncation`, `decode_rejects_trailing_bytes`, `decode_rejects_unknown_op_tag`, `decode_rejects_non_finite_and_negative_rect`, `decode_rejects_unbalanced_clip`, `encode_rejects_oversized_dimension_and_too_many_ops`.

```rust
#[test]
fn decode_rejects_unbalanced_clip() {
    let list = DisplayList { width: 16, height: 16, ops: vec![Op::PopClip] };
    assert_eq!(encode(&list), Err(DisplayListError::UnbalancedClip));
}
```

- [ ] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-displaylist`
Expected: FAIL — package/crate and functions do not exist.

- [ ] **Step 3: Implement the wire format and validator**

Implement the header/op encoding as an explicit immutable byte buffer (`Vec::with_capacity`), a bounds-checked reader with a cursor that never borrows past the slice, and a shared `validate(&DisplayList)` used by both `encode` and `decode`.

- [ ] **Step 4: Run it and watch it pass**

Run: `pixi run cargo test -p omnilet-displaylist`
Expected: PASS — all contract tests green, zero clippy warnings.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-displaylist Cargo.lock
git commit -m "feat(displaylist): add binary DisplayList v1 contract crate"
```

---

### Task 2: taffy layout to DisplayList and hit regions

**Files:**
- Create: `crates/omnilet-hmi-render/Cargo.toml`
- Create: `crates/omnilet-hmi-render/src/lib.rs`
- Create: `crates/omnilet-hmi-render/src/layout.rs`
- Create: `crates/omnilet-hmi-render/tests/layout.rs`

**Interfaces:**
- Consumes: `omnilet_displaylist::{Color, DisplayList, Op, Rect}` from Task 1.
- Produces:
  - `pub enum Direction { Row, Column }`
  - `pub struct Size { pub width: u32, pub height: u32 }`
  - `pub struct LayoutNode { pub id: Option<u32>, pub direction: Direction, pub width: Option<f32>, pub height: Option<f32>, pub padding: f32, pub gap: f32, pub fill: Option<Color>, pub stroke: Option<(Color, f32)>, pub children: Vec<LayoutNode> }`
  - `pub struct HitRegion { pub id: u32, pub rect: Rect }`
  - `pub struct LayoutOutput { pub display_list: DisplayList, pub hits: Vec<HitRegion> }`
  - `pub enum LayoutError { InvalidViewport, InvalidNode, LayoutOverflow }`
  - `pub fn layout_tree(root: &LayoutNode, viewport: Size, clear: Color) -> Result<LayoutOutput, LayoutError>`

Rules: reject zero/oversized viewport (`MAX_DIMENSION`), negative padding/gap/size, zero stroke width; map each node to a taffy style with `Display::Flex`, `FlexDirection::Row/Column`, `Size` from `Some` dimensions and `auto()` for `None`, `padding` on all four edges, and taffy `gap` for the main axis; compute layout at the viewport with taffy; emit `Clear { color: clear }` first; walk nodes pre-order to emit `FillRect` then `StrokeRect` (if configured) using taffy absolute location plus size, and push `HitRegion` for nodes with `id: Some(id)` in the same pre-order; all returned rects/sizes must be finite and non-negative (otherwise `LayoutOverflow`).

- [ ] **Step 1: Write the failing layout tests**

```rust
#[test]
fn column_row_fixture_matches_taffy_geometry_and_paint_order() {
    let root = LayoutNode {
        id: None,
        direction: Direction::Column,
        width: Some(320.0),
        height: Some(240.0),
        padding: 8.0,
        gap: 8.0,
        fill: Some(Color { r: 240, g: 240, b: 240, a: 255 }),
        stroke: None,
        children: vec![
            LayoutNode {
                id: Some(1),
                direction: Direction::Row,
                width: Some(304.0),
                height: Some(40.0),
                padding: 0.0,
                gap: 0.0,
                fill: Some(Color { r: 255, g: 0, b: 0, a: 255 }),
                stroke: None,
                children: vec![],
            },
            LayoutNode {
                id: Some(2),
                direction: Direction::Row,
                width: Some(304.0),
                height: Some(40.0),
                padding: 0.0,
                gap: 4.0,
                fill: None,
                stroke: None,
                children: vec![
                    LayoutNode {
                        id: Some(3),
                        direction: Direction::Row,
                        width: Some(100.0),
                        height: Some(40.0),
                        padding: 0.0,
                        gap: 0.0,
                        fill: Some(Color { r: 0, g: 255, b: 0, a: 255 }),
                        stroke: None,
                        children: vec![],
                    },
                    LayoutNode {
                        id: Some(4),
                        direction: Direction::Row,
                        width: Some(150.0),
                        height: Some(40.0),
                        padding: 0.0,
                        gap: 0.0,
                        fill: Some(Color { r: 0, g: 0, b: 255, a: 255 }),
                        stroke: None,
                        children: vec![],
                    },
                ],
            },
        ],
    };
    let out = layout_tree(&root, Size { width: 320, height: 240 },
                          Color { r: 255, g: 255, b: 255, a: 255 }).unwrap();
    assert!(matches!(out.display_list.ops[0], Op::Clear { .. }));
    assert_eq!(out.hits, vec![
        HitRegion { id: 1, rect: Rect { x: 8.0, y: 8.0, width: 304.0, height: 40.0 } },
        HitRegion { id: 2, rect: Rect { x: 8.0, y: 56.0, width: 304.0, height: 40.0 } },
        HitRegion { id: 3, rect: Rect { x: 8.0, y: 56.0, width: 100.0, height: 40.0 } },
        HitRegion { id: 4, rect: Rect { x: 112.0, y: 56.0, width: 150.0, height: 40.0 } },
    ]);
    assert_eq!(out.display_list.ops.len(), 5); // clear + root fill + row1 fill + row2 child fills
}
```

Also add `rejects_invalid_viewport_node_and_stroke` and `emits_stroke_after_fill_and_clips_parent_paint_order`.

- [ ] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-hmi-render`
Expected: FAIL — crate and `layout_tree` do not exist.

- [ ] **Step 3: Implement the layout crate**

Add pinned dependencies with `pixi run cargo add -p omnilet-hmi-render omnilet-displaylist --path crates/omnilet-displaylist`, `pixi run cargo add -p omnilet-hmi-render omnilet-render --path crates/omnilet-render`, `pixi run cargo add -p omnilet-hmi-render taffy skia-safe`; read the fetched taffy/skia-safe source docs before coding their APIs (source-driven-development), commit `Cargo.lock`. Implement `layout_tree` using taffy `TaffyTree::new()`, `new_leaf_with_context`/`new_with_children`, `compute_layout`, and absolute `Layout::location`/`size` converted to `f32` rects. Keep `display_list` and `hits` derived from one pre-order walk; do not mutate taffy nodes after layout.

- [ ] **Step 4: Run it and watch it pass**

Run: `pixi run cargo test -p omnilet-hmi-render`
Expected: PASS — layout and validation tests green; clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-render Cargo.lock
git commit -m "feat(hmi): lay out style tree with taffy into DisplayList and hit regions"
```

---

### Task 3: skia-safe CPU headless renderer behind frozen `Renderer`

**Files:**
- Create: `crates/omnilet-hmi-render/src/renderer.rs`
- Create: `crates/omnilet-hmi-render/src/lib.rs` (re-exports `layout` + `renderer`)
- Create: `crates/omnilet-hmi-render/tests/renderer.rs`
- Create: `crates/omnilet-hmi-render/tests/golden/d1-headless.png`

**Interfaces:**
- Consumes: Task 1 `DisplayList::{decode, encode}`, `Op`, `Rect`; Task 2 `LayoutOutput`; existing `omnilet_render::{Renderer, RenderCommands, DamageReport, RenderError, SurfaceHandle}`.
- Produces:
  - `pub struct HeadlessSurface { pub width: u32, pub height: u32 }`
  - `pub struct Frame { pub width: u32, pub height: u32, pub rgba: Vec<u8>, pub png: Vec<u8> }`
  - `pub struct HeadlessRenderer { /* private */ }` with `pub fn new() -> Self`, `pub fn frame(&self) -> Option<&Frame>`, `pub fn full_redraw(&self) -> bool`
  - `impl Renderer for HeadlessRenderer`:
    - `attach`: downcasts `SurfaceHandle.0` to `HeadlessSurface`; width/height must be `1..=MAX_DIMENSION`; second attach returns `Err(RenderError::AttachFailed("already attached"))`; wrong payload returns `AttachFailed("headless surface required")`.
    - `submit`: unattached -> `AttachFailed("attach before submit")`; decode failure or dimension mismatch with attached surface -> `CommandsRejected(...)`; renders to a fresh skia-safe raster surface each frame, then stores `Frame` (`rgba` = N32 premultiplied converted to RGBA8 bytes; `png` = skia-safe PNG encoding).
    - `report_damage`: sets `full_redraw = damage.full_redraw` (D1 always accepts full redraw; rect damage belongs to D3).

Rendering contract: `Clear` fills the whole surface with `Src` blend; `FillRect` and `StrokeRect` draw in op order with anti-aliasing disabled for deterministic pixels; `PushClip` intersects/clips with the clip stack and `PopClip` restores the previous clip; `StrokeRect` draws a stroked border of the given width inside the rect extents; no text ops in v1.

- [ ] **Step 1: Write the failing renderer tests**

```rust
fn render_through_trait(bytes: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut concrete = HeadlessRenderer::new();
    {
        let r: &mut dyn Renderer = &mut concrete;
        r.attach(SurfaceHandle(Box::new(HeadlessSurface { width, height }))).unwrap();
        r.submit(RenderCommands { payload: bytes }).unwrap();
        r.report_damage(DamageReport { full_redraw: true });
    }
    assert!(concrete.full_redraw());
    concrete.frame().expect("frame stored").png.clone()
}

#[test]
fn renderer_renders_encoded_layout_to_golden_png_and_repeats_identically() {
    let out = fixture_layout();
    let bytes = omnilet_displaylist::encode(&out.display_list).unwrap();
    let png_a = render_through_trait(&bytes, 320, 240);
    let png_b = render_through_trait(&bytes, 320, 240);
    assert_eq!(png_a, png_b);
    let golden = include_bytes!("golden/d1-headless.png");
    assert_eq!(png_a.as_slice(), golden.as_slice());
}
```

Add tests: `submit_before_attach_and_wrong_surface_fail`, `malformed_display_list_returns_commands_rejected`, `clip_does_not_leak_across_frames`, `dimension_mismatch_rejected`.

- [ ] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-hmi-render renderer_`
Expected: FAIL — `HeadlessRenderer` and golden file do not exist.

- [ ] **Step 3: Implement the headless renderer**

Add `omnilet-render` dependency if Task 2 did not already add it. Use `skia_safe::Surface::new_raster_n32_premul(Some((w, h)))`, `skia_safe::Canvas::{clear, draw_rect, save, restore, clip_rect}`, `skia_safe::Paint` with anti-alias off, `skia_safe::Rect::from_xywh`, `skia_safe::Color4f` (premultiplied when `a < 255`), `skia_safe::EncodedImageFormat::Png`; convert the raster `Pixmap` to RGBA bytes by reading `rgba_unpremul` / `read_pixels` per skia-safe API. Keep all rendering state local to a `submit` call so frames cannot leak.

- [ ] **Step 4: Run it, generate the golden once, and confirm it passes**

Run: `pixi run cargo test -p omnilet-hmi-render renderer_` once with the renderer output written to `crates/omnilet-hmi-render/tests/golden/d1-headless.png` via a temporary test-only writer (remove the writer afterwards; the committed test compares bytes only and must never overwrite the golden). Run again: `pixi run cargo test -p omnilet-hmi-render renderer_`
Expected: PASS — repeat-run bytes equal and equal to the checked-in golden; malformed/clip/mismatch tests pass.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-render Cargo.lock
git commit -m "feat(hmi): add skia-safe CPU headless renderer behind frozen Renderer"
```

---

### Task 4: Pointer input injection and hit-test contract

**Files:**
- Create: `crates/omnilet-hmi-render/src/input.rs`
- Create: `crates/omnilet-hmi-render/tests/input.rs`
- Modify: `crates/omnilet-hmi-render/src/lib.rs`

**Interfaces:**
- Consumes: Task 2 `HitRegion`, `LayoutOutput`, `layout_tree`.
- Produces:
  - `pub fn hit_test(hits: &[HitRegion], x: f32, y: f32) -> Option<u32>`
  - `pub struct PointerEvent { pub x: f32, pub y: f32 }`
  - `pub fn inject_pointer(hits: &[HitRegion], event: PointerEvent) -> Option<u32>` (delegates to `hit_test`; D1 input contract has press only, no bubbling)

Rules: iterate `hits` in reverse (topmost last-emitted wins); a region matches when `x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height` and `width > 0 && height > 0`; non-finite coordinates return `None`.

- [ ] **Step 1: Write the failing input tests**

```rust
#[test]
fn overlapping_regions_pick_topmost_and_edges_are_half_open() {
    let hits = vec![
        HitRegion { id: 1, rect: Rect { x: 0.0, y: 0.0, width: 100.0, height: 40.0 } },
        HitRegion { id: 2, rect: Rect { x: 50.0, y: 0.0, width: 100.0, height: 40.0 } },
        HitRegion { id: 3, rect: Rect { x: 10.0, y: 10.0, width: 0.0, height: 10.0 } },
    ];
    assert_eq!(hit_test(&hits, 10.0, 10.0), Some(1));
    assert_eq!(hit_test(&hits, 50.0, 10.0), Some(2));
    assert_eq!(hit_test(&hits, 100.0, 10.0), Some(2));
    assert_eq!(hit_test(&hits, 150.0, 10.0), None);
    assert_eq!(hit_test(&hits, 10.0, 40.0), None);
    assert_eq!(hit_test(&hits, f32::NAN, 10.0), None);
}
```

Also add `injects_pointer_into_layout_fixture_boxes` using Task 2's fixture coordinates and `zero_size_and_outside_return_none`.

- [ ] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p omnilet-hmi-render input_`
Expected: FAIL — `hit_test` and `inject_pointer` do not exist.

- [ ] **Step 3: Implement `hit_test` / `inject_pointer`**

Implement the reverse scan with an explicit finite-coordinate guard and no allocations.

- [ ] **Step 4: Run it and watch it pass**

Run: `pixi run cargo test -p omnilet-hmi-render`
Expected: PASS — input tests plus Tasks 1-3 suites green; `pixi run cargo clippy -p omnilet-displaylist -p omnilet-hmi-render --all-targets -- -D warnings` clean.

- [ ] **Step 5: Commit**

```bash
git add crates/omnilet-hmi-render
git commit -m "feat(hmi): add half-open topmost pointer hit testing"
```

---

### Task 5: Module doc, evidence log, and closeout

**Files:**
- Create: `docs/modules/hmi-renderer.md`
- Modify: `docs/modules/README.md`
- Create: `docs/plans/track-h-displaylist-v1/evidence/d1.log`
- Modify: `docs/plans/README.md` (state row updated on delivery)
- Modify: `docs/plans/track-h-displaylist-v1/PLAN.md` (header/checkboxes at closeout)
- Modify: `docs/plans/mvp-long-range/PLAN.md` (Task D1 outcome line)
- Modify: `.agents/memorys/status.md`

**Interfaces:**
- Consumes: Tasks 1-4 crate APIs/tests and the checked-in golden PNG; D55/D28 closeout rules.
- Produces: a living module doc with contract summary, wire format table, commands, golden sha256, and explicit D1 gaps (no text/shaping, no wgpu presentation, no resize/detach/device-lost/rect damage); a tracked evidence log `d1.log` recording fresh command outputs.

- [ ] **Step 1: Run the full verification set and capture fresh outputs**

Run:
```bash
pixi run cargo test -p omnilet-displaylist
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run test-unit
pixi run ci-all
```
Expected: all commands exit 0; `ci-all` 23/23; record the exact output lines, golden PNG sha256 (`sha256sum crates/omnilet-hmi-render/tests/golden/d1-headless.png`), and Rust/dependency versions in `docs/plans/track-h-displaylist-v1/evidence/d1.log`.

- [ ] **Step 2: Write the module doc and sync indexes**

Write `docs/modules/hmi-renderer.md` (English-only, C4) and add its row to `docs/modules/README.md`; update `docs/plans/README.md` row to `✅ delivered` only after every task checkbox is checked; update `docs/plans/mvp-long-range/PLAN.md` Task D1 outcome with the evidence path; update `.agents/memorys/status.md` Phase status/next steps with the measured state.

- [ ] **Step 3: Archive the plan and verify docs gates**

Run `git mv docs/plans/track-h-displaylist-v1 docs/plans/_archive/track-h-displaylist-v1` after updating links; run `pixi run agent-sync`, `pixi run ci-all`, `pixi run accept-mvp` (must remain `pass`; D1 changes no checklist entry), and `git status --short` (clean after commit).

Expected: `ci-all` 23/23, `accept-mvp` pass, plan archived under `_archive/`, module index/status synced.

- [ ] **Step 4: Final commit**

```bash
git add crates/omnilet-displaylist crates/omnilet-hmi-render docs/modules docs/plans .agents/memorys Cargo.lock AGENTS.md
git commit -m "docs(hmi): close Track H D1 DisplayList headless renderer round"
```

---

## Non-goals (D55)

- Text ops and text shaping/font pinning (D3 or later ruling).
- wgpu GPU presentation, windowed host surface, IME/accessibility, OSR (D3).
- Compiler HMI target emission and shared semantic parity fixtures (D2).
- Changing frozen `Renderer` ops or adding lifecycle extension slots for resize/detach/device-lost/rect damage (D3 or new ruling).
- Any MVP checklist/evidence status change; T4 real-device sampling stays pending/unverified.
- Performance claims/thresholds; A1 benchmark remains record-only evidence under D51/Adjudication 1.

## Self-review

- [x] Every D55/D1 requirement maps to a task: contract -> Task 1; taffy layout -> Task 2; skia-safe headless + golden -> Task 3; input injection -> Task 4; evidence/docs/closeout -> Task 5; text/wgpu/lifecycle extension explicitly non-goals.
- [x] Every task has a failing test/step before code: Task 1 contract tests; Task 2 layout test; Task 3 renderer/golden tests; Task 4 input tests; Task 5 evidence/gates.
- [x] Every Produces name is consumed by a later task: displaylist types -> Tasks 2-3; layout output/hit regions -> Tasks 3-4; module APIs -> Task 5 docs.
- [x] Every verification command is a real task or `pixi run <cargo>` command used elsewhere in this repo (`pixi run test-unit`, `pixi run ci-all`, `pixi run accept-mvp`).
- [x] No step decides nothing: wire format, op tags, validation, APIs, error variants, fixture geometry, golden path, and hit-test rules are fixed above.
- [x] Global Constraints carry exact values: edition 2024, zero-dependency displaylist, frozen Renderer ops, MAX_DIMENSION/MAX_OPS, little-endian/f32 bits, 800-line cap, clippy `-D warnings`, C4/D28/D55.
- [x] Review Focus lines each name an owning test: 1 -> contract.rs/frozen_renderer.rs; 2 -> layout.rs; 3 -> renderer.rs; 4 -> input.rs; 5 -> frozen_renderer.rs.
