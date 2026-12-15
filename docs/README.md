# docs/ — section guide

Everything a human or an agent needs to know where to look. The living index of plans is
`plans/README.md`; this file only maps the sections. English-only since 2026-12-15 (D33).

| Section | Contents | Nature |
|---|---|---|
| `*.md` at this level | living narrative: `whitepaper.md`, `tech-whitepaper.md`, `architecture.md` | living — edited with a decision, never silently |
| `contracts/` | engineering contracts: `dsl-spec.md`, `devtools-spec.md`, `test-matrix.md` | living — contracts, edited with a decision |
| `acceptance/` | `mvp-checklist.md` — the MVP done-definition | living — entry change = new decision |
| `modules/` | `README.md` — index into the implemented module docs | living index |
| `governance/` | `governance-surfaces.md` — the agent-governance surface map (D25) | living |
| `reference/` | 17 dated competitor profiles plus the DSL design-space synthesis and the uni-app compiler map | research archive — English translations of dated snapshots (D33) |
| `plans/` | one directory per round; the status index is `plans/README.md` | records — never deleted, only re-statused and archived |

## Rules

- A plan is one directory: `plans/<slug>/PLAN.md` is the main document; `design.md`, `tasks.md`,
  `evidence/` are attachments only when length earns them.
- Every plan directory has a row in `plans/README.md`, and that row's target is a relative link.
- Delivered rounds move to `plans/_archive/` in the commit that closes them; nothing is ever deleted.
- Records may cite the counts and paths of the day they were written; living docs may not.
- New plans are written in English. Ruling quotations belong in `.agents/memorys/decisions.md`.
