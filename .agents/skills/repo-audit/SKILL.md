---
name: repo-audit
description: "Whole-repo engineering audit across 12 domains (skills, rules, MCP, scripts, docs, tests, structure, naming, gates, build, workspaces, memory) + governance inventory (2D nine-asset, 3D increment table) + external scan for adoptable skills/rules/MCP and practices. Two-tier Quick/Full, scoring, security gate. Use for whole-repo health, which surfaces lack gates, what to clean up next, auditing .agents, finding new skills, or before a release/handoff."
type: process
notes: "owns the former ecosystem-scan territory; does NOT re-do doc-audit / ponytail-audit; hands those domains off"
---

# repo-audit — Gates-First Whole-Repo Audit + Ecosystem Scan

> Two-tier scan (Quick daily / Full deep) across this repo's **12 engineering domains**,
> with quality scoring, a security-audit gate, and the **2D/3D governance inventory**.
> Governing principle: **gates-first** — this repo runs its full chain through `pixi run ci`
> / `pixi run ci-all` (read `pixi.toml` for the live member count; never quote it from memory).
> The scan never re-checks by hand what a gate already proves. It (a) verifies every surface
> HAS an enforcement owner, (b) runs gap checks where none exists, (c) spends judgment only
> where judgment is needed.

## Trigger conditions

- "What is unhealthy across the whole repo?" / "Which surfaces have no gate?"
- "What should the next round clean up?" / before a release or handoff sweep.
- "Optimize agents" / "audit .agents/" / "scan ecosystem" / "find new skills".
- `/repo-audit`, `/repo-audit quick`, `/repo-audit full`, `/repo-audit report`.

Use `repo-triage` to locate ONE ambiguous task's layer/files; use this skill for whole-repo
health. Use `doc-audit` for deep doc/decision consistency and `ponytail-audit` for deep code
quality — do not duplicate those domains.

## Boundary (read before anything else)

| Domain | Owner | repo-audit's role |
|---|---|---|
| whole-repo engineering health + `.agents/` governance + external adoption scan | **repo-audit** | this is the void it fills |
| documentation corpus depth (consistency, gaps, archaeology, doc↔code drift) | `doc-audit` | hand off; do not re-read the docs set |
| code quality: bugs, security holes, bloat, what to delete | `ponytail-audit` | hand off; do not re-read the source |

If you are re-reading a file to judge prose or code quality, you are in the wrong skill.

## The 12 domains and their enforcement owners

Read `pixi.toml` `[tasks]` for the live gate census. The standing owner set includes the
`gate-*` family, `language-gate`, `rule-ref`, and `gate-memory-budget`.

| # | Domain | Surface | Enforcement owner | What the scan adds (only if no gate) |
|---|--------|---------|-------------------|----------------------------------------|
| 1 | skills | `.agents/skills/` | `gate-skills` (skill-lint), `gate-agents` (registry/index) | duplicate detection, dead routing, retirement candidates |
| 2 | rules | `.agents/rules/` | `gate-rules-lint`, `rule-ref`, `gate-agents` (`GATE-RULES`) | semantic dedup, runnable-command checks, stale prose |
| 3 | MCP | `.agents/mcp.json`, `scripts/mcp-servers.json` | `gate-mcp`, `gate-mcp-probe`, `gate-agents` (`GATE-MCP-LINKS`) | launcher portability, pin vs installed drift, permission scope |
| 4 | scripts | `scripts/` | `gate-scripts-lint` (parse/orphans), `gate-agent-tests` | true orphan detection (excluding discovered tests), duplicated logic, EOL |
| 5 | docs | `docs/` | `gate-prose`, `language-gate`, `gate-numbering` | hand off deep doc consistency to `doc-audit` |
| 6 | tests | `crates/*`, `compiler/`, `runtime/`, `console/`, `packages/`, `scripts/test_*.py` | `gate-agent-tests`, `cargo test --workspace && pnpm -r test` | orphaned tests, suite not wired into a runner/gate |
| 7 | structure | repo tree | none | `AGENTS.md` STRUCTURE block vs `git ls-files` top-level drift, root pollution |
| 8 | naming | files, tasks, branches | partial (`gate-numbering`) | case-collision scan, task naming style, mixed line endings |
| 9 | gates | `pixi.toml` | the gates themselves | census: every declared gate reachable from `ci`; green-but-never-biting |
| 10 | build | `cmake/`, `cmake-build/`, `PolyOrch` | `ci`'s cmake lane | submodule pin drift, build-dir pollution |
| 11 | workspaces | `crates/*/Cargo.toml`, TS workspace manifests | `gate-cargo-deny`, the build/test tasks | member added but not tested; stale lockfile |
| 12 | memory | `.agents/memorys/` | `gate-memory-budget`, `gate-numbering`, `rule-ref`, ledger gates | stale status claims vs git, open items whose trigger passed |

**Reading the table**: when the enforcement owner is green, that domain's mechanical health
is proven — do not re-audit it. The scan's local value concentrates in domains 4, 7, 8, 9
and the judgment checks in 1, 2, 3, 6, 10, 11, 12. A domain whose enforcement owner is empty
AND has no scan finding is a **coverage hole**, not a pass.

## Two tiers

| Feature | Quick | Full |
|---|---|---|
| Local audit | one fast check per domain | deep checks per domain |
| External scan | 3-5 known high-star repos | websearch + GitHub search + practice scan |
| Scoring | 3 dimensions | 5 dimensions |
| Security audit | none | 6 checks |
| Governance inventory | none | 2D nine-asset + 3D increments |
| Duration | < 1 min | multi-minute |

>=5 Quick runs without a Full → recommend Full. Team mode is Full-only (see below).

### Quick scan (default)

1. `pixi run ci-all` — the gate census; every `gate-*` has an owner and a result.
2. Run one gap check per thin domain (scripts, structure, tests, naming, gates).
3. Emit a one-screen verdict: green count, findings by domain, ranked by blast radius.

### Full scan

Quick scan, plus deep domain checks, the 2D nine-asset inventory, the 3D increment table,
external scan (2B/2C), and the gatekeeper pass.

## Gap checks (verified for this repo)

```bash
# domain 4 — orphan scripts: tracked scripts wired by no task, gate, doc, or script
# (unittest-discovered scripts/test_*.py are auto-run and excluded as candidates;
# memory-ledger and plan-record mentions do not count as wiring)
git ls-files 'scripts/*.py' 'scripts/*.mjs' 'scripts/*.sh' | while read -r f; do
  case "$(basename "$f")" in test_*.py) continue;; esac
  stem=$(basename "$f"); stem=${stem%.*}
  if ! git grep -q -F -- "$stem" -- pixi.toml .agents docs scripts .github .githooks \
      ":(exclude)docs/plans" ":(exclude).agents/memorys" ":(exclude)$f" 2>/dev/null; then
    echo "ORPHAN $f"
  fi
done

# domain 7 — structure drift: AGENTS.md tree top-level entries vs tracked top-level paths
python3 - <<'PY'
import re, subprocess
from pathlib import Path
text = Path("AGENTS.md").read_text(encoding="utf-8")
block = re.search(r"## STRUCTURE\s+```\n(.*?)```", text, re.S).group(1)
listed = set()
for line in block.splitlines():
    m = re.match(r"^[├└]──\s+([^#\s]+)", line)
    if m and m.group(1).endswith("/"):
        listed.add(m.group(1).strip("/").split("/")[0])
tracked = set()
for line in subprocess.check_output(["git", "ls-files", "--stage"], text=True).splitlines():
    meta, path = line.split("\t", 1)
    if "/" in path:
        tracked.add(path.split("/")[0])
    elif meta.split()[0] == "160000":  # submodule gitlink
        tracked.add(path)
print("missing from AGENTS tree:", sorted(tracked - listed))
# .refinfo is intentionally gitignored, so it is expected in the next line
print("listed but untracked:", sorted(listed - tracked))
PY

# domain 6 — test orphans: every tracked test belongs to a family with a wired runner
python3 - <<'PY'
import subprocess
from pathlib import Path
tracked = subprocess.check_output(["git", "ls-files"], text=True).splitlines()
runners = Path("pixi.toml").read_text(encoding="utf-8") + Path("scripts/tools-check.sh").read_text(encoding="utf-8")
has_cargo = "cargo test --workspace" in runners
has_pnpm = "pnpm -r test" in runners
has_unittest = "unittest discover" in runners
tests = [p for p in tracked if (
    p.startswith("scripts/test_") and p.endswith(".py")
    or p.endswith("_test.rs")
    or ("/tests/" in p and p.endswith(".rs"))
    or p.endswith((".test.ts", ".test.tsx")))]
unrun = []
for p in tests:
    if p.startswith("scripts/test_") and p.endswith(".py"):
        ok = has_unittest
    elif p.endswith(".rs"):
        ok = has_cargo
    else:
        ok = has_pnpm
    if not ok:
        unrun.append(p)
for p in unrun:
    print("UNWIRED", p)
print("test files checked:", len(tests))
PY

# domain 8 — case collisions by lowercased basename per directory + CR in source/docs
python3 - <<'PY'
import subprocess
from collections import defaultdict
from pathlib import Path
paths = subprocess.check_output(["git", "ls-files"], text=True).splitlines()
skip = (".refinfo/", ".pixi/", "target/", "build/", "node_modules/", ".git/")
paths = [p for p in paths if not p.startswith(skip)]
groups = defaultdict(list)
for p in paths:
    parent, _, name = p.rpartition("/")
    groups[(parent, name.lower())].append(p)
for key, vals in sorted(groups.items()):
    if len(vals) > 1:
        print("COLLISION", *vals)
cr = [p for p in paths
      if p.startswith(("scripts/", "docs/", "crates/", "compiler/"))
      and Path(p).is_file() and b"\r" in Path(p).read_bytes()]
for p in cr:
    print("CRLF", p)
print("CR files:", len(cr))
PY

# domain 9 — gate census: declared gate tasks vs pixi.toml ci depends-on
pixi run python3 - <<'PY'
import tomllib
from pathlib import Path
tasks = tomllib.loads(Path("pixi.toml").read_text(encoding="utf-8"))["tasks"]
ci = list(tasks["ci"]["depends-on"])
declared = sorted(t for t in tasks if t.startswith("gate-"))
print("gate tasks:", len(declared), "ci members:", len(ci))
print("gate tasks missing from ci:", sorted(set(declared) - set(ci)))
print("ci entries that are not gate-*:", sorted(x for x in ci if not x.startswith("gate-")))
PY
```

A check that never matches is a permanently green false gate — prove it bites on a
known-positive before trusting it.

## 2D: Nine-Asset Governance Inventory (Full)

| Asset | True source | Mechanical (run this) | Judgment (conclusion) |
|---|---|---|---|
| roles | `.agents/agents/*.md` | `python3 scripts/agent-lint.py` | unique acceptance? merge candidate? |
| teams | `.agents/teams/*.md` | `python3 scripts/agent-lint.py` (member resolution) | optimal lineup? discipline cited? |
| skills | `.agents/skills/*` | `pixi run gate-skills` + TRIGGERS coverage | duplicate? promote or retire? |
| rules | `.agents/rules/**` | `pixi run gate-rules-lint` + `pixi run rule-ref` | semantic dup? stale? |
| constraints | `.agents/rules/common/constraints.md`, `CONSTRAINTS.md` | `pixi run gate-agents` (`GATE-CONSTRAINTS`) | bypassable? gate list in sync? |
| config | `scripts/agent-targets.json`, `scripts/mcp-servers.json`, `.opencode/opencode.json` | `pixi run gate-agents` + `pixi run agent-sync` check | over-configured? parity? |
| scripts | `scripts/**` | `pixi run gate-scripts-lint` | merge? missing gate? true orphans? |
| MCP | `.agents/mcp.json`, `scripts/mcp-servers.json` | `pixi run gate-mcp` + `pixi run gate-mcp-probe` | pin drift? permission scope? |
| memory | `.agents/memorys/*` | `pixi run gate-memory-budget`, `pixi run gate-numbering`, ledger gates | bloat/staleness; never prune (append-only) |

The mechanical column is collected by `pixi run report-2d` (the script prints each asset's
gate result; it does not judge). Record a judgment conclusion for every row in Full mode.

**Memory ownership split**: repo-audit owns size + staleness; `doc-audit` owns duplication,
conflict coverage, and growth rate; count each finding once with an owner tag.

## 3D: Governance Increment Table (candidates, not a schedule)

| Asset | Current | Gap | Candidate (source + pattern) | Landing (specific file) | Cost | Round | Quota verdict | Gate (new/reuse) |
|---|---|---|---|---|---|---|---|---|

**Hard rule**: missing **Landing** OR **Gate** → the row demotes to backlog; writing "no gate"
must attach a reason. 3D gives suggestions; it never schedules or replaces a plan.

A candidate with ruling value upgrades to an **evolution proposal card**; add options
(2-3 with recommendation), source evidence, a strategy tag (`harden` / `repair-only` /
`innovate`; default `harden`), and a pre-registered recheck criterion (gap anchor, baseline,
closure command, verification round). A row without options is a finding, not a proposal.
Proposal cards enter a plan only after user ruling.

## Gatekeeper pass + dismissal log

Before the report ships, re-verify every finding against its cited evidence yourself. Remove
false positives and record each dismissal with its reason in the status paragraph (3C). The
next audit consults past dismissals before re-investigating — the same false positive is
checked once, ever.

## External scan (2B + 2C, Full; Quick samples 3-5 repos)

**2B — adoptable content search lanes** (parallel):
1. Known repos: `anthropics/skills`, `addyosmani/agent-skills`,
   `VoltAgent/awesome-agent-skills`, `superpowers`.
2. High-star discovery: `websearch: "github opencode skills popular stars"`.
3. Tech-stack specialization: `websearch: "best AI agent skills for Rust/TypeScript github"`.
4. MCP search: GitHub MCP-server repos for Rust, cargo, git, docker.

**Scoring (5 dimensions, max 10)**: Fit 0.30 (tech-stack match), Trust 0.20 (stars, owner,
LICENSE), Track-record 0.20 (proven use, not auto-generated), Freshness 0.15 (deduct >180
days stale), Specificity 0.15 (focused vs generic). **Sanity Gate**: Trust < 2 or unreadable
content → discard.

**Security-audit gate (before install)**: repo-trust (`block`), code-review — no `curl | sh`,
no `eval()`, no unauthorized file access (`block`), permissions-scope — no global filesystem,
no sudo (`block`), dependency-audit (`warn`), data-exfil (`block`), freshness (`warn`). Any
block → reject; any warn → warning + confirmation; all pass → SAFE.

**2C — practice scan** (pattern cards, adopters not artifacts): P-1 workflow/ci-gate design,
P-2 documentation system, P-3 repo structure/naming, P-4 tooling choices, P-5 agent-product
mechanisms (packaging, routing, permission dialect — mechanism only, never content). A
pattern card has Pattern, Source (repo + file:line), Here (have/lack/better), Fit against
this repo's constitution (English-only, append-only memory, gates-first, quotas, user start
gate; conflict → rewrite-to-fit or discard), Cost, Verdict (adopt P1 / consider P2 / discard).
Precedents: autoskills (5-dimension scoring), agent-self-audit (Quick/Full escalation),
agent-skill-discovery (two-tier scope), skill-update-team (security gate).

## Synthesis and output

Rank findings by **blast radius**, not domain order. Every finding carries `file:line` or a
reproducible command.

```markdown
# repo-audit — <date> (Quick | Full)

## Gates (the census)
<N> check tasks, all green / <M> red — list the red ones

## Findings by domain
| Domain | Finding | Evidence | Severity |

## Handed off
- docs corpus → doc-audit (unchanged since <date>)
- code quality → ponytail-audit (unchanged since <date>)

## 2D inventory (Full only)
| Asset | Mechanical result | Judgment |

## 3D increment table (Full only)
| Asset | Current | Gap | Candidate | Landing | Cost | Round | Quota verdict | Gate |

## Rejected / dismissed
| Item | Reason |
```

The handoff section is not filler: it shows the specialized domains were not skipped, only
owned elsewhere.

## Persistence

Record each scan's findings, scores, decisions, and the Quick-run counter in
`.agents/memorys/status.md` (English, one paragraph — keep the four-file memory surface).
The next scan first checks whether last time's issues were fixed. Track gap closure rate
against the previous 3D rows; >=5 Quick runs → suggest Full.

## Team mode (Full only; per-team cap is 4; synthesizer is the main session)

| Member | Scope |
|---|---|
| 1 structure-analyst | domains 7 + 8 + scripts syntax sweep |
| 2 content-auditor | domains 1 + 2 + 5 (content depth) |
| 3 platform-auditor | domains 3 + 6 + 9 + 10 + 11 |
| 4 ecosystem-auditor | 2B/2C external lanes + security-audit gate |

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|---|---|
| "I'll manually re-check what the gates check" | Gates-first forbids it. Read the gate output. |
| "I'll also re-review code quality / docs" | Those are `ponytail-audit` / `doc-audit`. Hand off. |
| "The gate is green so the domain is fine" | Green proves the mechanical check; gap checks and judgment are what green does not cover. |
| "I'll quote the gate count from memory" | Read `pixi.toml`. A stale count is drift. |
| "Orphan scripts are harmless" | An orphan is maintained by nobody and rots silently. |
| "More skills = better" | AI-slop dilutes routing; adopt only high-fit, safe ones. |

## Red flags

- Re-running by hand what `ci-all` already printed.
- A finding with no evidence (`file:line` or a command).
- A gate count quoted from memory.
- A domain with no enforcement owner and no scan finding (coverage hole).
- Installing an external skill without the security gate.
- A 3D row lacking Landing or Gate, or a proposal card without options.
- A gap check never proven to bite.

## Verification (evidence)

- `pixi run ci-all` output quoted, with any red row named.
- Each gap check's real output, including the empty case.
- Every finding has `file:line` or a reproducing command.
- Full mode: 2D mechanical results match gate output; 3D rows have Landing + Gate; gatekeeper
  dismissals logged; external items carry score + security verdict.

## Relations

| Skill | Boundary |
|---|---|
| `repo-triage` | routes one task to a layer; repo-audit surveys the whole repo |
| `doc-audit` | owns deep docs consistency; repo-audit hands it over |
| `ponytail-audit` | owns code quality; repo-audit hands it over |
| `ci-cd-automation` | owns pipeline mechanics; repo-audit checks reachability |
| `skill-authoring` | authors ruled-in skills; repo-audit finds candidates |
| `documentation-and-adrs` | records what the scan decides to act on |
