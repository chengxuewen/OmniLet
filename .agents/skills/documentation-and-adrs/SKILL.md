---
name: documentation-and-adrs
description: Record OmniLet decisions and keep docs consistent: D-series entries, architecture and protocol updates, changelog, link checks. Use when a decision must be durable or docs drift from code.
---

> **Ported** from the same-lineage upstream governance repo (`.refinfo/MediaServo`, MIT).
> Mechanism kept; product-specific content adapted to this repo. Where a command or a path
> below is generic, treat it as an example — the authority is this repo's own rules and
> `AGENTS.md` COMMANDS (`pixi run <task>`, `./omnilet.sh <task>`).

# Documentation and ADRs

> A decision that is not recorded will be re-litigated.

## Trigger Conditions

- A design choice changes a public contract, a gate, or a cross-crate boundary.
- Code and `docs/architecture.md` disagree.
- A new feature needs a book chapter or a migration note.
- 用户说“记录决策 / ADR / 更新架构文档 / 写进文档” <!-- c1:allow:trigger -->

## Do Not Use

- Auditing the whole documentation set: use `doc-audit`.
- A typo-only fix: edit it and run the doc gate.
- Requirements exploration: use `brainstorming`.

## Decision Record

Use the D-series in `.agents/memorys/decisions.md`:

```markdown
## D<n>: <short decision title> (<date>)

- **Context**: <the problem and the constraints>
- **Decision**: <what was chosen>
- **Alternatives**: <what was rejected and why>
- **Consequences**: <trade-offs, compatibility, follow-ups>
- **Evidence**: <paths, gates, measurements>
```

Rules:

- One decision per entry; do not bundle unrelated choices.
- State the rejected alternatives; a decision without alternatives is an assertion.
- Include the verification path; "done" is not evidence.
- If the decision supersedes an older D-entry, link both.
- Update the memory index/high-water if the project requires it.

## Docs Consistency Workflow

1. **Find the source of truth.** Code, protocol schema, or config schema; docs follow it.
2. **Update the nearest doc, not every copy.**
   - Architecture: `docs/architecture.md`.
   - Plans: `docs/plans/<slug>/PLAN.md` (an upstream convention lifecycle).
   - Book: `book/toc.toml` + the chapter.
   - Protocol: the API/WS contract doc.
3. **Check links and paths.** Every referenced path must exist.
4. **Check language.** English unless a line is an explicit trigger/translation.
5. **Run the docs gates.**
   ```bash
   pixi run gate-prose
   pixi run language-gate
   pixi run ci
   ```
6. **Record the decision** if the change alters a contract or a gate.

## What Goes Where

| Content | Home |
|---|---|
| Why a choice was made | `.agents/memorys/decisions.md` |
| Current architecture | `docs/architecture.md` |
| Forward-looking plan | `docs/plans/<slug>/PLAN.md` |
| User-facing narrative | `book/` |
| Operational steps | module/deploy docs |
| Code contract | code + protocol schema |

## Anti-Patterns

| Smell | Fix |
|---|---|
| Decision only in a chat or commit message | Move it to a D-entry. |
| Docs copy code that already has a schema | Link to the schema; explain the why. |
| "Will update docs later" | The change is not done until the docs match. |
| Multiple conflicting pages | Pick one source; link the rest. |
| Dead relative links | Resolve or remove them before the gate. |

## Exit Criteria

- The decision is durable and dated.
- The nearest doc is updated; no duplicate source of truth.
- Links resolve; language gate green.
- The change is traceable from code to decision.

## Boundaries

- `doc-audit`: finds gaps and inconsistencies across the set; this skill writes the fix.
- `api-interface-design`: defines the contract; this skill records and explains it.
- `writing-plans`: drafts the plan; this skill records the accepted decision.

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "I'll update the docs after the code lands" | The change is not done until the doc matches. A stale doc is a bug that reads like truth. |
| "The commit message records the decision" | A commit is not searchable by decision id. Record a D-entry. |
| "No alternatives worth listing" | A decision without alternatives is an assertion. Name what was rejected and why. |
| "Every doc copy needs updating" | Update the nearest source of truth; link the rest. Copies drift. |
| "English gate is bureaucracy for this line" | C4/D27 applies to tracked bytes; mark the trigger exception or rewrite. |

## Red Flags

- A contract or gate change with no D-entry.
- `docs/architecture.md` disagreeing with the code.
- A dead relative link or a cited path that does not exist.
- Two pages claiming to be the source of truth for the same thing.
- A D-entry with no Consequences or Evidence line.
- Unmarked Chinese in a tracked doc.

## Verification (evidence)

- The D-entry exists with Context / Decision / Alternatives / Consequences / Evidence.
- `gate-prose` and `language-gate` are green — quoted.
- Cited paths resolve (`gate-prose` checks links).
- The superseded entry (if any) links to the new one.
