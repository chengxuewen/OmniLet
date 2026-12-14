# Docs Tree Reorg — Plans Get One Home

> Status: ✅ delivered 2026-12-14 | opened 2026-12-14 | v5.2 (three commits: `8bb848e`, `79da79b`, `4be2a0a`)
> Rulings: F1-F6 + F-A + F-B + R1-R3, user-adjudicated one by one, 2026-12-14.
> Execution gate: **NOT opened**.
> Counts were measured 2026-12-14 and are not maintained; re-measure before acting. `/tmp` went read-only
> twice on this date — use `$TMPDIR` or `/tmp/opencode` for scratch work.

## 0. Revision history (read this before trusting any section)

| Round | What the panel/facts changed |
|---|---|
| v2 -> v3 | A four-role panel returned fail on v2: header set named the two directories that already arrive with a `PLAN.md`, the index was 9 rows instead of 8, operations were 29 not 37, and two acceptance commands could not run or could not fail |
| v3 -> v4 | Three cards ruled A: **R1** the three RECORD files take English edits only from 2026-12-14; **R2** `agent-governance` is archived as superseded by parity, boxes untouched; **R3** the two dead `.omo/plans/2026-10-28-*.md` citations are deleted rather than repointed |
| v5 -> v5.1 (execution) | S2 found a gap the three panels missed: the 8 evidence files are Chinese, so moving them in red 64 gate hits. Card F-A2 ruled A: they join `RECORD` by name (11 total), no directory wildcard. S1 landed as `8bb848e`; S2's counts below are re-measured, not predicted (449 scanned / 190 prose at the S2 commit) |
| v4 -> v5 | The evidence premise was **wrong**. The 8 slice-2 reports went missing at 17:05 and were restored byte-exact at 17:13; HEAD `146e25f` records the correction. v3-v4 had dropped the "move the evidence" step on a premise that no longer held — and S3 would have deleted the restored files. The move step is back. Also corrected: `360+5+2 = 367` (not 366), S1 must fix two gate docstrings it makes false, `commit-lint` length rule is `:96-97`, R2's census is 14 boxes across three files (4 tasks / 8 design / 2 proposal), and `docs/AGENTS.md` gains an explicit status-authority rule |

**Evidence status, stated once:** `.superpowers/sdd/2026-10-26-slice2-web-container/` holds 8 markdown files
(454 lines: `progress.md`, 4 task briefs, 3 task reports) plus 3 commit-range diffs, all untracked because the
directory's own `.gitignore` is `*`. They exist now and are moved in S2 (PIT-17: untracked evidence is one
`rm` away from gone, which is why they move rather than being cited in place).

## 1. Status board

| Slice | Scope | State |
|---|---|---|
| S0 | Plan record + `a164f9c` (prose excludes all of `docs/plans/`) | ✅ landed mid-review |
| S1 | Gate wiring: `RECORD` class (3 exact paths, wired into `main()`), exclusion narrowed to plan directories, two docstrings corrected | ⏳ |
| S2 | The move: 22 tracked files + 8 evidence files, 5 header documents, 2 index files; 12-surface pointer sweep; `.gitignore` | ⏳ |
| S3 | Cleanup: D9 quotation preserved, shadows deleted, dead globs and module docstring removed, C10, fresh clone | ⏳ |

## 2. Why (measured 2026-12-14)

| Fact | Measure |
|---|---|
| Plans live in three places | `.sisyphus/plans/` 18 tracked / 2367 lines; `docs/superpowers/` 4 tracked / 1542 lines; `.omo/plans/` 9 untracked |
| Two naming laws, two shapes | slug directories with proposal/design/tasks vs date-prefixed single files |
| Shadow copies drifted | 6 of 9 identical, 3 diverged (`container-core-wry/{design,tasks}`, `cef-backend/tasks`); `.sisyphus` is newer except one line |
| The D9 window-layer ruling's Chinese parenthetical | lives only at `.omo/plans/container-core-wry/design.md:35`. The **ruling itself** is tracked (`decisions.md:76`), so what would be lost is the user's verbatim aside, not the decision |
| A load-bearing claim sits in an untracked folder | `status.md` item 6 supports the "Playwright tier never ran green" statement with `progress.md`; the path exists but is one `rm` from gone (PIT-17) |
| Plans sat outside prose checks by accident of path | corpus is `*.md` under `docs/`, `.agents/`, root; `.sisyphus/` was outside only because the files happened to live there |
| Two tracked scripts cite design notes that never existed | `scripts/mcp-cli.py:10`, `scripts/skills-links.py:18` -> `.omo/plans/2026-10-28-*.md` |
| Status had no owner | `agent-governance` has 14 open boxes across three files (4 tasks / 8 design / 2 proposal), of which 2 are "untouched" scope guards; `compile-slice1` shows none while its human tier is open |

## 3. Target tree

```
docs/
├── README.md                     # section guide (no "N members"/"N skills" claims — the count predicate reads it)
├── AGENTS.md                     # gains the placement matrix + six rules
├── architecture.md / .zh.md            whitepaper.md / .zh.md
├── tech-whitepaper.md / .zh.md         test-matrix.md / .zh.md
├── dsl-spec.md / .zh.md                mvp-checklist.md / .zh.md
├── devtools-spec.md / .zh.md
├── agents/governance-surfaces.md       # untouched (F6)
├── plans/
│   ├── README.md                 # index, 8 rows: slug | main doc | state | opened | one line
│   ├── docs-tree-reorg/
│   ├── compile-slice1/
│   ├── slice2-web-container/
│   │   └── evidence/sdd/         # the 8 recovered reports + progress.md
│   ├── container-core-wry/
│   └── _archive/
│       ├── agent-governance/     # superseded by agent-governance-parity (R2)
│       ├── agent-governance-parity/
│       ├── cef-backend/
│       └── scaffold-monorepo/
└── reference/                    # untouched
```

**Eight plan directories** (4 live + 4 archived) -> eight index rows, this plan included.
Every one carries a `PLAN.md`: two arrive with the move (`compile-slice1`, `slice2-web-container`), five are
written in S2 (`agent-governance`, `agent-governance-parity`, `container-core-wry`, `cef-backend`,
`scaffold-monorepo`).

## 4. Ruling ledger

| Card | Ruling |
|---|---|
| F1 shape | **B'**: one `PLAN.md` main document; attachments only when length earns them |
| F2 language | **A**: Chinese legacy plans move verbatim; permanent exemption for that history; new plans are English |
| F3 naming | **B**: directory = slug; the date lives in the index and the header line |
| F4 archiving | **B**: `_archive/` + index; delivered is judged by header and index, never by checkbox counts |
| F5 tool dirs | **B**: delete `.omo/plans/` shadows; **move** slice2's evidence into the repo; revoke the `.sisyphus/plans` exception |
| F6 `docs/agents/` | **A**: leave it; build `docs/modules/` when the A15-A20 documents land as a family |
| F-A record scope | **A**: named list, no `_archive/**` wildcard; plans cite ruling ids instead of pasting Chinese. Extended the same day (card F-A2, ruled A) to **11** named files: the three plans plus the eight slice-2 evidence files that F5 moved in — an evidence directory never inherits the exemption |
| F-B prose scope | **A**: exclude plan **directories** only; the two entry files stay in the corpus |
| R1 freeze rule | **A**: the three RECORD files take English edits only from 2026-12-14. **Enforced by review, not by the gate** — the exemption is file-level and content-blind; this is stated, not hidden |
| R2 `agent-governance` | **A**: archived as `superseded by agent-governance-parity`; 14 boxes stay untouched (4 tasks / 8 design / 2 proposal; 10 done elsewhere, 1 downgraded by D24, 1 awaiting your whitepaper pair review, 2 are scope guards) |
| R3 dead pointers | **A**: the `.omo/plans/2026-10-28-*.md` citations are deleted; those files never existed here |
| C1 landing shape | **A**: three commits (S1 / S2 / S3), each carrying its own proofs; the failure modes are different (a gate judged wrong vs files moved wrong) and need separate evidence |
| C2 evidence placement | **A**: all 8 recovered files go into `plans/slice2-web-container/evidence/sdd/`; the plan header and the index remain the only status source, so no second progress document sits at a plan root |

## 5. Operations (37 file-level operations + 3 deletions)

| Kind | Count | Detail |
|---|---|---|
| `git mv`, tracked | 22 | enumerated below |
| moves from an ignored tree into the repo | 8 | `.superpowers/sdd/2026-10-26-slice2-web-container/*.md` -> `plans/slice2-web-container/evidence/sdd/` |
| new `PLAN.md` headers | 5 | `agent-governance`, `agent-governance-parity`, `container-core-wry`, `_archive/cef-backend`, `_archive/scaffold-monorepo` |
| new index/guide files | 2 | `docs/plans/README.md`, `docs/README.md` |
| deletions | 3 | `.omo/plans/` (9 files, after the D9 quotation is preserved), `.superpowers/sdd/2026-10-26-slice2-web-container/` (3 diffs only — the 8 markdown files have already moved), the emptied `docs/superpowers/` |

The 22 tracked sources, verbatim (S2 asserts each with `test -f` before moving):

```
.sisyphus/plans/scaffold-monorepo/proposal.md        -> plans/_archive/scaffold-monorepo/proposal.md
.sisyphus/plans/scaffold-monorepo/design.md          -> plans/_archive/scaffold-monorepo/design.md
.sisyphus/plans/scaffold-monorepo/tasks.md           -> plans/_archive/scaffold-monorepo/tasks.md
.sisyphus/plans/cef-backend/proposal.md              -> plans/_archive/cef-backend/proposal.md
.sisyphus/plans/cef-backend/design.md                -> plans/_archive/cef-backend/design.md
.sisyphus/plans/cef-backend/tasks.md                 -> plans/_archive/cef-backend/tasks.md
.sisyphus/plans/agent-governance-parity/analysis.md  -> plans/_archive/agent-governance-parity/analysis.md
.sisyphus/plans/agent-governance-parity/design.md    -> plans/_archive/agent-governance-parity/design.md
.sisyphus/plans/agent-governance-parity/proposal.md  -> plans/_archive/agent-governance-parity/proposal.md
.sisyphus/plans/agent-governance-parity/review-panel.md -> plans/_archive/agent-governance-parity/review-panel.md
.sisyphus/plans/agent-governance-parity/rulings.md   -> plans/_archive/agent-governance-parity/rulings.md
.sisyphus/plans/agent-governance-parity/tasks.md     -> plans/_archive/agent-governance-parity/tasks.md
.sisyphus/plans/agent-governance/proposal.md         -> plans/_archive/agent-governance/proposal.md
.sisyphus/plans/agent-governance/design.md           -> plans/_archive/agent-governance/design.md
.sisyphus/plans/agent-governance/tasks.md            -> plans/_archive/agent-governance/tasks.md
.sisyphus/plans/container-core-wry/proposal.md       -> plans/container-core-wry/proposal.md
.sisyphus/plans/container-core-wry/design.md         -> plans/container-core-wry/design.md
.sisyphus/plans/container-core-wry/tasks.md          -> plans/container-core-wry/tasks.md
docs/superpowers/plans/2026-10-21-compile-slice1.md  -> plans/compile-slice1/PLAN.md
docs/superpowers/specs/2026-10-21-compile-slice1-design.md -> plans/compile-slice1/design.md
docs/superpowers/plans/2026-10-26-slice2-web-container.md  -> plans/slice2-web-container/PLAN.md
docs/superpowers/specs/2026-10-26-slice2-web-container-design.md -> plans/slice2-web-container/design.md
```

## 6. Slices

Landing shape (ruled, C1): **three commits**, in this order, each one's proofs run before it is committed.


### S1 — gate wiring (one condition, one wired class, two docstrings)

1. `scripts/language-gate.py`
   - `prose_files()` (def :111, condition :119): narrow to plan **directories** —
     `if path.startswith("docs/plans/") and "/" in path[len("docs/plans/"):]: continue`
   - `RECORD` class: three **exact path literals** (no globs) —
     `docs/plans/compile-slice1/PLAN.md`, `docs/plans/compile-slice1/design.md`,
     `docs/plans/slice2-web-container/PLAN.md`. Wiring is four edits: the list, the branch in `main()` before
     the hit scan (:144-158), the `exempt` dict (:142), and the summary line (:174-177); the class docstring
     (:18-30) gains one line.
   - Docstring :114-116 says "`docs/plans/` is excluded alongside `.sisyphus/`" — that becomes false the
     moment the exclusion narrows; rewrite it to "plan directories are excluded; the two entry files are not".
2. `scripts/gate-prose.py:15-18` carries the same blanket sentence; rewrite it to match.
3. Proofs, all runnable at the S1 commit (a probe file makes S1 observable before S2 exists):
   - create `docs/plans/_probe/PLAN.md` with one Chinese line, `git add` it -> `language-gate` rc=1
     (a live plan is gated); add its path to `RECORD` -> rc=0 (the list admits); remove the probe and the
     temporary list entry -> rc=0, `git ls-files docs/plans` back to one file.
   - `language-gate` stays 360 files and `gate-prose` stays 192 when the probe is absent.
4. Memory: `scripts/` is durable (`commit-lint.py:44-48`); stage a ledger entry or carry `- Memory:`.
   Body bullets stay <=120 chars (`commit-lint.py:36` defines the cap, `:96-97` enforces it;
   `:98-100` is the bullet-shape rule).

### S2 — the move

1. Existence assertion over the 22 paths listed in section 5 (verbatim, not regenerated from git), then
   `git mv` each. Then assert the 8 evidence files exist and move them to
   `plans/slice2-web-container/evidence/sdd/` (plain `mv`: the source is untracked, `git mv` refuses).
2. Write the five `PLAN.md` headers (state, opened, one-line goal, attachment list, ruling ids).
3. Write `docs/plans/README.md` — 8 rows, columns `slug | main doc | state | opened | one line`; every row's
   target is a relative markdown link (`[_archive/agent-governance/PLAN.md](_archive/agent-governance/PLAN.md)`) —
   a live-style path reds `[link]` for the four archived plans — because the index is inside the
   corpus and only `[link]` / full backticked paths are checked. Write `docs/README.md` as the section guide;
   no `N members` / `N skills` phrasing.
4. Living-pointer sweep, one commit, 12 surfaces:

| File | Change |
|---|---|
| `AGENTS.md:24-32` | the `docs/` children sketch gains `plans/` (today it lists neither plans nor agents) |
| `AGENTS.md:54-56` | three rows to `docs/plans/…`; archived programs take `_archive/` (omitting it reds `[path]`); add a fourth row for this plan |
| `docs/AGENTS.md` | `plans/` row + the placement matrix + **six** rules: main-document-plus-attachments; records exempt / new plans English / plans cite D-numbers; **the index and the plan header are the only authorities, `status.md` and the `AGENTS.md` rows restate them**; archiving judged by header + index; retire the "no new top-level docs before implementation exists" anti-pattern for this case (the implementation exists: 8 crates + the compiler); the R1 freeze rule |
| `.agents/memorys/conventions.md:29,33` | two C4 sentences name `.sisyphus/` or `docs/superpowers/` as the plan home: rewrite to `docs/plans/` + the named RECORD list. **Leave `:37` alone** — it describes the gate corpus, which still includes `.sisyphus/` because `ROOTS` is untouched, so the sentence stays true. No `_archive/**` wildcard (F-A). Keep the delta within ~120 chars: the resident budget ends at ~17 920 with ~80 tok to spare |
| `.agents/memorys/status.md:34` and `:36` | `:34` points at the evidence path (rewrite to `docs/plans/slice2-web-container/evidence/sdd/progress.md` after the move); `:36` carries `.sisyphus/plans/agent-governance-parity/` which dies at S2. Both are living pointers; the historical narrative in items 6-9 stays |
| `.agents/skills/openspec-propose/SKILL.md` | template emits `PLAN.md` at the new path; attachments only when long |
| `.agents/skills/openspec-explore/SKILL.md` | lookup path |
| `.agents/skills/openspec-apply-change/SKILL.md` | reads `tasks.md` when present, else the checklist in `PLAN.md` |
| `.agents/skills/TRIGGERS.md` | two routing rows |
| `.agents/skills/test-harness/SKILL.md:140,358` | cites `docs/plans/p0-milestone-roadmap.md`, which never existed: point at `docs/plans/README.md` |
| `scripts/mcp-cli.py:10`, `scripts/skills-links.py:18` | delete the `.omo/plans/2026-10-28-*.md` citations outright (R3) |
| `.gitignore:96-97` | drop `!.sisyphus/plans/` **only after** `git ls-files .sisyphus` prints nothing — S3 step 2, not here |

5. Proofs at the S2 commit: break one link in `docs/plans/README.md` -> `gate-prose` rc=1, restore -> rc=0;
   Chinese in `plans/compile-slice1/PLAN.md` -> rc=0 while the same line in `plans/docs-tree-reorg/PLAN.md`
   -> rc=1; every index link resolves (`gate-prose` rc=0).
6. `pixi run agent-sync`, then `pixi run ci`.

### S3 — cleanup and closeout (order is not optional)

1. **Preserve the quotation first**: append to the D9 entry in `.agents/memorys/decisions.md` the verbatim
   D9-3 aside from `.omo/plans/container-core-wry/design.md:35` with the recovery note. The ledger is
   FUNCTIONAL, so Chinese is legal there and the plan need not carry it.
2. `git ls-files .sisyphus` **and** `find .sisyphus -type f` must both print nothing (tracked state alone
   misses untracked leftovers, which become invisible the moment the exception drops — PIT-17's shape);
   only then drop the `.gitignore` exception.
3. Delete `.superpowers/sdd/2026-10-26-slice2-web-container/` — which by now holds **only the 3 diffs**
   (the 8 markdown files moved in S2) — then `docs/superpowers/` (emptied by the move), then `.omo/plans/`
   (9 files, after step 1 and after re-reading the 3 diverged copies).
4. Remove the dead `docs/superpowers/**` globs: `scripts/language-gate.py:72-73` and `scripts/gate-prose.py:57`
   and `:62` (line 52 is a comment); also fix `scripts/language-gate.py:24`, the module docstring that still
   names "dated SDD snapshots under `docs/superpowers/`". Substitute evidence for all four: both gates rc=0
   before and after, and `grep -rn --include='*.py' 'docs/superpowers' scripts/` **empty** afterwards
   (`--include` matters: a stale `scripts/__pycache__/*.pyc` keeps the string alive and is not tracked).
5. Add `C10` to `.agents/memorys/conventions.md`: three lines pointing at `docs/AGENTS.md` for the matrix.
   The digest regenerates from `##` headings, so `pixi run agent-sync` must run **before the commit** or
   `gate-agents` / `gate-memory` red on a stale hub.
6. Commit, **then** run the fresh-clone acceptance (a clone sees committed HEAD; running it before the
   commit would test the previous state — PIT-13's shape). Memory record in the same commit as the code edits.

## 7. Acceptance

```bash
python3 scripts/language-gate.py            # rc=0; 367 at S2 (360 + 5 headers + 2 indexes), 363 after S3
python3 scripts/gate-prose.py               # rc=0; 190 at S2 (192 - 4 moved records + 2 indexes)
python3 scripts/check-memory-budget.py      # <= 18000; 17 825 today (~175 tok of room for C4+C10+status)
python3 scripts/check-numbering.py          # rc=0
pixi run ci-all                             # 16/16, no early exit
git ls-files .omo .sisyphus .superpowers    # only .omo/omo.jsonc
git status --short                          # empty (nothing left uncommitted when the clone runs)
```

Index coverage (a table cell with escaped pipes silently prints nothing, so this is a script):

```bash
miss=0
for d in docs/plans/*/ docs/plans/_archive/*/; do
  n=$(basename "$d")
  [ "$n" = "_archive" ] && continue
  grep -q "$n/PLAN.md" docs/plans/README.md || { echo "missing index row: $n"; miss=1; }
done
[ "$miss" = 0 ] && echo "index coverage ok"
```

Fresh clone (run after the commit; `$TMPDIR` if `/tmp` is read-only):

```bash
rm -rf "${TMPDIR:-/tmp}/omni-clone"
git clone --no-hardlinks . "${TMPDIR:-/tmp}/omni-clone"
ln -s "$PWD/.pixi" "${TMPDIR:-/tmp}/omni-clone/.pixi"
cd "${TMPDIR:-/tmp}/omni-clone" && pixi run agent-sync && pixi run ci
```

## 8. Risks and guards

| Risk | Guard |
|---|---|
| Concurrent sessions edit or delete files mid-program (6 incidents on 2026-12-14, one of them this plan's own evidence base) | re-read every target immediately before editing; the 22-path existence assertion; the 8 evidence files move on the first opportunity (`git mv` cannot, they are untracked) |
| The resident budget is nearly full (~175 tok, ~700 chars) | matrix goes to `docs/AGENTS.md` (on-demand); C10 is three lines; if a commit would exceed the cap, cut words from `status.md`, never raise the cap |
| Hook rejection | bullets <=120 chars (`commit-lint.py:36`/`:96-97`); every commit stages a ledger entry or carries `- Memory:` |
| A moved plan's internal links still point at `docs/superpowers/specs/…` | records are not rewritten (F2); they sit inside plan directories, which F-B leaves out of the corpus |
| `.omo/plans` deletion loses unique text | S3 step 1 preserves the one known aside; step 3 re-reads the 3 diverged files first |
| Dropping the `.gitignore` exception hides leftovers | only after `git ls-files .sisyphus` is empty |
| The three RECORD literals bind to live paths: archiving `compile-slice1` or `slice2-web-container` later reds the gate until the literal is updated | `docs/AGENTS.md` rule 7: any `git mv` of a RECORD file updates the `language-gate` literal in the same commit |
| The evidence files could vanish again before S2 | this plan is the only place that says so; move them first in S2, before any `git mv` |

## 9. Disposition of every panel finding (37 issues)

| Issue | Roles | Closed by |
|---|---|---|
| Red at HEAD (the plan reddened `gate-prose` on landing) | 4/4 | S0 `a164f9c`; S1 narrows it (F-B) |
| S1 named `gate-prose.py` for a function in `language-gate.py` | correctness, evidence | S1 step 1 |
| Blanket exclusion un-guarded the live index | 3 roles | F-B + S1 step 1 + S2 proof |
| `PENDING` existed and was ignored | correctness | not adopted: covers backticked paths only (F-B option C rejected) |
| Sweep incomplete (decisions/conventions/skills/scripts) | 3 roles | S2 sweep, 12 rows, line-addressed |
| `.superpowers/sdd` holds non-regenerable reports | correctness | S2 step 1 **moves** them (v5: they exist) |
| `.omo/plans` deletion would orphan two tools' design records | correctness | measured: those paths never existed; R3 deletes the citations |
| Five program dirs have no `PLAN.md` | correctness | S2 step 2 |
| Count arithmetic (move is net-neutral) | 3 roles | §7 states 367 and why |
| "Four Chinese legacy plans" — actually three | evidence | F-A list = 3, fourth has 0 CJK |
| Target tree omitted this plan; "8 rows" | 3 roles | §3 (8 directories, this plan included) |
| Two acceptance rows had no command | correctness, gate-ops | §7 is all commands |
| `AGENTS.md` has three rows; `_archive/` subpath mandatory | 3 roles | S2 sweep row 2 |
| Fresh-clone recipe not rerunnable, missing `.pixi` | gate-ops, correctness | §7 (TMPDIR, symlink, `git status` empty) |
| "3 uncommitted plan edits" no longer true | 3 roles | §8 row 1 (re-read, assert) |
| parity's 3 open boxes are scope declarations | evidence | archived with that fact in its index row |
| 22 vs 23 targets | evidence | §5 counts by kind (37) |
| `.omo/run-continuation` is 69 files | evidence | not touched, not counted |
| C10 would break the resident budget | gate-ops | matrix in `docs/AGENTS.md`; C10 three lines |
| The RECORD list exempts two *live* plans forever | correctness | R1 freeze rule, **review-enforced** (stated in §4) |
| `agent-governance`'s boxes can never close honestly | evidence, consistency | R2 archived as superseded, boxes untouched |
| Two shipped scripts cite design notes that never existed | gate-ops | R3 deletes the citations |
| The 8 evidence files vanished (round-3 CRITICAL) | correctness, evidence | v5 §0/§5: they were restored at 17:13; S2 moves them and S3 deletes only the diffs |
| `360+5+2` is 367, not 366 | correctness, evidence | §7 |
| S1 leaves two docstrings asserting the blanket exclusion | correctness | S1 steps 1-2 |
| `language-gate.py:24` orphaned | correctness | S3 step 4 |
| Status-authority rule never written | correctness | S2 sweep row 3, "six rules", authority stated |
| S2's existence guard was a placeholder | correctness | §5 enumerates the 22 paths verbatim |
| S1 was unobservable | evidence | S1 step 3 probe file |
| R2's census (14 vs 4) | correctness, evidence | §4/R2: 14 across three files, broken down |
| `commit-lint` 120-char rule is `:96-97` | evidence | S1 step 4 |
| Fresh clone ran before the commit | evidence | S3 step 6, §7 |
| S3's grep proof could never be green (`__pycache__` keeps the string) | gate-ops | S3 step 4 uses `--include='*.py'` |
| S3 added C10 without `agent-sync`, so `gate-agents` reds | gate-ops | S3 step 5 |
| S2's example index link pointed at the archived plan without `_archive/` | gate-ops | S2 step 3 example |
| RECORD literals are live-path-bound, so the first archive reds the gate | gate-ops | `docs/AGENTS.md` rule 7 + §8 row |
| The C4 sweep row would have falsified `conventions.md:37` (corpus text, still true) | gate-ops | S2 sweep row scoped to `:29,:33` |
| `.gitignore` guard checked tracked state only | gate-ops | S3 step 2 adds `find .sisyphus -type f` |

## 9b. Delivered — measured at closeout (2026-12-14)

| Claim | Measured |
|---|---|
| `language-gate` | 449 files: 56 functional, 18 historical, **11 record**, 0 grace |
| `gate-prose` | 190 files, rc=0 — and `docs/plans/README.md` is inside it |
| Move neutrality | 449 before S3 and 449 after — the 22 records changed address, not corpus size |
| Index coverage | 8 rows, zero missing (the loop skips `_archive` itself) |
| Tracked tool state | `.omo/omo.jsonc` only |
| Resident budget | 17 978 -> **17 125** (history moved to the ledger it duplicated) |
| Fresh clone | `4be2a0a` + `agent-sync` + `ci` -> rc=0, 23 checks, `docs/plans` resolves with 8 `PLAN.md` |
| Evidence | 8 files recovered, moved into `plans/slice2-web-container/evidence/sdd/`, named in `RECORD` (F-A2) |

What landed that the plan did not predict: the evidence is Chinese, so F-A2 added it to `RECORD` by name (three
panels simulated the move while that evidence was still untracked and outside every corpus); and the budget
breached its cap twice mid-execution, which is why `status.md` item 6 was compressed into the ledger pointer it
already duplicated.

## 10. Open items

1. `compile-slice1`'s human-review tier (A1) is still yours to sign; `slice2-web-container`'s Playwright tier
   has never run green. Both stay live — R2 archives `agent-governance`, not these.
2. `docs/agents/governance-surfaces.md` stays put (F6).

## 11. Non-goals

- No plan content rewritten, translated, or merged.
- No new `ci` member; the gate work is one condition, one wired class, four docstring/glob corrections.
- No `docs/modules/` tree, no evidence-directory standard for future plans.
