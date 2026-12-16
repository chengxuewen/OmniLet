# Agent Governance Hardening — Design, Reference Analysis, and Adjudication Ledger

> Attachment to [PLAN.md](PLAN.md) | opened 2026-12-16 | baseline: HEAD `513680a`
> Scope: agent governance only — host configuration, models, MCP, repo-audit, truth gates,
> memory hygiene, language/gate self-tests, rules/roles/quotas, skill tree, and audit cleanup.
> Product code, CEF runtime, compiler behavior, and PolyOrch's own `.agents/` are out of scope.

## 1. Baseline (measured 2026-12-16)

| Fact | Measurement |
|---|---|
| Baseline commit | `513680a` (`chore(docs): close the docs-english-restructure round`) |
| Gate census | `pixi run ci-all`: 15 of 16 check tasks green; `gate-cargo-deny` red because `Cargo.lock` pins `serde_derive 1.0.229` (yanked upstream) |
| Resident memory | `pixi run gate-memory-budget`: 17,735 tokens at analysis, 17,818 after this plan's status entry, over 16 resident files (hard cap 18,000; warn 17,000) |
| Skills / roles / teams | 44 skills (4 inoperative), 9 roles (cap 9), 5 team-intent files including `routing.md` |
| Host surfaces | `.opencode/opencode.json` (merged with generated `mcp` segment), `.agents/mcp.json`, `scripts/agent-targets.json` |
| Workspace state | No tracked edits outside `PolyOrch` at analysis time; analysis was read-only |

## 2. Reference inventory (read-only `.refinfo/` copies, 2026-12-16)

| Reference | Mechanisms worth adopting | Mechanisms deliberately not adopted |
|---|---|---|
| MediaServo | Mature governance tree: 10 roles + 5 teams with a machine-readable quota table and `check_quotas.py`; memory ledger cap (96 KiB) and memory index gate (>100 KiB); `check_promises`, `check_docs_links`, `check_docs_numbers`, `check_guards`; `report_2d.sh` and the 415-line full `repo-audit` (2D nine-asset inventory, 3D increment table, gatekeeper pass + dismissal log); role frontmatter `model:` mapping to gateway aliases (D305 retired the five-tier document); host config keys `policies`/`permissions`/`commands`/`watcher`/`references`/`skills`/`default_agent`; governed self-evolution protocol, execution discipline and multi-session worktree governance (development-workflow.md; D313); D314 orphan-script disposition | Monolithic 1,160-line `cli.py`; product-bound weaknet/media rules; `cxw@` commit identity guard; parent/submodule dual-context inheritance; five-tier model document (retired there) |
| OpenDIADS | Governance-for-a-fresh-repo methodology: modular per-layer generator instead of monolithic CLI; `gate-ruling-evidence` (coverage claims must name tests/commands, applied from a floor with a planted-red self-test); `gate-memory-digest`; `gate-i18n` with per-line CJK markers and `--self-test`; stricter commit-shape; copied hooks; entry-contract gate; detailed `agent-governance-port` plan as a reusable decision record | Product/domain content; `model: inherit` dialect token (its renderer strips it for opencode/qoder; our agent projection copies frontmatter verbatim) |
| ms_rtc | Thin-shell patterns: entry translation, release checklist, parent/child memory ownership gate, dual-context generator (`--source/--target-root/--targets`) | Not a thin shell over one submodule; PolyOrch's `.agents/` is explicitly not inherited (card 7-A), so dual-context generator and child-refs memory gate do not apply |
| PolyOrch | Early shared template: base64-embedded gate bodies generated from convention text to avoid quoting drift; original model-tier document | Older `.agents/` template with retired plugin mix; its model-tier document is superseded by MediaServo D305; its governance is not inherited by this repo |

## 3. Gap analysis in the current repository

| # | Gap | Evidence | Landed by |
|---|---|---|---|
| 1 | Host config uses deprecated OpenCode fields and lacks hardening keys | `.opencode/opencode.json:3-14` uses `plugin`, `enabled_providers`, `compaction.tail_turns`; `https://opencode.ai/config.json` marks these deprecated; no `policies`, `permissions`, `watcher`, `references`, `skills`, `default_agent`, `commands` while both reference host configs carry them | Task 2 |
| 2 | Default model alias is not offered; five-tier model doc is stale; roles carry no model | `.opencode/opencode.json:3` says `new-api/deepseek-v4-pro`; `opencode models` lists only `new-api/flash` and `new-api/max`; `.opencode/agent-model-tiers.md` still describes premium-max/premium/fast/vision/lite; `.agents/agents/README.md:17` records model omission as T4.1 open; MediaServo D305 retired the tier doc and moved models to role frontmatter | Task 3 |
| 3 | MCP host launcher and probe launcher diverge; unpinned auto-install exists | `.agents/mcp.json` hosts `.opencode/init-mcp-codegraph.mjs` / `init-mcp-playwright.mjs`; `init-mcp-codegraph.mjs:17-25` auto-installs without version; `package.json:9` has `^1.6.2` while `scripts/mcp-servers.json` pins `1.6.2`; `scripts/mcp-probe.py:46-53` launches `scripts/mcp-serve.mjs` instead; playwright init passes `--isolated` while registry args are empty | Task 4 |
| 4 | `repo-audit` is a simplified rewrite with broken gap-check commands; overlaps `ecosystem-scan` | `.agents/skills/repo-audit/SKILL.md` is 163 lines vs MediaServo 415 / OpenDIADS 436; missing 2D nine-asset inventory, 3D increment table, gatekeeper pass/dismissal log; `.agents/skills/repo-audit/SKILL.md:75-93` falsely flags `scripts/test_*.py` as orphans, uses broken `find` precedence, cannot detect case collisions via `sort | uniq -di`, misses dot-dirs; `scripts/sign-package.mjs` is unreferenced; `ecosystem-scan` (213 lines) overlaps local governance audit | Tasks 5, 13, 15 |
| 5 | Citation checks stop at `.agents/`; predecessor numbering remains in script comments | `scripts/rule-ref-lint.py:51-52` scans only `.agents/rules`, `.agents/skills`, `AGENTS.md`, `SKILL.md`; local ids end at D33 / PIT-19 / C10, yet comments cite D47, D50, D551, D38, C17, C19, D46, PIT-88 in `scripts/agent_common.py:190,198`, `scripts/memory-aggregate.py:29,81`, `scripts/mcp-links.py:24,110`, `scripts/rules-links.py:10,206,477`, `scripts/skills-links.py:67,254,293`, `scripts/skills-index.py:44,177`, `scripts/skill-lint.py:165`, `scripts/rule-ref-lint.py:44-46` | Task 6 |
| 6 | No ruling-evidence gate and no summary overclaim gate | PIT-16 records decision text reading like work that happened while nothing checked it; MediaServo `check_promises.py` and OpenDIADS `gate-ruling-evidence.sh` implement both with self-tests; our `gate-prose.py` covers only links/paths/counts | Task 7 |
| 7 | Decision ledger exceeds its own rotation threshold; rotation script slightly overshoots; no size or index gate | `scripts/memory-rotate.py:16` sets decisions 60,000 chars / pitfalls 40,000 chars; `python3 scripts/memory-rotate.py` measures `decisions.md` at 87,834 chars and says moving D6..D13 leaves 60,039 active (still over limit due to pointer accounting); `pitfalls.md` 31,650 chars; no `gate-*` enforces ledger size or index; MediaServo caps active ledger and requires an index block above 100 KiB | Task 8 |
| 8 | Language gate uses file/tree-level exemptions and has no self-test; several gates lack a negative proof; `omnilet.sh` has no entry-contract test | `scripts/language-gate.py:66-72` exempts whole `.agents/skills/*/SKILL.md` files; `:100-105` skips all `.agents/` code comments (declared known limit); 21 skill files have 87 CJK lines; only `skill-lint.py` and `rule-ref-lint.py` provide `--self-test`; no negative tests for `check-no-parent`, `check-generated-tracked`, `rules-lint`, `scripts-lint`; `omnilet.sh` has no contract test | Tasks 9, 10 |
| 9 | Rules still name non-existent roles; quota caps are hardcoded in prose/code; reference evolution and multi-session rules absent | `.agents/rules/common/agents.md:42-45` tells agents to use `planner`, `tdd-guide`, `architect` (none exist); role cap 9 only in `scripts/agent-lint.py` and README prose; team member counts 3/2/3/3/0; no governed self-evolution protocol, execution discipline, multi-session single-writer clauses (MediaServo `development-workflow.md:100-186`; `lesson-memory.md:34`; D313) | Tasks 11, 12 |
| 10 | One reference skill relevant here is missing; skill-lint misses one lifecycle check | `observability-and-instrumentation` (106 lines) exists in MediaServo and OpenDIADS; `weaknet-testing` is product-bound and skipped by OpenDIADS too; `scripts/skill-lint.py` lacks `status` value validation and the requirement that an inoperative skill's TRIGGERS row carries `INOPERATIVE` (MediaServo `skill_lint.py` has both) | Task 14 |
| 11 | Known documentation/config drift and baseline red | `AGENTS.md:64` says D1-D31; `docs/plans/README.md:17` says the Playwright tier never ran green while `.agents/memorys/status.md:34` records it green 2026-12-14; `scripts/mcp-servers.json` local-playwright note repeats the stale D24-card-5 claim; `gate-cargo-deny` red from yanked `serde_derive 1.0.229` (`Cargo.lock:1880-1883`); `scripts/sign-package.mjs` has no task/doc reference | Task 15 |

## 4. Adjudication ledger (2026-12-16, user-adjudicated one by one; 10 cards, no skips)

All ten cards were presented one at a time in plain text and answered by the user with **A**.

| Card | Decision | Ruling | Plan landing |
|---|---|---|---|
| 1 | Host configuration upgrade and permission hardening | A — adopt current OpenCode v2 keys: policies, permissions, compaction keep/buffer, watcher, references, skills, default_agent, commands; migrate deprecated fields | Task 2 |
| 2 | Model aliases and per-role model assignment | A — default `new-api/max`; five roles on `new-api/max`, four on `new-api/flash`; retire the five-tier document and update roles README | Task 3 |
| 3 | MCP launcher unification and version pinning | A — one pinned launcher with per-server isolated cache prefix; host `.agents/mcp.json` and probe use the same path; pin registry is the single version source; root dependency removed or made exact consistently | Task 4 |
| 4 | `repo-audit` repair and upgrade | A — rebuild from the reference version adapted to this repo (2D nine-asset inventory, 3D increment table, gatekeeper/dismissal log, fixed gap checks, mechanical report script); retire `ecosystem-scan` into it | Tasks 5, 13 |
| 5 | Citation, ruling-evidence and summary-promise gates | A — extend citation checks to full corpus and fix predecessor-number comments; add ruling-evidence gate from D34 with self-test; add promises/overclaim gate with self-test | Tasks 6, 7 |
| 6 | Memory ledger size gate, index gate, and rotation | A — enforce existing 60,000 / 40,000 char thresholds via a gate; fix pointer-boundary accounting; rotate now using the execution-time dry-run range (no hardcoded ending id); add >100 KiB index gate | Task 8 |
| 7 | Language gate tightening and gate self-proof | A — per-line CJK markers instead of whole-file/tree exemptions; add `language-gate --self-test`; add self-tests/negative tests for gates lacking them and an `omnilet.sh` entry-contract test | Tasks 9, 10 |
| 8 | Rules and roles refresh | A — fix dangling role names; add machine-readable quota table + quota gate (roles <=9, team members <=4, MCP quality-gated, skills report-only); add governed self-evolution, execution-discipline, and multi-session single-writer clauses while respecting the 18,000 resident token cap | Tasks 11, 12 |
| 9 | Remaining reference skills and skill-lint gap | A — port and adapt `observability-and-instrumentation`; skip `weaknet-testing`; add inoperative TRIGGERS-row marker and status-value validation to `skill-lint.py` | Task 14 |
| 10 | Audit cleanup and all-green acceptance baseline | A — fix doc/config drift, wire/document `sign-package.mjs`, resolve yanked `serde_derive` dependency, update generated surfaces, and run full acceptance | Task 15 |

## 5. Explicit non-goals and open items

- **Dual-context generator (S/P submodule mode)** from MediaServo / ms_rtc: not adopted now; PolyOrch keeps its own
  `.agents/` tree (card 7-A) and no other submodule inherits this repo's agent layer.
- **Monolithic `cli.py`**: rejected; this repo and OpenDIADS already use the modular per-layer generator shape.
- **Hooks install via copy instead of `core.hooksPath`**: this repo's hooksPath design is documented and its
  `development-workflow.md` already explains the shadowing constraint; no change ruled.
- **72-character commit subject/body hard cap**: MediaServo/OpenDIADS use it; this repo's `commit-lint.py` policy
  (120 subject cap, bullet bodies) stays as-is; not part of the ten rulings.
- **`weaknet-testing` skill**: skipped (product-bound to a media binary and stream pipeline that do not exist here).
- **`design-library` data payload**: remains deferred with the console slice (D25); `openspec-*` remain retired (D31).
- **Plugin version pinning in `.opencode/opencode.json`**: existing plugin entries are kept as-is during Task 2
  (the key moves to `plugins`); pinning versions is not ruled here and stays an open follow-up if desired.
- **Pre-existing unverified surfaces** (stated by status.md, unchanged by this round): the Windows front door is
  syntax-verified only, and `.github/workflows/ci.yml` has never executed on a runner.
- **Yanked dependency resolution**: if the package mirror cannot resolve a non-yanked `serde_derive` during Task 15,
  the task records the blocker and does not claim an all-green `ci-all`; it is not silently waived.

## 6. Re-review adjudication ledger (2026-12-16; 8 cards, all user-adjudicated A)

After the first plan draft was committed, a read-only adversarial re-review produced 10 findings
(3 HIGH, 4 MEDIUM, 3 LOW); finding 8 (stale resident baseline) was folded into card 4, and LOW
findings 9/10 were combined into card 8. All eight cards were presented one at a time and the user
answered A for each.

| Card | Re-review finding | Ruling | Plan landing |
|---|---|---|---|
| 1 | Per-gate additions would redden `gate-prose` via the `16 members` count in `governance-surfaces.md` | A — every gate-adding task updates the surface map member count/gate list, runs `agent-sync`, and runs `gate-prose`/`gate-agents` in the same commit; final count 22 | Tasks 6, 7, 8, 11 + Global Constraints |
| 2 | Task 8 hardcoded `D6..D13` / active starts at `D14`, but Task 1 adds D34 | A — derive the moved range from the execution-time dry-run and verify invariants (active <= limit, archive/active disjoint, next id contiguous, digest/citations resolve) instead of hardcoding ids | Task 8 |
| 3 | Task 6 citation gate would flag predecessor ids quoted as evidence in this plan's own active plan record | A — exclude all `docs/plans/<slug>/**` record directories (keep `docs/plans/README.md` scanned), matching `gate-prose`; test both record exclusion and living-index scanning | Task 6 |
| 4 | Resident baseline was 17,818 after plan status entry (not 17,735), leaving ~180 tokens for Task 12 | A — record both measured values; Task 12 caps net resident additions to execution-time headroom, moves long procedures to on-demand skills, trims/relocates existing prose if needed, measures after each edit | Header/design baseline + Task 12 |
| 5 | Task 4 did not move `mcp-cli.py` `_install` off root `npm install -D`; raw host-vs-probe command comparison would false-fail on wrapper | A — shared `scripts/mcp-install.mjs` used by `mcp-serve.mjs` and `mcp-cli.py setup`, isolated prefix reads for status; test parses node args and compares `mcp-serve.mjs --from ... --name` plus forbids root install | Task 4 |
| 6 | Task 10 entry test did not isolate HOME, so missing-pixi branch could find real `$HOME/.pixi/bin/pixi` | A — temp empty HOME + restricted PATH, absolute script invoked from another cwd; pass-through/exit-code propagation also tested; `/tmp` branch may skip if explicitly documented | Task 10 |
| 7 | Task 9's fixed 21 SKILL.md / 87 CJK lines included Task 5's retired skill and missed Task 14's new skill / code comments | A — recompute CJK hit baseline at execution, include `.agents/` code comments (e.g., `book-to-skill` if flagged) and Task 14 trigger lines; migrate all hits | Tasks 9, 14 |
| 8 | Task 15 claimed `sign-package.mjs --help` exists (it does not); self-review claimed all `pixi run` commands are named `pixi.toml` tasks | A — document only real script behavior (no `--help`; no-arg exits 2 with usage); self-review distinguishes named tasks from valid pixi passthrough commands | Task 15 + Self-review checklist |
