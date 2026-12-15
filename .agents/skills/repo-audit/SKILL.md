---
name: repo-audit
description: "Gates-first whole-repo engineering scan: verifies every surface has an enforcement owner, then spends judgment only where no gate exists — scripts hygiene, repo-structure drift, test orphan detection, the gate census, and a per-domain increment table. Use when asking 'what is unhealthy across this whole repo', 'which surfaces have no gate', 'what should the next round clean up', or before a release/handoff sweep."
type: process
notes: "does NOT re-do ecosystem-scan / doc-audit / ponytail-audit; hands those domains off"
---

# repo-audit — Gates-First Whole-Repo Engineering Scan

> The governing principle is **gates-first**: this repo runs a full gate chain
> (`pixi run ci` / `ci-all`, 16 check tasks). The scan never re-checks by hand what a gate already
> proves. It (a) verifies every surface HAS an enforcement owner, (b) runs gap checks where none
> exists, (c) spends deep analysis only where judgement is needed.

## The boundary (read this before anything else)

This skill is the *generalist* scan. Three neighbours own specialised domains, and repo-audit
**hands those domains off instead of duplicating them**:

| Domain | Owner | repo-audit's role |
|--------|-------|-------------------|
| the `.agents/` governance tree (skills/rules/MCP quality) + community adoption candidates | `ecosystem-scan` | hand off; do not re-score skills |
| the documentation corpus (consistency, gaps, archaeology, doc↔code drift) | `doc-audit` | hand off; do not re-read the docs set |
| code quality: bugs, security holes, bloat, what to delete | `ponytail-audit` | hand off; do not re-read the source |
| **everything else**: scripts hygiene, structure drift, test orphans, the gate census, per-domain increment table | **repo-audit** | this is the void it fills |

If you find yourself re-reading a file to judge its prose or its code, you are in the wrong skill.

## Trigger conditions

- "What is unhealthy across the whole repo?"
- "Which surfaces have no gate?" / "what should the next round clean up?"
- Before a release or handoff sweep, to confirm no surface is silently unowned.
- After a large structural change, to find orphans and drift.

## The domains, and who already enforces them

Read `pixi.toml` `[tasks]` for the live gate census — never quote a gate count from memory. The
standing set today is the `gate-*` family plus `language-gate`, `rule-ref`, `gate-memory-budget`.

| # | Domain | Surface | Enforcement owner | What the scan ADDS (only if no gate) |
|---|--------|---------|-------------------|--------------------------------------|
| 1 | governance | `.agents/{skills,rules,agents,teams}` | `gate-skills`, `gate-agents`, `gate-agent-lint`, `gate-rules-lint` | hand off to `ecosystem-scan` |
| 2 | scripts | `scripts/` | `gate-scripts-lint` (syntax/ast) | **orphan detection**: a script no pixi task, gate or doc references |
| 3 | docs | `docs/` | `gate-prose`, `language-gate`, `gate-numbering` | hand off to `doc-audit` |
| 4 | structure | repo tree | none | `AGENTS.md` STRUCTURE tree vs `ls` drift; unexpected top-level dirs; territory ownership (`target/`, `cmake-build/`, `node_modules/`) |
| 5 | tests | `crates/*`, `compiler/`, `runtime/` | `gate-agent-tests`, the suite itself | **orphaned tests**: a test file nobody runs; a suite green but not wired into a gate |
| 6 | naming | files, tasks | partial (`gate-numbering`) | case-collision, kebab-case adherence, mixed line endings, task-name style |
| 7 | gates | `pixi.toml` | the gates themselves | **the census**: is every declared gate reachable from `ci`? is any gate green-but-never-biting? |
| 8 | build | `cmake/`, `cmake-build/`, PolyOrch | `ci`'s cmake leg | submodule pin drift, build-dir pollution |
| 9 | workspaces | `crates/*/Cargo.toml`, `compiler/package.json` etc. | `gate-cargo-deny`, the build | a workspace member added but not tested; a stale lockfile |
| 10 | memory | `.agents/memorys/` | `gate-memory-budget`, `gate-numbering`, `rule-ref` | stale status claims vs git; open items whose trigger has passed |

**Reading the table**: if the enforcement owner is green, that domain's *mechanical* health is
proven — do not re-audit it. The scan's local value concentrates in domains 2, 4, 5, 6, 7 (thin or no
gate coverage) and the judgement checks in 8, 9, 10.

## Two tiers

### Quick scan (default, < 1 min)

1. `pixi run ci-all` — the gate census. Every `gate-*` needs an owner and a green line.
2. For each of domains 2, 4, 5, 6, 7 run its one gap check (below).
3. Emit a one-screen verdict: green count, findings by domain, ranked.

### Full scan (multi-minute)

Quick scan, plus 8-10 deep items and the increment table. Use when the user asks for "the whole
picture" or before a release.

## Gap checks (the ones no gate does)

```bash
# domain 2 — orphaned scripts: in scripts/ but named by no pixi task, gate, or doc
for f in scripts/*.py scripts/*.mjs scripts/*.sh; do
  n=$(basename "$f"); grep -rq "$n" pixi.toml .agents docs 2>/dev/null || echo "ORPHAN $f"
done

# domain 4 — structure drift: AGENTS.md STRUCTURE tree vs reality
ls -d */ | sort   # compare against the tree block in AGENTS.md

# domain 5 — test files nobody runs
find crates compiler -name "*.test.ts" -o -name "*_test.rs" | while read f; do
  grep -rq "$(basename "$f")" pixi.toml .github 2>/dev/null || echo "UNWIRED $f"
done

# domain 6 — case collisions + line endings
find . -path ./target -prune -o -path ./node_modules -prune -o -type f -print | sort | uniq -di
grep -rIl $'\r' --include="*.rs" --include="*.ts" crates compiler | head

# domain 7 — every gate reachable and biting
pixi task list | grep '^gate-'
grep -oE "gate-[a-z-]+" pixi.toml | sort -u   # cross-check against the ci depends-on list
```

A check that never matches is a permanently green false gate — run each once against a known-positive
before trusting it (this repo's own rule).

## Synthesis

Rank findings by **blast radius**, not by domain order: a surface with no owner and a live risk
first, a cosmetic naming issue last. Every finding carries `file:line` or a reproducible command.

Output shape:

```markdown
# repo-audit — <date> (Quick | Full)

## Gates (the census)
<N> check tasks, all green / <M> red — list the red ones

## Findings by domain
| Domain | Finding | Evidence | Severity |

## Handed off
- .agents/ quality → ecosystem-scan (unchanged since <date>)
- docs corpus → doc-audit (unchanged since <date>)
- code quality → ponytail-audit (unchanged since <date>)

## Increment table (candidates, not a schedule)
| Candidate | Domain | Why now | Cost |
```

The handoff section is not filler: it is how the reader knows the specialised domains were *not*
skipped, only owned elsewhere.

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "I'll manually re-check what the gates check" | That is the one thing gates-first forbids. Read the gate output. |
| "I'll also re-review the code quality" | That is `ponytail-audit`. Hand off. |
| "I'll re-read the docs to be thorough" | That is `doc-audit`. Hand off. |
| "The gate is green so the domain is fine" | Green proves the mechanical check; the judgement checks in 2/4/5/6/7 are exactly what green does not cover. |
| "I'll quote 16 gates from memory" | Read `pixi.toml`. A stale count is the drift this scan exists to find. |
| "Orphan scripts are harmless" | An orphan is a script nobody runs and nobody maintains. It rots silently. |

## Red Flags

- Re-running by hand what `ci-all` already printed.
- A finding with no evidence (`file:line` or a command).
- A gate count quoted from memory rather than read from `pixi.toml`.
- The handoff section listing a domain as "checked" rather than "owned elsewhere".
- Findings ranked by domain order instead of blast radius.
- A gap check that was never proven to bite.

## Verification (evidence)

- `pixi run ci-all` output, quoted, with the red row named if any.
- Each gap check's real output, including the "no orphans" case (an empty result is evidence too).
- Every finding has `file:line` or a command that reproduces it.
- The handoff section names the three specialised owners.

## Relations

| Skill | Boundary |
|-------|----------|
| `ecosystem-scan` | owns the `.agents/` governance tree and community adoption; repo-audit hands that domain over |
| `doc-audit` | owns the docs corpus; repo-audit hands it over |
| `ponytail-audit` | owns code quality; repo-audit hands it over |
| `ci-cd-automation` | owns the pipeline mechanics; repo-audit only checks reachability |
| `repo-triage` | routes one task to a layer; repo-audit surveys the whole repo |
| `documentation-and-adrs` | records what the scan decides to act on |
