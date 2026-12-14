# Agent-governance parity — reference analysis (GOV-PARITY)

**Date**: 2026-12-14
**Status**: analysis only (no implementation; plan doc follows the adjudication round)
**Sources (read-only, `.refinfo/` is gitignored research material — not buildable project code)**:

| Source | Role in this analysis |
|---|---|
| `.refinfo/MediaServo` | **Upstream of OmniLet's governance lineage** (D23 batch 1-5 ported a subset of it into `scripts/`, `.agents/`). Richest surface: 39 skills, 10 subagent roles, 5 team intents, 17 `rules/common` files, 44 `scripts/agents` files, 11 governance self-tests, 3 MCP seats. |
| `.refinfo/ms_rtc` | **Hub/consumer precedent**: it already ran this exact exercise ("agent-governance-borrow", archived plan with batch ledger + not-copy list) against MediaServo, and it demonstrates the hub/`inherit` targets model, `*-archived.md` memory rotation, commit-msg lint layering, and the shell-entry translation doc. |
| `.refinfo/PolyOrch` | **Our build-orchestrator submodule** (D7). Own `.agents/` (10 skills, 14 rule dirs) that we do **not** currently inherit; also carries `gate-gen.py` (gate bodies generated from conventions), cross-platform pixi bootstraps, model-tier doc. |

Method: inventory every governance surface on both sides, diff by artifact, then classify each difference as
**port / adapt / decline** with evidence. Nothing here was edited in any reference repo.

---

## 1. Current OmniLet inventory (what the port must reach)

| Surface | Today | Evidence |
|---|---|---|
| Skills | 23 + `TRIGGERS.md` (28 data rows) | `.agents/skills/` |
| Rules | 14 language dirs; `rules/common/` = 13 files | `.agents/rules/` |
| Subagent roles | **none** | no `.agents/agents/`, no `.opencode/agents/` |
| Team intents | **none** | no `.agents/teams/` |
| Memory | `status/conventions/decisions/pitfalls.md`, no archive rotation | `.agents/memorys/` |
| Generators/gates (`scripts/`) | 23 files: agents-cli, agent-links, rules-links, mcp-links, mcp-cli, mcp-serve, memory-aggregate, skills-index, constraints-index, skills-links, skill-lint, rule-ref-lint, gate-mcp, language-gate, mcp-file-guard, ci-all, mcp-launch, agent_common | `scripts/` |
| CI chain | 5 members: `gate-agents`, `gate-mcp`, `rule-ref`, `gate-skills`, `language-gate` | `pixi.toml:30` |
| Hook | `pre-commit` only (agent-links check + rule-ref) | `.githooks/pre-commit` |
| MCP | 1 enabled server (codegraph); playwright declared-disabled; probe = "can it start" | `.agents/mcp.json`, `scripts/gate-mcp.py` |
| Config schema | `scripts/agent-targets.json` **v1** (flat keys + `targets[]` array, one `generated_tracked` list), `skills-targets.json` v1 | `scripts/agent-targets.json` |
| Host faces | opencode (instructions+mcp), `.qoder/rules` (18 generated) | `.opencode/opencode.json`, `.qoder/` |
| Tooling quality | no unit tests, no linter for `scripts/`; python unpinned floor | `scripts/` (no `test_*.py`, no `ruff.toml`) |
| Env | `pixi.toml` (linux-64 only), `omnilet.sh` (Unix-only front door) | `pixi.toml`, `omnilet.sh` |

---

## 2. Gap register

Legend — Verdict: **P** = port as-is (rename only), **A** = adapt (mechanism ported, content/semantics localized),
**D** = decline (with reason), **?** = adjudication card. Cost is rough (S < 1h, M 1-3h, L > 3h).

### 2.1 Subagent + team layer (the largest structural gap)

| ID | Upstream artifact | What it does | OmniLet state | Verdict | Cost |
|---|---|---|---|---|---|
| R1 | `MediaServo/.agents/agents/*.md` (10 roles, frontmatter `name/description/mode/read_only/tools/skills/model`) | Declarative role roster; a generator renders it into `.opencode/agents/` (`surfaces: ["agents"]`, `agents_source`→`agents_target`) | none | **?** roster must be OmniLet-shaped (rust-core / cef-container / compiler-ts / console / docs-governance / code-reviewer / evidence-critic) | M |
| R2 | `MediaServo/.agents/teams/*.md` (5: `routing`, `delivery-review`, `interface`, `design-system`, `agent-infrastructure`) | Host-neutral orchestration intents: "which lineup for this task", explicitly *not* a file format | none | **?** | S |
| R3 | `MediaServo` qoder host surfaces = `agents+skills+constraints` (rules are a separate directory face); `ms_rtc` qoder adds a `rules` surface, `hosts[]` schema | Per-host projection including agents/skills/constraints lives, not only rules | `.qoder/rules` only | **?** (part of R20) | M |

### 2.2 Skills — 21 present upstream, absent here

| ID | Skill (upstream lines) | Why it matters in OmniLet | Verdict |
|---|---|---|---|
| R4 | `test-driven-development` (87) | TDD is mandated by `rules/common/testing.md` but has no executable procedure | **P** |
| R5 | `code-review-and-quality` (136) | Five-axis review with finding labels; `code-review.md` rule is prose only | **P** |
| R6 | `debugging-and-error-recovery` (110) | Localize-the-layer procedure; complements `think-before-act` | **P** |
| R7 | `expert-panel-review` (251) | Multi-role panel for one artifact; `doc-audit` references a "team mode" that has no engine | **P** |
| R8 | `parallel-subagent-delivery` (186) | Dispatch discipline for subagents (unlocks R1 value) | **P** |
| R9 | `plan-brief` (228) | Compresses a plan into a status card + ruling ledger; our plans are long (`.sisyphus/plans/*/tasks.md`) | **P** |
| R10 | `mechanism-porting` (44) | Executing a *ruled* adoption of an external mechanism — this very program's repeatable form | **P** |
| R11 | `reuse-first` (84) | Prove the existing surface can't take it before writing a new mechanism | **P** |
| R12 | `documentation-and-adrs` (95) | D-series entry + doc-consistency procedure (C3/C4/C9 discipline needs a skill face) | **P** |
| R13 | `deprecation-and-migration` (103) | Alias window + migration path; needed for schema v1→v2 (R20) and CEF/wry swaps | **P** |
| R14 | `branch-isolation-and-closeout` (189) | Worktree isolation + branch closeout; currently ad-hoc | **P** |
| R15 | `shipping-and-launch` (138) | Release checklist; `docs/test-matrix.md` defines red-lines R1/R2/R3 but no runbook | **A** (adapt to three red-lines) |
| R16 | `lsp-code-analysis` (123) | Semantic pre-change impact analysis; rust-analyzer is already configured | **P** |
| R17 | `repo-triage` (84) | Classify an ambiguous task to layer/files. Overlaps `skill-router` ~50% | **?** (merge into skill-router vs port) |
| R18 | `observability-and-instrumentation` (106) | Logs/metrics/traces discipline; no runtime instrumentation surface yet | **D for now** (no consumer; reopen with HMI-Renderer/telemetry slice) |
| R19 | `ui-ux-review`, `ui-conformance`, `design-system`, `design-library` (64/42/72/59) | Console/dashboard track only; `console/` is at code-zero | **A** (card 5-A + fork F6-A: port dormant, status-labelled) |
| R20 | `weaknet-testing` (93), `e2e-weaknet` role | Media/bitrate/loss-specific; OmniLet has no media plane | **D** |
| R21 | `repo-audit` (414, 11 domains) | Overlaps `doc-audit` + `ecosystem-scan` (~80% per ms_rtc's own not-copy list); would add a third audit entry point | **D** (but see R30 `report_2d`) |
| R22 | Skill-internal scripts + their tests (e.g. `design-library/scripts/tests`, `design-tests` pixi task) | Precedent that a skill may ship executable assets with a test task | **A** (apply to R7/R9 if they ship scripts) |

### 2.3 Rules — 4 files + 1 structural split

| ID | Upstream artifact | Content | Verdict |
|---|---|---|---|
| R23 | `rules/common/communication.md` (17) | Conclusion-first, say-enough, only-true, be-clear, answer-what-was-asked | **P** |
| R24 | `rules/common/tool-routing.md` (44) | Tool division matrix: grep/LSP/codegraph/playwright seats + "one retrieval path per question" ban, grounded in a measured attribution round | **P** |
| R25 | `rules/common/platform.md` (40) | Platform constraints split out of `constraints.md` (MediaServo D202). OmniLet's equivalent content is OS/CEF/glibc-wall (D16) + win/mac wry | **A** (CEF/glibc/winmac content, not mediasoup) |
| R26 | `rules/common/edit-safety-cases.md` (154) | Case archive split OUT of `edit-safety.md` so the resident copy stays small; indexed on demand | **?** — directly attacks our **F13 open item** (`status.md`: always-on 12.4k tokens, `edit-safety.md` alone 93%, i.e. 6683 words) |
| R27 | `constraints.md` `<!-- BEGIN:always-on-core -->` table (5 bottom-line constraints, machine-read by `rules_lint.py`, rendered per host) | Turns "what is always-on" into a parsed table instead of prose | **?** |
| R28 | `rules/common/agents.md` **Quotas** section (hard cap on roles, parsed by `check_quotas.py`) | Keeps the roster from growing without a ruling | **A** |

### 2.4 Gates (upstream family we do not have)

| ID | Upstream gate | Enforces | OmniLet today | Verdict |
|---|---|---|---|---|
| R29 | `check_docs_links.py` (**merged into the R33 gate by Adjudication 18-B**) | Every relative link in user-facing docs resolves | none (0 dead links verified by hand once, batch 5.3) | **P** |
| R30 | `check_docs_numbers.py` + `check_numbering.py` | D/PIT number continuity inside each ledger's active range; high-water marks agree with `D<max>` claims | none — **note**: measured by the ported gate, the only real gaps are **C5-C8**; D9/D10/D12 exist as `###` sub-entries (a `^## ` census misses them) | **A** (declared-gap = C5-C8 only) |
| R31 | `check_memory_ownership.py` (194) | Active budget, child index, citations, cross-repo ownership | none — this is the missing enforcer behind F13 | **A** |
| R32 | `check_memory_index.py` | Ledger index stays navigable (one bullet per entry + pointer) | digest is generated, no gate | **P** |
| R33 | `check_promises.py` → `gate-prose.py` (merged with R29) | Cited in-repo paths exist; count claims match a fact countable without building | none (D24 card 2 downgraded CI claims by hand) | **P** |
| R34 | `check_generated_tracked.py` | Every host projection is tracked XOR ignored — the `generated` list gets a reader | key exists in `agent-targets.json`, no checker | **P** |
| R35 | `check_no_parent.py` | Forbids parent-workspace literals in a submodule's agent layer | none (PolyOrch submodule is the risk surface) | **A** |
| R36 | `check_guards.py` | One entry point running the guard family (numbering, skills, rule refs, parent literals) | `ci-all.sh` discovers tasks instead | **A** (fold into ci-all) |
| R37 | `agent_lint.py` | Role files validate against a semantic schema | blocked on R1 | **P** |
| R38 | `rules_lint.py` | Always-on annex parses; rule files consistent | blocked on R27 | **P** |
| R39 | `scripts_lint.py` | `bash -n` every `.sh` + `ast.parse` every `.py` + orphan check | none | **P** |
| R40 | `mcp_probe.py` | Drives the real launcher through JSON-RPC `initialize`→`tools/call`, asserts a real payload (not just "process starts") | `gate-mcp.py` stops at start-probe | **P** |
| R41 | `mcp_selftest.py` | Nine acceptance items incl. negative proofs, with backup/restore | none | **A** |
| R42 | `check_memory.sh <base>..HEAD` | Durable path changed ⇒ memory touched **or** explicit `- Memory: none (<reason>)` | none — C9 is honor-system | **?** |
| R43 | `tools-check.sh` | Watchdog: lint + unit tests for the agent toolchain | none | **P** |

### 2.5 Tooling quality (tests + linter)

| ID | Artifact | Verdict |
|---|---|---|
| R44 | 11 governance self-tests (`test_agent_lint`, `test_agents_render`, `test_cli_behavior`, `test_common`, `test_docs_numbers`, `test_dual_context`, `test_inherit_merge`, `test_mcp_browser`, `test_mcp_gate`, `test_quota_gate`, `test_skills_surface`) | **?** — adopting means our 27 scripts gain a test suite (and CI time); declining means the family stays unproven |
| R45 | `ruff.toml` + `ruff` in pixi (**`pyyaml` declined**: the frontmatter reader stays hand-rolled, one dependency less) | **A** |

### 2.6 Config / schema / host faces

| ID | Artifact | Verdict |
|---|---|---|
| R46 | `targets.json` **v2**: `hosts[]` with `kind`, `surfaces[]`, `agents_source/agents_target`, `mcp_launcher`, `accepts_types`, `filter_disabled`, `generated[]`, plus `hub`/`inherit` | **?** (migration touches `agents-cli.py`, `agent-links.py`, `rules-links.py`, `mcp-links.py`) |
| R47 | `codebuddy` host (`.mcp.json` + alwaysApply rules) and `claude` host surfaces | **?** (we disabled both as placeholders) |
| R48 | `serena` MCP seat (`mcp-serena` task, `serena-launch.sh`, **pypi** pin `serena-agent==2.1.0` in a separate feature env) | **?** (new dependency; LSP-backed exploration — see R24's measured rationale) |
| R49 | `local-playwright` seat + `browser-testing` skill wiring | **A** (fork F4-A: launcher fixed to the pinned path, unversioned install + `pkill -f` removed, seat **stays disabled** until the console slice) |
| R50 | `PolyOrch/.agents` inheritance (`hub: true`, `inherit: "3rdparty/.../.agents"`, `repo_artifacts: false`) per `ms_rtc` | **?** — architectural: OmniLet currently owns independent copies while the submodule carries its own layer |
| R51 | Model tiering: `.opencode/agent-model-tiers.md` **already exists here** (11 226 B, five-tier table); the real gap is a per-role `model:` field + the alias ruling (`new-api/*`) | **A** (per-role field only; do not re-port the doc) |

### 2.7 Memory layer

| ID | Artifact | Verdict |
|---|---|---|
| R52 | `*-archived.md` rotation + `child-refs.md` (ms_rtc) | **A** (fork F5-B: thresholds 60 000 / 40 000 so it fires on today's data; citation resolution extended into the archives) |
| R53 | `check_memory.sh` disposition gate (R42 duplicate reference — kept once above) | **?** |
| R54 | `check_quotas.py` (quota table parsed from `agents.md`, enforced) | **A** (pairs with R28) |

### 2.8 Commit / CI / release

| ID | Artifact | Verdict |
|---|---|---|
| R55 | `commit-lint.sh` (first-line length/format lint, `--message-file`, `--current`) + `commit-anchor` + `commit-msg` hook layering | **?** (we have no commit-msg hook; `.githooks/pre-commit` only) |
| R56 | `install-hooks.sh` using `git rev-parse --git-path hooks` (submodule-safe) instead of `core.hooksPath` | **A** (our `hooks-install` task sets `core.hooksPath` — fine standalone, but it cannot install a `commit-msg` without shadowing) |
| R57 | `gate-shell.sh` (entry-contract checks E1-E7), `nightly.sh`, `quick-check.sh` canary, `msrv-deploy-verify.sh` | **D mostly** (release-shell specific; `quick-check` idea folds into `ci-all`) |
| R58 | `gate-gen.py` (PolyOrch): gate bodies embedded verbatim from `conventions.md` C-blocks, never retyped | **?** — structural answer to the retyped-variant class (VisiaEngine PIT-19); our `rule-ref-lint.py` covers citations but not executable bodies |

### 2.9 Environment / cross-platform

| ID | Artifact | Verdict |
|---|---|---|
| R59 | `pixi.sh` / `pixi.ps1` / `pixi.bat` / `pixi-init.sh` (3-stage auditable install, gitee mirror fallback, `PIXI_REPOURL`) | **?** — `platforms = ["linux-64"]` today while the winmac-wry slice is on the roadmap |
| R60 | `.agents/shell/entry.md` (ms_rtc): translates upstream doc forms to this workspace's command forms; "two namespaces are distinct" | **A** — we have `omnilet.sh` + PolyOrch submodule commands with no translation table |
| R61 | `docs/governance/reuse-first-consumer.md`, `language-convention.md` | **A** (C4 language boundary and reuse-first charter have no doc face here) |
| R62 | `.devcontainer/`, `docker-compose.yml`, `deny.toml`, `clippy.toml`, `.cargo/` | **?** (`cargo deny`/`clippy.toml` are cheap; devcontainer is a separate env decision already registered as open) |
| R63 | `report_2d.sh` — one-click mechanical evidence for an audit's per-asset table | **A** (only if we adopt an audit surface that needs it) |

### 2.10 Negative space (do not copy — scope guard)

| Item | Reason |
|---|---|
| Qt/QML review skills, `platform.md` Qt 5.15 / rk3568 cross-compile content | No Qt face here (Rust + CEF + wry + TS) |
| `weaknet-testing`, `e2e-weaknet` role, `e2e-bitrate-probe.cjs` | No media plane |
| `repo-audit` skill (11 domains) | Third audit entry point; `doc-audit` + `ecosystem-scan` already cover it |
| ms_rtc's python-retirement gate, Change-Id/Gerrit hook half | Different repo policy (bash-only shell, Gerrit) |
| `gate-shell.sh` E1-E7 entry contract, `msrv-deploy-verify.sh` | Release-shell of a different product |
| MediaServo's `mediasoup`/`sfu` constraints, host/client/server crate triage | Different product surface |
| `openspec-*` skills, `.sisyphus/plans` layout from ms_rtc | OmniLet already has the newer five-skill set (we have more, not fewer) |

---

## 3. Conflicts and implications that need an explicit ruling

1. **Always-on budget vs "port everything".** Measured baseline: 16 instruction files = 96 912 chars ≈ 24 228 tok (edit-safety 45 835 B = 11 459 tok, 47%); the older 12.4k / 93% figure in `status.md` covers a narrower set and must not be mixed with it. Adding `communication.md`, `tool-routing.md`, `platform.md`, the always-on annex, plus 21 skills, would grow resident context. Upstream's own answer is structural: keep the resident copy tiny (`constraints.md` annex = 5 rows), push cases to on-demand files (`edit-safety-cases.md`), and enforce the budget with `check_memory_ownership.py` (R31). Our F13 measurement (12.4k tokens, 93% from one file) makes R26 the single highest-value item in this register.
2. **Schema v1→v2 (R46)** is the only item that forces a generator rewrite. It is also the prerequisite for R1/R3/R47 (agents/skills/constraints surfaces) and for `check_generated_tracked` (R34). Do it before the hosts, not after.
3. **PolyOrch inheritance (R50)** changes the ownership model: today OmniLet owns copies, and the submodule has its own divergent layer. `ms_rtc` proves the `hub/inherit` shape works with a submodule, but it also proves the cost (every agent edit becomes a submodule commit + pointer bump).
4. **Ledger numbering (R30)** cannot be a naive continuity gate: D9, D10, D12 are absent by history, and `D24` introduced the "anchors bind to ids" rule. A declared-gap allowlist is required or the gate will fail forever.
5. **Governance tests (R44)** are new CI time in a repo whose CI has never executed anywhere (D24 card 2). They are still the only thing that makes "the gate can bite" a machine claim.
6. **Reference repos are read-only** (`AGENTS.md` anti-pattern: no import/build of `.refinfo/`). Porting is copy-then-localize, with brand-needle greps and a negative proof per gate (rules #19/#23).

---

## 4. Proposed batch decomposition (for the plan doc — depends on rulings)

| Batch | Content | Exit proof |
|---|---|---|
| P0 | Schema v2 + `generated` reader; regenerate all existing faces with zero behavior change | double-sync byte-stable; `check_generated_tracked` green and red on a planted drift |
| P1 | Rules: `communication`, `tool-routing`, `platform`; always-on annex table; **edit-safety split** + memory budget gate | resident measurement before/after the instructions list against the F1-A cap (18 000 tok); annex parses |
| P2 | Memory: archive rotation + index gate + numbering gate with declared gaps + ownership budget | each gate red on a planted violation, green after |
| P3 | Gates: `gate-prose` (links + cited paths + counts), `no_parent`, `scripts_lint`, `rules_lint`; guards folded into `ci-all` | 4 planted-red proofs + `ci-all` table |
| P4 | Subagent role layer + teams + renderer (`surfaces: agents`) + `agent_lint` + quotas | roster renders into `.opencode/agents`; lint red on a bad role file |
| P5 | Skills: 17 ports (13 core + 4 dormant; superseded the earlier 18) + TRIGGERS rows + registry refresh | `gate-skills` green, self-test of one skill's executable asset |
| P6 | MCP depth: real `mcp_probe` handshake, `mcp_selftest`, serena seat decision, playwright seat | probe green on codegraph, red on a broken launcher |
| P7 | Tooling quality: `ruff` + governance unit tests + `tools-check` (no `pyyaml`) | tests green, `tools-check` red on a deliberate break |
| P8 | Commit/CI: `commit-lint` + `commit-msg` hook + memory disposition gate; entry-translation doc (R60) | negative proofs: bad first line, missing memory, `--no-verify` bypass visible |
| P9 | Cross-platform env (R59) + `gate-gen` (R58) — **only if ruled in** | `bash -n`/`pwsh -NoProfile -Command` parse checks; regenerated gate body byte-identical |

---

## 5. Adjudication card index (one at a time, per `adjudication-walkthrough`)

| Card | Question | Items |
|---|---|---|
| 1 | Subagent role layer + teams: adopt, and with which roster? | R1, R2, R37, R28, R54 |
| 2 | Schema v1→v2 + host faces (qoder agents/skills, codebuddy, claude) | R3, R46, R47, R34 |
| 3 | Rules additions + always-on annex + edit-safety split (the budget lever) | R23, R24, R25, R26, R27, R31 |
| 4 | Gate family: which of the 10 gates, how to handle our ledger gaps and the no-parent gate | R29, R30, R32, R33, R35, R36, R39, R38 |
| 5 | Skills: 17 ports, `repo-triage` merge-or-port, UI cluster now-or-defer | R4-R17, R19, R21 |
| 6 | Governance tests + ruff (new CI cost) | R44, R45, R43 |
| 7 | PolyOrch submodule governance: inherit vs independent copies | R50, R35, R60 |
| 8 | Commit-time gates: commit-lint + memory disposition + submodule-safe hooks | R42, R55, R56 |
| 9 | MCP depth: real handshake probe, serena seat, playwright seat | R40, R41, R48, R49 |
| 10 | Environment/cross-platform + gate-gen; negative-space confirmation | R58, R59, R62, §2.10 |

---

## 6. Evidence appendix (commands used)

```
find .refinfo/{MediaServo,ms_rtc,PolyOrch}/.agents -maxdepth 2
comm -23 <(ls MediaServo/.agents/skills) <(ls .agents/skills)     # 21 only-upstream, 5 only-local
comm -23 <(ls MediaServo/scripts/agents) <(ls scripts)            # 44 upstream vs 23 local
wc -w .agents/rules/common/*.md                                   # edit-safety.md = 6683 words
grep -c '^|' .agents/skills/TRIGGERS.md                           # 28 data rows local vs 26 upstream (raw | lines +2)
cat .githooks/pre-commit; grep -nE '^\[tasks|dependency' pixi.toml
python3 -c "json.load(open('.refinfo/ms_rtc/.agents/targets.json'))"  # hub/inherit/hosts[]
sed -n '/^## 5/,/^## 6/p' .refinfo/ms_rtc/docs/plans/_archive/agent-governance-borrow/PLAN.md
```
