---
name: skill-authoring
description: "Add, revise, or retire a project skill under .agents/skills: frontmatter contract, generated registry, TRIGGERS.md ownership row, the lint family, and the inoperative/deprecated lifecycle. Use when creating a new skill, changing a skill's trigger phrases or body, or deciding whether a skill should be retired."
type: process
notes: "the contract this repo's skill tree is built to"
---

# Skill Authoring (this repo)

## What a skill is here

- One skill = one directory under `.agents/skills/<lower-kebab-name>/` holding a `SKILL.md`.
  The directory name **is** the skill name and must equal the frontmatter `name` (`skill-lint` check 3).
- `.agents/skills/` is the only editable copy. Everything a host reads is projected from it by
  `pixi run agent-sync` — never hand-edited.
- Three surfaces are **generated** and must never be edited by hand:
  the `skill-registry` region of the root `SKILL.md`, the `skills-directory` region of the root
  `AGENTS.md`, and the per-host skill trees. Edit the source, then `pixi run agent-sync`.
- `TRIGGERS.md` is the one hand-written routing map (one intent = one owner). It is hand-written
  because "which skill owns this intent" is a judgement, and machine-checked from both rot
  directions by `skill-lint` check 9.

## When to use this skill

- Adding a project skill (or porting one from `.refinfo/`).
- Changing a skill's `description` (that frontmatter line is the routing key — every trigger phrase
  lives there, not in a second table).
- Retiring a skill: inoperative, or a deprecated alias. Never a silent `rm -rf`.
- Auditing whether a skill is actually reachable: the description is the only auto-activation
  surface an agent sees.

## The frontmatter contract

```yaml
---
name: <must equal the directory name>
description: "<what it does>. Use when <trigger phrase>."   # <= 1024 chars
type: process | tooling | reference | rust                        # optional, routing hint
status: inoperative                          # only when dormant; never on a live skill
---
```

Rules the linters actually enforce:

| Rule | Enforced by | Failure |
|------|-------------|---------|
| `name` == directory name | `skill-lint` check 3 | red |
| description non-empty, <= 1024 chars | `skill-lint` checks 2, 4 | red |
| `SKILL.md` <= 800 lines | `skill-lint` check 5 | red |
| every `@path` reference resolves inside the skill dir | `skill-lint` check 6 | red |
| `status: inoperative` => the word INOPERATIVE appears in the description | `skill-lint` check 8 | red |
| every skill directory has a `TRIGGERS.md` row, and every owner token names a real skill | `skill-lint` check 9 | red |
| registry row set == directory set | `gate-agents` (via `skills-index.py`) | red |
| prose is English (C4/D27); only marked trigger phrases may be CJK | `language-gate` | red |

## Process

1. **Name it**: lower-kebab, verb-oriented, unique (`code-review-and-quality`, not `reviewer`).
2. **Write the description first.** It is the activation surface. State what the skill does and the
   phrases that should route to it. Keep it under 1024 characters.
3. **Write the body** in the house shape (below). Stay under 800 lines — a skill is a workflow an
   agent reads once, not a document.
4. **Register**: run `pixi run agent-sync`. It rewrites the `SKILL.md` registry row and the
   `AGENTS.md` skills-directory region from the directory tree. A new skill with no row reds
   `gate-agents`.
5. **Own an intent**: add exactly one row to `TRIGGERS.md` (`| Intent | \`skill-name\` | hand-off |`).
   `skill-lint` check 9 reds both when a skill has no row and when a row names a skill that no
   longer exists.
6. **Verify**, do not assume:
   ```bash
   python3 scripts/skill-lint.py        # frontmatter + refs + boundary map
   python3 scripts/skills-index.py check # registry drift
   pixi run agent-sync && pixi run ci-all
   ```
7. **Activation timing**: OpenCode scans `.agents/skills/` natively and the host watches the
   directory, so a new skill appears without a restart. A skill that a host *copies* into its own
   tree needs that tree regenerated — `agent-sync` owns it.

## The house shape

A skill that carries real work has these sections; the quality sections (Rationalizations,
Red Flags, Verification) are what keep it from being advice instead of a gate:

```markdown
## When to Use            -- the trigger surface, in plain sentences
## Process                -- numbered steps with explicit checkpoints
## Rationalizations       -- the excuses, each with its rebuttal
## Red Flags              -- what a violation looks like on sight
## Verification           -- the command or artifact that proves it was done
## Relations              -- which neighbouring skill owns the adjacent intent
```

Not every skill needs all six, but a skill missing `Verification` is telling the next reader
"trust me", which this repo does not accept.

## Lifecycle: inoperative vs deprecated vs deleted

| State | Frontmatter | Body | Routing |
|-------|-------------|------|---------|
| operative | (none) | full | routed normally |
| inoperative | the `status:` field says inoperative + INOPERATIVE in the description | may stay full; say why it is dormant and what re-enables it | `TRIGGERS.md` row says Dormant + the trigger |
| deprecated alias | `status: deprecated` | short: name the replacement, one pointer | row names the canonical skill |
| deleted | gone | gone | **sweep every reference in the same commit** |

Deletion is the last resort and the most expensive: a plugin removal in this repo once silently
took 14 skills with it (PIT-19). Before deleting, `grep` the skill name across `.agents/`, `docs/`,
`AGENTS.md`, `SKILL.md` and `scripts/`; repoint each hit at the skill that now owns the intent, or
drop the line.

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "I'll add the TRIGGERS row later" | `skill-lint` check 9 reds immediately. Add it in the same change. |
| "The registry updates itself" | Only `agent-sync` updates it, and only from the directory tree. Run it. |
| "It's a small helper, it doesn't need Verification" | A skill without a Verification section is advice. Name the command or the artifact. |
| "This skill is stale, I'll just delete it" | Mark it inoperative or a deprecated alias. Deletion loses the routing record and leaves dangling refs (PIT-19). |
| "I'll put the trigger phrases in a table in the body" | The body is only read *after* activation. Triggers belong in the description, the only surface an agent sees cold. |
| "Chinese here is fine, it's internal" | C4/D27: every tracked byte is English. Marked trigger phrases are the one carve-out. |

## Red Flags

- A new skill directory with no `agent-sync` run (registry row missing).
- Two skills whose descriptions claim the same trigger.
- A `TRIGGERS.md` row naming a skill that does not exist (check 9 will catch it — do not disable it).
- Hand-edited text inside a `BEGIN:skill-registry` / `BEGIN:skills-directory` region.
- A body over 800 lines, or prose in Chinese outside a marked trigger.
- `status: inoperative` without the INOPERATIVE word in the description.

## Verification (evidence)

- `python3 scripts/skill-lint.py` prints `✓ N skill(s) clean`.
- `python3 scripts/skills-index.py check` prints no `[ FIX ]`.
- `pixi run ci-all` shows 0 red.
- The new skill's line is present in the generated `AGENTS.md` skills-directory region and in
  `SKILL.md` — quoted from the actual file, not from memory.

## Relations

| Skill | Boundary |
|-------|----------|
| `ecosystem-scan` | finds *candidates* to adopt; this skill authors the ones that are ruled in |
| `mechanism-porting` | lands a user-ruled external mechanism; authoring is the format layer underneath it |
| `doc-audit` | audits the doc corpus including skills; this skill is the how-to when the audit says "write one" |
| `context-engineering` | routes a task to rule files; this skill routes a *skill* into the tree |

## A trap this skill itself fell into

Writing the *literal* word INOPERATIVE (or a real `status:` line) inside a skill's body makes
naive greps lie about that skill's state — this file was briefly counted as inoperative by exactly
such a grep. The registry is built from **parsed frontmatter**, not from a text search, and that is
the point: when you need a skill's state, read its frontmatter block, never `grep INOPERATIVE`.
Reference the lifecycle in prose ("dormant", "the `status:` field says inoperative") rather than
pasting the marker, and the text search stays honest too.
