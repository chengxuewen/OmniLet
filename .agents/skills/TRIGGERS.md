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
| Manage CI pipelines, compose services, pre-merge gates | `ci-cd-automation` | red-lines R1-R3 live in docs/contracts/test-matrix.md |
| Reduce Rust/TS complexity, dead code, borrow fights | `code-simplification` | complements the edit-safety rule |
| Route multi-language work to the right rules per file/module | `context-engineering` | loads Rust/TS/FFI rule sets by extension and domain |
| Audit docs/architecture self-consistency, interactively | `doc-audit` | confirmed findings feed decisions.md |
| Implement multi-file, multi-layer changes slice by slice | `incremental-implementation` | evidence/ under docs/plans/<slug>/ |
| Batch-review a session and write lessons to project memory | `lesson-review` | sinks: pitfalls.md, decisions.md |
| Profile latency, throughput, UI render, benchmark regressions | `performance-optimization` | binary-envelope perf slice (mvp-checklist) |
| Instrument container/host/compiler paths with logs, metrics, traces, alerts | `observability-and-instrumentation` | hands tuning to performance-optimization, failure debug to debugging-and-error-recovery, redaction to security-hardening |
| Full security audit (OWASP, PSK/JWT auth, WS transport) | `security-hardening` | before release, after auth changes |
| Ambiguous intent — "how should I approach this" | `skill-router` | outputs a recommended skill list |
| Ground a dependency/API decision in official upstream docs | `source-driven-development` | cef-rs read-bindings-before-use discipline (#22) |
| Generate test skeletons from SDD specs, reverse-trace coverage | `test-harness` | 4-tier pyramid (docs/contracts/test-matrix.md) |
| Investigate before acting; options before non-trivial changes | `think-before-act` | meta-constraint, always in force |
| Pre-build Socratic exploration of what the user actually wants and why | `brainstorming` | design gate; retired openspec-explore folded in |
| Write a plan an unseen engineer can execute (PLAN.md per D28) | `writing-plans` | author the plan; executing-plans runs it |
| Execute a plan inline, task by task, with a compaction-proof ledger | `executing-plans` | inline twin of parallel-subagent-delivery |
| Three always-on lenses on any option set (community/long-term/stand) | `decision-lenses` | full form of C1; C1 stays the floor |
| Add, revise or retire a project skill | `skill-authoring` | frontmatter, registry, TRIGGERS row, lint |
| Route an ambiguous multi-layer task to a layer and a gate | `repo-triage` | layer → skill → gate |
| Whole-repo engineering + governance scan (2D/3D, external adoption; no gate re-run, no doc/code re-read) | `repo-audit` | hands docs/code depth to doc-audit / ponytail-audit |
| Rust gate workflow: test/clippy/deny/ci-all, unsafe/FFI review | `rust-engineering` | workspace facts read from Cargo.toml |
| Idiomatic Rust: ownership, errors, enums vs traits, unsafe | `rust-patterns` | the knowledge layer under rust-engineering |
| Rust test shapes and the four tiers | `rust-testing` | no proptest/insta/rstest here; std fixtures |
| IDE product questions, MCP setup, skill/subagent editing | `qoder-ide-helper` | host-shipped (no repo directory) |
| Create a new agent skill | `create-skill` | host-shipped (no repo directory) |
| Create a specialized subagent | `create-subagent` | host-shipped (no repo directory) |
| Render .canvas.tsx visual artifacts | `canvas` | host-shipped; slash-command only; no current use case |
| Deploy web projects to Vercel | `vercel-deploy` | host-shipped; no deployment plan in current scope |
| Write a failing test first, then the minimal fix | `test-driven-development` | Rust/protocol changes; pairs with the test matrix |
| Review a diff on five axes with finding labels | `code-review-and-quality` | Before merge; adversarial second pass |
| Debug a failing test, build, gate or runtime behaviour | `debugging-and-error-recovery` | Reproduce → localize → minimal fix → guard |
| Multi-role panel review of ONE artifact | `expert-panel-review` | Independence first; disagreements kept |
| Dispatch independent tasks to parallel subagents | `parallel-subagent-delivery` | One implementer per task; review after each |
| Compress a long plan into a brief or task graph | `plan-brief` | Status card + ruling ledger + open items |
| Execute a user-ruled adoption of an external mechanism | `mechanism-porting` | Mechanism, never content |
| Prove the existing face cannot take it before building | `reuse-first` | Four-step evidence chain |
| Record a decision durably / fix drifting docs | `documentation-and-adrs` | D-series + link checks |
| Deprecate or migrate a surface safely | `deprecation-and-migration` | Alias window, then guarded removal |
| Isolate a risky change in a worktree, then close it | `branch-isolation-and-closeout` | Verify → base → integration menu |
| Prepare a release, tag or production handoff | `shipping-and-launch` | Gates + pins + rollback |
| Semantic impact analysis before editing a symbol | `lsp-code-analysis` | LSP seat first, codegraph fallback |
| Review a UI surface for usability/accessibility | `ui-ux-review` | INOPERATIVE — dormant (console code-zero) |
| Pixel-diff an implemented surface against its design | `ui-conformance` | INOPERATIVE — dormant (no prototype yet) |
| Govern design tokens / component styling | `design-system` | INOPERATIVE — dormant (token layer absent) |
| Explore styles, palettes, typography, industry rules | `design-library` | INOPERATIVE — dormant (data payload deferred) |
