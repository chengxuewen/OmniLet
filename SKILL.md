# OmniLet Skills Registry

This repo's skills come in two layers: **global plugin skills** (not distributed with the repo) and **project skills** (`.agents/skills/`, versioned with the repo).

## Global Plugin Skills

Loaded by the `superpowers`, `ponytail`, `oh-my-openagent`, and `context-mode` plugins (assembly point: `.opencode/opencode.json` → `plugin`). Generic methodology, applicable to all projects; not duplicated here.

## Project Skills (23, under `.agents/skills/`)

The routing trigger surface = each SKILL.md frontmatter's `description`; agents activate them automatically by task context, no manual invocation needed.


## Division of Labor vs Rules/Memory

- **Rules** (`.agents/rules/`) = constant constraints, some loaded every turn (list in `.opencode/opencode.json` → `instructions`, 16 entries)
- **Memory** (`.agents/memorys/`) = volatile facts (the C/D/PIT numbering system)
- **Skills** (this table) = on-demand deep workflows
- Layer details: root `AGENTS.md` + `.agents/AGENTS.md`

## License

This registry is part of the OmniLet repository: core content is open source under **MIT OR Apache-2.0** (texts at [LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)); the license of a released version is irrevocable. Future commercial components (visual designer, industrial suite — whitepaper roadmap phase 2/3) are licensed separately.

<!-- BEGIN:skill-registry -->

| Skill | Purpose |
|-------|---------|
| `adjudication-walkthrough` | one-at-a-time adjudication protocol. |
| `api-interface-design` | Contract-first interface design for polygl... |
| `book-to-skill` | Converts books and documents (PDF, EPUB, D... |
| `browser-testing` | Internal web dashboard verification via Pl... |
| `ci-cd-automation` | Generic CI/CD pipeline management: Docker... |
| `code-simplification` | Reduce complexity in Rust/TS code. |
| `context-engineering` | Route language-specific rules to the right... |
| `doc-audit` | Project documentation and architecture audit. |
| `ecosystem-scan` | Audit the .agents/ system and scan the com... |
| `incremental-implementation` | Thin vertical slice methodology — implemen... |
| `lesson-review` | Batch session review: systematically extra... |
| `openspec-apply-change` | Implement tasks from an OpenSpec change. |
| `openspec-archive-change` | Archive a completed change in the experime... |
| `openspec-explore` | Enter explore mode — a thinking partner fo... |
| `openspec-propose` | Propose a new change with structured artif... |
| `openspec-sync-specs` | Sync delta specs from a change to main specs. |
| `performance-optimization` | Generic performance profiling and optimiza... |
| `review-hardcode` | Hardcoded secrets/ports/URLs scan. |
| `security-hardening` | Generic security audit and hardening: OWAS... |
| `skill-router` | Analyze user intent and output a recommend... |
| `source-driven-development` | Ground every external dependency decision... |
| `test-harness` | Multi-language automated test harness. |
| `think-before-act` | Meta-constraint: investigate before acting... |
<!-- END:skill-registry -->
