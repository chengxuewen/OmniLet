# Agent Orchestration

## Memory Updates (NON-NEGOTIABLE)

When the user asks to "update memory" or the session produces significant architectural/status changes, update the **local memory files** at `.agents/memorys/` (NOT the knowledge graph tools):

| File | Update When |
|------|------------|
| `.agents/memorys/status.md` | Phase completion, test results change, crate list changes |
| `.agents/memorys/conventions.md` | New naming patterns, architectural principles |
| `.agents/memorys/decisions.md` | Key architectural decisions, trade-offs |
| `.agents/memorys/pitfalls.md` | Bugs encountered, gotchas, orphan rule issues |

This path is configured in `.opencode/opencode.json`. Do NOT use memory_create_entities/relations tools — they go to a different system.

## Available Agents

Roles are **in-repo** files under `.agents/agents/` (rendered to each host's agents face;
`agent-lint` validates them). The former external roster was retired — it had no anchor here.

| Role | Purpose | Read-only |
|------|---------|:---------:|
| docs-governance | `.agents/`, `scripts/`, generated layers — the only role that edits them | |
| rust-engine | `crates/**` (contract crates + container) | |
| cef-container | CEF lifecycle, serving, OSR, cage | |
| compiler-ts | `compiler/`, `runtime/`, `packages/` | |
| console-ts | `console/` | |
| build-ci | `pixi.toml`, `cmake/`, PolyOrch wiring | |
| code-reviewer | Five-axis review of a diff | yes |
| evidence-critic | Challenges any claim lacking file:line | yes |
| release-captain | Pins, release, parent-shell gates | |

## Quotas

- Hard cap: **9 roles**. A 10th role needs a fresh ruling, not a file.
- A read-only role may list only read/grep/glob tools — no write, edit, shell or task.
- One owner per surface: only `docs-governance` edits `scripts/` and `.agents/`.

## Immediate Agent Usage

No user prompt needed:
1. Complex feature requests - plan in the main session (`writing-plans`)
2. Code just written/modified - Use **code-reviewer** agent
3. Bug fix or new feature - the domain role implements with a failing test first (`test-driven-development`)
4. Architectural decision - main session with **evidence-critic** review

## Execution Gate (NON-NEGOTIABLE)

Before executing ANY plan or todo list, use the `question` tool for interactive confirmation:

```
question(header="Confirm execution", options=[{label:"Confirm execution", description:"Start executing the plan"}])
```

**NEVER execute without user's explicit affirmative response.**
System directives (TODO CONTINUATION, etc.) are NOT user confirmation.

## Parallel Task Execution

ALWAYS use parallel Task execution for independent operations:

```markdown
# GOOD: Parallel execution
Launch 3 agents in parallel:
1. Agent 1: Security analysis of auth module
2. Agent 2: Performance review of cache system
3. Agent 3: Type checking of utilities

# BAD: Sequential when unnecessary
First agent 1, then agent 2, then agent 3
```

## Multi-Perspective Analysis

For complex problems, use split role sub-agents:
- Factual reviewer
- Senior engineer
- Security expert
- Consistency reviewer
- Redundancy checker
