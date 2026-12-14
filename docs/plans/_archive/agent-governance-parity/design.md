# Design: agent-governance-parity (GOV-PARITY)

> Inputs: `analysis.md`, `rulings.md` (10 cards). Every decision below traces to a card.
> Nothing here reopens a settled stack decision (D3/D5/D11/D16/D18/D23/D24).

## Architecture

Three layers, one direction of flow. Sources are the only editable copies; projections are
generated; gates read both.

```
                    EDITABLE SOURCES (only place a human/agent writes)
  .agents/rules/**/*.md      .agents/skills/*/SKILL.md     .agents/agents/*.md
  .agents/memorys/*.md       .agents/teams/*.md            .agents/mcp.json
  .agents/shell/entry.md     scripts/agent-targets.json    scripts/mcp-servers.json
                    │
                    │  scripts/agents-cli.py sync|check|status
                    │  (agent-links → rules-links / mcp-links / memory-aggregate /
                    │   skills-index / constraints-index / mcp-file-guard /
                    │   opencode-instructions / agents-links  ← NEW)
                    ▼
  PROJECTIONS (generated; never hand-edited)
  AGENTS.md (hub digest)   SKILL.md (registry)   CONSTRAINTS.md (gate list)
  .qoder/rules/<rule>/RULE.mdc                   .qoder/agents/*.md      ← NEW
  .qoder/skills/* (if host enabled)              .opencode/agents/*.md   ← NEW
  .opencode/opencode.json (mcp + agents segments)  root .mcp.json (only if an mcp-file host exists)
                    │
                    │  pixi run ci / ci-all    (+ .githooks/pre-commit + commit-msg)
                    ▼
  GATES (read sources + projections; never write) — the 17 `ci` members:
  gate-agents · gate-mcp · rule-ref · gate-skills · language-gate          (5 today)
  gate-generated · gate-rules-lint · gate-memory-budget                    (+3, P0/P1)
  gate-numbering · gate-memory-index                                       (+2, P2)
  gate-prose · gate-no-parent · gate-scripts-lint                            (+3, P3)
  gate-agent-lint (+1, P4) · gate-mcp-probe (+1, P6) · gate-agent-tests (+1, P7)
  gate-cargo-deny (+1, P9)                                                 = 17
  HOOKS (not ci members): commit-lint (message shape), memory-disposition (in commit-msg)
  Every **new** check-class task is `gate-*`; `rule-ref` and `language-gate` are grandfathered by name
  (renaming them would break every documented `pixi run rule-ref`). `scripts/ci-all.sh:19` discovers by
  that regex, so a new check task without the prefix is invisible.
```

Ownership rules (enforced in prose + gates):

| Rule | Owner | Gate |
|---|---|---|
| Role files, team intents, rules, skills, memorys | human + `docs-governance` role only | `agent-lint`, `rules-lint`, `gate-skills` |
| `scripts/` | `docs-governance` role only | `code-review` (prose) + `agent-tests` |
| Generated projections | **nobody** (generator only) | `gate-agents` check + `check_generated_tracked` |
| `PolyOrch/.agents` | the submodule's own repo | drift report (informational only, card 7) |

## Files to Touch

### Create — sources

| Path | Purpose | Card |
|---|---|---|
| `.agents/agents/{docs-governance,rust-engine,cef-container,compiler-ts,console-ts,build-ci,code-reviewer,evidence-critic,release-captain}.md` | 9 role files, frontmatter `name/description/mode/read_only/tools/skills/model` | 1 |
| `.agents/agents/README.md` | role schema + hard cap (9 roles; parent-shell role included) | 1 |
| `.agents/teams/{routing,delivery-review,interface,design-system,agent-infrastructure}.md` | host-neutral orchestration intents (not a file format) | 1 |
| `.agents/rules/common/{communication,tool-routing,platform,edit-safety-cases}.md` | three new rules + the on-demand case archive | 3 |
| `.agents/skills/<17 dirs>/SKILL.md` | 13 core + 4 console-track ports (see `tasks.md` P5 list) | 5 |
| `.agents/shell/entry.md` | namespace translation table | 7 |
| `docs/agents/governance-surfaces.md` | one-page surface/generator/gate map | proposal |

### Create — tooling

| Path | Purpose | Card |
|---|---|---|
| `scripts/agents-links.py` | role-file projection + lint driver (sibling of `rules-links.py`) | 1 |
| `scripts/agent-lint.py` | role/team schema gate (frontmatter keys, allowed tools, read-only ⇒ no write tools, model alias present) | 1 |
| `scripts/check-generated-tracked.py` | tracked XOR ignored, paths derived from `hosts[]` (upstream mechanism) | 2 |
| `scripts/gate-prose.py` | one corpus (reused from `language-gate.py`) + three predicates: link resolution, cited-path existence (both syntaxes), count claims — labelled `[link]`/`[path]`/`[count]` (Adjudication 18-B merge) | 4 |
| `scripts/check-numbering.py` | ledger continuity + registered-void placeholders (`VOID_C={5,6,7,8}` only — D9/D10/D12 exist as `###` entries) + high-water-mark agreement | 4 |
| — (merged into `gate-prose.py`) | the promise predicates are predicates 2 and 3 of `gate-prose.py`; no separate script | 4 |
| `scripts/check-memory-index.py` | one bullet per ledger entry + pointer to the source file | 4 |
| `scripts/check-memory-budget.py` | resident `instructions` estimate ≤ hard cap; per-file contribution table (F13 enforcer) | 3 |
| `scripts/check-no-parent.py` | parent-workspace literals forbidden in the submodule layer (report-only for `PolyOrch/`, gate for ours) | 4/7 |
| `scripts/scripts-lint.py` | `bash -n` every `.sh`, `ast.parse` every `.py`, orphan check (every script referenced by a task/gate/hook) | 4 |
| `scripts/rules-lint.py` | always-on annex parses (5 rows, sequential), gate-site count, layer-2 folder check | 3 |
| `scripts/commit-lint.py` | message shape: `type(scope): summary`, blank line, list body, no trailing period, trailers exempt; hard 120 / soft 100 | 8 |
| `scripts/gate-gen.py` | regenerates the executable C-check **block inside `gate-rules-lint`** from `conventions.md` (no separate script, no extra ci member) | 10 |
| `scripts/tools-check.sh` | toolchain watchdog: `ruff` + `unittest` | 6 |
| `scripts/drift-report.py` | shared-basename drift between `.agents/` and `PolyOrch/.agents/` (informational) | 7 |
| `scripts/pixi-init.sh`, `pixi.bat`, `pixi.ps1`, `omnilet.bat` | three-stage auditable installer + Windows front door | 10 |
| `scripts/ruff.toml` | `select = ["E4","E7","E9","F"]` — defects, not style | 6 |
| `scripts/test_*.py` (10) | governance unit tests (`test_common`, `test_cli_behavior`, `test_agents_render`, `test_agent_lint`, `test_skills_surface`, `test_mcp_gate`, `test_docs_numbers`, `test_quota_gate`, `test_dual_context`, `test_mcp_browser`) | 6 |
| `.githooks/commit-msg` | commits the message into `commit-lint.py --message-file --current` | 8 |
| `deny.toml`, `clippy.toml` | supply chain (licenses/bans/dupes) + lint thresholds | 10 |
| `THIRD-PARTY-NOTICES.md` | ported skills' `license:` / `source:` / `donor:` attribution (review H7) | 5 |

### Modify

| Path | Change | Card |
|---|---|---|
| `scripts/agent-targets.json` | v1 → v2 `hosts[]`; `generated_tracked` deleted; add `agents` surface; qoder faces = `agents|skills|constraints` with the constraints target in its **own** `.qoder/constraints/` dir (a file inside `.qoder/rules/` would be backed up and deleted by `rules-links` — review M15); `expected_hosts` | 2 |
| `scripts/agent_common.py` | host resolution from `hosts[]`; `RESIDENT_HARD/WARN` constants; shared `readme`/frontmatter helpers | 2/3 |
| `scripts/agent-links.py` | **`cfg["targets"]` → host lookup (dies on rename otherwise)**; add `agents_links` to `LAYERS`; drift report in `status` | 2/7 |
| `scripts/mcp-file-guard.py`, `scripts/gate-mcp.py`, `scripts/opencode-instructions.py` | drop the independent `json.load(...).get("targets", [])` re-reads (they go vacuously green on a rename) and **guard** on zero matches | 2 |
| `.github/workflows/ci.yml` | replace the hand-listed governance steps with one `pixi run ci` (review M22) | 9 |
| `scripts/rules-links.py` | host lookup via `hosts[]`; emit `always_on` from the annex table instead of a hardcoded list | 2/3 |
| `scripts/mcp-links.py`, `scripts/mcp-file-guard.py` | `accepts_types` / `filter_disabled` per host; launcher path from host config | 2/9 |
| `scripts/skills-links.py`, `scripts/skills-index.py` | qoder skills face + registry Status column for dormant skills | 2/5 |
| `scripts/gate-mcp.py` | start-probe → real JSON-RPC handshake + one `tools/call` with non-empty payload assertion; `environment-blocked` outcome distinct from pass/fail | 9 |
| `scripts/mcp-cli.py` | `probe` subcommand; serena env launch; pin registry gains serena | 9 |
| `.agents/mcp.json` | add `local-serena`; **playwright stays absent** (F4-A) — its launcher is fixed and pinned, the seat is off | 9 |
| `scripts/mcp-servers.json` | serena pin (`pypi`, `2.1.0`), playwright pin kept | 9 |
| `.githooks/pre-commit` | generated-surface check + rule-ref only; the **memory-disposition leg lives in `.githooks/commit-msg`** (it needs the message file) | 8 |
| `pixi.toml` | `ci` grows to 17 members, all named `gate-*`: `gate-generated`, `gate-rules-lint`, `gate-memory-budget`, `gate-numbering`, `gate-memory-index`, `gate-prose`, `gate-no-parent`, `gate-scripts-lint`, `gate-agent-lint`, `gate-mcp-probe`, `gate-agent-tests`, `gate-cargo-deny` (+ the 5 existing). Plus `ruff`, `cargo-deny`, the `serena` env (`no-default-feature`), and non-member tasks: `drift-report`, `mcp-selftest`, `commit-lint` (hook), `agent-tests` (alias) | 1-10 |
| `.agents/rules/common/{agents,constraints,development-workflow,testing}.md` | roster in-repo + quotas; annex table; `- Memory:` trailer + hook-shadow note; gate-can-bite clause | 1/3/8 |
| `.agents/rules/common/edit-safety.md` | **shrunk** to resident discipline (≈10 000 chars / ≈2 500 tok, F3-A) with an index into `edit-safety-cases.md` | 3 |
| `.agents/memorys/{decisions,conventions,pitfalls}.md` | append void placeholder lines (C5-C8 only; D9/D10/D12 exist as `###` entries); rotation ships with **firing** thresholds (F5-B: decisions 60 000, pitfalls 40 000) + archive files + citation resolution extended | 4 |
| `.agents/memorys/status.md` | per-batch state + measured budget | all |
| `.agents/skills/TRIGGERS.md` | ~17 new routing rows (bidirectional coverage) | 5 |
| `.agents/skills/context-engineering/SKILL.md` | absorb `repo-triage` (task→layer→files) | 5 |
| `AGENTS.md` | regenerate hub regions; add ownership/boundary paragraph; COMMANDS gains Windows forms | 7/10 |
| `SKILL.md`, `CONSTRAINTS.md` | regenerated (registry 40 skills; gate list 18) | 5/1-10 |
| `.opencode/opencode.json` | mcp segment regenerated; **instructions list re-cut** after the `edit-safety` split (hand-written list stays hand-written, existence-checked) | 2/3 |
| `.gitignore` | generated-path parity after v2 derivation | 2 |

### Delete

| Path | Reason |
|---|---|
| `scripts/skills-targets.json` | folded into `agent-targets.json` v2 `hosts[]` (one config file, one truth) |
| `scripts/agent-targets.json` `generated_tracked` key | readerless list; derivation replaces it (card 2) |

## Data Flow

`sync` (write path):

1. `agents-cli.py sync` loads `agent-targets.json` v2 → per-host `surfaces` + extension fields.
2. Each layer module reads only its source (`rules/`, `skills/`, `agents/`, `memorys/`, `mcp.json`).
3. Projection writers are idempotent: second run must be byte-identical (the acceptance proof).
4. `check_generated_tracked` then verifies each derived path is tracked XOR ignored.

`check` (read path, what CI runs): same modules, compare instead of write; exit = max severity
(0 clean / 1 findings / 2 guard), unchanged contract.

Resident-context path (the budget lever, card 3):

```
.opencode/opencode.json instructions[]            ← hand-written, existence-checked
  ├─ .agents/memorys/{status,conventions}.md        (phase anchor; status is capped by rotation)
  ├─ .agents/rules/common/*.md                      (12 files, of which constraints carries the annex)
  └─ .agents/rules/rust/*.md
check-memory-budget.py  →  chars/4 estimate per file + total over the COUNTED SET
                            (instructions list + root AGENTS.md + .agents/AGENTS.md);
                            hard cap 18 000 / warn 17 000 over the **instructions list** (F1-A;
                            baseline 24 228 tok); root AGENTS.md is printed as info and has its own
                            HUB_LIMIT gate; .agents/AGENTS.md is not injected and not counted
edit-safety.md  ──index──▶  edit-safety-cases.md    (on demand: read the section you need)
```

Commit path (card 8, corrected by review B4): `git commit` → `pre-commit` (generated-surface check +
rule-ref) → `commit-msg` (message shape **and** memory disposition — it receives the message file;
reading `.git/COMMIT_EDITMSG` from `pre-commit` would judge the *previous* message) → commit; `ci` re-runs everything including the legs deliberately
left out of the hook (`gate-mcp`, `agent-tests`, `cargo-deny`).

## Integration Points

| Boundary | Contract | Failure mode to guard |
|---|---|---|
| Sources → generators | `agent-targets.json` v2 shape; unknown keys are host-level extensions, never silently dropped | a renamed key turning a whole surface into a no-op (the `mcp-file-guard` DEAD SURFACE lesson) |
| Generators → hosts | idempotent, segment-merge for `opencode.json` (never whole-file rewrite) | clobbering the hand-written `model`/`plugin`/`lsp` segments |
| Memory ledger → gates | `## D<n>:` / `## C<n>:` / `## PIT-<n>:` headings + registered void placeholder lines | renaming headings silently disables numbering/rule-ref/aggregation |
| Roles → host agents face | frontmatter schema; `read_only: true` ⇒ tools list cannot contain write tools | a read-only reviewer quietly gaining write access |
| MCP launcher → probe | JSON-RPC `initialize` → `tools/call` → assert payload | "process started" counted as healthy (today's gap) |
| Hook → CI | hook runs a subset; CI runs the full family | hook/CI divergence being invisible (D24 card 2 disease) |

## Stack Specifics

- **Python 3.10+** for every generator/gate (D23 13-A: locked env, never runner interpreters).
  Style: stdlib only (no new third-party deps except `ruff` for linting); follow existing
  `agent_common.py` helpers rather than re-implementing path/JSON handling.
- **Exit-code contract** is `0` clean / `1` findings / `2` guard, with `3` meaning *internal error*
  (already used by `rule-ref-lint.py` and `skill-lint.py`); CI reads max, so a 3 can never look green.
- **YAML frontmatter** for role files and skills: parse with the minimal hand-rolled reader already
  used by `skill-lint.py`/`skills-index.py` (do not add PyYAML just for this).
- **Naming**: hyphenated script names match the existing `*-lint.py` family (`skill-lint.py`,
  `rule-ref-lint.py`); upstream's underscore names are **not** copied.
- **Windows**: `omnilet.bat` / `pixi.ps1` mirror `omnilet.sh` semantics (PATH fallback, then
  pass-through); no PowerShell logic beyond that. Labelled syntax-verified only (card 10).
- **serena seat**: separate pixi feature environment, which requires an explicit `[environments]`
  table (`default = {features = [...]}`, `serena = {features = ["serena"]}`) — a bare
  `[feature.serena]` either errors `environment 'serena' not found` or folds into the default solve.
  Its own Python + `serena-agent == 2.1.0` (pypi); the `pixi.lock` re-solve is stated in the batch commit.

## Error Handling

- Gates exit `2` on guard failure (missing source file, unparsable config) so a broken gate is
  distinguishable from a real finding (`1`) — the existing convention, kept.
- The MCP probe has three outcomes: `pass`, `fail`, `environment-blocked` (missing browser/node
  prerequisites). Only `pass` may be cited as evidence; `environment-blocked` is printed in the
  `ci-all` table and never masked with `|| true` (rules #19: no pipe-eaten exit codes).
- Generator errors abort before writing (assert-then-write), so a failed `sync` cannot leave a
  half-written host file (PIT-6 family).
- Every gate's remedy line names the command that fixes it (existing pre-commit pattern).

## Testing Strategy

- [x] **Unit**: 10 files under `scripts/test_*.py` (unittest, stdlib) covering schema resolution,
      render idempotence, role lint, skills surface, MCP gate classification, docs-numbers voids,
      quota gate, dual context (submodule vs parent), common helpers.
- [x] **Gate negative proofs** (planted red, one per new gate, recorded in the commit message):
      delete a rule file → `gate-agents` red; unstage memory after touching a durable path →
      pre-commit red; 130-char subject → `commit-lint` red; break a link → `gate-prose` `[link]` red;
      renumber D11 → `numbering` red; cite `crates/nope/src` → `gate-prose` `[path]` red; add an untracked
      projection → `check-generated` red; `dash -n` failure → `scripts-lint` red.
- [x] **Integration**: `pixi run ci-all` one table, 17 members, no early exit.
- [x] **End-to-end (human-facing)**: fresh-clone simulation (`git clean -xdf` in a temp worktree,
      `pixi run agent-sync`, `ci`) — proves a new machine reaches green without local state.
- [ ] **Not covered** (declared, per D24 card 5 discipline): Windows front door end-to-end;
      playwright browser leg until a healthy environment runs it.

## Execution model

- Batches run in the dependency order drawn in `tasks.md`; each batch is one commit whose message
  carries its planted-red proofs.
- Rollback = `git revert <sha>` + `pixi run agent-sync`: projections are regenerated, so a revert
  cannot leave a hand-edited host file behind (the reason nothing generated is ever hand-edited).
- Three measurement points are mandatory because they can invalidate the design:
  1. after P1 — instructions-list estimate ≤ 18 000 tok (F1-A; if the split lands above it, the answer
     is another measured cut, not a raised cap);
  2. after P5 — `AGENTS.md` must stay ≤ 24 000 chars with the 40-row registry (`HUB_LIMIT` = 30 000 is
     the hard stop, not the target);
  3. after P9 — `ci` = 17 members and `ci-all` still completes in one table with no early exit.
- `.github/workflows/ci.yml` is **documentation parity only**: it has never executed on any runner
  (D24 card 2), so its step list is kept in sync with `pixi.toml` but is never cited as enforcement.
  The enforcement face is `.githooks/*` plus `pixi run ci-all`.

## Dependencies

| Dependency | Why | Risk control |
|---|---|---|
| `ruff` (pixi) | lint the toolchain | correctness-only rule set; pinned in `pixi.lock` |
| `cargo-deny` (pixi) | license/vuln/dupe audit | `deny.toml` starts permissive; tightening is a later ruling |
| `serena-agent == 2.1.0` (pixi feature env) | LSP-backed exploration seat | isolated env, own Python; not in the main env |
| `@playwright/mcp 0.0.82` | already pinned in `scripts/mcp-servers.json` | seat **stays disabled** (F4-A); launcher fixed to the pinned path, unversioned install + `pkill -f` removed |
| No new Python packages | keep stdlib-only generators | PyYAML **not** added; frontmatter reader stays hand-rolled |
