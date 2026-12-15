# Governance surfaces — one page, no prose copies

> For each surface: where the truth lives, what generates it, what checks it. If a value
> here disagrees with the generator, the generator wins and this page is the bug (it is
> checked by `gate-prose`, which refuses dead links and wrong counts).

## Sources (the only editable copies)

| Surface | Truth | Edited by |
|---|---|---|
| Rules | `.agents/rules/**/*.md` | `docs-governance` |
| Skills | `.agents/skills/<name>/SKILL.md` | `docs-governance` |
| Roles / teams | `.agents/agents/*.md`, `.agents/teams/*.md` | `docs-governance` |
| Memory ledgers | `.agents/memorys/*.md` (+ `*-archived.md`) | any role, C9 timing |
| Host declarations | `scripts/agent-targets.json` (v2 `hosts[]`) | `docs-governance` |
| MCP registry | `scripts/mcp-servers.json` (+ `.agents/mcp.json` for the enabled set) | `build-ci` |

## Projections (generated; never hand-edited)

| Projection | Generator | Gate |
|---|---|---|
| `AGENTS.md` digest regions | `memory-aggregate.py` / `skills-index.py` | `gate-agents` (`GATE-MEMORY`, `GATE-SKILLS-INDEX`) |
| `SKILL.md` registry | `skills-index.py` | `gate-agents` |
| `CONSTRAINTS.md` gate list | `constraints-index.py` (reads `pixi.toml` `ci`) | `gate-agents` (`GATE-CONSTRAINTS`) |
| `.qoder/rules/` | `rules-links.py` | `gate-agents` (`GATE-RULES`) |
| `.opencode/opencode.json` mcp segment | `mcp-links.py` | `gate-agents` (`GATE-MCP-LINKS`) |
| `.opencode/agents/`, `.qoder/agents/` | `agents-links.py` | `gate-agents` (`GATE-AGENTS-LINKS`) |
| tracked-XOR-ignored invariant | — (derived from `hosts[]`) | `gate-generated` |

## Commit-time face

| Face | What it judges | Where |
|---|---|---|
| message shape + memory disposition | `type(scope): summary`, caps, staged-set memory | `.githooks/commit-msg` |
| generated-surface drift + citations | `agent-links.py check`, `rule-ref-lint.py` | `.githooks/pre-commit` |

`.github/workflows/ci.yml` runs `pixi run ci` for parity and is **not** an enforcement
face on this machine (it has never executed here — D24-2).

## The whole chain

`pixi run ci` (16 members) covers structure, prose, numbering, budget, roles, MCP and
supply chain; `pixi run ci-all` sweeps every `gate-*` task and fails if the discovered
set and `pixi.toml`'s `ci` chain disagree.
