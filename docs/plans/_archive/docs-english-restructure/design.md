# Docs English-Only Restructure — Design

> Status: approved direction (2026-12-15) — option A (translate and keep) + the draft tree adopted.
> Plan: `docs/plans/docs-english-restructure/PLAN.md` in this directory.
> Rulings: D33 (lands at execution; supersedes D2 for `docs/` and narrows C4/D27's `docs/` exemptions).

## 1. Intent and why

`docs/` is the project's only knowledge home, but it is mixed-language and its shape is flat:

- 78 tracked files; **36 files contain Chinese, 2,006 lines in total**:
  - 8 `*.zh.md` translation pairs — 602 lines, the D2-named authoritative originals;
  - 17 competitor profiles under `docs/reference/` — 906 lines, the C4 `HISTORICAL` exemption;
  - 9 plan/evidence records under `docs/plans/` — 493 lines, the C4 `RECORD` exemption
    (compile-slice1's PLAN + design, slice2's PLAN + 5 evidence files, agent-governance's tasks);
  - `docs/whitepaper.md` (4 lines: the Chinese brand gloss) and `docs/AGENTS.md` (1 line: one Chinese word).
- Living specs sit flat at the docs root; there is no module entry, no contract section, no
  governance section.

The three reference repositories were read first-hand in `.refinfo/`:

- OpenDIADS: `architecture.md` + `contracts/` + `modules/<module>/` + `plans/` + `reference/`
- MediaServo: `architecture.md` + `modules/NN-*.md` + `acceptance/` + `governance/` + `reference/`
- ms_rtc: `architecture.md` + `modules/` + `plans/` (+ `_archive/`) + `governance/` + `README.md`

The user wants OmniLet's docs to follow that shape: English only, no Chinese, a section guide, and
per-section homes.

## 2. Goals, non-goals, anti-goals

**Goals**

1. `docs/` contains zero Chinese characters or Chinese punctuation after the round.
2. Content is preserved: every Chinese reference profile and plan/evidence record is translated to
   English; the 8 `.zh.md` pairs are deleted because their English counterparts already exist and
   become the sole authority (originals stay in git history).
3. The tree follows the reference shape: live narrative at the root, engineering contracts under
   `contracts/`, acceptance under `acceptance/`, a module index under `modules/`, governance under
   `governance/`, research under `reference/`, round plans under `plans/` (D28, unchanged).
4. Gates stay green and get **tighter**: the `docs/` entries disappear from `language-gate`'s
   `FUNCTIONAL`, `HISTORICAL`, and `RECORD` exemption lists.
5. Every moved file's living pointers resolve; the compiler test that reads `docs/dsl-spec.md` keeps
   reading the spec at its new path.

**Non-goals**

- No source behaviour changes; no compiler/Rust logic edits beyond comments and the existing
  `docs/dsl-spec.md` path constant in the compiler test.
- No new module docs written: `docs/modules/README.md` indexes only the real module documents that
  exist today (`crates/omnilet-container/SDD.md`, `compiler/README.md`).
- No changes outside `docs/` except living pointer/structure fixes, gate exemption cleanup, and the
  required memory-ledger updates.
- Plan records keep their dated content (paths and counts of their day); only their language changes.

**Anti-goals**

- Do not delete research/records to satisfy a language gate (PIT-17).
- Do not weaken any gate; do not raise the resident memory budget cap.
- Do not rewrite dated history inside `.agents/memorys/decisions*.md`; append D33 instead.

## 3. Constraints

- D28 plan shape: one `PLAN.md` main document; attachments only when length earns them (`design.md`
  is kept here because the ruling and translation rules are too long for the plan header).
- C4/D27: all newly written bytes are English; Chinese survives only in AI-session chat, product
  diagnostic copy, skill trigger phrases, verbatim ruling quotations in the ledger, and git history.
- C2: no circled-number glyphs in newly written docs or in translated headings (use plain ASCII
  numbering).
- C3: the same commit that lands D33 sweeps the old D2/translation-pair wording from live surfaces.
- Invariants 5/6 of `docs/architecture.md` and all frozen contract surfaces are untouched.
- Memory budget hard cap: 18,000 tokens; current reading 17,591. Any ledger growth must be offset.
- Concurrent sessions work in this repo: re-read a file immediately before editing it; never stage
  unrelated modifications (e.g. a dirty submodule or another session's file).

## 4. Decisions the user made (2026-12-15)

| # | Decision | Reason |
|---|---|---|
| A | **Translate and keep**: translate every Chinese profile/record to English, delete the `.zh.md` pairs after their English counterparts stand alone; new ruling supersedes D2 for `docs/` and retires the `docs/` Chinese exemptions | No content loss; docs become single-language without losing the research archive or dated records |
| Structure | **Adopt the draft tree** below | Aligns with the three reference repositories; existing D28 plan tree stays as-is |

## 5. Target tree

```text
docs/
├── README.md            section guide (updated to this tree)
├── AGENTS.md            docs-local placement rules
├── architecture.md      macro living architecture
├── whitepaper.md        product definition (OmniLet only; no Chinese-gloss parenthetical)
├── tech-whitepaper.md   engine/tech baseline
├── contracts/
│   ├── dsl-spec.md
│   ├── devtools-spec.md
│   └── test-matrix.md
├── acceptance/
│   └── mvp-checklist.md
├── modules/
│   └── README.md        index → container SDD, compiler README (no invented module docs)
├── governance/
│   └── governance-surfaces.md
├── reference/
│   ├── README.md
│   └── <17 profiles>.md  all English
└── plans/               D28 shape: <slug>/PLAN.md (+ attachments) + _archive/
```

Moves: `dsl-spec.md`, `devtools-spec.md`, `test-matrix.md` → `contracts/`; `mvp-checklist.md` →
`acceptance/`; `agents/governance-surfaces.md` → `governance/`; `docs/agents/` disappears.
Deletes: the 7 root `*.zh.md` originals plus `reference/README.zh.md` (8 pairs total). New file:
`docs/modules/README.md`. Everything else under `plans/` stays in place (except this round's own
archive move).

## 6. Approaches considered

| Approach | Trade-offs | Outcome |
|---|---|---|
| **A translate-and-keep** (chosen) | Cost: ~1,400 lines of Chinese profile/record translation + note headers. Benefit: zero content loss, single-language tree, gate exemptions shrink to empty. Risk: translation wording drift (mitigated by preserving ids, tables, counts, dates, links, `*UNCERTAIN*` markers, and adding a dated translation note). | Picked by the user |
| B delete Chinese-only files | Fastest; but destroys 17 dated profiles and dated plan evidence — the exact failure PIT-17 recorded (evidence outside tracked truth is not evidence). | Rejected |

Directory approaches: keep the flat root (smallest diff) vs reference-aligned sections. The flat
root was rejected because it leaves no homes for contracts/acceptance/governance and diverges from
all three reference repos; the reference-aligned tree was adopted, with `modules/` deliberately an
index only until real module docs exist.

Lenses:
- Community/mainstream: MediaServo's product docs are English-only; OpenDIADS docs are English;
  ms_rtc's shell docs keep Chinese plans, but its product/architecture docs are English. Evidence:
  in-repo first-hand (`.refinfo/*/docs` read this session).
- Long-term: a single English authority removes the pair-maintenance problem forever; originals
  remain retrievable from git history. Reversal cost is a `git revert` of one round.
- Stand: A + the adopted tree is the right call; no further discretion remains at this level.

## 7. Translation and move rules

1. **Profiles**: translate every Chinese file under `docs/reference/` to English; preserve headings,
   tables, links, snapshot dates, numeric claims, and `*UNCERTAIN*` markers; change display headings
   to plain ASCII numbering; each gets one translation note line after its H1:
   `> Translation note (2026-12-15): English rendering of the Chinese snapshot written <date>; facts, numbers and links are as of that snapshot date.`
   In-repo doc pointers inside a translated profile point at the moved living-doc paths.
2. **Plan/evidence records**: translate the 9 Chinese files under `docs/plans/` in place; preserve
   every id, checkbox, count, path of that day, and decision reference; do not re-status anything.
   Each gets one note line after its H1:
   `> Translation note (2026-12-15): English rendering of the Chinese record written <date>; counts, paths and decisions are as of that date.`
3. **Living docs headers**: remove the "English rendering of Chinese original / `.zh.md` is
   authoritative" translation notes (8 docs + `reference/README.md`) and replace with a one-line
   pointer-free status where useful; `docs/whitepaper.md` drops its Chinese-gloss parenthetical (4 occurrences);
   `docs/AGENTS.md` translates its one Chinese word to "takeaway".
4. **Deleted pairs**: the 7 root `*.zh.md` plus `docs/reference/README.zh.md` are removed by `git rm`
   after their English counterparts are in place; the translation note on each English file says
   the English file is the sole living authority.
5. **Moves**: use `git mv`; in the same commit update every live pointer (docs root files, README,
   AGENTS.md, `.agents/agents/`, `.agents/skills/`, `.agents/rules/`, `compiler/src/diag.test.ts`
   and `diag.ts`, `crates/omnilet-container/src/main.rs`, `compiler/README.md`, status pointers).
   Records under `docs/plans/` may keep paths of their day (D28; excluded from `gate-prose`).
6. **Ledger**: D33 records the ruling (A + structure), supersedes D2 for docs, retires the `docs/`
   Chinese exemption classes, and notes the originals remain in git history. C4 is amended in place
   to drop the `docs/` exceptions while keeping the product-name and ledger-quotation classes.

## 8. What the user decided vs. what the builder owns

User: Chinese handling (A); the adopted tree; the supersession of D2 for docs.
Builder (this design): slug, task/commit slicing, translation-note wording, exact gate edits,
verification probes, and the memory-budget decision (compress ledger prose to offset D33).

## 9. History

- 2026-12-15 spec self-review: no placeholders left; one incoherence fixed before writing (the draft
  said "contracts/ + acceptance/ + governance/" but did not say whether `agents/` stayed — resolved
  to `governance/`; module docs move is fixed to index-only so no fabricated content is created).
- 2026-12-15 builder check (cold self-read as implementer): no open questions left — translation-note
  wording is fixed in §7; plan records keep their dated paths; `modules/` is an index only; gate
  cleanup is the final task after the zero-CJK probe.
