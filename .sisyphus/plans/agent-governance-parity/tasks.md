# Tasks: agent-governance-parity (GOV-PARITY)

> Inputs: `analysis.md` (gap register), `rulings.md` (10 cards), `design.md` (architecture).
> Execution gate: nothing here runs until the user says go (rules/common/agents.md
> "Execution Gate"). Each batch is independently stoppable and rollback-able; the
> compile-side mainline preempts at any batch boundary.
>
> **Every task carries its own proof.** A "verify" that is not run in the same turn it is
> claimed is a lie (D24 card 2). Planted-red = deliberately break the object, watch the gate
> go red and name it, restore, watch green.
>
> `ci` count after each batch is stated so a half-migrated state is visible.

---

## How to execute a batch

1. **One batch = one commit.** Message lists the batch id and its planted-red proofs; no
   `--no-verify`, ever.
2. **Proof in the same turn.** Every "verify" line is run and its output pasted before the task is
   ticked. A tick without output is a claim, not evidence.
3. **`status.md` in the same commit** (C9) — what landed, what stayed red, what is unverified.
4. **Rollback is the batch commit**: `git revert <sha>` then `pixi run agent-sync` (projections
   regenerate from the reverted sources; nothing hand-edited survives, by design).
5. **Preemption boundary**: the compile-side mainline may interrupt at any `---`. A half-finished
   batch must leave `pixi run ci` green for the members that already exist.

### Dependency graph

```
P0 schema v2 ──┬─▶ P1 rules+budget ──▶ P2 memory ──▶ P3 gates
               ├─▶ P4 roles/teams (needs agents surface from P0)
               ├─▶ P5 skills (needs registry/TRIGGERS only; independent of P1-P4)
               ├─▶ P6 MCP depth (needs P0 host config)
               ├─▶ P7 tooling tests (needs the scripts from P0-P4 to test)
               ├─▶ P8 commit pipeline (independent of P1-P7 except memory paths)
               └─▶ P9 env/supply-chain/gate-gen ──▶ P10 acceptance
P10 needs every other batch (it measures the whole).
```

### Definition of done, every batch

- `pixi run ci` green at the member count stated by the batch.
- `pixi run agent-sync` twice → byte-identical.
- Each new gate has a recorded planted-red proof (the exact command and the red output).
- `status.md` updated; no claim without a command behind it.

---

## Phase P0: Schema v2 (blocks every other batch) — DONE 2026-12-14

> Landed in three commits: `1a7cb4b` (T0.0), `bc4c0cf` (T0.1-T0.4), `525d300` (T0.5-T0.7).
> Proofs in the commit messages; one new pitfall (PIT-10) came out of T0.4's planted red.

- [x] **T0.0 Gate naming + `ci-all` denominator (review B1 — do this first)**
  - File: `scripts/ci-all.sh`
  - Rule: every *new* check-class task is named `gate-*`; the **two** grandfathered names `rule-ref`
    and `language-gate` (plus the existing `gate-*` set) keep their names — renaming them would break
    every documented `pixi run rule-ref` call. `commit-lint` and the memory-disposition leg are
    **hooks**, not members.
  - Parser note: this box's `python3` is 3.8 (no `tomllib`), so the helper either parses `pixi.toml` as
    text or runs under `pixi run python3`.
  - Verify: after the last batch, `ci-all` table rows == `len(pixi.toml ci.depends-on)` **and** every
    name in `depends-on` appears in the table; the script exits 2 when the sets differ.
  - Planted red: add a temporary `stub-probe` task (no `gate-` prefix) and declare it in
    `ci.depends-on` while removing a real member → the denominator assert fires and names the missing
    member; delete the stub and restore the member immediately after the proof.

- [x] **T0.1 Rewrite `scripts/agent-targets.json` to v2 `hosts[]`**
  - File: `scripts/agent-targets.json`
  - Keep as host-level extension keys: `langs`, `rule_descriptions`, `quote_descriptions`, `rules_mode`, `rules_files`, `router_card`, `mcp_shape`, `mcp_launcher*`, `optional`, `structured_compare`
  - Keep as **policy keys** (they are not derivable from `surfaces`; dropping them silently turns
    qoder's three always-on rules into zero and loses the codebuddy→qoder alias):
    `rules_inherit_from`, `always_on_rules`, and the `skills_dir` / `forbidden_dirs` pair (top-level
    `skills` section). Second-round review rows 2 and 8.
  - qoder **skills face stays disabled** (the live config proves qoder discovers `.agents/skills`
    natively); record that reason in the host note instead of enabling it.
  - Add: `version: 2`, `expected_hosts`, per-host `kind/file/surfaces/accepts_types/filter_disabled`,
    qoder `agents_source`+`agents_target`, `skills_target` (qoder, disabled), `constraints_target`
    (qoder, **own dir `.qoder/constraints/`** — a file inside `.qoder/rules/` would be backed up and
    deleted by `rules-links` on the next sync, review M15)
  - Do **not** declare opencode `agents_target` here: `.opencode/agents` is neither tracked nor
    ignored, and its emitter only lands in T4.5, so `check-generated-tracked` would red for four
    batches (review B3). Declare it in T4.5, in the same commit as the emitter.
  - Delete: `generated_tracked` array; fold `skills-targets.json` into `hosts[]`
  - Verify: `python3 -c "import json;d=json.load(open('scripts/agent-targets.json'));assert d['version']==2 and d['hosts']"`; hosts labelled exactly `codebuddy, trae, qoder, claude, cursor, opencode`

- [x] **T0.2 Host resolution helper in `agent_common.py`**
  - File: `scripts/agent_common.py`
  - Add `load_hosts(root)`, `host_paths(host)` (derives projection paths from `surfaces`, mirroring
    upstream's FIELDS logic), and the resident-budget constants **as ruled (F1-A)**:
    `RESIDENT_HARD = 18000`, `RESIDENT_WARN = 17000`, **counted set = the instructions list only**
    (F1-A; the hubs are governed by the existing `HUB_LIMIT` = 30 000 chars). The gate also *prints*
    the total including root `AGENTS.md` (~3.8k tok) as information — never as a red threshold.
    Measured baseline 24 228 tok over the instructions list at plan time.
  - Verify: `cd scripts && python3 -c "import agent_common as a; h=a.load_hosts('..'); assert len(h)==6, len(h)"` (exit 0), then `python3 scripts/agent-links.py list` (exit 0)
  - Note: `agent-links.py list` prints the layer list, not hosts; the host count is asserted by the
    one-liner above (review M12).

- [x] **T0.3 Migrate all eight readers** (review B2 — "four" was wrong)
  - File: `scripts/agent-links.py` (**`cfg["targets"]` → host lookup; without this every gate dies
    with `KeyError`**), `rules-links.py`, `mcp-links.py`, `mcp-file-guard.py`, `skills-links.py`,
    `gate-mcp.py`, `opencode-instructions.py`, `skills-index.py`
  - Rule: the three readers that re-read `scripts/agent-targets.json` on their own must use the config
    passed in, and must return `EXIT_GUARD` (not `EXIT_OK`) when their host match set is empty —
    otherwise a rename turns them green (the vacuous-green class, review H9).
  - Verify: `pixi run agent-sync` twice → `git status --porcelain` unchanged; `pixi run gate-agents` green;
    `pixi run gate-mcp`, `rule-ref`, `gate-skills` green; planted red: rename `hosts`→`targets_v2` in a
    scratch copy → every reader exits 2 (guard), not 0.

- [x] **T0.4 `scripts/check-generated-tracked.py`** (derived paths, tracked XOR ignored)
  - File: `scripts/check-generated-tracked.py`
  - Verify: green on the real tree; **planted red**: `git add -f .qoder/rules/common-security/RULE.mdc`
    (now tracked **and** ignored) → red naming that path; `git reset -- .qoder` → green.
    (`git rm --cached` cannot work: `.qoder/` is wholly ignored and `git ls-files .qoder` is empty — review M16.)

- [x] **T0.5 `.gitignore` parity + delete `scripts/skills-targets.json`**
  - Verify: `python3 scripts/check-generated-tracked.py` green; `grep -rn "skills-targets" scripts/ pixi.toml .github/` → 0 hits
  - `ci` members: 5 → 6

- [x] **T0.6 Hub-headroom check before the registry grows**
  - Why: `agent_common.HUB_LIMIT = 30000` chars governs `AGENTS.md`; P4 (roles) and P5 (17 skills)
    both add digest rows.
  - Verify: record `wc -c AGENTS.md` before (today 15 295) and after P5; must stay ≤ 24 000. If it
    crosses, the answer is a shorter digest (pointers, not one-liners), not a raised limit — raising it
    is a decision, not a fix.

- [x] **T0.7 Card 7 deliverables: drift report + namespace doc + ownership paragraph (review H10 — was missing)**
  - File: `scripts/drift-report.py` (new), `.agents/shell/entry.md` (new), `AGENTS.md` (one paragraph)
  - Drift report: for every basename present in both `.agents/` and `PolyOrch/.agents/`, print
    `same | differs(<changed lines>)`. Naming rule: it is called **`drift-report`**, not `gate-*` —
    `ci-all` discovers `gate-*`, so calling it `gate-drift` would silently make a 19th member and break
    the 18-member roster. Visibility instead comes from `pixi run agent-links.py status` (already
    prints the layer table) plus the `ci-all` notes column, which reads the same status call.
  - entry.md: `./omnilet.sh <task>` vs `pixi run` inside `PolyOrch`; two namespaces, never mixed.
  - Verify: `pixi run drift-report` prints the table; `python3 scripts/gate-prose.py` green on the new doc;
    `grep -c "PolyOrch" .agents/shell/entry.md` ≥ 1; the drift baseline file is tracked and its first
    commit is "start of record", not a green claim.

---

## Phase P1: Rules + resident budget (the F13 payoff) — DONE 2026-12-14

> Resident 24 228 → 17 268 tok (measured by `gate-memory-budget`). Cases file 38.0k chars,
> all 35 headings preserved. `ci` 6 → 8.

- [x] **T1.1 Always-on annex into `constraints.md`**
  - File: `.agents/rules/common/constraints.md`
  - Five bottom-line rows (verify-then-stop / never weaken a gate / never hand-edit a generated layer / no batch without explicit authorization / every conclusion carries evidence), inside `BEGIN:always-on-core` markers
  - Verify: table has exactly 5 rows, indices sequential

- [x] **T1.2 `scripts/rules-lint.py`** (annex parses; layer-2 folders; gate-site count)
  - Verify: green; **planted red**: delete row 4 → red naming "annex indices not sequential"; restore

- [x] **T1.3 Split `edit-safety.md`** → resident discipline + on-demand cases
  - Files: `.agents/rules/common/edit-safety.md` (shrink to discipline + index), `.agents/rules/common/edit-safety-cases.md` (cases, verbatim)
  - Boundary rule **as ruled (F3-A — split by irreversibility cost)**: resident = the tool-selection
    tables + the ~8 rules whose violation is *unrecoverable* (batch replace without uniqueness check,
    deleting without a read, git restore/reset, history rewrite, whole-repo format drift, process kill
    by pattern, container rebuild losing tools, "resume without re-reading disk") + a 34-entry index;
    everything else moves to the cases file verbatim. Resident target ≈ 10 000 chars (≈2 500 tok).
  - Why not the old rule: measured content is 34 numbered rules = 36 877 chars with only ~16 %
    precedent narrative, so "keep discipline, move narrative" lands at ~30k and buys nothing.
  - Index shape (second-round review row 7): 34 entries — **8 point into the resident file, 26 into the
    cases file**. Stating "every entry resolves in the cases file" was self-contradictory.
  - Resident bodies may be **compressed** (headings preserved); the cases file stays verbatim. Measured
    floor: 8 verbatim rules ≈8 054 chars + tables ≈690 + index ≈2 040 → ≈10.8k, so the ≈10 000 target is
    a goal, not a gate; record the measured number and correct the budget row if it lands at 10.8k.
  - Verify: zero `### N.` heading lost (count before == after across both files); every index entry
    resolves in whichever of the two files owns it; the measured resident size is recorded.

- [x] **T1.4 `scripts/check-memory-budget.py`** (resident estimate + per-file table)
  - Counted set (must be stated in the gate's own output): the `.opencode/opencode.json` instructions
    list only (F1-A). Root `AGENTS.md` is auto-injected too but has its own `HUB_LIMIT` gate; the gate
    prints it as an information line. `.agents/AGENTS.md` is **not** injected and is not counted
    (second-round review, row 12).
  - Verify: prints the per-file table (measured at plan time: 16 instruction files = 96 912 chars = 24 228 tok;
    re-measure in the task, the figure moves with every ledger edit,
    edit-safety 45 835 B = 11 459 tok / 47 %) and the total over the counted set; the hard cap is the
    ruled cap (**F1-A**: hard 18 000 / warn 17 000 over the counted set); **planted red**: append
    20 KB to a resident rule → red naming the file; **denominator guard**: an empty instructions list
    exits 2, never "0 tok ✓".

- [x] **T1.5 Three new rules: `communication.md`, `tool-routing.md`, `platform.md`** (licence + provenance preserved)
  - Content: communication (5 clauses, conclusion-first); tool-routing (grep/LSP/codegraph/browser seat matrix + "one retrieval path per question"); platform (CEF Linux standard mode per D16, glibc wall, win/mac = wry per D18, pixi linux-64 today)
  - Verify: `gate-agents` green after `agent-sync`; qoder rule dir count grows by 3; `rule_descriptions`
    entries added for tiered hosts; the brand grep is **prose-scoped** (`license:`, `source:`, `donor:`
    exempt) so upstream attribution survives (review H7); any executable C-check the ported text claims
    is either implemented or the claim is deleted (review M23).

- [x] **T1.6 Rewrite `rules/common/agents.md`** (roster in-repo, quotas, execution gate kept)
  - Verify: no `~/.claude/agents` reference remains (`grep -rn "claude/agents" .agents/ AGENTS.md` = 0); quota table parses (consumed by T4.6)

- [x] **T1.7 `opencode.json` instructions re-cut**
  - Decision boundary: keep `status.md` + `conventions.md` resident (D23 "loaded every turn"); re-list the rule files after the split
  - Verify: `python3 scripts/opencode-instructions.py` green; `check-memory-budget` under hard cap —
    note the measured headroom is only ~900 tok (68 372 chars ≈ 17 093 tok vs the 18 000 cap), so any
    new resident file needs a matching cut in the same commit.
  - `ci` members: 6 → 8 (`gate-rules-lint`, `gate-memory-budget`)

- [x] **T1.8 Decide the always-on tier of the three new rules (qoder face)**
  - Why: qoder's `alwaysApply` tier injects bodies verbatim; three new always-on rules would add
    ~1.5k tokens to a context we just spent a batch shrinking (D23 ruling 6-A: probe before tier).
  - Verify: `tool-routing` + `communication` decision recorded in `agent-targets.json` notes with the
    measured cost; `platform` stays on-demand. Re-measure `check-memory-budget`.

---

## Phase P2: Memory layer integrity — DONE 2026-12-14

> Deviations, recorded rather than silently skipped:
> 1. **D9/D10/D12 are not voids** — the gate's `#{2,3}` census found them as `###` sub-entries, which a
>    `^## ` reading misses (the first move registered them and immediately red the duplicate check).
>    Only C5-C8 needed registration.
> 2. **T2.3 was not built**: `GATE-MEMORY` already regenerates the digest and reds on divergence
>    (proven: one deleted bullet in `AGENTS.md` -> `gate-agents` rc=1). A second reader would be a
>    duplicate gate — the class the review asked us to stop adding.

- [x] **T2.1 Register voids** in `decisions.md` (D9, D10, D12) and `conventions.md` (C5-C8) as placeholder lines tagged intentional
  - Verify: `grep -c "intentional void" .agents/memorys/*.md` = 7 (3 D + 4 C)

- [x] **T2.2 `scripts/check-numbering.py`** (continuity + voids + high-water-mark agreement)
  - Scope: continuity, high-water mark and duplicate ids are computed over the **union of the active
    ledger and its `*-archived.md` file** (second-round review row 4) — otherwise the first rotation
    makes the active file start at D26 and the gate reds on its own success.
  - Verify: green (D24 is the current high-water mark and `status.md` agrees); **planted red**: renumber `## D11:` → `## D11x:` → red naming the ghost number; restore; **denominator**: zero headings → exit 2; **rotation sanity**: with the archive present, continuity still green and an id duplicated *across* the two files reds.
  - `ci` members: 8 → 9 (`gate-numbering`)

- [x] **T2.3 (superseded — see phase note) `scripts/check-memory-index.py`** (window-aware digest completeness)
  - Rule: the digest is **windowed** (`memory-aggregate.py:31` — decisions newest 25, pitfalls 15,
    status 6) and emits a "N older entries omitted" line. The gate must accept exactly that shape:
    newest-N bullets + the omitted line. Measured: 21 real `## D` headings + 3 void placeholders + D25
    lands exactly on the window (25), so a strict per-entry rule is fine **today** and breaks the day a
    26th entry here exists — encode the window now rather than discover it at acceptance (review H5).
  - Verify: green; **planted red**: delete one *windowed* bullet → red naming the entry; add a 26th
    decisions entry → still green (the omitted line absorbs it).
  - `ci` members: 9 → 10 (`gate-memory-index`)

- [x] **T2.4 Archive rotation** for `decisions.md` / `pitfalls.md` — **ruled (F5-B): ship with firing thresholds**
  - Files: `.agents/memorys/{decisions,pitfalls}-archived.md` + a `child-refs.md` index line
  - Triggers: decisions > 60 000 chars (today 75 563 → **fires on the first commit**), pitfalls >
    40 000 (today 12 862 → later). Never renumber, never delete.
  - Blockers for the same commit (second-round review row 4):
    1. `rule-ref-lint.py`: add the archive files to **both** `MEMORY_FILES` **and** `HEADING` (a missing
       `HEADING` key is a `KeyError`), so archived citations resolve;
    2. `memory-aggregate.py` iterates every `.md` under the memorys dir and windows by file stem — the
       archive would become an **unwindowed** hub section, so exclude `*-archived.md` from the digest
       (or give it a `WINDOW` entry) and keep `check-memory-index`'s expected-section list in sync.
  - Verify: after the first rotation, `check-numbering` green, `rule-ref` green (archived ids resolve),
    the active file's newest block intact; planted red: rename an archived heading → rule-ref red.

---

## Phase P3: The remaining structural gates — DONE 2026-12-14

> 1. `gate-prose` merged `docs-links` + `promises` (Adjudication 18-B), reusing the
>    language gate's corpus. The first run found real defects (a wrong relative link in
>    `rules/README.md`, a dangling `git-workflow.md` bullet, a stale `scripts/scan-hardcode.sh`
>    reference) — fixed, not allowlisted. Ported/historical trees are exempt for the path
>    predicate (their paths are quotations), not for counts.
> 2. `check-no-parent` was re-specified: upstream forbids a submodule naming its parent; here
>    the real hazard is a machine-specific absolute path. `PolyOrch/` and `.refinfo/` are
>    declared relations and stay allowed.
> 3. `ci` 9 → 12 (three gates, not four — the prose merge removed one).

- [x] **T3.1 `scripts/gate-prose.py`** — one corpus, three predicates (Adjudication 18-B: merged)
  - Corpus + exemption classes are **reused from `scripts/language-gate.py`** (one file enumeration, one
    exemption table — two tables that must agree is exactly the failure this merge removes).
  - Predicate 1: every relative markdown link resolves (fences stripped).
  - Predicate 2: every cited in-repo path (`docs/`, `crates/`, `scripts/`, `compiler/`, `.agents/`) exists
    — covers both the `[x](path)` and the backticked `` `path` `` syntaxes in one pass.
  - Predicate 3: `N entries` / `N members` / `N skills` claims match a fact countable **without building**
    (ledger headings, `pixi.toml` `ci.depends-on` length, skill directories). `cargo test --list` is
    excluded (it compiles the CEF workspace).
  - Output labels each finding with its predicate (`[link]` / `[path]` / `[count]`) so a red is still
    attributable after the merge.
  - Verify: green; **planted red** ×3: `[x](docs/nope.md)` in README → `[link]`; cite
    `crates/nope/src/lib.rs` → `[path]`; claim "21 ci members" in `status.md` → `[count]`; **denominator**:
    zero files scanned → exit 2.

- [x] **T3.3 `scripts/check-no-parent.py`**
  - Ours: hard gate (no `PolyOrch/` paths, no parent-worktree literals in `.agents/`)
  - Submodule: report-only (we cannot fix a foreign repo; card 7)
  - Verify: green; **planted red**: add `PolyOrch/scripts/gate.sh` into a skill body → red naming the line

- [x] **T3.4 `scripts/scripts-lint.py`** (`bash -n`, `ast.parse`, orphan check)
  - Verify: green on 27+ scripts; **planted red**: break a `fi` in `mcp-launch.sh` → red naming the file; restore

- [x] **T3.5 Wire P3 gates into `ci` and regenerate `CONSTRAINTS.md`**
  - Verify: `pixi run ci` green; `pixi run ci-all` prints one table with every member
  - `ci` members: 10 → 13 (`gate-prose`, `gate-no-parent`, `gate-scripts-lint`)

---

## Phase P4: Roles + teams + agent lint + quotas — DONE 2026-12-14

> Deviations: **T4.1 model aliases were omitted** — the gateway aliases exist only in
> `.opencode/agent-model-tiers.md` and could not be probe-verified here, so no role writes a
> `model:` field (a host falls back to the session model). Recorded as an open item, not faked.
> Role `skills:` cite skills that exist today; P5 swaps in the ported ones.
> `ci` 12 → 13.

- [x] **T4.1 Verify model aliases before writing role frontmatter** (never write a model id from memory)
  - File: none modified (read-only probe of the provider's model list)
  - Verify: alias resolves via the provider's model list; record the two aliases used (premium / fast)

- [x] **T4.2 Role schema doc — `.agents/agents/README.md` with an explicit `SKIP` (review H4)**
  - Why: the ported linter scans **every** `*.md` in `.agents/agents/` and requires `name == stem`, so
    a README reds it and inflates the role count to 10.
  - Verify: schema table lists every frontmatter key `agent-lint` enforces; `agent-lint` prints
    "9 roles" with the README present; `SKIP = {"README"}` is stated in the script's docstring.

- [x] **T4.3 Nine role files**
  - `docs-governance`, `rust-engine`, `cef-container`, `compiler-ts`, `console-ts`, `build-ci`, `code-reviewer` (read-only), `evidence-critic` (read-only), `release-captain`
  - Verify: each 25-40 lines; `read_only: true` roles list no write/edit tools

- [x] **T4.4 Five team intents** (`routing`, `delivery-review`, `interface`, `design-system`, `agent-infrastructure`)
  - Verify: every member named in a team resolves to a real role file; `routing.md` classifies into four categories with no overlap

- [x] **T4.5 `scripts/agents-links.py`** + wire into `agent-links.py LAYERS`
  - Policy (same commit, second-round review row 6): `.opencode/agents/` is a host projection, so it is
    **gitignored** (consistent with `.qoder/`); `.gitignore` gains the line, and the emitted files are
    never tracked. Declare `agents_source`/`agents_target` for opencode here (moved out of T0.1).
  - Verify: `.opencode/agents/*.md` and `.qoder/agents/*.md` populated; second `agent-sync`
    byte-identical; `opencode.json` gains the agents segment without touching `model`/`plugin`/`lsp`;
    `python3 scripts/check-generated-tracked.py` green (tracked XOR ignored holds for the new path).

- [x] **T4.6 `scripts/agent-lint.py` + quota check**
  - File: `scripts/agent-lint.py` (new); quota rows read from `.agents/agents/README.md`
  - Verify: green with `README.md` present and "9 roles" printed (not 10); **planted red** ×2:
    unknown frontmatter key → red; add a 10th **real role file** → red naming the cap. Also assert the
    denominator: 0 role files → exit 2, never green (review H9).

- [x] **T4.7 `rules/common/agents.md` "Available Agents" points at the new roster**
  - Verify: `grep -c "\.agents/agents/" .agents/rules/common/agents.md` ≥ 1
  - `ci` members: 13 → 14 (`gate-agent-lint`; the quota check lives inside it)

---

## Phase P5: Skills (17 ports + 1 merge) — DONE 2026-12-14

> Ported by copy-then-adapt (mechanism kept, product content adapted), with a provenance banner.
> Deviations recorded:
> 1. **design-library ships its SKILL.md only** — the 3.7 MB CSV payload is deferred to the console
>    slice (skill marked `inoperative`, machine-visible, re-enable steps in its description).
> 2. The four console-track skills are `inoperative` with the same re-enable protocol.
> 3. Upstream ledger ids inside ported bodies (`C45`/`C53`/`PIT-246`…) were neutralised: they point at
>    another repo's history and cannot resolve here (`rule-ref` caught them on the first commit).
> 4. Roles were re-pointed at the ported skills (P4 had cited the pre-existing ones as a placeholder).

- [x] **T5.1 Port 5 core skills** — `test-driven-development`, `code-review-and-quality`, `debugging-and-error-recovery`, `expert-panel-review`, `parallel-subagent-delivery`
  - Rule: `skill-lint` check 9 is bidirectional and has **no** `--allow-missing-trigger` flag, so each
    skill lands with its TRIGGERS row in the same commit (review M13).
  - Rule (F6-A): a ported skill **cites** the resident rule it depends on (`see rules/common/testing.md`)
    instead of copying its text — one policy source, one procedure source.
  - Verify: `pixi run gate-skills` green after the rows land; brand grep is prose-scoped
    (`grep -rni "mediaservo\|visiaengine" --include=SKILL.md .agents/skills/ | grep -v "license:\|source:\|donor:"` = 0)
    so `license: MIT`, `source:` and `donor:` attribution survives (review H7).

- [x] **T5.2 Port 5 core skills** — `plan-brief`, `mechanism-porting`, `reuse-first`, `documentation-and-adrs`, `deprecation-and-migration`
  - Verify: same as T5.1

- [x] **T5.3 Port 3 core skills** — `branch-isolation-and-closeout`, `shipping-and-launch` (adapted to red-lines R1/R2/R3 in `docs/test-matrix.md`), `lsp-code-analysis`
  - Verify: same; `shipping-and-launch` cites the three red-lines by their ids, not by prose paraphrase

- [x] **T5.4 Port 4 console-track skills** — `ui-ux-review`, `ui-conformance`, `design-system`, `design-library` (status-labelled dormant)
  - Verify: registry Status column shows the label; `design-library`'s `data/` + scripts land, its test task added only if it ships code
  - If `design-library` ships scripts: add `design-tests` task and run it

- [x] **T5.5 Merge `repo-triage` into `context-engineering`**
  - Verify: `context-engineering/SKILL.md` has a "task → layer → files" section; no new skill directory; TRIGGERS has one owner for triage intents

- [x] **T5.6 TRIGGERS rows + registry regeneration**
  - Verify: `pixi run gate-skills` green (bidirectional coverage: 40 dirs ↔ owners); `SKILL.md` shows 40 rows; each new row's trigger phrase is unique (`sort | uniq -d` empty)
  - `ci` members: unchanged (14 — skills add no check member)

---

## Phase P6: MCP depth — DONE 2026-12-14

> 1. The probe is now a real handshake (`initialize` → `notifications/initialized` →
>    `tools/list` → `tools/call`) with **three** outcomes; `environment-blocked` is reported
>    separately and never counted as a pass.
> 2. **serena is live**: isolated pixi env (`no-default-feature = true`, own python 3.13),
>    pypi pin 2.1.0, launcher addressing the binary by absolute path (a GUI host PATH has no
>    `.pixi/envs`), verified with a real `tools/call`. Default env unchanged (`pixi run verify`
>    green, `serena-agent` absent from the default listing).
> 3. **playwright stays off** (F4-A) but its launcher is fixed: no unversioned install, no
>    `pkill -f`, pinned path, exit 2 with the remedy when the binary is missing.
> 4. `mcp-selftest` runs 9 items including three negative legs (absent launcher, dying
>    launcher, silent launcher).
> 5. `ci` 13 → 14 (`gate-mcp-probe`).

- [x] **T6.1 serena seat plumbing**
  - Files: `scripts/mcp-servers.json` (pypi `serena-agent == 2.1.0`), `pixi.toml` (`[feature.serena]` isolated env + `mcp-serena` task), launcher wrapper
  - Blocking detail (review M14 + second-round row 5): an explicit `[environments]` table is required,
    **and** the serena env needs `no-default-feature = true` — without it pixi implicitly includes the
    default feature, so serena re-solves rust/node/gtk3/cmake into a second env (not isolation at all).
    Shape: `default = { features = [] }`, `serena = { features = ["serena"], no-default-feature = true }`.
  - Verify (row 5): `pixi info` default-env dependency set is **identical** before and after (snapshot
    the 8 names); a `serena` env exists whose dependency count equals its own feature only;
    `pixi list | grep -c serena-agent` = 0 in default; `pixi run -e serena serena --version` = 2.1.0;
    `git diff --stat pixi.lock` explained in the batch message.

- [x] **T6.2 Seats in `.agents/mcp.json`** — `local-serena` **added/enabled**; `local-playwright` **stays disabled** (F4-A) + `agent-sync`
  - Same-commit fix (F4-A): the playwright entry points at the pinned path (`node scripts/mcp-serve.mjs
    --from scripts/mcp-servers.json --name local-playwright`); `.opencode/init-mcp-playwright.mjs` loses
    its unversioned install branch and its `pkill -f` line (review H6).
  - Verify: `pixi run mcp-status` shows serena enabled and playwright **absent** from `.agents/mcp.json`
    (the pin stays in `scripts/mcp-servers.json`); the launcher file contains no `npm install` without a
    version and no `pkill -f`; `agent-sync` idempotent; enabling later is a one-line flip.

- [x] **T6.3 `scripts/gate-mcp.py` → real handshake**
  - Outcomes: `pass` / `fail` / `environment-blocked`; a `tools/call` must return non-empty content
  - Verify: codegraph `pass`; **planted red**: point the launcher at `false` → `fail` naming the server; playwright → `environment-blocked` (recorded, not masked)

- [x] **T6.4 `mcp-selftest`** (nine acceptance items incl. negative proofs, backup/restore)
  - Verify: `pixi run mcp-selftest` prints item-level results; the playwright item says `environment-blocked` until a real green run exists

- [x] **T6.5 `tool-routing.md` seats proven live**
  - Verify: one `codegraph_explore` call and one serena `find_references` call recorded (file:line evidence) in `status.md`
  - `ci` members: 14 → 15 (`gate-mcp-probe`; `gate-mcp` keeps the start-probe leg)

---

## Phase P7: Tooling tests + linter — DONE 2026-12-14

> Ten unit files under `scripts/test_*.py` (37 tests), `ruff` limited to correctness
> (`E4/E7/E9/F`), and a watchdog task. One ruff finding was a real defect family: the
> `findings` variable in `memory-aggregate` was dead — the branch reported directly, so the
> variable only ever confused a reader. `ci` 14 → 15.

- [x] **T7.1 `ruff` + `scripts/ruff.toml`** (`select = ["E4","E7","E9","F"]`)
  - Verify: `pixi run ruff check scripts/` clean after fixes; every fix is a real defect, not a style edit

- [x] **T7.2 Test files 1-5** — `test_common`, `test_cli_behavior`, `test_agents_render`, `test_agent_lint`, `test_skills_surface`
  - Verify: `python3 -m unittest discover -s scripts -p 'test_*.py'` green

- [x] **T7.3 Test files 6-10** — `test_mcp_gate`, `test_docs_numbers`, `test_quota_gate`, `test_dual_context`, `test_mcp_browser` (browser case skips explicitly with a reason)
  - Verify: same; skip is reported as skip, never as pass

- [x] **T7.4 `scripts/tools-check.sh` + `gate-agent-tests` task**
  - Verify: green; **planted red**: introduce an always-true assertion in a gate → its test red; restore
  - `ci` members: 15 → 16 (`gate-agent-tests`)

---

## Phase P8: Commit pipeline — DONE 2026-12-14

> `commit-msg` judges the message being born (shape + memory disposition of the staged
> set); `pre-commit` keeps the generated-surface and citation legs. The type vocabulary is
> read from `development-workflow.md`, never hardcoded. An empty staged set prints
> `skipped (no staged change)` and the verdict line says `(memory: skipped)` — never a bare
> pass. History is never walked (D24-1). The hook was exercised end to end: a bad message
> is rejected with the remedy, a good one lands.

- [x] **T8.1 `scripts/commit-lint.py`** (shape **as ruled (F2-B)**; hard 120 / soft 100; trailers exempt)
  - Shape: subject must match `type(scope): summary`; the allowed type list is **read from
    `rules/common/development-workflow.md`** (single source, never hardcoded in the script); merge,
    revert, `fixup!` and `squash!` subjects skip; history is never walked (D24-1).
  - Why the prefix survives: it is already written in the rule file and 76/81 commits follow it, with
    4 recent drifts — that drift is exactly what the gate is for. Add `wip` only if the rule file lists it.
  - Verify: fixtures, not real history — a 130-char subject → red; subject 100-120 → pass; a body
    without a blank line → red; a `Signed-off-by:` trailer line > 100 → pass; one real subject that
    satisfies the ruled shape → pass.

- [x] **T8.2 `.githooks/commit-msg`**
  - Verify: `pixi run hooks-install`; a scratch commit with a bad subject is rejected and the remedy
    line names `commit-lint`; a `--no-verify` commit is recorded by the `post-commit` "ungated" marker
    (review H8 — the bypass is *not* visible in `git log` unless we write it somewhere).

- [x] **T8.3 Memory-disposition leg in `.githooks/commit-msg`** (review B4 — not `pre-commit`)
  - Why: `pre-commit` runs before the message exists; reading `.git/COMMIT_EDITMSG` there judges the
    **previous** message, and merges skip `pre-commit` entirely. `commit-msg` receives `$1` (the file)
    and `git diff --cached --name-only` still works there.
  - Empty staged set (second-round row 9): an amend or pathspec-limited commit has nothing staged, so a
    naive read passes silently. The leg must print `memory-disposition: skipped (no staged change)`
    and never a bare pass; `post-commit` records the staged-file count for the audit trail.
  - Verify: stage `scripts/x.py` without memory → commit red with remedy; add `- Memory: <path or
    entry>` to the message → pass; a bare `- Memory: none (x)` is **not** enough (reason must be ≥ 20
    chars and end with a file path or ledger id); stage a memory edit → pass; a merge commit is judged
    too (not skipped); `git commit --amend --no-edit` prints the explicit skip line.

- [x] **T8.4 `development-workflow.md`**: `- Memory:` trailer + `core.hooksPath` shadow note + **the allowed type list**
  - Rule (F2-B): the gate reads the type list from this file (`feat|fix|refactor|docs|test|chore|perf|ci`
    plus any type the rule file already legitimises); the script hardcodes nothing.
  - Budget note (second-round row 12): this file is resident and the P1 headroom is ~900 tok, so the
    type list + trailer note must cost < 300 tok — a fenced one-liner, not a paragraph.
  - Verify: the trailer string, the shadow note and a fenced type list are all present; `rule-ref-lint`
    green; `commit-lint --current` on a subject using a type outside the list → red naming the type.
  - `ci` members: unchanged (16 — both P8 legs are hooks, not members)

---

## Phase P9: Environment + supply chain + gate generation — DONE 2026-12-14

> 1. `cargo-deny` found **real** problems: two rejected licences, nine wildcard path deps and
>    four advisories. Fixed by fixing, not silencing: path deps now carry `version = "0.1.0"`,
>    the two permissive licences were allowed, and **two lock bumps cleared all four advisories**
>    (`serde_json` 1.0.157, `rustls-webpki` 0.103.17). The `ignore` list is empty — the first
>    draft registered two, then the bumps made them stale, so they were removed (a registered
>    exemption that no longer matches anything is a quiet lie).
> 2. **T9.3 was re-scoped, not skipped**: `conventions.md`'s C-checks are not self-contained
>    (`$REPLY_TEXT`, placeholders), so generating a runner from them would produce checks that
>    can only pass. Instead the one mechanically checkable convention (C2, circled digits) became
>    a `gate-prose` predicate, scoped to the agent surface this program authors — the frozen
>    whitepaper pair (D2) and ledger histories keep their symbols.
> 3. `ci.yml` now runs `pixi run ci` in both jobs (the hand-listed steps could never include the
>    new members); the file states it is documentation parity, not an enforcement face (D24-2).
> 4. Windows front door + installer are **syntax-verified only** (no Windows machine here).
>    `pixi.ps1` lives under `scripts/` because the root activation-script paths are gitignored
>    by an earlier decision — moving it keeps the file reviewable instead of machine-local.
> 5. `ci` 15 → 16 (`gate-cargo-deny`).

- [x] **T9.1 `deny.toml` + `clippy.toml` + `gate-cargo-deny` task**
  - Verify: `pixi run cargo-deny` runs and reports; `ci` gains the member (**17**)

- [x] **T9.2 Three-stage installer port + Windows front door**
  - Files (four, of which one is `.sh`): `scripts/pixi-init.sh`, `scripts/pixi.bat`, `scripts/pixi.ps1`,
    `omnilet.bat`
  - Verify: `bash -n scripts/pixi-init.sh`; `pwsh -NoProfile -Command "Get-Content scripts/pixi.ps1 | Out-Null"`
    if pwsh exists, else label **syntax-verified only**; `AGENTS.md` COMMANDS gains Windows forms.

- [x] **T9.3 `scripts/gate-gen.py` → a generated block **inside** `gate-rules-lint` (no 19th member)**
  - Scope: only the C-checks that are executable commands (C2's circled-digit ban); prose checks stay in
    `conventions.md`. Emitting it as its own `gate-*` task would make `ci-all` discover 19 members and
    break the 18-member roster and the denominator assert.
  - Verify: `python3 scripts/gate-gen.py` rewrites the block idempotently (second run → no diff); hand-editing
    the generated block then regenerating restores it **and** `gate-rules-lint` reports a red *before*
    regeneration (that is the bite proof); `ci` members stay 17.

- [x] **T9.4 `ci.yml` → one line `pixi run ci` instead of a hand-listed step subset** (review M22)
  - File: `.github/workflows/ci.yml`
  - Why: the workflow has never executed anywhere (D24 card 2), and its hand-listed steps would never
    run the 13 new gates. One command keeps `pixi.toml` the only source.
  - Verify: `grep -c "pixi run gate-agents\|pixi run rule-ref\|pixi run gate-mcp" .github/workflows/ci.yml`
    = 0; `grep -c "pixi run ci" .github/workflows/ci.yml` ≥ 2 (both jobs); the file header states the
    enforcement face is the hook + `pixi run ci-all`.

- [x] **T9.5 Record the deferred platform trigger**
  - File: `.agents/memorys/status.md` open items
  - Verify: the line names the trigger ("winmac-wry slice starts ⇒ add `win-64`/`osx-*` to `pixi.toml` platforms with wry-only deps")

---

## Phase P10: Acceptance + write-back — DONE 2026-12-14

> Fresh clone + `agent-sync` + `ci` green. The leg found two defects worth their own PITs
> (PIT-12 submodule path predicate, PIT-13 unstaged lockfile) and both were fixed before
> closing. Declared unverified: Windows entry, playwright browser leg, `ci.yml` execution.

- [x] **T10.1 `docs/agents/governance-surfaces.md`** (surface → generator → gate → truth source)
  - Verify: `pixi run gate-prose` green; every row's path exists

- [x] **T10.2 Fresh-clone simulation**
  - File: none modified (temp worktree only)
  - Verify: temp worktree + `git clean -xdf` + `pixi run agent-sync` + `pixi run ci` → green with no local state

- [x] **T10.3 `D25` decision entry + `status.md` rewrite**
  - Content: the 10 rulings (+ the review forks F1-F6 as they are ruled), measured before/after
    resident budget, `ci` 5 → **18** (not 19 — review M1), skill count 23 → 40, and the review's
    carried risks (playwright leg, Windows entry, vacuous-green denominators now gated).
  - Verify: `check-numbering` green (D25 is the new high-water mark and `status.md` says so); `gate-prose` green on the numbers claimed

- [x] **T10.4 Final sweep**
  - File: `.agents/memorys/status.md` (acceptance record) + every batch's commit message
  - Verify: `pixi run ci-all` — one table, 17 members, zero red; every member's planted-red proof recorded in its commit message; `status.md` states what is **not** verified (Windows end-to-end, playwright browser leg)

---

## Deliberately not done (recorded so nobody re-litigates)

| Item | Why | Reopen trigger |
|---|---|---|
| `weaknet-testing`, `e2e-weaknet` role | no media plane | a media/transport face appears |
| `observability-and-instrumentation` | no instrumentation consumer | HMI-Renderer / telemetry slice |
| `repo-audit` skill | overlaps `doc-audit` + `ecosystem-scan` | those two fail to cover a domain |
| Inherit `PolyOrch/.agents` | content regression + foreign upstream | PolyOrch upstream gains a richer layer than ours |
| Upstream 72/50 subject thresholds | reds 66/81 of our history | a decision to normalize commit style + rewrite history |
| Multi-platform `pixi.toml` | solver cannot resolve gtk3/CEF off Linux | winmac-wry slice starts |
| Gerrit Change-Id, python-retirement gate | different repo policy | never (foreign policy) |
