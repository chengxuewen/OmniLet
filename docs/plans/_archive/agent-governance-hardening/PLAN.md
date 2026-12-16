# Agent Governance Hardening Implementation Plan

> Status: ✅ delivered 2026-12-16 | opened 2026-12-16
> Goal: bring OmniLet's agent-governance layer to verified parity with the four reference
> repositories across host configuration, models, MCP, repo-audit, truth gates, memory hygiene,
> language/gate self-testing, rules/roles/quotas, skills, and audit cleanup.
> Outcome: Tasks 1-16 landed; `pixi run ci-all` 0 red / 22 check tasks; `pixi run test` green
> (cargo + pnpm, compiler 235/235); resident budget 17,986 / 18,000; rotation moved D6-D16
> (decisions active 57,761 chars <= 60,000); skills 44, roles 9, team cap 4; `gate-cargo-deny`
> rc=0 (one pre-existing yanked warning remains on owned_ttf_parser 0.25.1 because 0.25.3
> breaks ab_glyph 0.2.32).
> Attachments: [design.md](design.md) (reference inventory, gap analysis, adjudication ledger)
> Rulings: 2026-12-16 adjudication ledger — 10 cards, all user-adjudicated A (design.md §4);
> re-review corrections 2026-12-16 — 8 cards, all A (design.md §6); D34 is minted in Task 1 and
> records the same ruling set.
> Baseline: HEAD `513680a`; `pixi run ci-all` 15/16 green (`gate-cargo-deny` red from yanked
> `serde_derive 1.0.229`); resident memory 17,735 at analysis / 17,818 after this plan's status
> entry (hard cap 18,000); skills 44; roles 9.
> Execution gate: **OPENED 2026-12-16** — user said go; all 16 tasks executed and verified.

## Global Constraints

- **Docs are English-only** (D33 / C4 / D27). Write every tracked byte of this plan's changes in
  English; Chinese trigger phrases exist only in skill files and must carry the line marker from
  Task 9 after that task lands. C2: no circled-number glyphs.
- **Resident memory cap**: 18,000 tokens hard, 17,000 warn (`scripts/check-memory-budget.py`).
  Run `pixi run gate-memory-budget` after every edit to `.opencode/opencode.json` instructions or
  any mounted rule/memory file; keep total <= 18,000. Prefer short resident rules plus on-demand
  skill text.
- **Never weaken, skip, or bypass a gate.** Every new gate must prove it can bite with a
  planted-red negative test or `--self-test`. New check tasks must be named `gate-*` and listed in
  `pixi.toml`'s `ci` `depends-on`; `pixi run ci-all` asserts the discovered set equals it.
- **Generated layers are never hand-edited.** Edit `.agents/` or `scripts/` sources, then run
  `pixi run agent-sync`; `CONSTRAINTS.md`, `SKILL.md`, `AGENTS.md` digest regions, `.qoder/rules`,
  and `.opencode/agents` are projections.
- **Memory discipline**: ledgers are append-only; ids never renumbered; archived ids remain part
  of the id space; a durable path change carries a `- Memory:` trailer or a staged ledger edit.
- **Git discipline**: re-read shared files immediately before editing; stage explicit paths only;
  never stage or revert another session's changes; `PolyOrch/` is untouched (card 7-A).
- **Verification honesty**: every completion claim names the command actually run and its result;
  do not report all-green while a known red gate remains. Named check tasks must exist in
  `pixi.toml`; `pixi run <binary> ...` passthrough commands (for example `pixi run python3`,
  `pixi run pnpm`, `pixi run cargo`) follow the repo's existing usage and must resolve as written.
- **Gate surface sync (re-review 1)**: every task that adds a `gate-*` task to `pixi.toml` updates
  `docs/governance/governance-surfaces.md` (member count and gate list), runs `pixi run agent-sync`
  to regenerate `CONSTRAINTS.md`, and runs `pixi run gate-prose` + `pixi run gate-agents` in the
  same commit. Final `ci` count after Tasks 6, 7, 8, 11 is 22 members.
- **Commit shape**: `type(scope): summary` (<=120 chars), bullet body (<=120 chars per line), and
  a memory disposition line (`- Memory: D34 ...` or staged ledger).
- **Scope boundary**: no product-code changes (except the lockfile resolution in Task 16); no
  CEF/compiler behavior changes; `.refinfo/**` is read-only reference material.

## Review Focus

1. **Host policy locks out a working provider/plugin or disables a usable command** — after Task 2
   verify `opencode debug config` and `opencode debug agents` exit 0, `new-api` is allowed, all 9
   role agents load, and the five commands point at existing role ids. Pinned by
   `scripts/test_opencode_config.py`.
2. **MCP host path and probe path still diverge** — after Task 4 every npm MCP entry in
   `.agents/mcp.json` must route through `scripts/mcp-serve.mjs --from scripts/mcp-servers.json
   --name <name>`, the same command `scripts/mcp-probe.py` builds; missing binary must fail closed
   with a setup hint, never an unpinned install. Pinned by `scripts/test_mcp_gate.py`.
3. **New truth gates false-positive on historical records or silently fail to catch planted
   violations** — Task 6/7 run a baseline scan, use explicit archive/allowlist exemptions, and
   plant both a red and a green sample before wiring into `ci`. Pinned by
   `test_gate_citations.py`, `test_gate_ruling_evidence.py`, `test_gate_promises.py`.
4. **Rotation loses an entry or leaves the active ledger over its limit** — Task 8 fixes the
   pointer-boundary arithmetic, proves active chars <= 60,000 after `--apply`, and checks union
   numbering / citation resolution / digests. Pinned by `test_memory_rotate.py` and
   `test_memory_gates.py`.
5. **Language marker migration breaks trigger routing or leaves unmarked CJK** — Task 9 keeps
   `.agents/memorys/**` and the two AGENTS hubs exempt for verbatim quotes, recomputes the CJK hit
   baseline at execution (including `.agents/` code comments and the Task 14 skill), applies markers
   to every hit, and proves red-without / green-with via `--self-test`. Pinned by
   `test_language_gate.py`.
6. **Rules/quota refresh exceeds the resident budget or duplicates existing skill text** — Task
   11/12 keeps the quota table in `.agents/agents/README.md` (not mounted instructions), caps
   Task 12 resident additions to the measured headroom (about 180 tokens at drafting), moves long
   procedures to on-demand skills, and verifies `gate-memory-budget <= 18,000` after every edit.
   Pinned by quota tests and the memory budget gate.
7. **Cleanup changes break the build** — Task 16 resolves yanked `serde_derive` in the lockfile
   only, then runs `gate-cargo-deny` and `pixi run test`; if the registry cannot resolve a
   non-yanked version, record the blocker and do not claim all-green. Pinned by Task 16 commands.

---

## Adjudication ledger

Recorded in full in [design.md §4](design.md#4-adjudication-ledger-2026-12-16-user-adjudicated-one-by-one-10-cards-no-skips).
Summary: Card 1 A -> Task 2; Card 2 A -> Task 3; Card 3 A -> Task 4; Card 4 A -> Tasks 5 and 13;
Card 5 A -> Tasks 6 and 7; Card 6 A -> Task 8; Card 7 A -> Tasks 9 and 10; Card 8 A -> Tasks 11
and 12; Card 9 A -> Task 14; Card 10 A -> Tasks 15 and 16.

## Re-review adjudication ledger (2026-12-16; 8 cards, all user-adjudicated A)

Recorded in full in [design.md §6](design.md#6-re-review-adjudication-ledger-2026-12-16-8-cards-all-user-adjudicated-a).
Summary: Card 1 -> per-gate surface/count sync in Tasks 6/7/8/11; Card 2 -> execution-time dry-run
range in Task 8; Card 3 -> citation gate excludes `docs/plans/<slug>/**` in Task 6; Card 4 ->
baseline 17,818 and budget-bounded Task 12; Card 5 -> shared MCP installer and resolved-arg parity
test in Task 4; Card 6 -> HOME/PATH isolation in Task 10 entry test; Card 7 -> dynamic CJK baseline
and Task 14 markers in Tasks 9/14; Card 8 -> accurate CLI/passthrough wording in Tasks 15 and self-review.

---

### Task 1: Mint D34 and enter the plan state

**Files:**
- Modify: `.agents/memorys/decisions.md` (append `## D34` after D33)
- Modify: `.agents/memorys/status.md` (add item 14 recording this plan and the 10 rulings)
- Modify: `docs/plans/README.md` (row for this plan is already present from drafting; set state `▶ active`
  only when execution starts; leave as `⏳ planned` until then)
- Generated: `AGENTS.md` via `pixi run agent-sync`

**Interfaces:**
- Consumes: `docs/plans/agent-governance-hardening/design.md` §4 (the 10 user-adjudicated A cards).
- Produces: local decision id `D34`; ledger floor for the future ruling-evidence gate (Task 7).

- [ ] **Step 1: Append D34**
  Content: context (four reference repos analyzed read-only; 11 findings; 10-card adjudication
  all A on 2026-12-16, plus 8 re-review corrections all A in design.md §6); decision (the 10
  headings and their landing tasks, pointing to this plan); consequences (new gates will enter
  `ci`, model aliases fixed to `new-api/max`/`new-api/flash`, MCP moved to isolated pinned
  launcher, repo-audit rebuilt and ecosystem-scan retired, memory ledger rotated, cleanup tracked);
  evidence (include exact command names in backticks whenever a coverage/test claim is made so
  Task 7's ruling-evidence gate passes on D34).
- [ ] **Step 2: Update status.md**
  Update the existing item 14 line under Next steps to record execution start (plan path,
  execution gate state, attachment design.md, 10 rulings A). Do not paste plan body.
- [ ] **Step 3: Regenerate and verify**
  Run: `pixi run agent-sync` (expect rc=0; AGENTS.md digest gains D34).
  Run: `pixi run gate-numbering && pixi run rule-ref && pixi run gate-memory-budget` (expect rc=0;
  budget <=18,000).
- [ ] **Step 4: Commit**
  `git add .agents/memorys/decisions.md .agents/memorys/status.md AGENTS.md && git commit -m
  "docs: record D34 and open agent-governance-hardening plan" -m "- 10 adjudications A ..."`
  (bullet body and `- Memory: D34` trailer).

---

### Task 2: Host configuration upgrade and permission hardening

**Files:**
- Modify: `.opencode/opencode.json`
- Create: `scripts/test_opencode_config.py`
- Modify: `docs/governance/governance-surfaces.md` (host-config row reference; may overlap Task 15)

**Interfaces:**
- Consumes: Task 1 D34; schema at `https://opencode.ai/config.json` (verified 2026-12-16).
- Produces: current OpenCode v2 host config with `policies`, `permissions`, `compaction.keep`,
  `watcher`, `references`, `skills`, `default_agent`, and five commands.

- [ ] **Step 1: Write the failing test**
  `scripts/test_opencode_config.py` loads the JSON and asserts: top-level keys include `policies`,
  `permissions`, `compaction`, `plugins`, `watcher`, `references`, `skills`, `default_agent`,
  `commands`, `instructions`, `mcp`, `lsp`; top-level `plugin` and `enabled_providers` are absent;
  `compaction` has `auto: true`, `keep.tokens == 15000`, `buffer == "15%"`, and no `tail_turns`;
  `policies` contains `{"action":"provider.use","resource":"*","effect":"deny"}` and
  `{"action":"provider.use","resource":"new-api","effect":"allow"}` plus allow entries for
  `skill.use`, `mcp.use`, `plugin.use`; `permissions` contains `external_directory -> ask` and
  `subagent -> allow`; `watcher.ignore` includes `**/__pycache__/**`, `**/node_modules/**`,
  `**/target/**`, `**/.pixi/**`, `**/.git/**`; `references` has `memorys` and `rules` entries;
  `skills` contains `.agents/skills`; `default_agent == "build"`; commands keys are
  `audit`, `docs`, `review`, `secure`, `lesson`, each with `subagent: true` and an `agent` that
  exists in `.agents/agents/<name>.md`.
  Run: `cd scripts && pixi run python3 -m unittest test_opencode_config -v` (expect FAIL).
- [ ] **Step 2: Update `.opencode/opencode.json`**
  Replace `plugin` with `plugins` (same two current entries), delete `enabled_providers` (replaced
  by policies), replace `compaction` with `{"auto": true, "keep": {"tokens": 15000}, "buffer":
  "15%"}`. Add policies in order: deny `provider.use` `*`; allow `provider.use` `new-api`; allow
  `skill.use` `*`; allow `mcp.use` `*`; allow `plugin.use` `*`. Add permissions:
  `[{"action":"subagent","resource":"*","effect":"allow"},{"action":"external_directory",
  "resource":"*","effect":"ask"}]`. Add watcher ignores (reference list plus `**/.refinfo/**`,
  `**/build/**`). Add references:
  `{"memorys":{"path":"../.agents/memorys","description":"Project memory (status/conventions/decisions/pitfalls) — read on demand"},
  "rules":{"path":"../.agents/rules","description":"Product rules; includes the on-demand edit-safety cases archive"}}`.
  Add `skills: [".agents/skills"]`, `default_agent: "build"`, and commands:
  `audit` -> agent `docs-governance`; `docs` -> `docs-governance`; `review` -> `code-reviewer`;
  `secure` -> `code-reviewer`; `lesson` -> `docs-governance`; all `subagent: true`, templates
  referencing `/repo-audit`, `/doc-audit`, `/code-review-and-quality`, `/security-hardening`,
  `/lesson-review` respectively. Leave `model` for Task 3.
- [ ] **Step 3: Verify**
  Run: `cd scripts && pixi run python3 -m unittest test_opencode_config -v` (expect PASS).
  Run: `pixi run gate-agent-tests`, `python3 -m json.tool .opencode/opencode.json >/dev/null`,
  `opencode debug config >/dev/null`, `opencode debug agents`.
  Expected: all rc=0; nine subagent roles plus `build` appear; no schema/JSON error.
- [ ] **Step 4: Commit**
  `git add .opencode/opencode.json scripts/test_opencode_config.py && git commit ...` with
  bullet body and `- Memory: D34 (host config task)`.

---

### Task 3: Model aliases and per-role model assignment

**Files:**
- Modify: `.opencode/opencode.json` (line 3 only: `"model": "new-api/max"`)
- Modify: `.agents/agents/*.md` (all 9 role files add `model:` frontmatter)
- Modify: `.agents/agents/README.md` (model schema row; remove T4.1-open wording)
- Delete: `.opencode/agent-model-tiers.md` (after grep confirms no remaining references)
- Test: `scripts/test_agent_lint.py` (add model assertions)

**Interfaces:**
- Consumes: Task 2 config; `opencode models` available aliases `new-api/max`, `new-api/flash`.
- Produces: role model map: `new-api/max` for `docs-governance`, `rust-engine`, `cef-container`,
  `compiler-ts`, `console-ts`; `new-api/flash` for `build-ci`, `code-reviewer`,
  `evidence-critic`, `release-captain`; default session model `new-api/max`.

- [ ] **Step 1: Write the failing test**
  In `scripts/test_agent_lint.py` add a test asserting every role file carries a `model:` field
  whose value is in `{"new-api/max", "new-api/flash"}`, and asserting the five/sets mapping above.
  Run the test and expect FAIL (missing model keys).
- [ ] **Step 2: Apply edits**
  Set `.opencode/opencode.json` model to `new-api/max`. Add the exact `model:` line to each role's
  frontmatter. Update `.agents/agents/README.md` schema row to say accepted values
  `new-api/max | new-api/flash`, and replace the T4.1-open paragraph note with a one-line
  statement that per-role models are now declared and the five-tier document is retired.
  Run `grep -rn 'agent-model-tiers' --exclude-dir=.refinfo --exclude-dir=target --exclude-dir=node_modules .`
  and delete `.opencode/agent-model-tiers.md` with `git rm` only if no live references remain
  (update any live pointer).
- [ ] **Step 3: Regenerate and verify**
  Run: `pixi run agent-sync`; `pixi run gate-agent-lint`; `pixi run gate-agents`;
  `pixi run gate-agent-tests`; `opencode models` (lists `new-api/flash`, `new-api/max`);
  `opencode debug agents` (no model errors; role system frontmatter carries model lines in
  `.opencode/agents/*.md`).
- [ ] **Step 4: Commit**
  Explicit paths, bullet body, `- Memory: D34 (model assignment task)`.

---

### Task 4: Unify MCP launcher with pinned isolated cache

**Files:**
- Create: `scripts/mcp-install.mjs` (shared isolated-prefix installer/verifier)
- Modify: `scripts/mcp-serve.mjs` (imports the shared installer), `scripts/mcp-probe.py` (only if
  launch_command needs parity), `scripts/mcp-cli.py` (setup invokes shared installer; status reads
  isolated prefix)
- Modify: `.agents/mcp.json`, `scripts/mcp-servers.json`
- Modify: `package.json`, `pnpm-lock.yaml`
- Delete: `.opencode/init-mcp-codegraph.mjs`, `.opencode/init-mcp-playwright.mjs`
- Test: `scripts/test_mcp_gate.py` (extend with launcher-parity and isolated-prefix tests)
- Generated: `.opencode/opencode.json` mcp segment via `pixi run agent-sync`

**Interfaces:**
- Consumes: `scripts/mcp-servers.json` pin records; `.opencode/with-node.sh` node resolver.
- Produces: one npm MCP launch path: `bash .opencode/with-node.sh node scripts/mcp-serve.mjs
  --from scripts/mcp-servers.json --name <name>`; one shared installer module
  `scripts/mcp-install.mjs`; isolated cache root `.cache/mcp/<name>`; registry args for playwright
  become `["--isolated"]`.

- [ ] **Step 1: Write failing tests**
  Extend `scripts/test_mcp_gate.py`: parse the node arguments from each npm host entry in
  `.agents/mcp.json` and from `scripts/mcp-probe.py`'s `launch_command`; assert both resolve to
  `scripts/mcp-serve.mjs` with `--from scripts/mcp-servers.json --name <server>` (ignore outer
  wrapper differences such as `.opencode/with-node.sh`); assert no entry names
  `init-mcp-codegraph.mjs` or `init-mcp-playwright.mjs`; assert playwright registry args equal
  `["--isolated"]`; assert root `package.json` has no `@colbymchenry/codegraph` entry (or, if
  retained, an exact version equal to the registry pin — prefer removal); assert `mcp-cli.py`
  setup uses the shared installer/prefix and does not run root `npm install -D`. Run test and
  expect FAIL where current state disagrees.
- [ ] **Step 2: Implement shared isolated installer and wire both callers**
  Create `scripts/mcp-install.mjs` (importable Node module plus small CLI
  `--from scripts/mcp-servers.json --name <server>`): resolve cache prefix `.cache/mcp/<name>`
  under repo root; read installed version from `<prefix>/node_modules/<pkg>/package.json`; if
  version is present but not equal to pin, print pin-drift error and exit 1; if missing, run
  `npm install --prefix <prefix> --no-package-lock --save-exact <pkg>@<version>` (stdout to stderr
  so JSON-RPC channel stays clean). `scripts/mcp-serve.mjs` imports/uses it and spawns
  `<prefix>/node_modules/.bin/<bin>` with registry args. `scripts/mcp-cli.py` setup invokes
  `node scripts/mcp-install.mjs --from scripts/mcp-servers.json --name <server>` (or equivalent
  shared invocation) and status reads the same prefix; keep status read-only and never run root
  `npm install -D`.
- [ ] **Step 3: Rewire host config and remove legacy wrappers**
  Update `.agents/mcp.json` codegraph/playwright entries to the unified command; keep serena on
  `scripts/serena-launch.sh`. Add `"args": ["--isolated"]` to local-playwright in
  `scripts/mcp-servers.json`. Delete the two `.opencode/init-mcp-*.mjs` files. Remove
  `@colbymchenry/codegraph` from `package.json` devDependencies and regenerate the lockfile with
  `pixi run pnpm install --lockfile-only`; verify `git diff -- pnpm-lock.yaml` only drops that
  dependency graph. Run `pixi run agent-sync`.
- [ ] **Step 4: Verify**
  Run: `cd scripts && pixi run python3 -m unittest test_mcp_gate -v` (PASS);
  `pixi run gate-mcp`; `pixi run gate-mcp-probe`; `pixi run mcp status`;
  `grep -rn 'init-mcp-' .agents .opencode scripts --exclude-dir=node_modules` (expect no live
  references). Confirm no unpinned install remains in any host-used launcher, root `package.json`
  is not rewritten by `mcp status`/setup, and both host and probe resolve to the same
  `mcp-serve.mjs --from ... --name ...` invocation.
- [ ] **Step 5: Commit**
  Explicit paths; bullet body; `- Memory: D34 (MCP pinning task)`.

---

### Task 5: Rebuild repo-audit and retire ecosystem-scan

**Files:**
- Rewrite: `.agents/skills/repo-audit/SKILL.md`
- Delete: `.agents/skills/ecosystem-scan/SKILL.md`, `.agents/skills/ecosystem-scan/.skill_id`
- Modify: `.agents/skills/TRIGGERS.md` (remove ecosystem-scan row; repo-audit row covers external+internal)
- Modify references in live skills: `.agents/skills/doc-audit/SKILL.md` (division-of-labor section),
  `.agents/skills/repo-triage/SKILL.md` (governance row), `.agents/skills/skill-router/SKILL.md`
  (explore row), `.agents/skills/skill-authoring/SKILL.md` (relations table),
  `.agents/skills/context-engineering/SKILL.md` (route table)
- Generated: `SKILL.md`, `AGENTS.md` via `pixi run agent-sync`

**Interfaces:**
- Consumes: reference versions at `.refinfo/MediaServo/.agents/skills/repo-audit/SKILL.md` and
  `.refinfo/OpenDIADS/.agents/skills/repo-audit/SKILL.md`; current repo domains and gates.
- Produces: one repo-audit owner for whole-repo engineering audit + governance 2D/3D + external
  scan; `ecosystem-scan` retired.

- [ ] **Step 1: Write the new skill**
  Adapt the reference structure to OmniLet: two-tier Quick/Full; domains covering our repository
  (skills, rules, MCP, scripts, docs, tests, structure, naming, gates, build, workspaces, memory);
  the 2D nine-asset governance inventory table (roles, teams, skills, rules, constraints, config,
  scripts, MCP, memory) with mechanical gate command and judgment column; the 3D increment table
  requiring Landing + Gate columns; gatekeeper pass/dismissal log; external scan/search lanes,
  scoring, security-audit gate and team mode folded in from the retired ecosystem-scan.
  Replace every broken gap-check command with verified replacements:
  - orphan scripts: inspect tracked `scripts/*.py|*.mjs|*.sh` excluding `unittest discover` files
    (`scripts/test_*.py`) and files referenced by `unittest discover`; report true orphans (expect
    `scripts/sign-package.mjs` until Task 15 wires it); check `.agents/skills/repo-audit/SKILL.md`
    commands by running them once against current tree.
  - structure drift: compare `AGENTS.md` tree block/root dirs against tracked top-level dirs from
    `git ls-files`, including dot directories and excluding `.git`; do not use bare `ls -d */`.
  - test orphans: enumerate tracked test files with `git ls-files` patterns and check invocation by
    the known runners (`cargo test`, `pnpm -r test`, unittest discover) rather than basename grep.
  - case collisions / CRLF: group tracked paths by lowercased name under each directory, exclude
    `.refinfo`, `.pixi`, `target`, `build`, `node_modules`; scan scripts/docs/crates/compiler for
    CR, not only rs/ts.
  - gate census: use `pixi task list` and compare against `pixi.toml`'s `ci` depends-on (same
    invariant `ci-all.sh` enforces), not a partial regex.
  Include the D28 boundary with doc-audit/ponytail-audit/ecosystem scan roles (repo-audit now owns
  the former ecosystem-scan territory).
- [ ] **Step 2: Retire ecosystem-scan and sweep live pointers**
  `git rm` the ecosystem-scan files; remove its TRIGGERS row; update the five live skill references
  listed above to point at `repo-audit`; do not edit archived plans (dated records).
  Run `pixi run agent-sync` to regenerate `SKILL.md`/`AGENTS.md`.
- [ ] **Step 3: Verify**
  Run: `pixi run gate-skills` (44 -> 43 skills accepted, skills clean);
  `pixi run gate-agents`; `pixi run gate-agent-tests`; `cd scripts && pixi run python3 -m unittest
  test_skills_surface -v`; run each corrected gap-check command from the skill against the current
  tree and record that the old false positive (`scripts/test_*.py` orphan) is gone.
- [ ] **Step 4: Commit**
  Explicit paths; bullet body; `- Memory: D34 (repo-audit rebuild task)`.

---

### Task 6: Full-corpus citation gate and predecessor-comment cleanup

**Files:**
- Create: `scripts/gate-citations.py`, `scripts/test_gate_citations.py`
- Modify: predecessor-number comments in `scripts/agent_common.py`,
  `scripts/memory-aggregate.py`, `scripts/mcp-links.py`, `scripts/rules-links.py`,
  `scripts/skills-links.py`, `scripts/skills-index.py`, `scripts/skill-lint.py`,
  `scripts/rule-ref-lint.py` (plus any additional findings from baseline scan)
- Modify: `pixi.toml` (add `gate-citations` task and include in `ci` depends-on)
- Modify: `docs/governance/governance-surfaces.md` (ci members 16 -> 17; add gate-citations row)
- Generated: `CONSTRAINTS.md` via `pixi run agent-sync`

**Interfaces:**
- Consumes: memory headings from `.agents/memorys/{conventions,decisions,pitfalls}*.md`;
  external allowlist `scripts/rule-ref-allowlist.txt`.
- Produces: corpus citation gate resolving `C\d+`, `D\d+`, `PIT-\d+` across live docs and code
  comments; no unmarked predecessor ids.

- [ ] **Step 1: Write failing test**
  `scripts/test_gate_citations.py`: in a temp fixture, plant a bare `D999` citation in a doc/script
  -> gate returns non-zero naming file:line; a valid local id (D34) -> zero; an allowlisted
  predecessor id from the allowlist -> zero; an unmarked predecessor-like id inside a
  `docs/plans/<slug>/` record fixture -> zero (plan records are excluded like `gate-prose`);
  `docs/plans/README.md` remains scanned as a living index; current repo scan must be green after
  fixes.
- [ ] **Step 2: Implement `scripts/gate-citations.py`**
  Scan tracked files under `docs/` (excluding all `docs/plans/<slug>/**` record directories for
  dated-history; keep `docs/plans/README.md` in scope), `scripts/`, `crates/`, `compiler/`,
  `.opencode/`, and root `*.md/*.toml/*.json`, skipping generated/ignored trees (`.refinfo`,
  `.pixi`, `PolyOrch`, `node_modules`, `target`, `build`, `.git`, `.sisyphus`, `.omo`,
  `.superpowers`) and memory ledger self-references. Resolve each token against memory headings
  (active + archived) and the allowlist; report all findings with file:line. Exclude shape tokens
  that are not citations only through explicit justified entries in the allowlist (never silent
  regex exceptions); add a `--self-test` mode (or test fixture) that plants a ghost and verifies
  red.
- [ ] **Step 3: Run baseline and fix findings**
  Run the scanner before fixing; fix every real leftover (for example mark predecessor history as
  `predecessor archive PIT-xx` / remove dead ids in `scripts/agent_common.py:190,198`,
  `scripts/memory-aggregate.py:29,81`, `scripts/mcp-links.py:24,110`,
  `scripts/rules-links.py:10,206,477`, `scripts/skills-links.py:67,254,293`,
  `scripts/skills-index.py:44,177`, `scripts/skill-lint.py:165`, `scripts/rule-ref-lint.py:44-46`).
  Any external id still needed gets an allowlist line with repository/date/source comment.
- [ ] **Step 4: Wire and verify**
  Add `gate-citations = { cmd = "python3 scripts/gate-citations.py" }` to `pixi.toml` and append
  `"gate-citations"` to the `ci` depends-on list; update `docs/governance/governance-surfaces.md`
  ci count to 17 and add the gate row; run `pixi run agent-sync` (CONSTRAINTS regenerates); run
  `pixi run gate-citations`, `pixi run rule-ref`, `pixi run gate-agent-tests`,
  `pixi run gate-prose`, `pixi run gate-agents`, `pixi run language-gate`.
- [ ] **Step 5: Commit**
  Explicit paths; bullet body; `- Memory: D34 (citation task)`.

---

### Task 7: Ruling-evidence gate and summary-promise gate

**Files:**
- Create: `scripts/gate-ruling-evidence.py`, `scripts/test_gate_ruling_evidence.py`
- Create: `scripts/gate-promises.py`, `scripts/test_gate_promises.py`
- Modify: `pixi.toml` (add `gate-ruling-evidence`, `gate-promises`, include both in `ci`)
- Modify: `docs/governance/governance-surfaces.md` (ci members 17 -> 19; add both gate rows)
- Generated: `CONSTRAINTS.md`

**Interfaces:**
- Consumes: `decisions.md` (floor D34); summary docs `docs/README.md`, `docs/architecture.md`.
- Produces: two self-testing gates; both must pass on the clean tree.

- [ ] **Step 1: Write failing tests**
  - ruling-evidence: plant a fake `D34` entry with `covered by the tests` and no named test -> red;
    plant `covered by \`scripts/test_x.py\`` -> green; empty/absent ledger guard.
  - promises: plant `Feature is delivered, but planned next quarter.` -> red overclaim; plant
    `See docs/not-there.md` -> red dangling; valid text -> green; self-test flag proves both
    directions.
- [ ] **Step 2: Implement ruling-evidence gate**
  Scan entries from `APPLIES_FROM = 34` onward: sentences claiming `covered by`, `stays covered`,
  `remains covered`, `is/are tested`, `tested by`, `verified by`, `proven by`, `is/are checked by`
  must contain a backticked name, test command, or script path. Run internal self-test first (plant
  unnamed claim red, then named claim green). `pixi run gate-ruling-evidence` should be green for
  D34..latest after D34 wording follows Task 1.
- [ ] **Step 3: Implement summary-promise gate**
  Check `docs/README.md` and `docs/architecture.md`: every cited in-repo path exists; reject
  same-sentence `delivered|shipped|available|supported|complete|implemented` paired with
  `planned|in progress|coming soon|pending|roadmap`; include `--self-test` and a small allowlist
  file only for genuine historical claims (prefer fixing wording; no allowlist entries expected).
- [ ] **Step 4: Wire and verify**
  Add tasks to `pixi.toml`, append to `ci` depends-on, update `docs/governance/governance-surfaces.md`
  ci count to 19 and add both gate rows, run `pixi run agent-sync`, then
  `pixi run gate-ruling-evidence`, `pixi run gate-promises`, `pixi run gate-agent-tests`,
  `pixi run gate-prose`, `pixi run gate-agents`, `cd scripts && pixi run python3 -m unittest
  test_gate_ruling_evidence test_gate_promises -v`.
- [ ] **Step 5: Commit**
  Explicit paths; bullet body; `- Memory: D34 (truth gates task)`.

---

### Task 8: Memory rotation fix, ledger size gate, index gate, and ledger rotation

**Files:**
- Modify: `scripts/memory-rotate.py` (fix boundary/pointer accounting; expose shared `LIMITS`)
- Create: `scripts/gate-memory-ledger.py`, `scripts/gate-memory-index.py`,
  `scripts/test_memory_rotate.py`, `scripts/test_memory_gates.py`
- Modify: `pixi.toml` (add `gate-memory-ledger`, `gate-memory-index`, include in `ci`)
- Modify: `docs/governance/governance-surfaces.md` (ci members 19 -> 21; add both gate rows)
- Move content in data: `.agents/memorys/decisions.md` -> `.agents/memorys/decisions-archived.md`
  via the fixed `--apply` tool (execution-time dry-run decides the moved range; do not hardcode ids)
- Generated: `AGENTS.md` digest via `pixi run agent-sync`

**Interfaces:**
- Consumes: `scripts/memory-rotate.py` thresholds (decisions 60,000 chars, pitfalls 40,000 chars).
- Produces: active entries strictly <= thresholds after rotation; `gate-memory-ledger` enforcing the
  same limits through a shared `LIMITS` source; `gate-memory-index` requiring an index block in
  any active ledger >100 KiB (archived exempt) with row count equal to `## ` heading count.

- [ ] **Step 1: Write failing tests**
  `test_memory_rotate.py`: build a temp ledger over limit with multiple blocks; run fixed rotate
  logic; assert resulting active length <= limit including inserted pointer line; assert no lost
  entry and archive ids disjoint. `test_memory_gates.py`: ledger-size gate red when a temp active
  ledger exceeds threshold, green under; index gate red on >100 KiB ledger without index block and
  red on row-count mismatch, green with matching block, archived exempt.
  Run and expect FAIL before implementation.
- [ ] **Step 2: Fix `scripts/memory-rotate.py`**
  Account for pointer-line length (and archive header) in the cut selection so `new_active` is
  <= limit; print pre/post counts; keep dry-run default, `--apply` assertions, no renumbering,
  half-moved guard. Keep thresholds in `LIMITS` importable by `gate-memory-ledger.py` (single
  source).
- [ ] **Step 3: Implement the two gates**
  `gate-memory-ledger.py` checks active decisions/pitfalls chars against shared `LIMITS`; exits
  non-zero naming file and overage. `gate-memory-index.py` checks active ledgers over 100 KiB:
  must contain `<!-- BEGIN:memory-index ... -->` / `<!-- END:memory-index -->` block whose data rows
  equal `## ` heading count; archived files exempt. Add both tasks to `pixi.toml` and `ci`.
- [ ] **Step 4: Rotate and verify**
  After Task 1 has added D34 and the script boundary fix has landed, run
  `python3 scripts/memory-rotate.py --ledger=decisions` (dry-run: record the actual moved id range
  and planned counts; assert planned active length <= 60,000); then run
  `python3 scripts/memory-rotate.py --apply --ledger=decisions`.
  Invariants to verify (do not hardcode D14): the moved ids exist only in `decisions-archived.md`;
  the active ledger starts at the next id after the moved range; active length stays <= 60,000
  chars; numbering stays continuous with no lost/duplicate ids across active + archive; the
  resident digest lists active ids correctly; citations resolve.
  Update `docs/governance/governance-surfaces.md` ci count to 21 and add both gate rows. Run:
  `pixi run agent-sync`, `pixi run gate-memory-ledger`, `pixi run gate-memory-index`,
  `pixi run gate-numbering`, `pixi run rule-ref`, `pixi run gate-memory-budget`,
  `pixi run gate-agent-tests`, `pixi run gate-prose`, `pixi run gate-agents`.
- [ ] **Step 5: Commit**
  Explicit paths including both ledger files and generated AGENTS.md; bullet body;
  `- Memory: D34 (memory ledger rotation task)`.

---

### Task 9: Language gate per-line markers and self-test

**Files:**
- Modify: `scripts/language-gate.py`
- Create: `scripts/test_language_gate.py`
- Modify: `.agents/skills/*/SKILL.md` and `.agents/` code comments (line markers for every CJK hit
  found by the execution-time `language-gate` baseline; do not hardcode 21/87 — Task 5 deletes
  `ecosystem-scan`, Task 14 adds a skill, and code comments such as `book-to-skill` are included)
- Modify: `.agents/memorys/conventions.md` C4 marker wording (few lines; watch resident budget)

**Interfaces:**
- Consumes: existing CJK scan corpus and exemption classes.
- Produces: line-level marker syntax `<!-- c1:allow:trigger -->` and `<!-- c1:allow:vocab -->`;
  `language-gate.py --self-test`; `.agents/skills/*/SKILL.md` removed from file-level FUNCTIONAL
  list; `.agents/` code comments scanned instead of skipped as a whole tree.

- [ ] **Step 1: Write failing tests**
  `scripts/test_language_gate.py`: assert `--self-test` plants an unmarked CJK line -> red and a
  marked line -> green; assert a skill-like fixture with unmarked CJK fails while a marked line
  passes; assert memory ledger exemption still passes. Run before changes and expect FAIL.
- [ ] **Step 2: Implement marker parsing and self-test**
  Keep file-level exemptions for `.agents/memorys/**`, `AGENTS.md`, `docs/AGENTS.md` (verbatim
  quotes/product name); remove `.agents/skills/*/SKILL.md` from FUNCTIONAL; change `_is_code` so
  `.agents/` code comment lines are scanned; allow a line when it contains one of the two marker
  comments; add `--self-test` mode that uses a temporary directory/fixture (never writes repo).
- [ ] **Step 3: Migrate markers**
  Run language-gate to list the real hit set at execution time (skill files plus `.agents/` code
  comments such as `book-to-skill/book_to_skill/utils.py` if flagged); add the correct marker to
  every CJK hit (use `trigger` for trigger phrases/routing keys, `vocab` for functional
  vocabulary/data); fix any unmarked non-functional CJK comment in `.agents/` code by writing
  English or adding a justified marker only if genuinely functional. Re-run the scan until zero
  unmarked hits; do not assume the drafting-time count. Update `conventions.md` C4 wording to
  describe line markers and run `python3 scripts/check-memory-budget.py` to ensure <=18,000.
- [ ] **Step 4: Verify**
  Run `pixi run language-gate`; `python3 scripts/language-gate.py --self-test`;
  `pixi run gate-skills`; `pixi run gate-prose`; `cd scripts && pixi run python3 -m unittest
  test_language_gate -v`; `pixi run agent-sync`.
- [ ] **Step 5: Commit**
  Explicit paths; bullet body; `- Memory: D34 (language gate task)`.

---

### Task 10: Gate bite proofs and `omnilet.sh` entry-contract test

**Files:**
- Modify: `scripts/check-no-parent.py`, `scripts/check-generated-tracked.py`,
  `scripts/rules-lint.py`, `scripts/scripts-lint.py` (add `--self-test` or testable functions)
- Create: `scripts/test_gate_bite.py`, `scripts/test_entry_contract.py`
- Modify: `scripts/tools-check.sh` only if needed to invoke new tests (unittest discover picks
  `test_*.py` automatically from `scripts/`).

**Interfaces:**
- Consumes: existing gate scripts and `scripts/agent_common.py`.
- Produces: each previously untested gate has a negative proof; every gate in the family is
  exercised red-then-green by `gate-agent-tests`; `omnilet.sh` contract documented and tested.

- [ ] **Step 1: Add bite tests**
  For each of `check-no-parent.py`, `check-generated-tracked.py`, `rules-lint.py`,
  `scripts-lint.py`, add a `--self-test` mode or temp-fixture test: plant a violation (parent
  literal, tracked-vs-ignored contradiction fixture, missing rule title/bad annex row, Python/JS
  syntax error) -> non-zero; clean fixture -> zero. `test_gate_bite.py` invokes each and asserts.
- [ ] **Step 2: Add entry contract test**
  `scripts/test_entry_contract.py` creates an empty temporary HOME and a restricted PATH (so
  `$HOME/.pixi/bin/pixi` cannot be found), prepends a temporary fake `pixi` shim when testing
  pass-through, and invokes `omnilet.sh` by absolute path from a different working directory:
  assert arguments pass through unchanged, the fake pixi exit code propagates, and a clean
  HOME + restricted PATH exits 127 with a message when no pixi is found. Also assert the TMPDIR
  fallback when `/tmp` is not writable (test can skip the /tmp branch if root or not reproducible;
  document skip explicitly). Do not start real pixi tasks from inside the test; do not rely on the
  host's real HOME or PATH for the missing-pixi branch.
- [ ] **Step 3: Verify**
  Run: `cd scripts && pixi run python3 -m unittest test_gate_bite test_entry_contract -v`;
  `pixi run gate-agent-tests`; `pixi run gate-agent-lint`; `pixi run gate-rules-lint`;
  `pixi run gate-scripts-lint`; `pixi run gate-no-parent`; `pixi run gate-generated`.
  Confirm planted cases are documented in test output.
- [ ] **Step 4: Commit**
  Explicit paths; bullet body; `- Memory: D34 (gate bite task)`.

---

### Task 11: Fix dangling role guidance and add machine-readable quota gate

**Files:**
- Modify: `.agents/rules/common/agents.md` (lines 41-45: replace planner/tdd-guide/architect
  guidance with main-session planning, domain-role implementation with tests, main session +
  evidence-critic for architecture decisions)
- Modify: `.agents/agents/README.md` (add fixed quota table; keep Caps prose aligned)
- Create: `scripts/check-quotas.py`, `scripts/test_check_quotas.py`
- Modify: `scripts/agent-lint.py` (read role cap from the same table or delegate to shared parser;
  keep one source), `scripts/test_quota_gate.py`
- Modify: `pixi.toml` (add `gate-quotas`; add to `ci` depends-on)
- Modify: `docs/governance/governance-surfaces.md` (ci members 21 -> 22; add gate-quotas row)
- Generated: `CONSTRAINTS.md`, `.qoder/rules`

**Interfaces:**
- Consumes: `.agents/agents/*.md`, `.agents/teams/*.md`, `.agents/skills/*`, `.agents/mcp.json`.
- Produces: quota table parsed by `check-quotas.py`: roles hard cap 9; team members per team hard
  cap 4; MCP servers no count cap (quality enforced by pins/probe); skills net +2 per quarter
  report-only. `gate-quotas` returns non-zero on role or team-member overage.

- [ ] **Step 1: Write failing tests**
  `scripts/test_check_quotas.py`: parse real table and assert values; plant a temp team with 5
  members -> red; temp role count over cap (or adjust cap via temp table) -> red; real tree green;
  routing.md with no Members section ignored. Update `test_quota_gate.py` to assert agent-lint and
  check-quotas agree on cap 9. Run expect FAIL before script/table exist.
- [ ] **Step 2: Add table and parser/gate**
  Add table to `.agents/agents/README.md` with exact columns `Asset | Hard cap | Counting rule |
  Over-cap action` and rows above. Implement `scripts/check-quotas.py` parsing that table, counting
  role files excluding README, team files with `## Members` (backticked members or list items),
  reporting MCP count/pins and skills count report-only. Wire `agent-lint.py` to consume the same
  parsed role cap (no duplicate constant). Add `gate-quotas` task and `ci` membership.
- [ ] **Step 3: Fix agents.md dangling guidance and verify**
  Update lines 42-45 as specified; update `docs/governance/governance-surfaces.md` ci count to 22
  and add the gate-quotas row; run `pixi run agent-sync`; `pixi run gate-quotas`,
  `pixi run gate-agent-lint`, `pixi run gate-agents`, `pixi run gate-rules-lint`,
  `pixi run gate-agent-tests`, `pixi run gate-prose`, `pixi run gate-memory-budget`. Confirm no
  references to planner/tdd-guide/architect remain in `agents.md`.
- [ ] **Step 4: Commit**
  Explicit paths; bullet body; `- Memory: D34 (quota gate task)`.

---

### Task 12: Port governed self-evolution, execution discipline, and multi-session single-writer rules

**Files:**
- Modify: `.agents/rules/common/development-workflow.md` (concise governed self-evolution,
  execution discipline, multi-session sections)
- Modify: `.agents/rules/common/lesson-memory.md` (single-writer under parallel sessions)
- Modify: `.agents/skills/branch-isolation-and-closeout/SKILL.md`,
  `.agents/skills/parallel-subagent-delivery/SKILL.md` (detailed multi-session/worktree and
  single-writer procedures; avoid duplicating rule text)
- Generated: `.qoder/rules`

**Interfaces:**
- Consumes: reference text at `.refinfo/MediaServo/.agents/rules/common/development-workflow.md:100-186`
  and `.agents/rules/common/lesson-memory.md:34`; existing worktree lifecycle in
  `branch-isolation-and-closeout`.
- Produces: resident short binding rules + on-demand detailed procedures; budget stays <=18,000.

- [ ] **Step 1: Draft budget-bounded resident text**
  First measure `python3 scripts/check-memory-budget.py` (baseline 17,818 / 18,000 after this
  plan's status entry; remaining headroom about 180 tokens at drafting — use the execution-time
  measurement). Add to `development-workflow.md` only concise binding clauses; keep detailed
  procedures in the two skills: governance changes need a proposal card (options, recommendation,
  sources, strategy tag, pre-registered recheck criterion) and user ruling; a batch cites its
  ruling id; drafts in `evidence/` then solidified via ruled batch + gates + rollback anchor;
  worktree merge-back updates pointer in same commit; recheck closure; execution discipline
  (self-contained plan for coldest executor, baseline reconciliation before start, delegated review
  max two rounds then revise plan); multi-session (one task/batch = one worktree + one branch +
  one session; one integration lane re-runs gates on merged tree; single writer for
  `.opencode/opencode.json`, `.agents/memorys/*`, `docs/plans/README.md`). Add one bullet to
  `lesson-memory.md` mirroring the single-writer paragraph. Hard rule: net resident addition must
  stay within the execution-time headroom; move detailed text to the two skills and, if needed,
  trim/relocate equivalent existing resident prose (never raise the cap) so
  `python3 scripts/check-memory-budget.py` stays <= 18,000 after every edit; re-measure after each
  sub-edit rather than only at the end.
- [ ] **Step 2: Add detailed skill procedures**
  Add multi-session/parallel sections to `branch-isolation-and-closeout/SKILL.md` (worktree
  naming/directory, integration lane, hot-spot ownership) and `parallel-subagent-delivery/SKILL.md`
  (single-writer handoff, worktree merge-back, review rounds). Do not duplicate the resident rule
  verbatim; skills cite the rule id.
- [ ] **Step 3: Verify**
  Run `pixi run agent-sync`; `python3 scripts/check-memory-budget.py` (assert total <=18,000);
  `pixi run gate-memory-budget`; `pixi run gate-rules-lint`; `pixi run gate-agent-lint`;
  `pixi run gate-skills`; `pixi run language-gate`; `pixi run gate-prose`.
- [ ] **Step 4: Commit**
  Explicit paths; bullet body; `- Memory: D34 (rules refresh task)`.

---

### Task 13: Mechanical 2D governance report script

**Files:**
- Create: `scripts/report-2d.py`, `scripts/test_report_2d.py`
- Modify: `pixi.toml` (add non-gate task `report-2d = "python3 scripts/report-2d.py"`)
- Modify: `.agents/skills/repo-audit/SKILL.md` to reference `pixi run report-2d`

**Interfaces:**
- Consumes: all existing gates after Tasks 6-12 (`agent-lint`, `check-quotas`, `skill-lint`,
  `rules-lint`, `agent-links check`, `scripts-lint`, `gate-mcp`, `gate-memory-ledger`,
  `gate-memory-index`).
- Produces: a table with nine rows (roles, teams, skills, rules, constraints, config, scripts, MCP,
  memory), one mechanical gate command per row, PASS/FAIL result; exits 1 if any row FAIL; prints
  a template reminder for the judgment column (audits judge, the script only collects proof).

- [ ] **Step 1: Write failing test**
  `scripts/test_report_2d.py`: import/report module or run subprocess; assert all nine asset labels
  appear and output has PASS/FAIL column; with a fake failing command mapping assert exit 1.
- [ ] **Step 2: Implement script and task**
  Implement subprocess runner using `sys.executable`/scripts with repo root cwd; map assets to the
  exact commands above; print markdown table; exit non-zero when any FAIL. Add pixi task and
  update repo-audit skill command references.
- [ ] **Step 3: Verify**
  Run: `pixi run report-2d` (expect table, current state may show any known red only if baseline
  unresolved; note it); `cd scripts && pixi run python3 -m unittest test_report_2d -v`;
  `pixi run gate-scripts-lint`.
- [ ] **Step 4: Commit**
  Explicit paths; bullet body; `- Memory: D34 (report-2d task)`.

---

### Task 14: Port observability skill and harden skill-lint lifecycle checks

**Files:**
- Create: `.agents/skills/observability-and-instrumentation/SKILL.md`
- Modify: `.agents/skills/TRIGGERS.md` (add row; handoff to performance/debugging/security)
- Modify: `scripts/skill-lint.py` (status value validation; inoperative TRIGGERS row marker check)
- Modify: `scripts/test_skills_surface.py` (assert inoperative row marker rule; adjust counts if
  hardcoded anywhere)
- Generated: `SKILL.md`, `AGENTS.md` via `pixi run agent-sync`

**Interfaces:**
- Consumes: `.refinfo/MediaServo/.agents/skills/observability-and-instrumentation/SKILL.md`
  (methodology only); Task 9 marker syntax for any Chinese trigger phrases.
- Produces: adapted skill (container/host/compiler observability, no media-stack terms),
  skill count restored to 44 after Task 5 retirement; skill-lint rejects unknown status values and
  missing INOPERATIVE marker in TRIGGERS rows.

- [ ] **Step 1: Write failing tests**
  Add skill-lint tests: temp skill with `status: deprecated` -> red; inoperative skill row without
  `INOPERATIVE` -> red; with marker -> green; normal skill unaffected. Add surface tests expecting
  observability skill directory/TRIGGERS coverage.
- [ ] **Step 2: Implement skill and lint**
  Write adapted skill with English body and trigger phrases; check if Chinese trigger lines need
  `<!-- c1:allow:trigger -->` per Task 9; add TRIGGERS row; update skill-lint with
  `ALLOWED_STATUS = {"inoperative"}` and row marker check; update test expectations.
- [ ] **Step 3: Verify**
  Run `pixi run agent-sync`; `pixi run gate-skills`; `pixi run gate-agents`;
  `pixi run language-gate`; `pixi run gate-agent-tests`;
  `cd scripts && pixi run python3 -m unittest test_skills_surface -v`.
  Verify 44 skill directories and `SKILL.md` registry includes observability.
- [ ] **Step 4: Commit**
  Explicit paths; bullet body; `- Memory: D34 (observability skill task)`.

---

### Task 15: Cleanup documentation drift, wire sign-package, and update governance surfaces

**Files:**
- Modify: `AGENTS.md` (decisions latest range row; ensure all new gates surfaces)
- Modify: `docs/plans/README.md` (slice2 row Playwright status; new plan row active/delivered
  state as execution progresses)
- Modify: `scripts/mcp-servers.json` (local-playwright note: remove stale unverified claim;
  reflect browser tier green 2026-12-14 / D26)
- Modify: `docs/governance/governance-surfaces.md` (new gate tasks, host-config row, language
  markers, quota/report-2d/hosts; keep checked counts accurate)
- Modify: `pixi.toml` (add `sign-package = "node scripts/sign-package.mjs"` non-gate task)
- Modify: `docs/modules/README.md` (document `scripts/sign-package.mjs` manual use for hand-written
  packages under D30 F1)
- Modify: `.agents/memorys/status.md` (final state after all changes; plan disposition)

**Interfaces:**
- Consumes: all Tasks 1-14 landed; D34; current gate list.
- Produces: accurate living docs; orphan script now wired/documented; governance surface map
  complete.

- [ ] **Step 1: Fix doc drift**
  Update `AGENTS.md` past-decisions row to current ledger range (D1-D34, D1-D5 archived); update
  `docs/plans/README.md` slice2 row to state browser tier green 2026-12-14 (evidence in
  `evidence/sdd/`); update stale `scripts/mcp-servers.json` note. Run `grep -rn` for stale claims
  (`D1-D31`, `never run green`, `browser TEST tier stays unverified`) and fix live hits only (do
  not rewrite archived plans/decisions history).
- [ ] **Step 2: Wire sign-package and update surfaces**
  Add `sign-package` task in `pixi.toml`; add a row/section in `docs/modules/README.md` describing
  manual package signing usage (`node scripts/sign-package.mjs <package-dir>`, D30 F1); verify
  `pixi run sign-package` with no args exits 2 with usage (expected); do not add or claim a
  `--help` option (the script has none — passing `--help` treats it as a directory and fails).
  Document only the real behavior: valid directory is signed per D30 F1; bad/absent directory is
  the script's own error.
  Update `docs/governance/governance-surfaces.md` rows/counts for all new gates, host config
  commands, quota table, language marker mechanism, report-2d task.
- [ ] **Step 3: Regenerate and verify**
  Run `pixi run agent-sync`; `pixi run gate-prose`; `pixi run language-gate`;
  `pixi run gate-agents`; `pixi run gate-numbering`; `pixi run gate-skills`;
  `python3 scripts/report-2d.py` (or `pixi run report-2d`) and record output.
- [ ] **Step 4: Commit**
  Explicit paths; bullet body; `- Memory: D34 (cleanup task)`.

---

### Task 16: Resolve yanked dependency and run final acceptance

**Files:**
- Modify: `Cargo.lock` (bump serde/serde_derive to non-yanked compatible versions only)
- Modify: `.agents/memorys/status.md` (final measured results, open blockers if any)
- Maybe: `docs/plans/agent-governance-hardening/PLAN.md` header/index state at closeout (only if
  execution completed; do not mark delivered on a blocked baseline)

**Interfaces:**
- Consumes: Tasks 1-15 landed; all new gates in `ci`; baseline `gate-cargo-deny` red from
  `serde_derive 1.0.229`.
- Produces: either all-green `pixi run ci-all` with recorded evidence, or an explicit documented
  external blocker (mirror/registry) that is not silently waived.

- [ ] **Step 1: Resolve yanked lock entry**
  Inspect `grep -n -A3 'name = "serde_derive"' Cargo.lock` and `pixi run cargo tree -i serde_derive`.
  Run `pixi run cargo update -p serde_derive` (or select the latest non-yanked compatible version
  with `--precise <version>` if needed; do not edit `Cargo.toml` unless required by an actual
  incompatibility, and keep the lockfile staged with the change). Re-run:
  `pixi run gate-cargo-deny` (expect rc=0, no yanked warning).
  If the registry is unreachable or no non-yanked version resolves, record the exact command/error
  in `status.md` under open items and stop claiming all-green; do not waive the gate.
- [ ] **Step 2: Run final verification sweep**
  Run: `pixi run agent-sync` (rc=0; no drift afterward).
  Run: `pixi run ci-all` (expect 0 red over every discovered `gate-*` + `rule-ref` +
  `language-gate`; record count).
  Run: `pixi run gate-agent-tests` (ruff + full unittest suite incl. new gate tests/selftests).
  Run: `pixi run test` (cargo test + pnpm -r test; if Rust build/lock changes affect this, record
  actual output; if network/toolchain blocked, state what failed and do not claim green).
  Run: `python3 scripts/report-2d.py` and `git diff --check`.
- [ ] **Step 3: Update memory/status and close out**
  Update `status.md`: measured resident budget, gate count, skills 44, roles/teams quotas,
  memory rotation result, D34 recorded, new gates list, any external blocker explicitly declared.
  Update plan header/index state if deliverable completed; archive only in the closeout commit
  after all gates are green (D28 `git mv` rule). If a blocker remains, keep plan active and list
  the open item rather than archiving.
- [ ] **Step 4: Commit**
  Explicit paths; bullet body; `- Memory: D34 (final acceptance task)`.

---

## Self-review checklist (filled before execution handoff)

- Every approved adjudication (cards 1-10) maps to a task: card 1 -> Task 2; 2 -> Task 3;
  3 -> Task 4; 4 -> Tasks 5/13; 5 -> Tasks 6/7; 6 -> Task 8; 7 -> Tasks 9/10; 8 -> Tasks 11/12;
  9 -> Task 14; 10 -> Tasks 15/16.
- Every new behavior has a failing-test-first step: Tasks 2-14 create or extend tests before
  implementation; Task 15/16 verification commands pin cleanup and baseline acceptance.
- Every "Produces" name is consumed later: D34 (all memory trailers), gate scripts (pixi tasks and
  Task 13 report map), quota table (agent-lint + check-quotas), markers (Task 14 skill).
- Named `pixi run <task>` commands are existing tasks or explicitly added by an earlier task; new
  tasks are added to `pixi.toml` and, for checks, to `ci` depends-on before verification.
  Passthrough `pixi run <binary> ...` commands (for example `pixi run python3`, `pixi run pnpm`,
  `pixi run cargo`) follow existing repo usage and must resolve as written; they are not pixi tasks.
- No TBD steps: threshold values, role model sets, marker syntax, quota caps, and file paths are
  fixed above.
- Review Focus items each name an owning task and a pinned test.
