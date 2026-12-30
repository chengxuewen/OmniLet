# Linux Full Gate Repair Implementation Plan

> Status: ✅ delivered 2026-12-30 | opened 2026-12-30
> Goal: make the Ubuntu/Linux full gate chain green by rotating and trimming resident memory, repairing generated layers, patching the two macOS/wry advisories, refreshing Linux gallery pins, and clearing Linux clippy errors, with recorded evidence.
> Attachments: evidence/linux-full-gate.log
> Rulings: Adjudications 1-4 (2026-12-30, user-adjudicated one by one; all A; recorded below); D11 (pixi single-source environment), D24 (machine anchors bind to ids), D28 (plan shape), D33/C4 (English-only), C2 (no circled-number glyphs), always-on constraints 1-5.
> Execution gate: **OPENED** by user 2026-12-30 (explicit user go: revise plan and start work); execute Tasks 1-9 sequentially.
> Revision: rev 3 (2026-12-30) — rev 2 applied plan review fixes (Task 5 `form_urlencoded 1.2.3` companion; Task 8 commit trailer 20-char minimum); rev 3 removed nonexistent `pixi run gate-instructions` from Task 4 (it is a sub-check inside `gate-agents`).

## Adjudication results (2026-12-30, user-adjudicated one by one; all A)

| # | Decision | Ruling |
|---|---|---|
| 1 | cargo-deny advisory handling | A: upgrade patch versions `url 2.5.9`, `cookie 0.18.3`, `tokio 1.54.1`; do not add ignore entries |
| 2 | resident memory budget trim | A: move historical status detail to `.agents/memorys/status-archived.md`; rewrite `status.md` compact (target total <= 17000 tok) |
| 3 | missing mobile evidence directories | A: point live docs to existing plan files (`PLAN.md`); no placeholder evidence files |
| 4 | Linux clippy remediation | A: refactor `caret_metrics` args into a small struct, alias `focused_input_layout` return type, fix `font.rs` `.iter()`; no new lint allows |

No open/deferred cards.

## Global Constraints

- All commands go through `pixi run` (D11); the full Linux sweep is `pixi run ci-all` with expected output `ci-all: 0 red / 24 check tasks (no early exit)`.
- Memory budget (`scripts/check-memory-budget.py`): hard cap 18000 tok, warn 17000 tok; this round targets total <= 17000 tok so no warn remains.
- Ledger rotation (`scripts/memory-rotate.py`): decisions limit 60000 chars, pitfalls limit 40000 chars; move ids append-only, never renumber or reuse ids, keep archive headers.
- Adjudication 1 A: `Cargo.lock` must resolve `url 2.5.9`, `cookie 0.18.3`, `tokio 1.54.1`; `deny.toml` stays unchanged (no new ignore entries). `Cargo.lock` ships with dependency changes (lockfile discipline).
- Adjudication 3 A: no placeholder evidence files; every live `docs/` path reference must point to an existing file/directory.
- Adjudication 4 A: no new `#[allow(clippy::...)]` suppressions; clippy must pass with `-D warnings`.
- Tracked docs and comments are English-only (D33/C4); no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate; if a verification command fails, stop and record the failure instead of masking it.
- Files stay under 800 lines; no `unwrap()` outside tests; no secrets in code, fixtures, or logs.
- No broad `cargo fmt`; format only touched `.rs` files with `rustfmt --edition 2024 <file>` when needed (edit-safety section 12).
- Evidence is tracked under the plan evidence directory and never gitignored (PIT-17).
- Linux fixed-X11 gallery outputs stay byte-for-byte exact:
  - `--check`: `GALLERY_NATIVE sections=7 input=ok edit=ok`, `GALLERY_WEB painted=1 served=4 click=ok key=ok`, `GALLERY_BACKENDS native_enabled=2 webgl=disabled webgpu=disabled`, `GALLERY_CHECK ok`.
  - `--smoke`: `GALLERY_WINDOW_SMOKE native=ok web=ok toggle=ok sections=7 caret=exact input=xtest`.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.

## Review Focus

1. **Ledger rotation breaks citations or id pointers** — moving D33-D35 and PIT-15..PIT-30 must keep every id and archived pointer resolvable; pinned by `pixi run gate-citations`, `pixi run gate-numbering`, and `pixi run gate-memory-ledger` in Task 1.
2. **Status rewrite loses current state or stays over budget** — the compact status must still carry the project/phase/open-item summary and stay inside both caps; pinned by the archived full copy in Task 2 and `pixi run gate-memory-budget` (<= 17000 tok).
3. **Generated layers drift or are hand-edited** — `AGENTS.md` and `.qoder/rules/common/testing.md` must be repaired only through `pixi run agent-sync`; pinned by `pixi run gate-agents` and `pixi run gate-generated` in Tasks 4 and 9.
4. **Dependency patch upgrades pull unrelated versions or break builds** — the `Cargo.lock` diff must stay limited to the three advisory packages, the known `form_urlencoded` companion bump required by `url 2.5.9`, and checksums, and the workspace must compile; pinned by the unfiltered deny check, `git diff Cargo.lock` review, and `pixi run cargo check --workspace` in Task 5.
5. **Linux pin refresh hides non-determinism or clippy refactors change caret/layout behavior** — the refreshed hashes must match the measured Ubuntu output on two consecutive runs and hmi-render tests must stay green after the parameter/type refactor; pinned by the repeated `section_render` runs in Task 6 and `pixi run cargo test -p omnilet-hmi-render` in Task 7.

---

### Task 1: Rotate over-limit memory ledgers

**Files:**
- Modify: `.agents/memorys/decisions.md`
- Modify: `.agents/memorys/decisions-archived.md`
- Modify: `.agents/memorys/pitfalls.md`
- Modify: `.agents/memorys/pitfalls-archived.md`

**Interfaces:**
- Consumes: `scripts/memory-rotate.py` (`LIMITS = {decisions: 60000, pitfalls: 40000}`) and the existing `*-archived.md` files.
- Produces: active `decisions.md` at 58668 chars (D33, D34, D35 moved) and active `pitfalls.md` at 38616 chars (PIT-15 through PIT-30 moved); both archives append the moved blocks with the existing rotation pointer header.

- [x] **Step 1: Observe the failing ledger gate**

Run: `pixi run gate-memory-ledger`
Expected: exit 1 with `.agents/memorys/decisions.md: 66553 chars > 60000 limit (+6553)` and `.agents/memorys/pitfalls.md: 64426 chars > 40000 limit (+24426)`.

- [x] **Step 2: Dry-run rotation to pin the moved ids**

Run: `pixi run memory-rotate`
Expected: `decisions: ... would move D33, D34, D35 ...` and `pitfalls: ... would move PIT-15 ... PIT-30 ...`.

- [x] **Step 3: Apply rotation**

Run: `pixi run memory-rotate --apply`
Expected: exit 0; both ledgers rewritten and the archive files contain the moved blocks.

- [x] **Step 4: Verify ledger, citation, numbering, and index gates**

Run:
```bash
pixi run gate-memory-ledger
pixi run gate-citations
pixi run gate-numbering
pixi run gate-memory-index
```
Expected: all exit 0; `decisions.md` <= 60000 chars and `pitfalls.md` <= 40000 chars; no D/PIT id renamed or reused.

- [x] **Step 5: Commit**

```bash
git add .agents/memorys/decisions.md .agents/memorys/decisions-archived.md .agents/memorys/pitfalls.md .agents/memorys/pitfalls-archived.md
git commit -m "chore(memory): rotate decisions and pitfalls ledgers" -m "- Memory: decisions.md pitfalls.md"
```
Expected: commit-msg hook passes; working tree clean.

---

### Task 2: Trim status.md into status-archived.md for resident budget

**Files:**
- Create: `.agents/memorys/status-archived.md`
- Modify: `.agents/memorys/status.md`

**Interfaces:**
- Consumes: current `.agents/memorys/status.md` (16866 chars / 4216 tok) and `scripts/memory-aggregate.py` which excludes `*-archived.md` from the generated digest.
- Produces: `.agents/memorys/status-archived.md` holding the full current status body verbatim under an archive header; compact `.agents/memorys/status.md` at <= 4000 chars so `scripts/check-memory-budget.py` reports total <= 17000 tok with margin.

- [x] **Step 1: Observe the failing budget gate**

Run: `pixi run gate-memory-budget`
Expected: exit 1 with `GATE-MEMORY-BUDGET total 20105 tok over 16 file(s)` and `GATE-MEMORY-BUDGET ✗ 20105 > 18000 hard cap`.

- [x] **Step 2: Archive the full status history and rewrite status.md compact**

Create `.agents/memorys/status-archived.md` with header `# OmniLet Status — archive` and the complete previous `.agents/memorys/status.md` body moved verbatim below it. Rewrite `.agents/memorys/status.md` with only: Generated header (2026-12-30), compact Overview table, compact Phase status table, compact Next steps with pointers to `status-archived.md` and current plan directories, compact Open items summary, and Archive note. Do not reference nonexistent mobile `evidence/` directories; use existing `PLAN.md` paths only.

- [x] **Step 3: Verify budget and ledger state**

Run:
```bash
pixi run gate-memory-budget
pixi run gate-memory-ledger
pixi run gate-memory-index
```
Expected: `GATE-MEMORY-BUDGET ✓ <total> <= 18000` with `<total> <= 17000` (no `!` warn line); other gates exit 0; `wc -c .agents/memorys/status.md` <= 4000.

- [x] **Step 4: Commit**

```bash
git add .agents/memorys/status.md .agents/memorys/status-archived.md
git commit -m "chore(memory): trim status into on-demand archive" -m "- Memory: status.md status-archived.md"
```
Expected: commit-msg hook passes; working tree clean.

---

### Task 3: Fix dangling mobile evidence paths in live docs

**Files:**
- Modify: `docs/modules/mobile.md`

**Interfaces:**
- Consumes: `gate-prose` path checker findings for `docs/modules/mobile.md:91` and `:129`.
- Produces: live doc references pointing to existing `docs/plans/mobile-native-phase2/PLAN.md` and `docs/plans/_archive/mobile-typography-parity/PLAN.md`; no nonexistent `evidence/` directory path remains in live docs.

- [x] **Step 1: Observe the failing prose gate**

Run: `pixi run gate-prose`
Expected: exit 1 with `GATE-PROSE ✗ [path] docs/modules/mobile.md:91 -> docs/plans/mobile-native-phase2/evidence/` and `:129 -> docs/plans/_archive/mobile-typography-parity/evidence/`.

- [x] **Step 2: Replace both dangling references with existing plan files**

In `docs/modules/mobile.md`, replace the line-91 reference `docs/plans/mobile-native-phase2/evidence/` with `docs/plans/mobile-native-phase2/PLAN.md`, and replace the line-129 reference `docs/plans/_archive/mobile-typography-parity/evidence/` with `docs/plans/_archive/mobile-typography-parity/PLAN.md`. Keep the surrounding prose, and do not add placeholder files or directories.

- [x] **Step 3: Verify the prose gate**

Run: `pixi run gate-prose`
Expected: exit 0 with no `GATE-PROSE ✗` findings.

- [x] **Step 4: Commit**

```bash
git add docs/modules/mobile.md
git commit -m "docs(mobile): point evidence references at existing plans" -m "- Memory: none (docs path correction only)"
```
Expected: commit-msg hook passes; working tree clean.

---

### Task 4: Resync generated agent layers

**Files:**
- Modify: generated outputs written by `pixi run agent-sync` (expected `AGENTS.md` and `.qoder/rules/common/testing.md`; never hand-edit them)

**Interfaces:**
- Consumes: `.agents/memorys/status.md` from Task 2 and the already-edited `.agents/rules/common/testing.md` source.
- Produces: regenerated `AGENTS.md` memory digest and `.qoder/rules/common/testing.md`; `pixi run gate-agents` exits 0 with no findings.

- [x] **Step 1: Observe the failing generated-layer gate**

Run: `pixi run gate-agents`
Expected: exit non-zero with `[ FIX ] qoder .qoder/rules common/testing.md mismatch` and `[ FIX ] hub AGENTS.md (memory region drift)`.

- [x] **Step 2: Regenerate through the sanctioned sync**

Run: `pixi run agent-sync`
Expected: exit 0; sync reports updated generated files.

- [x] **Step 3: Verify generated-layer gates**

Run:
```bash
pixi run gate-agents
pixi run gate-generated
pixi run gate-mcp
pixi run gate-skills
pixi run gate-rules-lint
```
Expected: all exit 0 (`GATE-INSTRUCTIONS ✓` is printed inside `gate-agents`, not a standalone pixi task); `git diff --stat` lists only generated paths produced by sync.

- [x] **Step 4: Commit**

```bash
git add AGENTS.md .qoder/rules/common/testing.md
git commit -m "chore(agents): resync generated layers" -m "- Memory: none (generated layer resync only)"
```
Expected: commit-msg hook passes; if `agent-sync` changed additional generated paths, add those exact paths and state them in the commit body; working tree clean.

---

### Task 5: Patch cargo-deny advisories in Cargo.lock

**Files:**
- Modify: `Cargo.lock`

**Interfaces:**
- Consumes: current `deny.toml` (Linux-only graph target) and current lock entries `url 2.5.8`, `cookie 0.18.2`, `tokio 1.54.0`.
- Produces: `url 2.5.9` (with its required `form_urlencoded 1.2.3` companion), `cookie 0.18.3`, `tokio 1.54.1` in `Cargo.lock`; no change to `deny.toml` or `Cargo.toml`.

- [x] **Step 1: Observe the advisory failures on the full dependency graph**

Run:
```bash
python3 - <<'PY'
s = open("deny.toml").read()
s = s.replace('[graph]\ntargets = [{ triple = "x86_64-unknown-linux-gnu" }]\n', '')
open("/tmp/opencode/deny-all.toml", "w").write(s)
PY
pixi run cargo deny --manifest-path Cargo.toml --config /tmp/opencode/deny-all.toml check advisories
```
Expected: exit 1 with `RUSTSEC-2026-0384` (tokio), `RUSTSEC-2026-0592` (url), and `RUSTSEC-2026-0594` (cookie).

- [x] **Step 2: Upgrade the three patch versions**

Run:
```bash
pixi run cargo update -p url --precise 2.5.9
pixi run cargo update -p cookie --precise 0.18.3
pixi run cargo update -p tokio --precise 1.54.1
```
Expected: dry runs confirmed `url 2.5.8 -> 2.5.9` with `form_urlencoded 1.2.2 -> 1.2.3`, `cookie 0.18.2 -> 0.18.3`, and `tokio 1.54.0 -> 1.54.1`; `Cargo.lock` contains those versions; no unrelated version changes.

- [x] **Step 3: Verify advisories and compilation**

Run:
```bash
pixi run cargo deny --manifest-path Cargo.toml --config /tmp/opencode/deny-all.toml check advisories
pixi run gate-cargo-deny
pixi run cargo check --workspace
git diff --stat Cargo.lock
```
Expected: unfiltered check exits 0 with `advisories ok`; Linux `gate-cargo-deny` exits 0 with `advisories ok`; workspace check exits 0; `Cargo.lock` diff only contains the three upgraded packages, `form_urlencoded 1.2.2 -> 1.2.3`, and their checksums (the `owned_ttf_parser` yanked warning may remain and is not a failure).

- [x] **Step 4: Commit**

```bash
git add Cargo.lock
git commit -m "fix(deps): patch url, cookie and tokio advisories" -m "- Memory: none (dependency patch upgrades only)"
```
Expected: commit-msg hook passes; working tree clean.

---

### Task 6: Refresh Linux section_render pinned hashes

**Files:**
- Modify: `crates/omnilet-gallery/tests/section_render.rs`
- Modify: `docs/modules/mobile.md`

**Interfaces:**
- Consumes: measured Ubuntu hashes from the failing test: `ed1f82428b0e8835`, `19bd8663c70b11ec`, `ba49aafd4d5a18c8`, `d8e3391e065860ff`, `67bfe0e5d3712484`, `527cf46e3112c222`, `29af87bc10da0050`.
- Produces: non-macOS expected vec matching those seven hashes; stale pending-refresh comment removed; live docs state both macOS and Linux pins refreshed.

- [x] **Step 1: Observe the failing Linux pin test**

Run: `pixi run cargo test -p omnilet-gallery --test section_render`
Expected: FAIL at `section_render.rs:59` showing the actual seven hashes above against the old expected vec.

- [x] **Step 2: Update the Linux expected hashes and stale wording**

Replace the `#[cfg(not(target_os = "macos"))] let expected = vec![...]` entries with the seven measured hashes above. Delete the stale `// Linux pinned hashes still need a refresh ...` comment. In `docs/modules/mobile.md`, change `(desktop geometry unchanged; macOS \`section_render\` pinned hashes refreshed, Linux pinned hashes still need a Linux-host refresh)` to `(desktop geometry unchanged; \`section_render\` pinned hashes refreshed on macOS and Linux)`.

- [x] **Step 3: Verify the pin on two consecutive runs and the gallery test suite**

Run:
```bash
pixi run cargo test -p omnilet-gallery --test section_render
pixi run cargo test -p omnilet-gallery --test section_render
pixi run cargo test -p omnilet-gallery
```
Expected: both repeated `section_render` runs PASS with the same pinned baseline; full `omnilet-gallery` tests PASS.

- [x] **Step 4: Commit**

```bash
git add crates/omnilet-gallery/tests/section_render.rs docs/modules/mobile.md
git commit -m "test(gallery): refresh Linux section render pins" -m "- Memory: none (Linux pin refresh only)"
```
Expected: commit-msg hook passes; working tree clean.

---

### Task 7: Fix Linux clippy findings in omnilet-hmi-render

**Files:**
- Modify: `crates/omnilet-hmi-render/src/dynamic_input.rs`
- Modify: `crates/omnilet-hmi-render/src/font.rs`

**Interfaces:**
- Consumes: `caret_metrics` definition/call sites at `dynamic_input.rs:323,408,562`; `focused_input_layout` definition/call sites at `:352,403,428`; `font.rs:207`.
- Produces:
  - In `dynamic_input.rs`: `struct TextMeasure<'a> { fonts: &'a FontRegistry, font: &'a str, font_size: f32, letter_spacing: f32 }`.
  - `fn caret_metrics(input: &DynamicInput, inner: Rect, state: &InputRenderState, preedit: Option<&str>, measure: &TextMeasure<'_>) -> Result<CaretMetrics, DynamicLayoutError>`.
  - `type FocusedInputLayout<'a> = (&'a DynamicInput, Rect, f32, f32, &'static str);` and `fn focused_input_layout<'a>(tree: &'a DynamicNode, frame: &DynamicFrame, state: &InputRenderState, fonts: &FontRegistry) -> Result<Option<FocusedInputLayout<'a>>, DynamicLayoutError>`.
  - `font.rs:207` uses `run.glyphs.iter().enumerate()`.

- [x] **Step 1: Observe the failing workspace clippy gate**

Run: `pixi run cargo clippy --workspace --all-targets -- -D warnings`
Expected: exit 101 with `dynamic_input.rs:323` too many arguments (8/7), `dynamic_input.rs:357` very complex type, and `font.rs:207` useless `.into_iter()` on slice.

- [x] **Step 2: Refactor the signatures without adding lint allows**

Add `TextMeasure` and change `caret_metrics` to take `measure: &TextMeasure<'_>`; at both call sites build `let measure = TextMeasure { fonts, font, font_size, letter_spacing };` and pass `&measure`. Add the `FocusedInputLayout` type alias and update the return signature. Change `run.glyphs.into_iter()` to `run.glyphs.iter()` in `font.rs`. Do not add `#[allow(clippy::...)]` attributes.

- [x] **Step 3: Verify clippy and behavior**

Run:
```bash
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run cargo test -p omnilet-hmi-render
pixi run cargo test -p omnilet-gallery --test section_render
```
Expected: clippy exits 0; `omnilet-hmi-render` tests PASS; `section_render` still matches the refreshed pins (behavior unchanged).

- [x] **Step 4: Commit**

```bash
git add crates/omnilet-hmi-render/src/dynamic_input.rs crates/omnilet-hmi-render/src/font.rs
git commit -m "fix(hmi-render): satisfy Linux clippy checks" -m "- Memory: none (clippy refactor only)"
```
Expected: commit-msg hook passes; working tree clean.

---

### Task 8: Record Ubuntu full gate evidence

**Files:**
- Create: `docs/plans/linux-full-gate/evidence/linux-full-gate.log`

**Interfaces:**
- Consumes: the completed Tasks 1-7 tree.
- Produces: tracked evidence log with exact command outputs from the Ubuntu host on 2026-12-30.

- [x] **Step 1: Run the full Linux gate set**

Run and capture outputs:
```bash
pixi run ci-all
pixi run test-unit
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run accept-mvp
pixi run gate-memory-budget
pixi run gate-memory-ledger
pixi run gate-cargo-deny
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 60 bash scripts/run_fixed_x11_gallery.sh --check
for i in 1 2 3; do
  sleep 2
  DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 60 bash scripts/run_fixed_x11_gallery.sh --smoke
done
```
Expected: `ci-all: 0 red / 24 check tasks (no early exit)`; `test-unit` rc 0 with cargo all passing (425 passed, 15 ignored, 0 failed), compiler 33 files/281 tests, console 8/22, runtime 2/5, rule-schema 1/22; clippy rc 0; `accept-mvp` ends `pass`; `gate-memory-budget` total <= 17000 tok; ledger/deny gates rc 0; `--check` prints the exact four lines in Global Constraints; each `--smoke` prints the exact `GALLERY_WINDOW_SMOKE ...` line and exits 0.

- [x] **Step 2: Stop on any red result**

If any command fails, do not weaken a gate or edit expectations to match; record the exact failing output in the evidence log and report it as an open finding before continuing.

- [x] **Step 3: Write the evidence log**

Create `docs/plans/linux-full-gate/evidence/linux-full-gate.log` with host/date, each command, rc, and raw output (including any note about `--smoke` settle intervals). Keep the file tracked; do not gitignore it.

- [x] **Step 4: Commit**

```bash
git add docs/plans/linux-full-gate/evidence/linux-full-gate.log
git commit -m "docs(linux): record Ubuntu full gate evidence" -m "- Memory: none (Ubuntu gate evidence log only)"
```
Expected: commit-msg hook passes; working tree clean.

---

### Task 9: Close and archive the Linux full gate round

**Files:**
- Modify: `docs/plans/linux-full-gate/PLAN.md`
- Modify: `docs/plans/README.md`
- Modify: `.agents/memorys/status.md`
- Modify: generated `AGENTS.md` (via `pixi run agent-sync`)
- Move: `docs/plans/linux-full-gate/` -> `docs/plans/_archive/linux-full-gate/`

**Interfaces:**
- Consumes: evidence log from Task 8; compact `status.md` structure from Task 2.
- Produces: delivered header, README row pointing to `_archive/linux-full-gate/PLAN.md`, compact status update for the delivered round, synced `AGENTS.md`.

- [x] **Step 1: Update plan header, index row, and compact status**

Set the plan header to `> Status: ✅ delivered 2026-12-30 | opened 2026-12-30`, mark executed task boxes checked if present, change the README row to delivered with a one-line summary referencing `_archive/linux-full-gate/evidence/linux-full-gate.log`, and add one compact line to `.agents/memorys/status.md` noting this round delivered and keeping total memory <= 17000 tok.

- [x] **Step 2: Archive the plan directory**

Run: `git mv docs/plans/linux-full-gate docs/plans/_archive/linux-full-gate`
Expected: directory moved; README link points to the archived path.

- [x] **Step 3: Resync generated layers**

Run: `pixi run agent-sync`
Expected: exit 0; `AGENTS.md` memory digest updated for the status line.

- [x] **Step 4: Verify post-closeout gates**

Run:
```bash
pixi run gate-memory-budget
pixi run gate-agents
pixi run gate-memory-ledger
pixi run ci-all
```
Expected: budget total <= 17000 tok; agents/ledger gates rc 0; `ci-all: 0 red / 24 check tasks (no early exit)`.

- [x] **Step 5: Commit closeout**

```bash
git add docs/plans/README.md docs/plans/_archive/linux-full-gate/PLAN.md .agents/memorys/status.md AGENTS.md
git add -A docs/plans/linux-full-gate docs/plans/_archive/linux-full-gate
git commit -m "docs(linux): close Linux full gate round" -m "- Memory: status.md Linux full gate delivered"
```
Expected: commit-msg hook passes; working tree clean; plan archived under `docs/plans/_archive/linux-full-gate/`.
