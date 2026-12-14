# Task routing map (orchestration intent, host-neutral)

> A routing map, not a team and not a skill: it classifies a task, then names the role and the
> discipline. The lead stays the main session; roles are spawned, never in charge.

## Four categories

| Category | Looks like | Lineup |
|---|---|---|
| **Change** | a feature or fix inside one surface (crates, compiler, console, build) | the owning role + `code-reviewer` |
| **Governance** | rules, gates, generators, agent config, memory ledgers | `docs-governance` + `evidence-critic` |
| **Investigation** | "why is it broken", a measurement, an audit | `evidence-critic` first, then the owning role |
| **Decision** | choosing between options that change architecture | main session + `evidence-critic`; a ruling is recorded before code |

## Rules

- Classify before dispatch. A task that spans two categories is split, not staffed twice.
- Whatever the category, the output carries evidence (file:line or a command), never a verdict alone.
- A decision is not a task: it ends in a ruling, and the ruling lands in `.agents/memorys/decisions.md`.
