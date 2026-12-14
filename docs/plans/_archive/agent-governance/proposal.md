# Proposal: agent-governance

## What

Port the agent-governance automation layer — single-source generation, consistency gates, host adaptation, memory discipline — from the three predecessor archives (`.refinfo/VisiaEngine` primary blueprint; MediaServo + remote_control_host_computer supplemental), shaped by 15 user adjudications (11 walked 2026-11-06 + 4 expert-panel conflicts resolved same day) and one expert-panel review (5 roles, sequential track, 19 findings). Closes the scaffold gap (D1): the `.agents/` content layer landed; the toolchain that keeps it synchronized, linted, host-adapted, and CI-enforced did not. Additionally mandates a repo-wide English migration (adjudication 14-B): Chinese lives in AI sessions only.

## Why

Measured gaps in this repo today:

1. **No `scripts/` toolchain** — AGENTS.md/SKILL.md/.mcp.json are hand-copied hubs; drift is invisible until a human notices.
2. **No citation lint** — C/D/PIT references unvalidated; dangling refs are hallucination sources (predecessor-proven).
3. **Unpinned live MCP reference** — `npx -y @modelcontextprotocol/server-github` pulls npm-latest at launch; package officially deprecated.
4. **CI has no governance step** — stale generated layers can merge.
5. **Qoder rule layer absent** — primary AI entry natively discovers `.agents/skills/` + AGENTS.md (in-session proof 2026-11-06) but rule-face loading is UNVERIFIED (expert finding F16: probe first, then shape).
6. **Version literal debt forming** — CMakeLists.txt hardcodes `0.1.0` beside the Cargo.toml authority (MediaServo C43 five-literal endpoint).
7. **Language split-brain** — governance docs English, product docs Chinese; adjudication 14-B rules: repo-tracked artifacts English, session prose Chinese.

## Scope

**In scope**
- Port + neutralize the toolchain family per the VE layer architecture: dispatcher (agent-links) + six layer generators (rules-links / mcp-links / memory-aggregate / skills-index / constraints-index / mcp-file-guard) + skills-links + agents-cli + rule-ref-lint (self-test + duplicate scan built in) + skill-lint + gate-mcp + mcp-cli + configs (agent-targets.json with `optional` field semantics, skills-targets.json, mcp-servers.json) + mcp-launch.sh + agent_common.py (hub-budget check included) (1-A; F2 real-name list; F17 optional-field audit)
- opencode.json adoption NARROWED to the mcp segment only; instructions stay hand-written with an existence check on every referenced file (12-A; F1 — no instructions-layer generator exists in either blueprint)
- AGENTS.md generated marker regions + English memory digest (four ledgers, not two — Qoder reads no instructions; F12); digest budget mechanism adopted from blueprint with explicit OmniLet thresholds (F11)
- One-time surgery: D1–D20 titles AND memory-ledger bodies translated to English — per-file diff review, numbering-unchanged assertion, dangling-ref check (2-B; F10 per MS PIT-98 / rchc PIT-257)
- **Repo-wide English migration** (14-B): docs/ 17+ files translated; whitepaper gets an English primary (Chinese verbatim original preserved archived; D2 gets a dated addendum recording this user ruling — not a silent edit); AI-session prose stays Chinese; PolyOrch submodule untouched (outside repo boundary); language gate added to the check chain
- MCP single source + pin registry; DELETE server-github (3-B); disabled entries kept as placeholders
- CI governance step on BOTH jobs (rust + js): materialize activation layers then gate (4-A; 15-A); wired via direct `python3 scripts/...` paths in batch 2, switched to pixi task names in batch 4 (F5 re-sequencing)
- CMake version single-sourced from Cargo.toml + FATAL guard; one full assembly-lane re-run after the change (5-A; F7)
- Host layers: Qoder + opencode enabled. Batch 3 OPENS with a Qoder rule-face probe (in-session, per D35 discipline) whose result decides whether `.qoder/rules/` is full-set or always-on-only; always-on candidates constraints/security/edit-safety subject to measured context budget (6-A; F16; F13)
- Lightweight pre-commit hook (timed once after install; target seconds-level, recorded in status) + CONSTRAINTS.md handwritten anti-gaming + generated gate list (7-A; F18)
- pixi task surface: ci chain, ci-all sweep, mcp lifecycle tasks; **python >=3.10 added to pixi dependencies** (8-B; 13-A); serena deferred with switch-on runbook
- TRIGGERS.md intent matrix + inoperative skill-status mechanism; audit all 23 skills (9-A)
- `omnilet.sh` thin passthrough front door + PATH/proxy/TMPDIR fallbacks; one doc line separating it from pixi.sh activation helper (10-A; F15)
- Manual acceptance steps recorded in status.md (Qoder session visibility; F14)

**Out of scope**
- serena semantic-retrieval environment (deferred, documented switch; 8-B)
- Enabling CodeBuddy/Trae/claude/cursor layers (declared disabled; enable = per-host verification batch; 6-A)
- CMakePresets lane matrix, behavior-neutral packaging gates (compile-side / packaging bands)
- mdBook docs site, devcontainer, PolyOrch cross-repo memory refs
- JS package version surfaces (revisit at release-face formation)
- MS check_promises / check_docs_links ports (P2 register; F4)
- opencode instructions-layer generator (rejected 12-A)

## Layers Affected

- [x] Agent toolchain — `scripts/` (new, blueprint-real-name file set)
- [x] Config hubs — `AGENTS.md`, `SKILL.md`, `CONSTRAINTS.md` (new), `.mcp.json` (new)
- [x] Host layers — `.qoder/` (generated, gitignored; shape decided by probe), `.opencode/opencode.json` (mcp segment generated)
- [x] Build entry — `pixi.toml` (+python dep, task surface), `CMakeLists.txt`, `.github/workflows/ci.yml`
- [x] Front door — `omnilet.sh` (new), `.githooks/pre-commit` (new)
- [x] Product docs — `docs/` full English migration + whitepaper EN-primary/ZH-archived (14-B)
- [ ] Shared core / crates — untouched
- [ ] compiler/runtime/console TS sources — untouched

## Existing Specs

None — `openspec/specs/` does not exist.

## New Specs Needed

None — governance behavior documented by CONSTRAINTS.md + this plan; no SDD-bearing product module touched.

## Risks

- **Ported residue** (PIT-243) — neutralization scan as a gate, not a manual pass.
- **Generated-vs-handwritten collision** — marker regions overwrite inside BEGIN/END only; planted-red self-tests (rule-ref-lint --self-test adopted).
- **Translation surgery** — batch edits historically eat guards (MS PIT-98) and edit tools silently no-op (rchc PIT-257): every translation batch lands with per-file diff review + numbering/ref assertions (F10).
- **English migration scale** — docs/ translation is a 1–2 week doc-only track; whitepaper EN must not drift from ZH verbatim original (D2 addendum binds the pair).
- **CI latency** — two added steps × two jobs, seconds-level (accepted 4-A/15-A).
- **Hook adoption** — one-command installer + onboarding note; CI backstops un-hooked machines.

## Success Criteria

1. `pixi run ci` green including new gates, each proven able to fail via planted-red self-tests.
2. Drift experiment: edit `.agents/` without sync → hook blocks locally; hook bypassed → CI blocks (both jobs). Both red-paths proven once.
3. `./omnilet.sh <task>` ≡ `pixi run <task>` for every task; script contains no command table.
4. Qoder rule-face probe executed and its conclusion recorded BEFORE `.qoder/` shape is fixed; layer regenerates idempotently.
5. CMake configure FATALs on perturbed Cargo.toml version; assembly lane re-run green.
6. AGENTS.md digest region English, four-ledger, regenerates from memorys; hand-written regions byte-stable across syncs.
7. TRIGGERS.md covers all skills bidirectionally (lint-enforced); inoperative labels applied where audit finds no current use case.
8. Language gate: repo-tracked prose English-only (functional-CJK exemptions per blueprint practice); whitepaper ZH original archived intact; manual acceptance steps + hook timing recorded in status.md.

## References

- Adjudication record + expert-panel summary: sections below.
- Blueprints: `.refinfo/VisiaEngine/scripts/` (primary), `.refinfo/MediaServo/scripts/agents/` + CONSTRAINTS.md + pixi features, `.refinfo/remote_control_host_computer/repo.sh` + agent-targets v2 + expert-panel-review SKILL (methodology source for this review).
- Key predecessor evidence: VE D35/D44/D47/D49/D57, PIT-84/96/99; rchc PIT-243/244/250/256/257, D19/D20/D23; MS C43, PIT-98.
- In-session verification 2026-11-06: Qoder native skills discovery + AGENTS.md injection; VE agent-links.py architecture read (dispatcher + six layers, hub-budget call at L58–61).

## Expert Panel Review (2026-11-06 — 5 roles, sequential track)

**19 findings: CRITICAL 0 / HIGH 4 / MEDIUM 9 / LOW 6.** All four HIGH items resolved into the scope above: F5 (batch re-sequencing — CI direct-path wiring moves to batch 2, task-name switch to batch 4), F1 (opencode narrowing, adjudicated 12-A), F16 (probe-first Qoder rule face), F9 (English boundary, adjudicated 14-B — user chose full-repo migration over the panel's governance-only recommendation). MEDIUM/LOW items absorbed as task-card notes: python source (13-A), cmake re-run (F7), translation protocol (F10), digest budget + four ledgers (F11/F12), always-on measurement (F13), manual acceptance (F14), optional-field audit (F17), hook timing (F18), real-name file list (F2), front-door/pixi.sh note (F15), .skill_id non-blocking (F3), P2 register (F4), both-jobs CI (15-A/F8), disclosure of the proposal.md write anomaly (F19 — tool reported failure, file had landed; disclosed in-session).

## Adjudication Record (user-adjudicated one by one, 2026-11-06)

| # | Point | Decision | One-line note |
|---|-------|----------|---------------|
| 1 | Toolchain port scope | A | Full family, item-by-item neutralization |
| 2 | Memory digest language | B | All English; new-entry English titles + one-time D1–D20 surgery (later widened by 14-B to full bodies) |
| 3 | server-github disposal | B | Delete; disabled entries stay as placeholders |
| 4 | Governance in CI | A | Materialize activation layers first, then gate |
| 5 | CMake version single source | A | Read Cargo.toml + FATAL guard |
| 6 | Host layer scope | A | Qoder + opencode enabled; others disabled placeholders |
| 7 | Hook + red-line page | A | Lightweight pre-commit + CONSTRAINTS.md |
| 8 | pixi task surface | B | ci chain + ci-all + mcp tasks; serena deferred |
| 9 | Skill matrix + status | A | TRIGGERS.md + inoperative mechanism |
| 10 | Front door | A | Thin passthrough omnilet.sh |
| 11 | Landing form | A | This plan, ~5 batches, parallel to mainline |
| 12 | opencode instructions face | A | Narrow: mcp segment generated; instructions hand-written + existence check (no blueprint generator exists) |
| 13 | Python source | A | pixi gains python >=3.10; no reliance on system interpreters (no fallback chain per 10-A) |
| 14 | English boundary | B | FULL-REPO English migration; Chinese lives in AI sessions only; whitepaper EN-primary/ZH-archived with D2 addendum; PolyOrch submodule untouched |
| 15 | CI step placement | A | Both rust and js jobs carry the governance step |

Deferred / explicitly open (not silently dropped): serena environment (8-B); CodeBuddy/Trae/claude/cursor enablement (6-A); CMakePresets lanes + packaging gates, mdBook site, devcontainer, PolyOrch cross-repo memory refs, JS version surfaces, check_promises/check_docs_links ports (P2 register, each re-adjudicated when its surface lands).

## Batch Skeleton (post-review, re-sequenced per F5)

1. **Port + neutralize** — blueprint-real-name file set, brand-needle gate, agent-targets/skills-targets declarations (optional-field audit), first local run (gates expected RED until batch 2 builds the sources).
2. **Sources live + stop-the-bleeding** — `.agents/mcp.json` single source + pin registry + server-github deletion; AGENTS.md markers + English digest (four ledgers); D1–D20 + ledger bodies translation surgery (diff/assertion protocol; split per-ledger/per-half review cards); CMake version source + assembly re-run; CI governance steps on BOTH jobs via direct python3 paths WITH the pixi python dependency landing here (13-A has no window period); gates turn GREEN here.
3. **Hosts + commit gate** — Qoder rule-face PROBE first, then `.qoder/` shape (always-on three subject to measured budget); opencode mcp-segment adoption; pre-commit installer (timed); CONSTRAINTS.md + generated gate list.
4. **Task surface + front door** — pixi ci chain / ci-all / mcp tasks (python dependency landed in batch 2); CI switches to task names; omnilet.sh + fallbacks; AGENTS.md COMMANDS unified through the front door.
5. **Skill audit + English migration + closeout** — TRIGGERS.md + inoperative labels; docs/ full English migration (whitepaper EN-primary/ZH-archived, D2 addendum); language gate; decisions/pitfalls/status write-back; manual acceptance record.

Batches are independently stoppable; the compile-side mainline preempts at any batch boundary.
