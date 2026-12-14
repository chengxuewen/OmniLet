# Docs Tree Reorg — Plans Get One Home

> Status: ▶ active | opened 2026-12-14 | six cards user-adjudicated one by one (2026-12-14)
> Execution gate: **NOT opened** — nothing below runs until the user says go.
> Reference model: `.refinfo/ms_rtc/.agents/shell/docs-convention.md` (C45, the sibling project's docs-tree rule).
> This file is also the first plan written in the shape it establishes: one `PLAN.md` main document,
> attachments only where length earns them (ruling F1).

## 1. Status board

| Slice | Scope | State |
|---|---|---|
| S1 | Gate admission + records home (language-gate record class, gate-prose corpus exclusion) | ⏳ planned |
| S2 | The move (18 + 4 files), index tables, living-pointer sweep, `.gitignore` | ⏳ planned |
| S3 | Cleanup (shadow copies, tool-dir evidence), C10 convention, fresh-clone acceptance | ⏳ planned |

## 2. Why (measured 2026-12-14, not impressions)

| Fact | Measure |
|---|---|
| Plans live in **three** places | `.sisyphus/plans/` 18 tracked files / 2367 lines; `docs/superpowers/` 4 tracked files / 1542 lines; `.omo/plans/` 9 untracked files |
| Two naming laws, two shapes | `.sisyphus/plans/` = slug directories with proposal/design/tasks; `docs/superpowers/plans/` = date-prefixed single files |
| Shadow copies already drifted | 6 of 9 `.omo/plans` files are byte-identical, **3 diverged** (`container-core-wry/{design,tasks}`, `cef-backend/tasks`), and the `.sisyphus` side is the newer one in every case |
| A load-bearing claim sits in an ungittable folder | `status.md` points at `.superpowers/sdd/2026-10-26-slice2-web-container/progress.md` for the "Playwright tier never ran green" statement; `.superpowers/sdd/.gitignore` is `*`, so a fresh clone cannot read it |
| Plans are exempt from prose checks **by accident of path** | `scripts/gate-prose.py` corpus = `*.md` under `docs/`, `.agents/`, root; `.sisyphus/` is outside it only because its files happen to live there |
| Nobody owns "which plan is alive" | checkbox counts disagree with reality: `agent-governance-parity` shows 3 unchecked boxes while `status.md` records 59/59 green; `compile-slice1` shows 0 unchecked boxes while its human-review tier is still open |

Root cause, one sentence: **plan artifacts were housed by whichever tool was in use, so no single rule could describe them.**

## 3. Target tree

```
docs/
├── README.md                     # section guide (new, mirrors the reference's docs/README.md)
├── AGENTS.md
├── architecture.md / .zh.md            whitepaper.md / .zh.md
├── tech-whitepaper.md / .zh.md         test-matrix.md / .zh.md
├── dsl-spec.md / .zh.md                mvp-checklist.md / .zh.md
├── devtools-spec.md / .zh.md
├── agents/governance-surfaces.md       # untouched (ruling F6)
├── plans/
│   ├── README.md                 # status index: slug / state / opened / one line
│   ├── agent-governance/         # ▶ 14 unchecked, implementation carried by parity
│   ├── agent-governance-parity/  # ▶ acceptance green 2026-12-14; 3 unchecked = progress bar only
│   ├── compile-slice1/           # ▶ machine tiers green, A1 human tier open
│   ├── slice2-web-container/     # ▶ Playwright tier never ran green (statement moves here)
│   ├── container-core-wry/       # ⏳ 7 of 25 tasks done
│   └── _archive/
│       ├── cef-backend/          # ✅ T1-T11
│       └── scaffold-monorepo/    # ✅ Phase 2 scaffold
└── reference/                    # untouched
```

Delivered plans move by `git mv` into `_archive/`; nothing is ever deleted (PEP/RFC/KEP convention).
`agent-governance-parity` stays live for now **only** because its 3 unchecked boxes are unexamined —
see Open items; if they resolve, it moves to `_archive/` in the same commit that closes them.

## 4. Ruling ledger (user-adjudicated one by one, 2026-12-14)

| Card | Question | Ruling | One-line note |
|---|---|---|---|
| F1 | Plan unit shape | **B'** | One `PLAN.md` main document; `design.md` / `tasks.md` / `evidence/` only as attachments when length earns them. Three co-equal documents may not be created again |
| F2 | Four Chinese legacy plans | **A** | Move verbatim; permanent exemption class for historical plan records; **new plans must be English** (C4 unchanged) |
| F3 | Date prefix in names | **B** | Directory = slug; the date lives in the index table and the `PLAN.md` header line |
| F4 | Archiving delivered plans | **B** | `_archive/` + index; "delivered" is judged by the status header and index table, **never** by checkbox counts |
| F5 | Shadow copies and tool directories | **B** | Delete `.omo/plans/`; fold slice2's never-green statement into its plan directory; revoke the `.sisyphus/plans` tracked exception |
| F6 | `docs/agents/` single-file directory | **A** | Leave it; build `docs/modules/` once, when the A15-A20 design docs land as a family |

## 5. Mapping

| Current | Target | State | Operation |
|---|---|---|---|
| `.sisyphus/plans/scaffold-monorepo/` (3) | plans/_archive/scaffold-monorepo/ | ✅ | `git mv` |
| `.sisyphus/plans/cef-backend/` (3) | plans/_archive/cef-backend/ | ✅ | `git mv` |
| `.sisyphus/plans/agent-governance-parity/` (6) | plans/agent-governance-parity/ | ▶ | `git mv` |
| `.sisyphus/plans/agent-governance/` (3) | plans/agent-governance/ | ▶ | `git mv` |
| `.sisyphus/plans/container-core-wry/` (3) | plans/container-core-wry/ | ⏳ | `git mv` |
| `docs/superpowers/plans/2026-10-21-compile-slice1.md` | plans/compile-slice1/PLAN.md | ▶ | `git mv` + drop prefix |
| `docs/superpowers/specs/2026-10-21-compile-slice1-design.md` | plans/compile-slice1/design.md | ▶ | `git mv` |
| `docs/superpowers/plans/2026-10-26-slice2-web-container.md` | plans/slice2-web-container/PLAN.md | ▶ | `git mv` + drop prefix |
| `docs/superpowers/specs/2026-10-26-slice2-web-container-design.md` | plans/slice2-web-container/design.md | ▶ | `git mv` |
| `.superpowers/sdd/2026-10-26-slice2-web-container/progress.md` | plans/slice2-web-container/progress.md | ▶ | **distil, do not copy**: only the statements that still hold today (the never-green tier, its evidence, the condition that washes the label off) |
| `.omo/plans/` (9) | — | stale shadows | delete after a per-file diff read |
| `docs/superpowers/` (empty shell) | — | — | delete directory |

Attachments keep their current contents. No plan text is rewritten in this program — except the
`PLAN.md` header line each moved plan gains (status, opened date, successor note where one exists).

## 6. Slices

### S1 — gate admission first (order is load-bearing)

The records home must be admitted by the gates **before** records land in it. Doing it the other
way round means the move commit is red, and the obvious fix at that moment is to weaken a gate.

1. `scripts/language-gate.py`: add a `RECORD` class covering `docs/plans/_archive/**` plus a frozen,
   one-line-per-file list naming the four migrated Chinese documents and the ruling date. New live
   plans under `docs/plans/` stay gated, which is what makes "new plans are English" a machine fact
   rather than a hope. Keep `.sisyphus/` inside `ROOTS`: a root that can silently regain tracked files
   is exactly the blind spot D27 found in `crates/` (SDD.md, two months).
2. `scripts/gate-prose.py`: exclude `docs/plans/**` from `prose_files()` and rewrite the docstring
   reason — plan records cite the counts and paths of the day they were written, and live plans cite
   paths that do not exist yet. Same measured basis as the 47-finding probe (PIT-9); this extends an
   existing exclusion to the records' new address, it does not relax a predicate.
3. Planted-red proof, recorded verbatim in the commit message: a Chinese line and a dead backticked
   path inside `docs/plans/` must each turn the *old* behaviour red, then the new behaviour green
   while `language-gate` still reports the CJK hit for a live plan.

### S2 — the move

1. `git mv` every row in section 5 that carries a target (22 files).
2. Write `docs/plans/README.md`: 8 rows, ordered by state then date; columns slug / state / opened /
   one line. Write `docs/README.md`: the section guide (living specs, plans, reference, agents) with
   one row per section and the rule that new files register in the same commit.
3. Living-pointer sweep, one commit, no exceptions:

| File | What changes |
|---|---|
| `AGENTS.md` | two plan rows to the new paths; add the parity row; the docs tree sketch gains `plans/` |
| `docs/AGENTS.md` | `plans/` row in WHERE TO LOOK; three rules: main-document-plus-attachments, record exemption covers history only, archiving is judged by index and header |
| `.agents/skills/openspec-propose/SKILL.md` | template emits `PLAN.md` at the new path, attachments only when long |
| `.agents/skills/openspec-explore/SKILL.md` | lookup path |
| `.agents/skills/openspec-apply-change/SKILL.md` | reads `tasks.md` when present, else the checklist inside `PLAN.md` |
| `.agents/skills/TRIGGERS.md` | two routing rows |
| `.agents/memorys/status.md` | living pointers; historical narrative left alone (ruling F2's spirit) |
| `.gitignore` | drop the `.sisyphus/plans/` exception; `.sisyphus/` returns to pure tool state |

4. `pixi run agent-sync` (skills and hubs are generated from `.agents/`), then `pixi run ci`.

### S3 — cleanup and closeout

1. Delete `.omo/plans/` (after the per-file diff read proves nothing unique lives there);
   delete `.superpowers/sdd/2026-10-26-slice2-web-container/` (the three review diffs are commit-range
   diffs, regenerable from git); delete the emptied `docs/superpowers/`.
2. Add `C10` to `.agents/memorys/conventions.md`: the placement matrix (living spec / plan / archive /
   record / tool state), the state lifecycle, and the index-coverage check. C10 lands **with** the gates
   that enforce it, not before.
3. Fresh-clone acceptance (PIT-12/PIT-13 discipline).

## 7. Acceptance

| Check | Command | Pass |
|---|---|---|
| Language boundary | `python3 scripts/language-gate.py` | rc=0; file count re-measured and recorded (the old 359 includes 18 `.sisyphus` files that no longer exist there) |
| Prose predicates | `python3 scripts/gate-prose.py` | rc=0 |
| Full sweep | `pixi run ci-all` | 16/16 green, no early exit |
| Index coverage | loop over every plan directory and archived directory, grep its slug in the index table | zero "missing index" lines |
| No tracked tool state | `git ls-files .omo .sisyphus .superpowers` | only `.omo/omo.jsonc` |
| No dead living links | the docs tree's own links resolve | 0 findings |
| Fresh clone | `git clone --no-hardlinks . /tmp/omni-clone && cd /tmp/omni-clone && pixi run agent-sync && pixi run ci` | green |

## 8. Risks and guards

| Risk | Guard |
|---|---|
| Three plan files carry **uncommitted** edits (`.sisyphus/plans/agent-governance/tasks.md`, `.sisyphus/plans/cef-backend/tasks.md`, `.sisyphus/plans/container-core-wry/design.md`) | `git mv` carries worktree content; never `git checkout` these paths; confirm ownership before S2 |
| Another session edits `status.md` / `AGENTS.md` concurrently (observed four times on 2026-12-14) | re-read both files immediately before editing; never write them from an earlier read |
| Move commit reds the gates and invites a shortcut | S1 lands first, with a planted-red proof for each leg |
| Shadow-copy deletion loses content | per-file diff read first; the 3 diverged files are older on the `.omo` side |
| Counts in prose drift the moment files move | numbers live in the index table only; `status.md` records the re-measured value in the same commit |

## 9. Open items

1. **`agent-governance`**: 14 unchecked boxes, implementation already carried by the parity program.
   Either they are closed or the plan is marked superseded-by-parity; until then it stays live and is
   **not** archived. Owner: whoever next touches D23's plan.
2. **`agent-governance-parity`**: 3 unchecked boxes against a recorded 59/59 green. Not archived in
   this program — recording the ruling (F4) does not resolve the discrepancy.
3. **`docs/agents/governance-surfaces.md`**: stays put per F6; the `modules/` move is deferred until
   the A15-A20 design documents land as a family.
4. **`.omo/run-continuation/`** (63 session files): tool state, not touched.
5. **C10 wording**: lands in S3 with its gates; writing it earlier would describe a rule nothing enforces.

## 10. Non-goals

- No plan content is rewritten, translated, or merged.
- No new gate is invented beyond the one record class and one corpus exclusion.
- No `docs/modules/` tree, no `PROGRAM.md` roadmap, no evidence-directory standard for future plans
  (each can earn its own ruling when a second consumer exists).
