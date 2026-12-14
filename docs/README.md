# docs/ — section guide

Everything a human or an agent needs to know where to look. The living index of plans is
`plans/README.md`; this file only maps the sections.

| Section | Contents | Nature |
|---|---|---|
| `*.md` at this level | living specs: `whitepaper.md`, `tech-whitepaper.md`, `architecture.md`, `dsl-spec.md`, `mvp-checklist.md`, `test-matrix.md`, `devtools-spec.md` | living — edited with a decision, never silently |
| `*.zh.md` at this level | the frozen translation-time originals (D2 pair semantics) | archive — authoritative for what was said, never edited |
| `plans/` | one directory per round; the status index is `plans/README.md` | records — never deleted, only re-statused and archived |
| `reference/` | 17 dated competitor profiles plus the DSL design-space synthesis and the uni-app compiler map | research archive — dated snapshots, Chinese kept by class |
| `agents/` | the agent-governance surface map (D25) | living |

## Rules

- A plan is one directory: `plans/<slug>/PLAN.md` is the main document; `design.md`, `tasks.md`,
  `evidence/` are attachments only when length earns them.
- Every plan directory has a row in `plans/README.md`, and that row's target is a relative link.
- Delivered rounds move to `plans/_archive/` in the commit that closes them; nothing is ever deleted.
- Records may cite the counts and paths of the day they were written; living docs may not.
- New plans are written in English. Ruling quotations belong in `.agents/memorys/decisions.md`.
