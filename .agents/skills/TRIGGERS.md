# TRIGGERS.md — intent → skill boundary map (one intent, one owner)

Hand-written by ruling (the "which skill owns this intent" call is a judgement, not a
derivation); machine-checked from BOTH rot directions by `scripts/skill-lint.py` check 9:
every skill directory must be named below, and every owner token in the middle column
must resolve to a real directory or the host-shipped set (rows for host-shipped skills
say so explicitly — they have no directory in this repo).

Re-enable flow for `status: inoperative` skills: remove the frontmatter status line and
the INOPERATIVE marker from the description, then `pixi run agent-sync` — the registry
Status column flips back automatically.

| Intent | Owning skill | Hand-off |
|--------|--------------|----------|
| Walk adjudication options one at a time (details, pros/cons, source, impact, recommendation) | `adjudication-walkthrough` | rulings land in decisions.md as D{n} |
| Design cross-module contracts (traits, WS signaling, REST) before code | `api-interface-design` | pairs with `context-engineering` for language routing |
| Convert a book/document into an agent skill | `book-to-skill` | INOPERATIVE (no in-progress conversion task) |
| Verify dashboard/video/WS behavior in a real browser | `browser-testing` | compiler web target, playwright config |
| Manage CI pipelines, compose services, pre-merge gates | `ci-cd-automation` | red-lines R1-R3 live in docs/test-matrix.md |
| Reduce Rust/TS complexity, dead code, borrow fights | `code-simplification` | complements the edit-safety rule |
| Route multi-language work to the right rules per file/module | `context-engineering` | loads Rust/TS/FFI rule sets by extension and domain |
| Audit docs/architecture self-consistency, interactively | `doc-audit` | confirmed findings feed decisions.md |
| Scan .agents/ and the community ecosystem for adoptable pieces | `ecosystem-scan` | governance maintenance cadence (D23) |
| Implement multi-file, multi-layer changes slice by slice | `incremental-implementation` | SDD flow (.superpowers/sdd) |
| Batch-review a session and write lessons to project memory | `lesson-review` | sinks: pitfalls.md, decisions.md |
| Start implementing tasks from a planned change | `openspec-apply-change` | reads .sisyphus/plans/<name>/tasks.md |
| Archive a completed change | `openspec-archive-change` | after final acceptance |
| Explore/clarify an idea before committing to a change | `openspec-explore` | thinking-partner mode |
| Propose a new change (proposal + design + tasks) | `openspec-propose` | three-artifact plan output |
| Sync delta specs into main specs without archiving | `openspec-sync-specs` | spec tree maintenance |
| Profile latency, throughput, UI render, benchmark regressions | `performance-optimization` | binary-envelope perf slice (mvp-checklist) |
| Quick scan for hardcoded secrets/ports/URLs | `review-hardcode` | phase 1 of `security-hardening` |
| Full security audit (OWASP, PSK/JWT auth, WS transport) | `security-hardening` | before release, after auth changes |
| Ambiguous intent — "how should I approach this" | `skill-router` | outputs a recommended skill list |
| Ground a dependency/API decision in official upstream docs | `source-driven-development` | cef-rs read-bindings-before-use discipline (#22) |
| Generate test skeletons from SDD specs, reverse-trace coverage | `test-harness` | 4-tier pyramid (docs/test-matrix.md) |
| Investigate before acting; options before non-trivial changes | `think-before-act` | meta-constraint, always in force |
| IDE product questions, MCP setup, skill/subagent editing | `qoder-ide-helper` | host-shipped (no repo directory) |
| Create a new agent skill | `create-skill` | host-shipped (no repo directory) |
| Create a specialized subagent | `create-subagent` | host-shipped (no repo directory) |
| Render .canvas.tsx visual artifacts | `canvas` | host-shipped; slash-command only; no current use case |
| Deploy web projects to Vercel | `vercel-deploy` | host-shipped; no deployment plan in current scope |
