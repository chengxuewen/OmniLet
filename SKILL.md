# OmniLet Skills Registry

This repo's skills come in two layers: **global plugin skills** (not distributed with the repo) and **project skills** (`.agents/skills/`, versioned with the repo).

## Global Plugin Skills

Loaded by the `ponytail` and `context-mode` plugins (assembly point: `.opencode/opencode.json` → `plugin`). Generic methodology, applicable to all projects; not duplicated here. The former `superpowers` and `oh-my-openagent` plugin layers were removed 2026-12-15 (the latter failed to load against this OpenCode; the former's project-relevant skills are covered by the repo's own set — see the table below).

## Project Skills (40, under `.agents/skills/`)

The routing trigger surface = each SKILL.md frontmatter's `description`; agents activate them automatically by task context, no manual invocation needed.


## Division of Labor vs Rules/Memory

- **Rules** (`.agents/rules/`) = constant constraints, some loaded every turn (list in `.opencode/opencode.json` → `instructions`, 16 entries)
- **Memory** (`.agents/memorys/`) = volatile facts (the C/D/PIT numbering system)
- **Skills** (this table) = on-demand deep workflows
- Layer details: root `AGENTS.md` + `.agents/AGENTS.md`

## License

This registry is part of the OmniLet repository: core content is open source under **MIT OR Apache-2.0** (texts at [LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)); the license of a released version is irrevocable. Future commercial components (visual designer, industrial suite — whitepaper roadmap phase 2/3) are licensed separately.

<!-- BEGIN:skill-registry -->

| Skill | Status | Purpose |
|-------|--------|---------|
| `adjudication-walkthrough` | operative | one-at-a-time adjudication protocol. |
| `api-interface-design` | operative | Contract-first interface design for polygl... |
| `book-to-skill` | inoperative | Converts books and documents (PDF, EPUB, D... |
| `brainstorming` | operative | Socratic pre-build exploration: find out w... |
| `branch-isolation-and-closeout` | operative | Isolate a long or risky change in a worktr... |
| `browser-testing` | operative | Browser-level verification for OmniLet wit... |
| `ci-cd-automation` | operative | Generic CI/CD pipeline management: Docker... |
| `code-review-and-quality` | operative | Review OmniLet changes on five axes (corre... |
| `code-simplification` | operative | Reduce complexity in Rust/TS code. |
| `context-engineering` | operative | Route language-specific rules to the right... |
| `debugging-and-error-recovery` | operative | Systematic debugging for OmniLet: reproduc... |
| `decision-lenses` | operative | Three lenses that are ALWAYS ON whenever o... |
| `deprecation-and-migration` | operative | Deprecate and migrate OmniLet surfaces saf... |
| `design-library` | inoperative | Design intelligence library (ported from u... |
| `design-system` | inoperative | Govern the console design-token layer (abs... |
| `doc-audit` | operative | Project documentation and architecture audit. |
| `documentation-and-adrs` | operative | Record OmniLet decisions and keep docs con... |
| `executing-plans` | operative | Execute an implementation plan inline, tas... |
| `expert-panel-review` | operative | Multi-role expert panel reviewing ONE arti... |
| `incremental-implementation` | operative | Thin vertical slice methodology — implemen... |
| `lesson-review` | operative | Batch session review: systematically extra... |
| `lsp-code-analysis` | operative | Semantic pre-change impact analysis for Om... |
| `mechanism-porting` | operative | Execute a USER-RULED adoption of an extern... |
| `observability-and-instrumentation` | operative | Instrument OmniLet with useful logs, metri... |
| `parallel-subagent-delivery` | operative | Dispatch work to subagents inside one sess... |
| `performance-optimization` | operative | Generic performance profiling and optimiza... |
| `plan-brief` | operative | Compress one plan document into a browsabl... |
| `repo-audit` | operative | Whole-repo engineering audit across 12 dom... |
| `repo-triage` | operative | Layer triage for an ambiguous task in this... |
| `reuse-first` | operative | Borrow before build: prove the existing fa... |
| `rust-engineering` | operative | Rust workflow for the OmniLet workspace: e... |
| `rust-patterns` | operative | Idiomatic Rust for this workspace: ownersh... |
| `rust-testing` | operative | Rust testing for this workspace: the RED-G... |
| `security-hardening` | operative | Generic security audit and hardening: OWAS... |
| `shipping-and-launch` | operative | OmniLet release checklist: full gates, ver... |
| `skill-authoring` | operative | Add, revise, or retire a project skill und... |
| `skill-router` | operative | Analyze user intent and output a recommend... |
| `source-driven-development` | operative | Ground every external dependency decision... |
| `test-driven-development` | operative | Red-green-refactor for OmniLet Rust and pr... |
| `test-harness` | operative | Multi-language automated test harness. |
| `think-before-act` | operative | Meta-constraint: investigate before acting... |
| `ui-conformance` | inoperative | Fourth layer of the UI workflow -- pixel-d... |
| `ui-ux-review` | inoperative | Structured interface-quality review method. |
| `writing-plans` | operative | Write an implementation plan a fresh engin... |
<!-- END:skill-registry -->
