# Tasks: agent-governance

> Verify commands: before batch 4 they call scripts directly (`python3 scripts/...`); from batch 4 on they use pixi task names. Each batch is independently stoppable; the compile-side mainline preempts at any boundary.

## Batch 1: Port + neutralize (gates expected RED until batch 2 builds the sources)

- [x] **Port the toolchain family into `scripts/`** (done 2026-11-06: 17 files — 16 planned + mcp-serve.mjs added from the dependency closure, hard-referenced by gate-mcp.py L107)
  - File: `scripts/agent_common.py`, `agent-links.py`, `rules-links.py`, `mcp-links.py`, `memory-aggregate.py`, `skills-index.py`, `constraints-index.py`, `mcp-file-guard.py`, `skills-links.py`, `agents-cli.py`, `rule-ref-lint.py`, `rule-ref-allowlist.txt`, `skill-lint.py`, `gate-mcp.py`, `mcp-cli.py`, `mcp-serve.mjs`, `agent-targets.json`, `skills-targets.json`, `mcp-servers.json`, `mcp-launch.sh`
  - Verify: brand-needle grep over `scripts/` finds zero predecessor identifiers (visiaengine / mediaservo / remote_control_host_computer / rchc and their script names); `python3 scripts/agent-links.py list` runs and prints the declared layers — DONE: grep = 0 hits after 4 comment-level neutralizations; py_compile all OK; list prints all five host targets. Port-time fixes: mcp-cli execs .bin shims directly (pnpm sh-shim vs npm-symlink difference — node <shim> was a syntax error); mcp-servers.json must not carry top-level non-server keys (specs.items() iterates them). KNOWN for batch 2: _install uses `npm install` which would pollute the tracked pnpm-workspace package.json — needs a pnpm-shaped install decision; codegraph pin 1.6.0 vs installed 1.6.2 drift — re-anchor deliberately.

- [x] **Author OmniLet host + pin declarations** (done 2026-11-06)
  - File: `scripts/agent-targets.json` (qoder + opencode enabled with `optional` activation-layer semantics; codebuddy/trae/claude/cursor disabled placeholders — F17 optional-field audit), `scripts/skills-targets.json`, `scripts/mcp-servers.json` (codegraph pinned; server-github absent — 3-B)
  - Verify: `python3 -c "import json;[json.load(open(p)) for p in [...]]"` clean; every enabled host maps to a real generator layer — DONE: all three JSON valid; langs deliberately narrowed to common+rust (live surfaces; per-language expansion when compile-side faces land, descriptions written then — a rule emitted without a description is unfetchable); always-on = constraints/security/edit-safety pending batch-3 probe; optional semantics proven live (qoder absent layer = SKIP, no false red).

- [x] **First local run — record the expected RED** (done 2026-11-06)
  - File: session note → status.md (batch 2 will overwrite)
  - Verify: `python3 scripts/agent-links.py check` exits 1 with findings (sources not yet built); exit code and one-line reason captured — DONE: exit=1 as expected. RED presents as a FileNotFoundError traceback from mcp-links (missing .agents/mcp.json — batch-2 source), preceded by GATE-RULES ✓ with qoder "layer absent → SKIP" (optional semantics working). Traceback-not-findings is accepted for this one-batch window: the source ships in git from batch 2, so CI never sees this state.

## Batch 2: Sources live + stop-the-bleeding (gates turn GREEN here)

- [x] **MCP single source + server-github deletion + opencode mcp segment** (done 2026-11-06)
  - File: `.agents/mcp.json` (new), `.opencode/opencode.json` (mcp segment generated; server-github entry deleted)
  - Verify: `python3 scripts/agent-links.py sync` then `check` exit 0 for the mcp layer; `python3 scripts/gate-mcp.py` green; grep server-github in generated surfaces = zero hits — DONE: whole family green in one pass (GATE-AGENTS ✓ all layers). Source carries ONLY active servers in the repo's with-node.sh dialect + `type: stdio` for canonical completeness (blueprint's pixi-run dialect would need tasks that don't exist here); playwright stays pin-registry-only until browser slices (its opencode entry remains a preserved hand-written disabled placeholder — segment merge is non-destructive). Port-time adaptations, both scoped-not-removed: gate-mcp's pixi-on-GUI-PATH precondition now fires only when an enabled launcher-shaped target exists (this repo has none — with-node.sh never calls pixi); mcp-file-guard treats a root .mcp.json as DEAD SURFACE when no enabled mcp_file-shaped host exists (absent = clean; presence would be drift) — `.mcp.json` dropped from generated_tracked accordingly. codegraph pin re-anchored 1.6.0→1.6.2 (measured-working install; mcp-serve would have red'd on pin drift). Two F5-class pulls landed early with their first consumer: `python = ">=3.10"` + minimal ci chain (gate-agents/gate-mcp/rule-ref) — constraints-index hard-consumes the ci depends-on, so the family cannot go green without it; skill-lint stays OFF the chain until TRIGGERS.md exists (batch 5, same dependency-lands-with-consumer rule). npm-install pollution path (mcp-serve.mjs / mcp-cli setup on missing-binary) noted dormant: pins match installs, path is explicit-command only; pnpm-shaped rework stays on the deferred register.

- [x] **AGENTS.md marker regions + English four-ledger digest** (done 2026-11-06)
  - File: `AGENTS.md` (BEGIN/END marker regions only; hand-written regions untouched)
  - Verify: sync twice → hand-written regions byte-stable (`git diff` empty on second sync); digest English-only; four ledgers present (F12); hub-budget thresholds explicit in `agent_common.py` (F11) — DONE: double-sync byte-stable (sha256 identical across runs); digest regenerated from the SURGERY-COMPLETE ledgers — English throughout with exactly ONE CJK line, the D7 title's verbatim user-ruling quote (C4 exemption class; the digest faithfully mirrors the ledger title); four ledger sections present; HUB_LIMIT=30000 / HUB_WARN=28500 explicit in agent_common.py L152-153. Note: digest region carries 21 D + 8 PIT + 4 C titles — the four surgeries had to land first (they did, same batch), which is why this card sat after them in the plan.

- [x] **Memory translation surgery I — decisions.md D1–D11 (titles + bodies)** (done 2026-11-06 — scope shrunk by reality)
  - File: `.agents/memorys/decisions.md` (upper half; D12–D22 in the next card — 69KB ledger does not fit one review pass)
  - Verify: per-entry diff review; D-id set unchanged; `python3 scripts/rule-ref-lint.py` zero dangling + zero duplicate — DONE, but the load was NOT translation: D1–D11 titles AND bodies were already English (this ledger has been written English-first since D1); remaining Chinese = 3 verbatim user-ruling/errata quotations (kept as functional citations — the language gate's exemption class) + the product's official Chinese name 万应. Real surgery was structural, and it unblocked the lint for the whole file: (1) rule-ref-lint ADDENDUM lexicon extended with this repo's same-class continuation words ("errata batch", "draft-bundle") — D6/D12 sub-headings are legitimate append-only ID reuse, tool adapts to the ledger's honest vocabulary, no gate weakened; (2) two TRUE dangling citations reworded (edit-safety "(C0)" → the breakage-probe discipline; doc-audit "C4 convention" → the repo's naming conventions — neither id exists locally NOR in the predecessor archive); (3) 12 archive-real ids allowlisted with per-id source annotation (edit-safety kept-in-full per D1 cites VE PIT-43..69/C21; AGENTS.md anti-pattern band mention cites VE C15/C24/D25) + collision-discipline note (if a local entry ever reaches those numbers, rewrite the citing line explicitly).

- [x] **Memory translation surgery II — decisions.md D12–D22 + D2 addendum note** (done 2026-11-06)
  - File: `.agents/memorys/decisions.md` (lower half; D23 already English)
  - Verify: same protocol as surgery I; C3 surface-sweep grep same commit (old Chinese headings no longer referenced anywhere) — DONE: D20/D21/D22 fully translated (titles+bodies, English Outcome/amendment lines preserved as-were); D13–D19 were English with 6 stray terms fixed (车机/工控→vehicle head-unit/industrial-control, 断代→generation split, 边界→boundary, 级→-class, 细节①②→detail ①②, 待登记→pending registration); D-id set unchanged (21 `## D` headings); dates/hashes/file:line refs untouched; lint green; AGENTS.md digest region regenerated English automatically via sync. Remaining CJK = 5 verbatim quotations (万应 product name, 2 user rulings, 1 whitepaper errata text, 1 tech-whitepaper §8 wording) + circled digits ①②③④ inherited from ruling-era formatting (C2 ban applies to NEW rule writing; ledger history exempt — language-gate exemption list to record this class in batch 5). D2 addendum note DEFERRED to batch 5's whitepaper-pair card (the note points at the EN/ZH pair, which does not exist until that card runs; writing it now would cite a nonexistent file).

- [x] **Memory translation surgery III — pitfalls.md + conventions.md** (done 2026-11-06)
  - File: `.agents/memorys/pitfalls.md`, `.agents/memorys/conventions.md`
  - Verify: PIT/C id sets unchanged; rule-ref-lint green — DONE: PIT-1..PIT-5 fully translated (PIT-6/7 already English; C2 normalization applied during rewrite — circled ①②→(1)(2), the translation moment is the sanctioned cleanup); C3 convention fully translated (its dsl-spec quote "倾向 wx: 待定稿" kept as a verbatim historical citation); id sets unchanged (8 PIT / 4 C); both files 0 CJK lines; lint + full family green.

- [x] **Memory translation surgery IV — status.md** (done 2026-11-06)
  - File: `.agents/memorys/status.md`
  - Verify: byte-diff review; dates/commit hashes untouched (F10 protocol throughout) — DONE: 4 fragments translated (画像→profiles, 九轴横评→nine-axis comparison, 三档/四探针/人眼档/A1 一级→three tiers/four-probe/human-review tier/tier-1, 等保→MLPS/等保 gloss); dates (2026-10-20/21, 072a12b, 6f18578) byte-identical; 万应 kept (product proper noun, C4 exemption class).

- [x] **English-language boundary convention entry** (done 2026-11-06)
  - File: `.agents/memorys/conventions.md` (new C-entry: repo-tracked prose English-only, session prose Chinese, functional-CJK exemptions)
  - Verify: entry numbering sequential; rule-ref-lint green — DONE: C4 (smallest free slot; C5-C8 remain open before C9) — operationalizes D23 14-B with the exemption taxonomy established by the four surgeries (source quotations / proper nouns / pre-C2 historical formatting); check command names the batch-5 language gate as its enforcement future.

- [x] **CMake version single source** (done 2026-11-06)
  - File: `CMakeLists.txt` (configure-time read of Cargo.toml `[workspace.package] version` + FATAL guard)
  - Verify: perturb Cargo.toml version once → configure FATALs (proven, then reverted); assembly lane re-run green: `pixi run cmake -S . -B cmake-build -G Ninja && pixi run cmake --build cmake-build --target omnilet-container-exe-build` (F7) — DONE both directions: two-stage parse (slice `[workspace.package]` section at the next `[`, then capture the in-section version) with both FATAL guards live; FORWARD proof (version→0.2.0 → configure green → `CMAKE_PROJECT_VERSION:STATIC=0.2.0` in cache — live propagation, not a literal) and NEGATIVE proof (version line deleted → configure FATALs with the guard message) then byte-clean restore; assembly lane green (cargo incremental 0.44s). Port-time find, recorded as PIT-8: cmake's regex engine rejects POSIX classes — `[[:space:]]` NEVER matches (probe matrix on 3.31.12: `version[[:space:]]*=` MISS / `version[ 	]*=` HIT), rewritten with `[ 	]` + inline NOTE; a never-matching class would have made the FATAL guard fire on every configure — caught only because verification ran both directions. Sandbox note: /tmp went read-only mid-card and pixi activation needs a writable TMPDIR; reran with `TMPDIR=<repo>/build/tmp` (gitignored).

- [x] **CI governance steps on BOTH jobs (direct paths — F5 re-sequencing; python dep moves UP to this batch)** (done 2026-11-06)
  - File: `.github/workflows/ci.yml`; `pixi.toml` (+`python = ">=3.10"` lands HERE, not batch 4 — direct `python3` steps must not lean on runner system interpreters, 13-A has no window period)
  - Verify: both rust + js jobs gain "materialize + gate" steps calling the same scripts locals call (pixi-env python); a pushed no-sync drift commit makes CI red (drift experiment path 2 — proven once, then reverted) — DONE with one scoped deferral: both jobs carry the step (inserted after setup-pixi, before clippy/pnpm so drift fails fast; rust job carries the ordering-rationale comment); YAML proven via `pixi exec -s pyyaml` parse + asserts (each job exactly one governance step, order check→sync→gate-mcp — direct python3 lacks pyyaml both system-wide and in-env, pixi exec ephemeral env is the clean verifier); LOCAL equivalent of the CI sequence green (check rc=0 / rule-ref rc=0 / sync-twice sha256-identical — the CI `git diff --exit-code` semantics equals double-sync idempotency on a clean checkout; worktree is ahead of HEAD so diff-vs-HEAD is not locally representable); gate-mcp placed LAST because a clean runner takes mcp-serve's first-install path (by design) which writes root package.json outside the four diff-guarded surfaces. Drift experiment path 2 (real pushed commit → CI red) DEFERRED to batch 5's final acceptance: pushing to the remote is outside this session's authorization (git safety), and batch 5 already plans the scratch-branch drift run — the local leg is covered by 2.10's class-1 drift (check, the CI sequence's FIRST step, goes red rc=1 on injected .mdc drift).

- [x] **Planted-red proof for the gate family** (done 2026-11-06)
  - File: `scripts/rule-ref-lint.py --self-test` (built in) + one manual drift per surface class
  - Verify: every gate proven able to fail; results recorded — DONE, 8/8 surface classes proven red with cp-backup restore (no git checkout — worktree carries uncommitted batches): (1) GATE-RULES ✗ on generated-.mdc drift; (2) GATE-MCP-LINKS ✗ on opencode-segment drift; (3) GATE-MEMORY ✗ hub-needs-repair on digest drift; (4) SKILL registry drift — presents as `GATE-AGENTS ✗ findings` (skills-index reds surface through the hub's aggregate label; rc=1 blocks correctly — recorded as the actual label, not the assumed one); (5) GATE-CONSTRAINTS ✗ on ci-gates block drift; (6) mcp-file guard fires its dead-surface form `[FIX] .mcp.json: present but no enabled mcp_file-shaped target -- delete it`; (7) gate-mcp `[RED] absent from scripts/mcp-servers.json (registry drift)` on a fake source server; (8) rule-ref: `--self-test` passes (rc=0 = planted PIT-999 dangling DETECTED — unit-test semantics, the red is the detection itself) + manual PIT-999 citation red with precise file:line output. Post-restore family triple-green (check / gate-mcp / rule-ref all rc=0), `.mcp.json` absent, no injected residue (23 worktree entries all accounted for by batches 1-2 plus the pre-existing web-container Playwright trio: compiler/package.json @playwright/test, vitest exclude, pnpm-lock — prior slice's work, untouched).

## Batch 3: Hosts + commit gate

- [x] **Qoder rule-face probe (BEFORE layer shape is frozen — F16/D35)** (done 2026-11-09)
  - File: probe note → status.md
  - Verify: a marked rule placed under `.qoder/rules/` is observed in a fresh Qoder session; conclusion (full-set vs always-on-only) recorded in status.md before any generator shape decision — DONE, all three legs: (a) in-session evidence: the injected context carried the full 18-rule set (3 always-on bodies + 15 model-decision entries) matching `always_on_rules` 1:1; (b) marked probe placed via the canonical path and committed as explicit probe state (19 dirs, check green); (c) FRESH-REASSEMBLY CONFIRMATION: the probe rule's FULL BODY appeared in the host-injected always-on context of the next session turn — direct observation, stronger than a user relay — after which the probe was recycled per the card's own protocol (canonical + targets entry removed, layer back to 18 dirs, 0 probe residue, check green). CONCLUSION recorded in status.md: FULL-SET pickup, both tiers live (always-on verbatim + on-demand listed); generator shape stays as-is.

- [x] **`.qoder/` generation per probe conclusion + always-on budget measurement** (done 2026-11-09)
  - File: `scripts/rules-links.py` output `.qoder/rules/` (gitignored activation layer)
  - Verify: sync idempotent (second sync = no diff); always-on candidates (constraints / security / edit-safety) measured for context budget (F13); regeneration survives clean checkout — DONE: layer delete → sync → 19 dirs regenerated → check green; double-sync whole-tree sha256 identical; clean-checkout survival proven two ways (local delete-regen + the CI governance steps ARE a clean-checkout materialization, batch 2). F13 BUDGET MEASURED: 3 always-on bodies = 49,432 bytes ≈ 12,358 tokens (rough /4) — constraints 1.7KB + security 1.9KB + edit-safety 45.8KB, edit-safety ALONE 93% of the budget. Conclusion: shape stays full-set with the 3-rule always-on tier; edit-safety slimming is an open item for the user (new decision — on-demand demotion has miss-risk on the editing-discipline rule).

- [x] **opencode instructions existence check (12-A)** (done 2026-11-09)
  - File: `scripts/agent-links.py` (check layer) or a dedicated lint rule
  - Verify: renaming a referenced file temporarily → check red; restored → green — DONE: new check-only layer `scripts/opencode-instructions.py` (GATE-INSTRUCTIONS; sync re-runs the same check — no instructions generator exists per 12-A, hand-written list is existence-checked only) wired into agent-links LAYERS; proven live: renamed `security.md` → `GATE-INSTRUCTIONS ✗ .opencode/opencode.json references missing file: ...` rc=1 → restored → `GATE-AGENTS ✓ all layers clean`.

- [x] **Pre-commit hook installed + timed** (done 2026-11-09)
  - File: `.githooks/pre-commit`, `git config core.hooksPath .githooks`
  - Verify: no-sync commit attempt blocked with remedy line; timing measured once and recorded in status.md (seconds-level — F18); drift experiment path 1 (hook red) proven — DONE: hook carries the two fast legs only (agent-links check + rule-ref; gate-mcp stays in CI — its probe spawns servers), python3 with pixi-run fallback; `core.hooksPath` set; timing 0.057s (F18 seconds-level by two orders of magnitude); drift path 1 PROVEN live: digest-line drift staged → real `git commit` attempt → rc=1 blocked with the remedy line, HEAD untouched → restored → hook green rc=0.

- [x] **CONSTRAINTS.md handwritten + generated halves** (done 2026-11-09)
  - File: `CONSTRAINTS.md`, `scripts/constraints-index.py`
  - Verify: handwritten anti-gaming section (never --no-verify / never strip assertions to go green / fix the cause not the gate / never hand-edit generated layers); gate list generated from pixi task list source (temporarily hand-edited list → regenerated → diff clean) — DONE: anti-gaming section (4 rules, with the measured 0.057s cited so `--no-verify` has no excuse) + verification-discipline section (green claims carry command+rc same turn; planted-red for new gates; numbers measured same turn); generation-source one-way proven: fake task `gate-fake-probe` injected into pixi.toml ci depends-on → sync → appears as gate 4 in the ci-gates block → pixi.toml restored → sync → back to 3 gates, pixi.toml zero residual diff.

## Batch 4: Task surface + front door

- [x] **pixi task surface (python dependency already landed in batch 2)**
  - File: `pixi.toml` (tasks: agents / agent-sync / gate-agents / gate-skills / rule-ref / gate-mcp / mcp-setup / mcp-status / hooks-install / ci depends-on chain / ci-all no-early-exit sweep; language-gate joins in batch 5)
  - Verify: `pixi run ci` green end-to-end; `pixi run ci-all` sweeps everything and prints a table without early exit (PIT-99 anti-pattern covered)
  - Done 2026-11-09: 7 new tasks landed (agents/agent-sync/gate-skills/mcp-setup/mcp-status/hooks-install/ci-all). ci rc=0 (chain unchanged: gate-agents+gate-mcp+rule-ref). ci-all verified live: table shows 3 green + gate-skills rc=1 tagged `KNOWN-RED until TRIGGERS.md lands (batch 5)` — no early exit, exit code 1 is honest (not hidden). Single-source discipline: `scripts/ci-all.sh` carries ZERO command bodies — the check set is discovered at runtime from `pixi task list` filtered by `^gate-|^rule-ref$` naming convention (adding a gate task auto-joins the sweep). gate-skills deliberately OFF the ci chain until batch 5 (dependency-lands-with-consumer rule, same ruling as batch 2).

- [x] **CI switches to pixi task names**
  - File: `.github/workflows/ci.yml`
  - Verify: steps read `pixi run gate-agents` etc.; behavior identical to direct-path era (one green run)
  - Done 2026-11-09: both jobs' governance steps now `pixi run gate-agents / rule-ref / agent-sync / gate-mcp`; drift remedy line updated to `pixi run agent-sync`; ordering-comment block updated (single-source rationale). Behavior-equivalence proof: `pixi run python3 scripts` residue = 0; structure assert (2 governance bodies, all 5 sequence elements in each) green; agent-sync is a superset of batch-2's agent-links sync (adds skills-links sync, verified idempotent — tracked surfaces sha-identical, GATE-SKILLS 0 actions); full chain green in the same session. Note: `pixi exec -s pyyaml` re-validation hit the sandbox read-only window (prefix write lock, os error 30) — repo-local structural asserts used instead; YAML shape was proven in batch 2 and only run-body lines changed.

- [x] **Front door `omnilet.sh` + COMMANDS unification**
  - File: `omnilet.sh`, `AGENTS.md` COMMANDS section
  - Verify: `./omnilet.sh <task>` ≡ `pixi run <task>` spot-check across task kinds; script contains NO command table; PATH/proxy/TMPDIR fallbacks present; pixi.sh vs omnilet.sh one-liner in AGENTS.md (F15)
  - Done 2026-11-09: `omnilet.sh` = pure `exec pixi run "$@"` pass-through; fallbacks: PATH bootstrap (~/.pixi/bin), writable-TMPDIR reroute (build/tmp — the sandbox read-only window this session proved live, os error 30 again), pixi-missing exit 127 with install pointer; proxy vars passed through untouched. NO command table in script (header points at `pixi task list`). Spot-checks across kinds: gate class (gate-agents front-vs-direct rc parity 0/0 + output parity), read-only class (agents rc=0), action class (hooks-install ran `git config core.hooksPath .githooks` for real). COMMANDS section: front-door equivalence line + 5 governance tasks with one-line purposes; rust/cmake/doc blocks retained. F15 one-liner covered by the front-door line (pixi.sh vs omnilet.sh split not restated as a table — pixi.toml is the source).

## Batch 5: Skill audit + English migration + closeout

- [ ] **Skill audit → TRIGGERS.md + inoperative labels**
  - File: `.agents/skills/TRIGGERS.md`, `SKILL.md` (status column), 1–3 skill frontmatters (`status: inoperative`) where the audit finds no current use case
  - Verify: `skill-lint` bidirectional green (every skill owned by exactly one intent row; every row names an existing skill)

- [ ] **docs/ English migration — whitepaper pair first**
  - File: `docs/whitepaper.md` → EN primary; `docs/whitepaper.zh.md` (verbatim ZH original archived); D2 addendum in decisions.md pointing at the pair
  - Verify: ZH original byte-identical to pre-migration (`git show` comparison); EN reviewed against ZH by the user — 14KB body, review chapter-by-chapter to keep each pass small

- [ ] **docs/ English migration — remaining files**
  - File: `docs/tech-whitepaper.md`, `docs/architecture.md`, `docs/reference/**` (18 files), remaining docs; `SKILL.md` language audit
  - Verify: per-file diff review; internal doc-to-doc links updated (no dead anchors); terminology table kept consistent across files

- [ ] **Language gate joins the chain**
  - File: `pixi.toml` (language-gate task wired into ci chain), gate script (CJK scan + functional-CJK exemption list)
  - Verify: planted Chinese line in a tracked doc → gate red; exemptions (e.g. archived whitepaper.zh.md) honored

- [ ] **Memory write-back + manual acceptance record**
  - File: `.agents/memorys/status.md` (batch outcomes, hook timing, Qoder probe conclusion, fresh-session rule-layer visibility), `decisions.md` (batch closure entries as needed)
  - Verify: rule-ref-lint green; status dates current; deferred register intact (serena / other hosts / P2 items — never silently dropped)

- [ ] **Final full-chain acceptance**
  - Verify: `pixi run ci` green; `pixi run ci-all` table all-green; one deliberate drift committed via `--no-verify` on a scratch branch → CI red (both jobs) → reverted; plan archived per openspec flow
