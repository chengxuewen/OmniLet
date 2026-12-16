# Roles — schema and caps

> Role files in this directory are the **source**. `pixi run agent-sync` renders them to each
> host's agents face (`.opencode/agents/`, `.qoder/agents/`) and `gate-agent-lint` validates them.
> `README.md` is documentation, not a role: the linter skips it by name.

## Frontmatter schema

| Key | Required | Accepted values |
|---|---|---|
| `name` | yes | must equal the file stem |
| `description` | yes | one sentence; it is what a host uses to pick the role |
| `mode` | yes | `subagent` \| `primary` \| `all` |
| `read_only` | yes | `true` \| `false` |
| `tools` | yes | subset of `read, grep, glob, shell, write, edit, task, webfetch, websearch, skill` |
| `skills` | yes | every entry must exist as `.agents/skills/<name>/SKILL.md` |
| `model` | yes | `new-api/max` \| `new-api/flash` |

## Caps (quota — machine-checked by `gate-quotas`)

| Asset | Hard cap | Counting rule | Over-cap action |
|---|---|---|---|
| roles | 9 | `.agents/agents/*.md` excluding README | gate fails; a tenth role needs a fresh ruling |
| team members | 4 | deduplicated bullet-list or standalone backticked names under `## Members`; unparseable content fails | gate fails; split the team or drop a member |
| MCP servers | none | entries in `.agents/mcp.json` / `scripts/mcp-servers.json`; quality via pins + probe | no count cap; pin/probe gate enforces quality |
| skills | +2 per quarter net (report-only) | directories under `.agents/skills/` | report only |

- A `read_only: true` role may not carry `write`, `edit`, `shell` or `task` in its tool list.
- Body ≤ 300 lines (a prompt, not a document).
- One owner per surface: only `docs-governance` lists `scripts/` and `.agents/` as its own.
- Per-role models are declared in each role file; the former five-tier tier document is retired.

## How a role differs from a skill

A role is *who* is doing the work and what they may touch (permissions + scope). A skill is *how*
to do a class of work (procedure). Roles cite skills; they never copy rule text.
