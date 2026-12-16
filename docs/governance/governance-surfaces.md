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
| Host config | `.opencode/opencode.json` (policies, permissions, commands, models) | `docs-governance` |
| Quota table | `.agents/agents/README.md` (roles/team caps) | `docs-governance` |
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

`pixi run ci` (22 members) covers structure, prose, numbering, budget, roles, MCP and
supply chain; `pixi run ci-all` sweeps every `gate-*` task and fails if the discovered
set and `pixi.toml`'s `ci` chain disagree.

Mechanisms added by D34: host policies/commands and per-role models in `.opencode/opencode.json`;
the quota table in `.agents/agents/README.md` enforced by `gate-quotas`; CJK line markers
(`<!-- c1:allow:trigger -->` / `<!-- c1:allow:vocab -->`) in `language-gate`; and the
mechanical 2D inventory with `pixi run report-2d` (audits judge the judgment column).

## Check gates (ci members)

| Gate | Checks |
|---|---|
| `gate-agents` | generated agent layers and registries match sources |
| `gate-mcp` | every MCP server starts; pins and registry shape are valid |
| `rule-ref` | skill/rule citations resolve to local memory or the allowlist |
| `gate-skills` | skill frontmatter, registry coverage, trigger boundary map |
| `language-gate` | tracked corpus stays English; CJK needs `c1:allow:trigger/vocab` line markers |
| `gate-generated` | tracked-XOR-ignored shape of generated layers |
| `gate-rules-lint` | rule frontmatter, titles and annex rows |
| `gate-memory-budget` | resident instruction tokens within cap |
| `gate-numbering` | C/D/PIT ids continuous and duplicate-free |
| `gate-prose` | living-doc links, cited paths, counts, glyph ban |
| `gate-no-parent` | parent-directory path escapes in tracked scripts |
| `gate-scripts-lint` | script syntax and orphan report |
| `gate-agent-lint` | role/team schema, read-only rule, quota |
| `gate-mcp-probe` | real MCP JSON-RPC handshake for codegraph |
| `gate-agent-tests` | ruff + scripts unittest suite |
| `gate-cargo-deny` | dependency policy and advisory check |
| `gate-citations` | full-corpus C/D/PIT citation resolution |
| `gate-ruling-evidence` | D34+ decision coverage/test claims name evidence |
| `gate-promises` | summary docs paths exist and no delivered/planned overclaim |
| `gate-memory-ledger` | active ledger sizes within rotation thresholds |
| `gate-memory-index` | active ledgers over 100 KiB have a matching index block |
| `gate-quotas` | role and team-member caps enforced from the quota table |
