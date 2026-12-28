# Gallery Interactive-State Pixel Regression Implementation Plan

> Status: ✅ delivered and archived 2026-12-28 | opened 2026-12-28 | Adjudications 1-2 ruled A/A (2026-12-28, user-adjudicated one by one); Tasks 1-3 delivered; workspace 374 passed + 15 ignored, compiler 272; ci-all 24/24
> Goal: extend the existing gallery Native/Web parity gate from the 7 initial section frames to a deterministic catalog of post-interaction states, comparing geometry, text_rect, text/styles and full-frame pixels node by node for every state.
> Attachments: none — PLAN.md only; execution writes command logs under `docs/plans/gallery-interactive-parity/evidence/`.
> Rulings: user direction 2026-12-28 to add interactive-state pixel regression on top of commit `1727403`; D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs); baseline gate `gate-gallery-parity` is a 24th ci-all task.
> Execution gate: **OPENED** 2026-12-28 by explicit user start authorization; Tasks 1-3 run in order.

## Adjudications (2026-12-28, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | A | Focused-input caret: both comparison sides deterministically exclude caret pixels; Native emits caret `mask_rects`, Web keeps `caret: 'hide'`, and the gate masks the same rects in both frames; caret/selection rendering is an explicit non-goal covered by existing D7/D9 input tests |
| 2 | A | Focus-style coverage: add normalized `outline_width` and `outline_color` computed-style fields to both dumps and exact tree comparison; keep the existing >=95% full-frame pixel floor; planted-red proof adds only a focus outline |

Residual accepted by adjudication 2-A: unenumerated pixel-only differences smaller than the 5% full-frame floor remain outside this gate; the explicit outline style fields are the interactive focus-ring guard.

## Global Constraints

- Existing 7-section checks remain in place and are not relaxed: rect and text_rect tolerance <=1px; exact role/text/background/border/text_color/font_size; full-frame pixel equality >=95% per section.
- Shared node dumps for both sections and states additionally emit normalized `outline_width` and `outline_color` and compare them exactly; Native emits `outline_width: 0` and `outline_color: null` because HMI has no outline primitive. This strictly adds focus-style coverage to the existing section comparison as well as the new state comparison.
- Interactive-state frames use the same comparison function and the same thresholds (<=1px geometry, exact styles/text, >=95% pixels) as the section baseline; errors name the state path.
- Determinism: fixed viewport 1024x712, deviceScaleFactor 1; each state starts from a fresh NativeView or fresh page load; markers/absent text are awaited before capture; two requestAnimationFrame ticks; Playwright screenshots use `animations: 'disabled'` and `caret: 'hide'`. Native emits `mask_rects` from `NativeView::caret()`; the gate masks those rectangles in both frames before pixel equality, so both sides deterministically exclude caret pixels. Caret rendering/selection visuals are an explicit non-goal covered by existing D7/D9 tests; gate validation requires `input-focused` to carry a non-empty mask and other states to carry an empty mask.
- Tracked docs and code comments are English-only (D33/C4); user-facing text uses ASCII cards/lists (C2); files stay <=800 lines; no new dependencies.
- Tests fail first (RED then GREEN); behavior code in the gallery app, compiler, or HMI renderer is not changed in this round. If a state exposes a real Native/Web mismatch, stop and record it as a separate finding; do not raise the pixel threshold or mask it. The only allowed mask is the adjudicated native caret `mask_rects` exclusion.
- `pixi run ci-all` must end with 0 red / 24 check tasks; `pixi run gate-gallery-parity` must remain in the `ci` depends-on list.

## Interactive State Catalog (pinned)

| State name | Native actions | Web actions | Expected exact leaf markers | Expected absent leaf |
|---|---|---|---|---|
| `buttons-increment` | `Tap("selectButtons")`, `Tap("incButton")` | click `Buttons`, click `Increment` | `Count: 1`, `Echo: increment` | none |
| `buttons-echo` | `Tap("selectButtons")`, `Tap("echoButton")` | click `Buttons`, click `Echo tap` | `Echo: tapped` | none |
| `buttons-reset` | `Tap("selectButtons")`, `Tap("incButton")`, `Tap("resetButton")` | click `Buttons`, click `Increment`, click `Reset` | `Count: 0`, `Echo: reset` | none |
| `lists-add-toggle` | `Tap("selectLists")`, `Tap("addItem")`, `Tap("togglePanel")` | click `Lists`, click `Add item`, click `Toggle panel` | `Item 3`, `Items: 3` | `Conditional panel visible` |
| `state-reactive-ref` | `Tap("selectState")`, `Tap("incState")`, `Tap("bumpRef")` | click `State`, click `Reactive +1`, click `Ref +1` | `Reactive count: 1`, `Ref counter: 8`, `Computed doubled: 2`, `Watch log: 0 -> 1` | none |
| `state-reset` | `Tap("selectState")`, `Tap("incState")`, `Tap("bumpRef")`, `Tap("resetState")` | click `State`, click `Reactive +1`, click `Ref +1`, click `Reset` | `Reactive count: 0`, `Ref counter: 0`, `Computed doubled: 0`, `Watch log: 1 -> 0` | none |
| `input-focused` | `Tap("selectInput")`, `FocusInput(0)` | click `Input`, click placeholder `First field` | `Counts: 0/0/1/0` | none |
| `input-edited` | `Tap("selectInput")`, `FocusInput(0)`, `Type("Hi")`, `KeyEnter`, `Blur` | click `Input`, click `First field`, `fill("Hi")`, press `Enter`, blur | `Echo: blur=Hi`, `Counts: 1/1/1/1` | none |
| `updates-tick` | `Tap("selectUpdates")`, `Tap("tickUpdate")` | click `Updates`, click `Tick update` | `Updates: 1`, `Partial update note: tick 1` | none |
| `updates-reset` | `Tap("selectUpdates")`, `Tap("tickUpdate")`, `Tap("resetUpdates")` | click `Updates`, click `Tick update`, click `Reset updates` | `Updates: 0`, `Partial update note: reset` | none |

Leaf markers are exact trimmed leaf text, not substring matches. Any state that cannot reach its markers on either side fails the gate before pixel comparison.

## Review Focus

1. **Both sides execute the wrong sequence and still match**: markers and absent leaves are checked independently in Rust and the browser script, while Python pins the exact state-name catalog; a missing or wrong action fails before comparison (pinned by Task 1 catalog/marker test and Task 2 catalog checks).
2. **Focus caret or animation causes flaky screenshots**: each state uses a fresh page/session, Web `caret: 'hide'`, Native caret `mask_rects` applied to both frames, `animations: 'disabled'`, and two rAF ticks; `input-focused` must have non-empty mask and all other states empty mask; the gate is run twice in Task 2 and must produce identical structural/pixel verdicts.
3. **One side omits a state or emits states in another order**: Python compares native names, web names, and the pinned 10-name list exactly; mismatch is a `GALLERY_PARITY_ERROR` catalog failure (Task 2).
4. **Input event semantics differ between native key injection and browser fill**: `Type("Hi")` is one text key event and `fill("Hi")` is one input event, pinned by exact `Counts: 1/1/1/1` in both catalogs (Task 1/2).
5. **Pixel threshold hides a real interactive defect**: exact outline style fields catch a focus ring even though its area is under 5%, and the planted-red proofs cover both a padding shift and an outline-only change; rect/text_rect/style diffs localize the state path, then restore green (Task 2).

---

### Task 1: Native interactive-state catalog and state dump mode

**Files:**
- Create: `crates/omnilet-gallery/src/interactive_states.rs`
- Modify: `crates/omnilet-gallery/src/lib.rs` (export `pub mod interactive_states;`)
- Modify: `crates/omnilet-gallery/examples/layout_dump.rs`
- Test: `crates/omnilet-gallery/tests/interactive_states.rs`

**Interfaces:**
- Consumes: `NativeView::{load, tap_method, handle, session}`, `HostInputEvent::{PointerTap, Key, Focused}`, `EditKey::Enter`, `DynamicNode`, `serde_json`.
- Produces:
  - `pub enum StateAction { Tap(&'static str), FocusInput(usize), Type(&'static str), KeyEnter, Blur }`
  - `pub struct StateScenario { pub name: &'static str, pub actions: &'static [StateAction], pub markers: &'static [&'static str], pub absent: &'static [&'static str] }`
  - `pub const STATE_SCENARIOS: &[StateScenario]` with the exact 10 rows from the catalog table
  - `pub fn apply_native(view: &mut NativeView, scenario: &StateScenario) -> Result<(), GalleryError>`
  - `pub fn check_markers(tree: &DynamicNode, scenario: &StateScenario) -> Result<(), GalleryError>`
  - `layout_dump` CLI adds `--mode sections|states` (default `sections`); states mode loads a fresh `NativeView::load(hmi_dir)` per scenario, calls `apply_native` and `check_markers`, dumps `{"state": name, "tree": tree, "mask_rects": [[x, y, width, height], ...]}` entries in catalog order (mask rects from `NativeView::caret()`), and writes `<name>.ppm` when `--frames-dir` is given.
  - Native `dump_node` emits `outline_width: 0` and `outline_color: null` for every node so the shared tree schema includes focus-style fields.

- [x] **Step 1: Write the failing tests**

```rust
// crates/omnilet-gallery/tests/interactive_states.rs
mod common;
use common::gallery_hmi_dir;
use omnilet_gallery::interactive_states::{STATE_SCENARIOS, StateScenario, apply_native, check_markers};
use omnilet_gallery::native_view::NativeView;

#[test]
fn state_scenarios_cover_interaction_states() {
    let names: Vec<&str> = STATE_SCENARIOS.iter().map(|s| s.name).collect();
    assert_eq!(names, vec![
        "buttons-increment", "buttons-echo", "buttons-reset", "lists-add-toggle",
        "state-reactive-ref", "state-reset", "input-focused", "input-edited",
        "updates-tick", "updates-reset",
    ]);
    assert!(STATE_SCENARIOS.iter().all(|s| !s.actions.is_empty() && !s.markers.is_empty()));
}

#[test]
fn state_scenarios_reach_expected_native_markers() {
    for scenario in STATE_SCENARIOS {
        let mut view = NativeView::load(gallery_hmi_dir()).unwrap();
        apply_native(&mut view, scenario).unwrap();
        check_markers(view.session().tree(), scenario).unwrap();
    }
    let bogus = StateScenario {
        name: "bogus",
        actions: &[],
        markers: &["missing marker"],
        absent: &[],
    };
    let view = NativeView::load(gallery_hmi_dir()).unwrap();
    assert!(check_markers(view.session().tree(), &bogus).is_err());
}
```

Keep the two test names above; every catalog scenario must have non-empty actions and non-empty markers.

- [x] **Step 2: Run them and watch them fail**

Run: `pixi run cargo test -p omnilet-gallery --test interactive_states`
Expected: FAIL — module `interactive_states` missing / compile failure.

- [x] **Step 3: Implement the catalog, native actions, marker checker, and dump mode**

`FocusInput(index)` finds the nth `DynamicNode` with `node.input.is_some()`, looks up its rect in `view.session().frame().nodes`, and calls `view.handle(HostInputEvent::PointerTap { x: center_x, y: center_y })`. `Type(text)` sends one `HostInputEvent::Key { key: None, text: Some(text.into()), repeat: false }`; `KeyEnter` sends `EditKey::Enter`; `Blur` sends `HostInputEvent::Focused(false)`. `check_markers` requires every marker to equal some leaf `node.text` exactly and every absent string to equal no leaf `node.text`. In states mode, after actions read `view.caret()` and serialize its `InputCaretPixels` rectangle as `mask_rects` (empty vector when `None`).

- [x] **Step 4: Run tests and example**

Run: `pixi run cargo test -p omnilet-gallery --test interactive_states`
Expected: PASS, 2 tests.
Run: `pixi run pnpm --dir compiler exec tsx src/cli.ts --dir "$PWD/examples/hmi-gallery" --out /tmp/opencode/gallery-state-hmi --target hmi --app-id dev.omnilet.gallery`
Then: `pixi run cargo run --quiet -p omnilet-gallery --example layout_dump -- --hmi-dir /tmp/opencode/gallery-state-hmi --mode states --frames-dir /tmp/opencode/gallery-state-frames`
Expected: JSON array of 10 `{"state": ...}` entries in catalog order and 10 `.ppm` files.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-gallery/src/interactive_states.rs crates/omnilet-gallery/src/lib.rs crates/omnilet-gallery/examples/layout_dump.rs crates/omnilet-gallery/tests/interactive_states.rs
git commit -m "feat(gallery): add interactive state scenario dump"
```

---

### Task 2: Web interactive-state dump and gate state comparisons

**Files:**
- Modify: `compiler/tests/browser/gallery_web_layout.mjs`
- Modify: `scripts/gallery_parity.py`

**Interfaces:**
- Consumes: native `layout_dump` sections array and `--mode states` array from Task 1; existing Chromium launch and tree dump logic.
- Produces:
  - `gallery_web_layout.mjs` accepts `--states-dir <dir>` alongside `--shots-dir <dir>` and always prints `{"sections": [{"section", "tree"}], "states": [{"state", "tree"}]}`. Every dumped node includes normalized `outline_width` (0 when `outline-style` is none) and `outline_color` (hex or null when width is 0) alongside the existing fields.
  - For each of the 10 state names, the script reloads the page from a clean load, runs the shared Web actions, waits until active leaf markers exist and absent leaf text is gone, waits two rAF ticks, screenshots `<states-dir>/<name>.png` with `{ animations: 'disabled', caret: 'hide' }`, and dumps the same tree shape as sections.
  - `scripts/gallery_parity.py` defines `STATES` with the exact 10 names, runs native sections, native states, and web once, validates all catalog names, runs `diff_node` (now also comparing `outline_width` and `outline_color`) for each state tree, computes `pixel_equal_percent(native_ppm, web_png, mask_rects=())` excluding masked pixels from both numerator and denominator, passes native state `mask_rects`, requires `input-focused` mask non-empty and all other state masks empty, applies the same 95% floor, and reports state errors as `state:<name>/...`.

- [x] **Step 1: Extend the gate first (RED)**

Add `STATES` and the state native/web invocations plus state tree/pixel checks to `scripts/gallery_parity.py`. Keep existing section checks unchanged. Run: `pixi run gate-gallery-parity`
Expected: FAIL — web output does not contain states / missing state screenshots.

- [x] **Step 2: Implement the Web state scenarios (GREEN)**

In `compiler/tests/browser/gallery_web_layout.mjs` add the 10 scenarios matching the catalog table. Use `page.getByRole('button', { name: ..., exact: true })` for section and action buttons; use `page.getByPlaceholder('First field')` for the input. For `input-edited`, sequence is click input, `fill('Hi')`, `press('Enter')`, then `blur()`. Use the exact leaf text wait predicate; do not use substring `getByText`.

Run: `pixi run gate-gallery-parity`
Expected: PASS with output containing `sections=7`, `states=10`, `state_pixel_min>=95.0` (new `state_pixel_min` field), and 7 section pixel percentages plus per-state state pixel results.

- [x] **Step 3: Run twice and prove the gate bites**

Run `pixi run gate-gallery-parity` twice; record both lines and confirm identical section/state percentages.
Planted-red proofs:
1. Padding shift: temporarily change the `buttons-increment` Web action to set `paddingLeft = '20px'` on `.omnilet-action-btn` after its markers appear, run `pixi run gate-gallery-parity`, expect nonzero with an error naming `state:buttons-increment` and a `rect` or `text_rect` mismatch; revert the temporary edit and confirm the gate is green again.
2. Focus outline only: temporarily set `style.outline = '2px solid #ff0000'` on `.omnilet-action-btn` in `buttons-increment` after its markers appear (geometry unchanged and pixel difference stays under 5%), run `pixi run gate-gallery-parity`, expect nonzero with `state:buttons-increment` and an `outline_width` or `outline_color` mismatch; revert and confirm green again.
Record the exact failure and recovery lines for both proofs in the evidence log in Task 3.

- [x] **Step 4: Commit**

```bash
git add compiler/tests/browser/gallery_web_layout.mjs scripts/gallery_parity.py
git commit -m "test(gallery): add interactive state parity regression"
```

---

### Task 3: Contract, evidence, memory, and closeout

**Files:**
- Modify: `docs/modules/hmi-compiler-target.md`
- Create: `docs/plans/gallery-interactive-parity/evidence/interactive-parity.log`
- Modify: `.agents/memorys/status.md`
- Modify: `docs/plans/README.md` (row state delivered at closeout)

**Interfaces:**
- Consumes: Task 1 test/example results, Task 2 gate lines and planted-red proof.
- Produces: updated parity-gate contract, archived evidence log, status/index state, and final gate output.

- [x] **Step 1: Update the SDD contract**

In `docs/modules/hmi-compiler-target.md` extend the gallery parity gate contract paragraph with: the 10 interactive state names, fresh-session/page determinism, `<name>.ppm`/`<name>.png` state frames, same geometry/text_rect/style/pixel thresholds, the exact-leaf marker/absent contract, normalized `outline_width`/`outline_color` checks, and the caret `mask_rects` exclusion rule (input-focused non-empty mask, other states empty; caret/selection visuals non-goal covered by D7/D9 tests). Keep it to the existing paragraph style and English-only prose.

- [x] **Step 2: Record evidence, update status/index, and close the round**

Append exact commands and outputs to `docs/plans/gallery-interactive-parity/evidence/interactive-parity.log`: Task 1 test names/count and example state count; Task 2 two gate lines, both planted-red failure lines, restored green lines. Update `.agents/memorys/status.md` Next steps item 9 with the delivered state regression and measured counts. Update the `docs/plans/README.md` row to delivered, then move the plan with `git mv docs/plans/gallery-interactive-parity docs/plans/_archive/gallery-interactive-parity` and update the row link. Do not add a pitfall unless an actual new pitfall was hit; if one was hit, add it with symptom/root cause/solution/verification.

- [x] **Step 3: Run final gates**

Run:
- `pixi run cargo test -p omnilet-gallery --test interactive_states` — expected PASS, 2 tests.
- `pixi run gate-gallery-parity` — expected `GALLERY_PARITY ok sections=7 ... states=10 ... state_pixel_min>=95.0`.
- `pixi run test-unit` — expected workspace 374 passed + 15 ignored (previous 372 + 2 new tests), compiler 272, console 22, runtime 5, rule-schema 22.
- `pixi run language-gate`, `pixi run gate-prose`, `pixi run gate-numbering` — expected PASS.
- `pixi run ci-all` — expected `ci-all: 0 red / 24 check tasks (no early exit)`.

- [x] **Step 4: Commit and push**

```bash
git add -A docs/modules/hmi-compiler-target.md docs/plans .agents/memorys/status.md
git commit -m "docs(gallery): record interactive state parity regression"
git push origin master
```

---

## Self-review checklist

- [x] Every spec requirement maps to a task: native catalog/dump (Task 1), web dump + gate comparison + planted-red proofs (Task 2), contract/evidence/closeout (Task 3); caret/selection rendering is an explicit non-goal covered by fresh sessions, Web `caret: 'hide'`, Native `mask_rects`, and existing D7/D9 tests.
- [x] Every behavior task has a RED test before code: Task 1 missing-module/tests fail first; Task 2 gate fails before web state implementation; Task 3 is verification/closeout only.
- [x] Every Produces name is consumed later: `STATE_SCENARIOS`, `apply_native`, `check_markers`, and `--mode states` feed Task 2; `--states-dir` object shape feeds `gallery_parity.py`.
- [x] All commands are existing pixi task forms (`pixi run cargo test ...`, `pixi run gate-gallery-parity`, `pixi run test-unit`, `pixi run ci-all`, `pixi run language-gate`, `pixi run gate-prose`, `pixi run gate-numbering`).
- [x] Global Constraints carry exact thresholds, viewport, and determinism values; no step leaves an undecided value.
- [x] Review Focus lines each pin a test/guard: marker drift (Task 1/2), caret/animation determinism and mask presence (Task 2 two runs + mask validation), catalog omission (Task 2), input event semantics (Task 1/2), hidden interactive defect (Task 2 padding + outline planted-red).
