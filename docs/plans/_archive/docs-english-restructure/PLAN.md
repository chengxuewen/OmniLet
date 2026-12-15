# Docs English-Only Restructure Implementation Plan

> Status: ✅ delivered 2026-12-15 | opened 2026-12-15 | six commits (`c450184`..`789c66b`)
> Goal: make `docs/` English-only and reference-repo shaped, with content preserved and every gate green and tighter.
> Outcome: docs/ has 73 files with zero raw CJK; reference-repo tree live; language-gate exemptions 0 historical / 0 record; ci-all 0 red / 16; fresh clone `pixi run ci` rc=0 (23 checks); budget 17 735 / 18 000.
> Attachments: `design.md` (approved direction, translation rules, target tree)
> Rulings: D33 (lands in Task 1; supersedes D2 for `docs/` and narrows C4/D27's `docs/` exemptions)
> Execution gate: **OPENED 2026-12-15** — the user said go.

## Global Constraints

- Every newly written byte under `docs/` is English; after Task 8 there are **zero** CJK ideographs or CJK punctuation in `docs/` (checked by the language-gate).
- D28 plan shape (this `PLAN.md` is the main document; `design.md` is the one attachment). Records under `docs/plans/` keep dated paths/counts (D28); only their language changes.
- C2: no circled-number glyphs in new or translated docs (use plain ASCII numbering).
- Moves use `git mv`; deletions use `git rm`; re-read a file immediately before editing it; never stage another session's dirty paths (`PolyOrch`, `SKILL.md` or whatever `git status` shows before the task).
- Resident memory hard cap 18,000 tokens (currently 17,591): after every ledger edit run `python3 scripts/check-memory-budget.py` and keep `total <= 18000`; if over, compress the oldest duplicated narrative in `status.md` to a pointer into `decisions.md`.
- Commit messages: `type(scope): summary` (<=120 chars), bullet body, `- Memory: ...` trailer.
- Verification commands are real tasks: `pixi run ci`, `pixi run ci-all`, `pixi run agent-sync`, `pixi run language-gate`, `pixi run gate-prose`, `pixi run test`.

## Review Focus

1. **Living pointer left on a deleted/moved path** — a doc, skill, agent, rule or `AGENTS.md` row still citing `docs/dsl-spec.md` or `.zh.md`. Pinned by Task 1/Task 2 sweeps and `gate-prose`.
2. **The compiler spec anchor breaks** — `compiler/src/diag.test.ts` reads `docs/dsl-spec.md` at runtime; moving the file without the path constant reds the compiler suite. Pinned by Task 2's compiler test run.
3. **Translation drops content** — headings, tables, ids, checkboxes, numeric claims or `*UNCERTAIN*` markers lost. Pinned by each translation task's preservation comparison against `git show HEAD:<path>`.
4. **A translated file still carries Chinese punctuation** (full-width comma/period) even with zero ideographs. Pinned by Task 8/Task 9's CJK probe including `\u3000-\u303f` and `\uff00-\uffef`.
5. **Exemptions are retired before the Chinese is gone** — any remaining profile/record file would red `language-gate` mid-round. Exemption removal is Task 8, strictly after the zero-CJK probe over all of `docs/`.

---

### Task 1: Land D33 and retire the Chinese pairs

**Files:**
- Modify: `.agents/memorys/decisions.md` (append `## D33` after D32)
- Modify: `.agents/memorys/conventions.md` (C4 exceptions drop the `docs/` classes)
- Modify: `.agents/skills/repo-triage/SKILL.md` (doc-pair rule -> English-only)
- Modify: `docs/README.md`, `docs/AGENTS.md`, `AGENTS.md`
- Modify: `docs/whitepaper.md`, `docs/tech-whitepaper.md`, `docs/architecture.md`, `docs/dsl-spec.md`, `docs/devtools-spec.md`, `docs/mvp-checklist.md`, `docs/test-matrix.md`, `docs/reference/README.md` (translation-note headers)
- Delete: `docs/whitepaper.zh.md`, `docs/tech-whitepaper.zh.md`, `docs/architecture.zh.md`, `docs/dsl-spec.zh.md`, `docs/devtools-spec.zh.md`, `docs/mvp-checklist.zh.md`, `docs/test-matrix.zh.md`, `docs/reference/README.zh.md`

**Interfaces:**
- Consumes: the user's 2026-12-15 ruling (A + adopted tree); current D2/C4 wording.
- Produces: D33 (the supersession record); English-only rule wording used by Tasks 2-9.

- [x] **Step 1: Record the precondition**
  Run: `git ls-files 'docs/**/*.zh.md' 'docs/*.zh.md'` — expect exactly 8 paths (7 root + `docs/reference/README.zh.md`).
  Run: `python3 scripts/check-memory-budget.py | tail -2` — record the total (expect 17,591).

- [x] **Step 2: Append D33 to `.agents/memorys/decisions.md`**
  Concise entry: context (78 docs files / 36 Chinese / 2,006 lines; three reference repos read first-hand); decision (A translate-and-keep; adopted tree `contracts/` `acceptance/` `modules/` `governance/`; D2 superseded for `docs/`; Chinese originals remain in git history; `.zh.md` pairs deleted after their English files stand alone); supersedes (D2's pair authority for docs); consequences (language-gate docs exemptions retired in Task 8; C4 exceptions lose the docs classes; ~1,400 lines translated). Keep under ~250 tokens.

- [x] **Step 3: Delete the 8 pairs and rewrite the 8 English headers**
  `git rm` the 8 files listed above. In each of the 7 root English docs and `docs/reference/README.md`, replace the "English rendering of the Chinese original / `.zh.md` is authoritative" translation note with one line: `> English-only since 2026-12-15 (D33); the former Chinese original lives in git history.`
  In `docs/whitepaper.md` replace all 4 occurrences of the OmniLet-plus-Chinese-gloss form with `OmniLet`.
  In `docs/AGENTS.md` replace the Chinese word for 'takeaway' with `takeaway`; update the product-definition row, the whitepaper pair/translation-pair bullets and the `reference/` row (profiles are English from 2026-12-15; no Chinese class). In `AGENTS.md` update the tree line, WHERE-TO-LOOK rows and the `NEVER edit docs/whitepaper.zh.md` anti-pattern to the English-only rule. In `docs/README.md` remove the `*.zh.md` section row. In `.agents/skills/repo-triage/SKILL.md` replace the doc-pair bullet with: `docs/ is English-only (D33); the former Chinese originals live in git history.` In `.agents/memorys/conventions.md` C4 remove the `docs/*.zh.md` and docs historical-archive classes; keep product-data, quotations, product name, pre-C2 ledger formatting classes.

- [x] **Step 4: Verify**
  Run: `pixi run agent-sync && pixi run ci` — expect rc=0.
  Run: `python3 scripts/check-memory-budget.py | tail -1` — expect `total <= 18000` (compress `status.md` duplicate narrative if over).
  Run: `git grep -n '\.zh\.md' -- ':!docs/plans' ':!.agents/memorys/decisions*'` — expect only the new English-only wording or none.

- [x] **Step 5: Commit**
  `git add` the listed files and commit: `docs: D33 — docs go English-only, the 8 .zh pairs retired`.

---

### Task 2: Move live specs into contracts/, acceptance/, governance/ and add the module index

**Files:**
- Move: `docs/dsl-spec.md` -> `docs/contracts/dsl-spec.md`; `docs/devtools-spec.md` -> `docs/contracts/devtools-spec.md`; `docs/test-matrix.md` -> `docs/contracts/test-matrix.md`; `docs/mvp-checklist.md` -> `docs/acceptance/mvp-checklist.md`; `docs/agents/governance-surfaces.md` -> `docs/governance/governance-surfaces.md`
- Create: `docs/modules/README.md`
- Modify (living pointers only; plan records keep dated paths): `docs/README.md`, `docs/AGENTS.md`, `docs/architecture.md`, `docs/contracts/*.md`, `docs/acceptance/mvp-checklist.md`, `docs/governance/governance-surfaces.md`, `AGENTS.md`, `.agents/agents/compiler-ts.md`, `.agents/agents/release-captain.md`, `.agents/skills/test-harness/SKILL.md`, `.agents/skills/rust-testing/SKILL.md`, `.agents/skills/browser-testing/SKILL.md`, `.agents/skills/think-before-act/SKILL.md`, `.agents/skills/TRIGGERS.md`, `.agents/rules/common/testing.md`, `compiler/src/diag.test.ts`, `compiler/src/diag.ts`, `compiler/README.md`, `crates/omnilet-container/src/main.rs`, `.agents/memorys/status.md`, `.agents/memorys/conventions.md` (C10 placement wording)

**Interfaces:**
- Consumes: new paths created in this task; D33 wording from Task 1.
- Produces: docs tree `contracts/` `acceptance/` `governance/` `modules/README.md`; old paths absent from the living corpus.

- [x] **Step 1: Record the precondition**
  Run: `for f in docs/dsl-spec.md docs/devtools-spec.md docs/test-matrix.md docs/mvp-checklist.md docs/agents/governance-surfaces.md; do test -f "$f" && echo "present: $f"; done` — expect 5 lines; `test ! -e docs/contracts` expect absent.

- [x] **Step 2: Move and create the index**
  `git mv` the 5 files into their new homes; remove the empty `docs/agents/` directory. Create `docs/modules/README.md` with: an H1 `# Modules — implemented module docs`, one line saying this is a docs-side index and creates no placeholder pages, and a 3-row table linking `[container SDD](../../crates/omnilet-container/SDD.md)`, `[compiler README](../../compiler/README.md)`, and `[contract crates](../../crates/)` with their current state. No other module docs are created.
  Rewrite `docs/README.md` as the section guide for the target tree (root narrative docs; `contracts/`; `acceptance/`; `modules/`; `governance/`; `reference/`; `plans/`). Update `docs/AGENTS.md` WHERE-TO-LOOK table and C10 placement wording.

- [x] **Step 3: Sweep living pointers**
  Update every moved-doc citation in the Modify list, the `docs/architecture.md` §⑦ test-matrix row, `docs/contracts/*.md` and `docs/acceptance/mvp-checklist.md` internal references, the compiler spec-path constant in `compiler/src/diag.test.ts` (`../../docs/dsl-spec.md` -> `../../docs/contracts/dsl-spec.md`) and its comment, `compiler/src/diag.ts` comments, `crates/omnilet-container/src/main.rs` comment, `.agents/` live files listed above, and `AGENTS.md` rows/tree. Do not rewrite paths inside `docs/plans/` records or historical `decisions*.md` lines.

- [x] **Step 4: Verify**
  Run: `python3 scripts/gate-prose.py` — expect rc=0, zero `[path]`/`[link]` findings.
  Run: `pixi run pnpm --dir compiler test` — expect all green (the spec-path test reads the new path); record the count.
  Run: `git grep -nE 'docs/(dsl-spec|devtools-spec|test-matrix|mvp-checklist|agents/governance-surfaces)' -- ':!docs/plans' ':!.agents/memorys/decisions*'` — expect no living hits (remaining hits only in records/history or in this plan's own design/PLAN under `docs/plans/`).
  Run: `pixi run ci` — expect rc=0.

- [x] **Step 5: Commit**
  Commit: `docs: reference-repo tree — contracts, acceptance, modules index, governance`.

---

### Task 3: Translate reference profiles — hosts and benchmarks (5 files)

**Files:**
- Modify: `docs/reference/wechat-miniprogram.md`, `docs/reference/alipay-miniprogram.md`, `docs/reference/baidu-miniprogram.md`, `docs/reference/finclip.md`, `docs/reference/quickapp.md`

**Interfaces:**
- Consumes: design §7 rules; new living-doc paths from Task 2.
- Produces: 5 English profiles; zero-CJK invariant for the reference directory set.

- [x] **Step 1: Record the precondition**
  Run a Python one-liner over the 5 files counting lines matching `[\u4e00-\u9fff]` — expect 35, 35, 32, 83, 43 (non-zero).
- [x] **Step 2: Translate**
  Translate every Chinese sentence/table cell/quote to English; preserve heading levels, table shape, links, snapshot dates, numeric claims, `*UNCERTAIN*` markers; convert circled headings to plain ASCII numbering; add after each H1: `> Translation note (2026-12-15): English rendering of the Chinese snapshot written <date>; facts, numbers and links are as of that snapshot date.` Point in-repo doc references at their new paths (`docs/contracts/dsl-spec.md`, etc.).
- [x] **Step 3: Verify**
  CJK probe over the 5 files returns 0 hits. Compare against `git show HEAD:<path>`: same count of `#` headings, table rows, markdown links and backticked in-repo paths (paths may have changed to new homes). Run `python3 scripts/gate-prose.py` — rc=0.
- [x] **Step 4: Commit**
  Commit: `docs(reference): translate host and benchmark profiles to English`.

---

### Task 4: Translate reference profiles — compile frameworks (8 files)

**Files:**
- Modify: `docs/reference/uniapp.md`, `docs/reference/uniapp-compiler-internals.md`, `docs/reference/taro.md`, `docs/reference/chameleon.md`, `docs/reference/mpx.md`, `docs/reference/glass-easel.md`, `docs/reference/remax.md`, `docs/reference/kbone.md`

**Interfaces:**
- Consumes: Task 3's note wording and rules.
- Produces: 8 English profiles.

- [x] **Step 1: Record the precondition**
  CJK line counts for the 8 files (expect 43, 243, 41, 33, 37, 35, 24, 25; non-zero).
- [x] **Step 2: Translate**
  Same rules as Task 3: full translation; preserve structure/counts/links/dates/`*UNCERTAIN*`; ASCII heading numbering; translation-note line after H1; in-repo doc references to the Task 2 paths.
- [x] **Step 3: Verify**
  CJK probe over the 8 files returns 0 hits; structure comparison against `git show HEAD:<path>`; `python3 scripts/gate-prose.py` rc=0.
- [x] **Step 4: Commit**
  Commit: `docs(reference): translate framework profiles to English`.

---

### Task 5: Translate reference profiles — engines and synthesis (4 files)

**Files:**
- Modify: `docs/reference/kraken.md`, `docs/reference/hippy.md`, `docs/reference/lynx.md`, `docs/reference/dsl-design-space.md`

**Interfaces:**
- Consumes: Task 3 rules.
- Produces: final 4 English profiles; all 17 profiles English.

- [x] **Step 1: Record the precondition**
  CJK line counts (expect 27, 33, 34, 93; non-zero).
- [x] **Step 2: Translate**
  Same rules; keep the nine-axis comparison table rows/columns intact; add translation note after each H1.
- [x] **Step 3: Verify**
  CJK probe over `docs/reference/` (all `.md`) returns 0 hits; structure comparison for the 4 files; `pixi run language-gate` rc=0.
- [x] **Step 4: Commit**
  Commit: `docs(reference): translate engine and synthesis profiles to English`.

---

### Task 6: Translate plan records — compile-slice1 and agent-governance tasks (3 files)

**Files:**
- Modify: `docs/plans/compile-slice1/PLAN.md`, `docs/plans/compile-slice1/design.md`, `docs/plans/_archive/agent-governance/tasks.md`

**Interfaces:**
- Consumes: design §7 rule 2; D28 record rule (keep dated paths/counts).
- Produces: 3 English records with untouched ids/checkboxes/status.

- [x] **Step 1: Record the precondition**
  CJK line counts: expect PLAN 118, design 95, tasks 6; record checkbox counts (`grep -c '\- \['` each file is `- [x]`/`- [x]` checkboxes).
- [x] **Step 2: Translate**
  Translate all Chinese prose/cells to English; preserve every heading, id, checkbox state, count, command block and path-of-that-day (do not update old paths in records); add after H1: `> Translation note (2026-12-15): English rendering of the Chinese record written <date>; counts, paths and decisions are as of that date.`
- [x] **Step 3: Verify**
  CJK probe over the 3 files returns 0 hits; heading count, checkbox count and table row count match `git show HEAD:<path>`; `python3 scripts/gate-prose.py` rc=0.
- [x] **Step 4: Commit**
  Commit: `docs(plans): translate compile-slice1 and agent-governance records`.

---

### Task 7: Translate plan records — slice2 PLAN and evidence (6 files)

**Files:**
- Modify: `docs/plans/slice2-web-container/PLAN.md`, `docs/plans/slice2-web-container/evidence/sdd/task-1-brief.md`, `task-1-report.md`, `task-2-brief.md`, `task-3-brief.md`, `task-4-brief.md`

**Interfaces:**
- Consumes: Task 6's note wording and rules.
- Produces: final 6 English records; all 9 Chinese plan files English.

- [x] **Step 1: Record the precondition**
  CJK line counts: expect PLAN 193, briefs/report 15, 2, 14, 15, 14; record checkbox/table counts.
- [x] **Step 2: Translate**
  Same rules as Task 6; preserve task ids, status words, evidence claims and dated paths; add the translation-note line after each H1.
- [x] **Step 3: Verify**
  CJK probe over all 9 previously-Chinese plan files returns 0 hits; structure counts match `git show HEAD:<path>`; `pixi run language-gate` rc=0.
- [x] **Step 4: Commit**
  Commit: `docs(plans): translate slice2-web-container plan and evidence`.

---

### Task 8: Retire the docs exemptions — make the gate tighter

**Files:**
- Modify: `scripts/language-gate.py` (FUNCTIONAL, HISTORICAL, RECORD lists + class docstrings)
- Modify: `scripts/gate-prose.py` (stale D2 comment only)
- Modify: `docs/AGENTS.md` (plan rule 3: no RECORD list for docs; English-only rule)
- Modify: `.agents/memorys/conventions.md` (C4 final wording if not already exact)

**Interfaces:**
- Consumes: zero-CJK docs from Tasks 1-7.
- Produces: language-gate with empty docs exemption classes; a planted-Chinese proof both directions.

- [x] **Step 1: Record the precondition**
  Run the zero-CJK probe over every tracked file under `docs/` (pattern `[\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]`). Expect 0 files / 0 lines. If non-zero, stop and finish translation before touching the gate.
- [x] **Step 2: Edit the gate**
  In `scripts/language-gate.py`: remove the `docs/*.zh.md` line from `FUNCTIONAL`; remove `docs/reference/*` and `docs/reference/**` from `HISTORICAL`; replace the 11-path `RECORD` list with `RECORD = []` and a comment that the class remains for future named exemptions but the docs records were translated in 2026-12-15 (D33); update the class docstring blocks (lines ~21-35) so none still claims Chinese docs exemptions exist. In `scripts/gate-prose.py` update the comment about the whitepaper pair frozen under D2 to say docs is English-only since D33. In `docs/AGENTS.md` rewrite rule 3 to: `docs/ is English-only (D33); the former Chinese plan records were translated on 2026-12-15; the gate's RECORD list is empty and any future named exemption needs a ruling; ruling quotations belong in decisions.md`. Ensure C4's check line matches.

- [x] **Step 3: Prove the gate can bite (both directions)**
  Append a temporary line containing Chinese text (e.g. a single CJK character) to `docs/contracts/dsl-spec.md`; run `pixi run language-gate`; expect rc=1 with that path reported. Remove the line (`git checkout`/re-edit) and run again: expect rc=0.
  Append a temporary Chinese line to `docs/plans/_archive/package-signature/PLAN.md`; expect rc=1 (proves plan directories are still scanned); remove and expect rc=0.

- [x] **Step 4: Verify**
  Run: `pixi run language-gate` — expect `0 record` and summary count (all docs entries gone from the script's lists; verify `grep -n 'docs/reference\|docs/\*\.zh\|docs/plans/compile-slice1/PLAN' scripts/language-gate.py` returns only ROOTS/DOCSTRING/none). Run `pixi run ci` — rc=0.
- [x] **Step 5: Commit**
  Commit: `docs: retire docs Chinese exemptions — language-gate gets stricter`.

---

### Task 9: Acceptance, closeout, archive

**Files:**
- Modify: `.agents/memorys/status.md` (add item 13; update Phase/Overview if needed; compress if budget over)
- Modify: `.agents/memorys/decisions.md` (append landed/evidence line to D33)
- Modify: `docs/plans/docs-english-restructure/PLAN.md` (status header -> ✅ delivered, outcome line, measured results)
- Move: `docs/plans/docs-english-restructure/` -> `docs/plans/_archive/docs-english-restructure/` (`git mv`)
- Modify: `docs/plans/README.md` (row -> `_archive/docs-english-restructure` ✅ delivered + one-line outcome)
- Modify: `AGENTS.md` (last-delivered-plan row if present; archived count row updated)

**Interfaces:**
- Consumes: Tasks 1-8 landed.
- Produces: closed round, archived plan, final fresh-clone proof.

- [x] **Step 1: Final full gates**
  Run: `pixi run ci-all` — expect `ci-all: 0 red / 16 check tasks`.
  Run: `pixi run test` — expect cargo + pnpm all green; record counts.
  Run: zero-CJK probe over `docs/` — expect 0 hits.
  Run: `python3 scripts/check-memory-budget.py | tail -1` — expect <= 18000.

- [x] **Step 2: Fresh-clone leg on the functional HEAD**
  Clone into `/tmp/opencode/omni-docs-clone` with `git clone --no-hardlinks .`; symlink `.pixi`; run `pixi run agent-sync` and `pixi run ci` — expect rc=0 for both, 23 checks. Record the clone HEAD, counts (`language-gate` summary, `gate-prose` file count, `docs/` file count, `language-gate` classes).

- [x] **Step 3: Closeout edits**
  Update plan header to `> Status: ✅ delivered 2026-12-15 | ...` with a short outcome and measured table (language-gate counts, gate-prose count, tests, ci-all 16/16, fresh-clone rc=0, docs file count / zero CJK). Append D33 landed/evidence line. Update `status.md` item 13 with the outcome and update `docs/plans/README.md` + `AGENTS.md` rows. Move the plan directory with `git mv docs/plans/docs-english-restructure docs/plans/_archive/docs-english-restructure` and fix its index/AGENTS links in the same commit. Run `pixi run agent-sync` (if root AGENTS generated region changed) and `pixi run ci`.

- [x] **Step 4: Commit**
  Commit: `chore(docs): close the docs-english-restructure round`.

- [x] **Step 5: Verify the archived HEAD once more**
  Fresh clone again at the closeout commit; `pixi run agent-sync` + `pixi run ci` rc=0; record result in `status.md` only if a correction is needed (otherwise the closeout commit already carries the measured state).
