# Panel review — agent-governance-parity (GOV-PARITY)

**Date**: 2026-12-14 · **Method**: five independent read-only reviewers, no shared state, no
cross-talk (evidence critic, feasibility/senior engineer, consistency, security & risk,
simplicity). Each wrote its own view; nothing was edited by a reviewer.

**Verification discipline**: a reviewer report is a *claim*. Every load-bearing finding below was
re-run by the orchestrator against the disk; the `V` column says whether it survived:
`✔` confirmed · `✘` wrong as written · `?` unverifiable from the working tree.
Findings marked `✘` are kept in the table on purpose (they show where a reviewer overreached).

---

## 1. Blockers — the plan cannot close as written

| # | Finding | Evidence (re-verified) | V | Fix |
|---|---|---|---|---|
| B1 | `ci-all` discovers only `^gate-|^rule-ref$|^language-gate$`; 11-13 of the planned members are named `docs-links`, `numbering`, `promises`, `memory-index`, `memory-budget`, `no-parent`, `scripts-lint`, `rules-lint`, `agent-lint`, `check-generated`, `agent-tests`, `cargo-deny`, `mcp-probe` → invisible. Acceptance "18 members, one table" is false by construction. Found independently by three panels. | `scripts/ci-all.sh:19` | ✔ | Rename every check task `gate-*` (cheapest, zero code) **and** add a denominator assert: discovered set == `pixi.toml` `ci.depends-on` set, exit 2 on mismatch. |
| B2 | v2 migration touches **8 readers**, not 4. The dispatcher itself dies: `cfg["targets"]` raises `KeyError` the moment the key becomes `hosts`. Three more readers go **vacuously green** instead of crashing (they re-read the config and `.get("targets", [])` → no match → skip → ✓). | `agent-links.py:52`; `mcp-file-guard.py:101`; `gate-mcp.py:72`; `opencode-instructions.py:27` | ✔ | Migrate all eight; delete the two independent config re-reads; every reader returns `EXIT_GUARD` (not `EXIT_OK`) on zero matches. |
| B3 | P0 cannot close: T0.1 declares an opencode `agents_target`, T0.4 derives it, but `.opencode/agents` is neither tracked nor ignored and the emitter only arrives in T4.5 → `check_generated_tracked` red for four batches. | `git check-ignore .opencode/agents` → not ignored; `git ls-files .opencode/agents` → empty | ✔ | Move the opencode `agents_target` declaration into T4.5 (same commit as its emitter), or make the checker skip surfaces with no registered emitter. |
| B4 | The memory-disposition leg is specified for `pre-commit`, where the commit message does not exist. Git order is pre-commit → prepare-commit-msg → commit-msg; reading `.git/COMMIT_EDITMSG` in pre-commit judges the *previous* message → silent false pass. Merges skip pre-commit entirely. Found by two panels. | `design.md:142`; `tasks.md:265`; git hook order | ✔ | Move the trailer check into `.githooks/commit-msg` (`$1` = message file); keep only the generated-surface check in `pre-commit`. |

## 2. High — wrong content, wrong arithmetic, or a ruled item with no task

| # | Finding | Evidence | V | Fix |
|---|---|---|---|---|
| H1 | **Budget target is unreachable by its own numbers.** 16 instruction files = 96 912 chars ≈ 24 228 tok (edit-safety 45 835 B = 11 459 tok, 47 %). Split to ≤12 000 chars → 15 769 tok; adding the three ruled-in rules (6 768 chars ≈ 1 692 tok) → **17 461 tok > 16 000 hard cap**. Root `AGENTS.md` (~3.8k tok) is auto-injected but never counted. | measured over `.opencode/opencode.json` list; upstream rule sizes | ✔ | Fork F1 below. Must also state the counted set (instructions + root `AGENTS.md` + `.agents/AGENTS.md`). |
| H2 | **The `type(scope):` requirement is my invention**, not upstream's mechanism (upstream checks subject length + body shape only). 5/81 subjects violate it, including the last 4 commits → T8.1's own verify fails. | `git log --format=%s`; `ms_rtc/scripts/commit-lint.sh:41-100` | ✔ | Fork F2 below. |
| H3 | **The `edit-safety` split rubric contradicts the size ceiling**: 34 numbered rules = 36 877 chars; precedent/source/blocking lines are only 16 %. "Resident keeps pre-edit discipline, cases keep narrative" lands at ~30k, not 12k. | `.agents/rules/common/edit-safety.md` (headings + measured bytes) | ✔ | Fork F3 below. |
| H4 | Ported `agent_lint` lints **every** `*.md` in `.agents/agents/` and requires `name == stem` → the planned `README.md` reds it, and "9 roles" becomes 10 files. | upstream `agent_lint.py:57,68`; `tasks.md:171-185` | ✔ | Put the role schema in `docs/agents/role-schema.md`, or add an explicit `SKIP={"README"}` and count roles from the same set. |
| H5 | `check-memory-index` as specified reds at acceptance: the digest is **windowed** (`WINDOW={"decisions":25}`), and voids (T2.1) + D25 (T10.3) push decisions to 26 → `D1` is replaced by an "omitted" line. | `memory-aggregate.py:31,58-60`; 22 `## D` entries today | ✔ | Gate must encode the window (newest N + the omitted line) and parse with a strict `^## (D|C|PIT-)` regex. |
| H6 | Enabling playwright as-is routes **around the pin**: the launcher runs an unversioned `pnpm/npm add` when the binary is missing, and carries `pkill -f 'ms-playwright/mcp-chrome'` (our own rule-16 self-kill pattern). | `.opencode/init-mcp-playwright.mjs:21-23,31`; pin lives only in `scripts/mcp-servers.json` | ✔ | Fork F4 below (enable-with-fixes vs keep disabled). |
| H7 | **"Licence attribution must not be stripped."** Ported skills carry `license: MIT` + `metadata.donor: obra/superpowers@v6.4.2` + `source: mediaservo`; `design-library` ships its own MIT LICENSE. My T5.1 verify ("grep mediaservo = 0") would delete exactly that. | upstream skill frontmatter; `design-library/LICENSE` | ✔ | Scope the brand grep to prose, preserve `license:`/`source:`/`donor:`, add `THIRD-PARTY-NOTICES`. |
| H8 | **The commit gate cannot protect itself** and the bypass is not visible: `.githooks/pre-commit` is tracked and executed from the working tree (a commit editing it passes), `--no-verify` leaves no record, and a fresh clone has no hook until `hooks-install` runs. | `.githooks/pre-commit`; `pixi.toml:37`; `tasks.md:262` claims "visible in git log" | ✔ | Either implement a gated-marker (`post-commit` records "ungated") or delete the visibility claim; add a warning when a commit touches `.githooks/`/`scripts/gate*`. |
| H9 | **Vacuous-green class** in the ported gates: `agent_lint` is green on a missing directory, `check_numbering` prints `D0` and passes on an empty match, `check_generated_tracked` passes when zero paths derive, `check_docs_links` passes with zero files, `scripts_lint` orphans are warn-only. | upstream sources, docstrings | ✔ | Every gate asserts a denominator (roles == 9, headings ≥ N, derived paths ⊇ expected) and exits 2 at zero. |
| H10 | **Card 7 has no task at all**: drift report, `.agents/shell/entry.md`, and the `AGENTS.md` ownership paragraph are ruled (7-A) and appear in design/analysis, but no T-task implements them. | `rulings.md:16` vs `tasks.md` | ✔ | Add one task (drift report + `drift`/`gate-drift` task + entry.md + AGENTS.md paragraph). |
| H11 | Card 7's "430 lines behind" is a diff-side count, not a net delta: files are 472 / 344 / 152 lines (Δ128 vs PolyOrch, Δ320 vs upstream). | `wc -l` | ✔ | Rewrite as "128 lines ahead of the submodule, 320 ahead of upstream". |

## 3. Medium / Low — documentation drift, one round each

| # | Finding | V | Fix |
|---|---|---|---|
| M1 | `ci` stated as 19 in T10.3 while every other surface says 18 (and T10.3's number would be re-read by `check-promises` → self-red). | ✔ | 18 everywhere; trajectory 5→6→8→10→14→15→16→17→18. |
| M2 | Skill ports: `analysis.md` §4/§5 say 18; rulings/proposal/design/tasks/status say 17 (21 − 1 merged − 3 declined). | ✔ | 17 (13 + 4 dormant inside the 17). |
| M3 | Design's gate diagram lists `commit-lint` (hook-only) and omits `mcp-probe`. | ✔ | Diagram lists the 13 ci members; `commit-lint` is a hook. |
| M4 | `scripts/` = 23 files (not 27); zero `test_*.py` → "23 of 23 untested", not "25 of 27". | ✔ | Superseded: the 25/27 claim was already corrected to 23; keep the number honest in proposal too. |
| M5 | Exit-code contract is 0/1/2 **plus 3 = internal error** in `rule-ref-lint.py` and `skill-lint.py`; design claims a clean 0/1/2 convention "kept". | ✔ | State the real contract. |
| M6 | Foreign ids cited unqualified: `D202` (MediaServo) and `PIT-19` (VisiaEngine). This repo has D1-D24 (voids D9/D10/D12) and PIT-1..PIT-9. | ✔ | Namespace them (`MediaServo D202`, `VisiaEngine PIT-19`). |
| M7 | `R51` (model tiers) is wrong: `.opencode/agent-model-tiers.md` exists (11 226 B). Gap is per-role `model:` only. | ✔ | Reclassify. |
| M8 | `R48` says conda pin; upstream is **pypi** (`[feature.serena.pypi-dependencies]`). | ✔ | Fix wording. |
| M9 | Schema v1 described as `targets{}`; it is `targets[]` (array). | ✔ | Fix. |
| M10 | `R3` conflates ms_rtc's qoder surfaces (`rules+agents+skills+constraints`) with MediaServo's (`agents+skills+constraints`). | ✔ | Fix per source. |
| M11 | TRIGGERS rows: 28 (data) / 26 upstream, not 30/28 (raw `|` lines include header+separator). | ✔ | Fix both citations. |
| M12 | `T0.2` verify is a literal `python3 -c "..."` placeholder; 4 tasks (T4.1, T10.2, T10.4, T4.6) have no `File:` line; T9.5 numbered before T9.4; T9.2 says "three shell scripts" while listing four files. | ✔ | Rewrite the verify; add File lines; renumber. |
| M13 | `--allow-missing-trigger` does not exist in `skill-lint.py` (only `--skills/--registry/--boundary/--self-test`), so T5.1's fallback is imaginary; skills must land with their TRIGGERS rows in the same commit. | ✔ | Drop the flag; state the same-commit rule. |
| M14 | The serena seat needs an `[environments]` table: a bare `[feature.serena]` either errors `environment 'serena' not found` or folds into the default solve (the opposite of isolation). | ✔ | Add explicit `[environments]` + `default`; verify default env unchanged; note the `pixi.lock` re-solve. |
| M15 | The qoder `constraints_target` collides with `rules-links`, which owns `.qoder/rules` and **backs up/deletes** unknown entries on sync. | ✔ | Give the constraints face its own dir (`.qoder/constraints/`) or add a `reserved` allowance. |
| M16 | T0.4's planted red is impossible: `.qoder` is wholly gitignored, `git ls-files .qoder` = 0, so `git rm --cached` fails. | ✔ | Use `git add -f <path>` (tracked **and** ignored) → red; then `git reset --`. |
| M17 | T2.4 rotation can never fire: trigger 120 000 chars vs `decisions.md` 75 563 / `pitfalls.md` 12 862, and neither ledger is resident → zero token saving. It is also ruled by **no card** (R52 never reached a card). | ✔ | Fork F5. |
| M18 | T3.2's "N tests" predicate via `cargo test --list` would compile the whole workspace (CEF) inside a prose gate — not viable in `ci`. | ✔ | Restrict predicate 2 to ledger headings + `ci` member counts + doc row counts. |
| M19 | The three new gates' names (`docs-links`, `promises`) duplicate one predicate over one corpus (path existence) in two syntaxes; `skill-lint` check 6 and `language-gate` already implement parts. | ✔ | Merge into one `gate-prose` (keeps both syntaxes; one member). |
| M20 | `status.md` header anchor is stale ("Generated 2026-10-20 … master (072a12b)" vs HEAD `cbd33ef`); declined items `gate-shell`, `msrv-deploy-verify`, `.devcontainer` appear in analysis but in neither out-of-scope nor the final decline table. | ✔ | Refresh anchor; add the two decline rows. |
| M21 | `rulings.md` records chosen letters only; C1 wants per-option pros/cons/sources/impact/recommendation in the durable artifact. The comparisons exist only in the session transcript. | ✔ | Attach a one-line C1 comparison per card, or state where it is archived. |
| M22 | `T9.5` ci.yml hand-parity is the wrong shape: one line `pixi run ci` is the single-source fix; and `docs/agents/governance-surfaces.md` restates a fourth time what CONSTRAINTS.md already generates. | ✔ | Replace T9.5 with the one-liner; keep the surfaces doc only if it links rather than restates. |
| M23 | `gate-gen` (T9.3) would generate ~5 executable lines (C2's grep; C4 already covered by `language-gate`; C1/C3/C9 are prose). | ✔ | Keep only if it also removes the retyped-C2 duplication; otherwise defer. |

## 4. Where the panels disagree (kept, not smoothed)

| Question | Security panel | Simplicity panel | Ruling on record |
|---|---|---|---|
| Playwright seat | **Keep disabled** — no consumer yet; browser = injection/exfil channel; launcher unpinned | Not addressed | Card 9 = **A, enabled** |
| Skill breadth | Not addressed | Port **5**, defer 12 (dormant/no trigger) | Card 5 = **A, 17 ports** |
| Role layer timing | — | Collapse P0+P4, defer the whole role layer (no consumer until subagents are used) | Card 1 = **A** |
| Archive rotation | — | Defer (cannot fire) | was unruled at review time; **later ruled F5-B** (firing thresholds) |
| Gate count | — | Cut to 12 tasks / 2 batches | Cards 2/3/4/6/10 = A/B |

The panels were not asked to re-litigate rulings, and I am not applying their scope cuts
silently. Where a panel's fact changes a ruling's premise (playwright pinning, cut(9-A);
skill dormancy, cut(5-A)), the fork is put back to the user below.

## 5. Forks this review created — **all six ruled 2026-12-14** (see `rulings.md` §Review forks)

| Fork | Question | Why it is a fork |
|---|---|---|
| F1 | Resident budget: measured 17.5k after the ruled scope vs the 16k cap | either raise the cap honestly or cut more resident content |
| F2 | Commit message gate: keep my invented `type(scope):` rule, soften it to a warning, or port upstream's length+body only | 5/81 existing subjects violate the prefix |
| F3 | `edit-safety` split boundary | the stated rubric cannot reach the stated ceiling |
| F4 | Playwright seat: enable with a pinned launcher + origin allowlist, or keep disabled until the console slice | card 9-A predates the unpinned-launcher and injection-channel facts |
| F5 | Archive rotation: cut, ship with a cap that can fire (e.g. 60k), or defer with a trigger | it is unruled and currently inert |
| F6 | Skill breadth: keep 17, trim to 10, or trim to 5 | 12 of 17 have no trigger surface in this repo today |

## 6. What is already being fixed without a ruling (mechanical, no scope change)

B1 naming + denominator, B2 all eight readers, B3 emitter-with-declaration, B4 hook relocation,
H4 role-schema file location, H5 window-aware index gate, H7 licence preservation, H9 denominators,
H10 card-7 task, H11 wording, plus every M-item except M17/M19/M22/M23 — those four are recorded
as forks/shape choices, and the second-round review found M18 and M19 still open. Current state:
M17 and M22 were ruled/applied (F5-B, ci.yml one-liner); M18 was applied in the second fix round
(`cargo test --list` removed from the prose gate); M19 (merge `docs-links` + `promises` into one
`gate-prose`) is **still open** — both gates stay separate until it is ruled. Net: the plan's task count and member count change; the *scope*
the user ruled does not.
