# Proposal: agent-governance-parity (GOV-PARITY)

> Change name: `agent-governance-parity` (directory already on disk with `analysis.md` and
> `rulings.md`; say if you want a different slug).
> Inputs: `analysis.md` (gap register, evidence) + `rulings.md` (10 cards, all ruled 2026-12-14).

## What

Bring OmniLet's agent-governance surface to parity with its own upstream lineage
(`.refinfo/MediaServo`), borrowing three mechanisms verified in `.refinfo/ms_rtc` and
`.refinfo/PolyOrch`. Concretely: a declarative subagent role layer + team intents, 17 new
skills, 4 new rule files (with the `edit-safety` split that pays down the resident-context
budget), 12 new gates (17 members), a governance unit-test suite + linter, the v2 per-host generator
schema, real MCP handshake probing plus two new seats, a commit-time gate pair, and the
environment/supply-chain/tooling legs.

## Why

D23 ported a **subset** of this toolchain and the gaps are now measurable:

- **Resident context tax**: ~23.8k tokens per turn, 48% of it one rule file
  (`analysis.md` §3.1); this is registered open item F13 and has been carried since batch 3.
- **No role layer**: `rules/common/agents.md` still points at `~/.claude/agents/`, an external
  system with no in-repo anchor — so "who may write `scripts/`" has no enforcement.
- **Gates that only exist as prose**: message shape, memory disposition, doc links, ledger
  numbering, overclaim, generated-surface parity — each has a human-found incident history.
- **Zero tests for the 23 files in `scripts/`**: we assert "gates bite" by hand, one planted
  red at a time; D24 already caught us reporting a CI promise that no one had ever executed.
- **One enabled MCP seat and a start-only probe**: `tool-routing`-style rules would be empty words.

## Scope

**In scope**

| Surface | Change |
|---|---|
| Generator config | v2 `hosts[]` schema; generated-path derivation; `check_generated_tracked` |
| Roles / teams | 9 role files + 5 team intents + `agents` host surface + `agent_lint` + quotas |
| Skills | 17 ports (13 core + 4 console-track), `repo-triage` merged into `context-engineering`, TRIGGERS rows |
| Rules | `communication`, `tool-routing`, `platform` (CEF/glibc/wry), `edit-safety` split, always-on annex table |
| Memory | archive rotation, index gate, numbering gate with registered voids, resident budget gate, disposition gate |
| Gates | `gate-prose` (links + cited paths + count claims, one corpus), numbering, memory-index, no-parent, scripts-lint, rules-lint, agent-lint, cargo-deny |
| Tooling | 10-file unit-test suite, `ruff` (correctness rules only), `tools-check`, `agent-tests`, drift report |
| MCP | real handshake probe, `mcp-selftest`, serena seat (isolated pixi env); playwright launcher fixed and pinned but the seat stays **off** (F4-A) |
| Commit pipeline | `commit-msg` + `commit-lint.py` (shape, measured thresholds), memory-disposition pre-commit leg |
| Environment | Windows front door, three-stage auditable installer, `deny.toml`/`clippy.toml`, generated conventions block inside `gate-rules-lint` |

**Out of scope** (ruled or declined)

- `weaknet-testing`, `observability-and-instrumentation` (no consumer yet), `repo-audit` (third audit entry).
- Inheriting `PolyOrch/.agents` (would regress: 10 vs 40 skills) or pushing our layer into it (foreign upstream).
- Rewriting commit history; upstream's 72/50 length thresholds; Gerrit Change-Id; python-retirement gate.
- Multi-platform `pixi.toml` (deferred to the winmac-wry slice; solver cannot resolve gtk3/CEF off Linux).
- Product code (compiler slices, CEF slices) — this program touches governance only.

## Layers Affected

- [x] Governance sources: `.agents/{rules,skills,agents,teams,memorys,shell}`
- [x] Generator/tooling layer: `scripts/*.py`, `scripts/*.sh`
- [x] Host projections: `.qoder/`, `.opencode/`, root `AGENTS.md` / `SKILL.md` / `CONSTRAINTS.md`
- [x] Build/env: `pixi.toml`, `.githooks/`, `deny.toml`, `clippy.toml`, `omnilet.*`
- [ ] Product crates (`crates/`), compiler (`compiler/`), console (`console/`) — untouched
- [ ] Frozen contracts (`WebViewBackend` ten-method surface, D12-add4) — untouched

## Existing Specs

| Spec | Overlap |
|---|---|
| `docs/architecture.md` (invariants) | Nothing changes; the program must not alter an invariant |
| `.agents/rules/common/agents.md` | Rewritten: roster moves in-repo, quotas section added |
| `.agents/skills/TRIGGERS.md` | Extended (one intent, one owner invariant preserved) |
| `.agents/memorys/*` | Content preserved; structure/rotation/budget gates added |
| `crates/omnilet-container/SDD.md` | Untouched (CEF contracts are behavioral, not governance) |

## New Specs Needed

- `.agents/shell/entry.md` — namespace translation (`./omnilet.sh <task>` vs `pixi run` inside `PolyOrch`).
- `.agents/agents/README.md` — role-file schema + roster cap (machine-read by `agent_lint`/`check_quotas`).
- `docs/agents/governance-surfaces.md` — one page listing every governance surface, its generator,
  its gate, and its truth source. (Referenced by `AGENTS.md`; ends the "where does this live" question.)

## Risks

- **Resident budget target is a goal, not a guarantee**: splitting `edit-safety` should save ~8.9k
  tokens; adding three rule files and an annex costs ~1.5-2k. If the measured result misses 15k, the
  honest response is to keep cutting, not to raise the threshold.
- **Playwright is never executed here**: the browser layer has never run in this environment (D24
  card 5). F4-A therefore keeps the seat off and fixes only its launcher; the probe reports
  `disabled`, not `environment-blocked`, while the seat is off.
- **Schema v2 touches four generators at once**: a half-migrated state produces silent projection
  drift. Mitigation: P0 lands with a double-sync byte-stability proof and a planted-drift red.
- **Gate count grows ~5 → 17**: local `ci-all` gets slower and the false-green risk moves from
  "no gate" to "gate that greps nothing" (PIT-9). Mitigation: every new gate ships one planted-red
  proof in the same commit, plus the unit-test suite.
- **Windows front door is syntax-verified only** until a Windows machine runs it — must be labelled
  as such, never claimed working (D24 card 5 discipline).

## Success Criteria

1. `pixi run ci-all` — 17 members, one table, zero red, every member having a recorded planted-red proof.
2. Resident measurement ≤ **18 000 tok** (warn 17 000, ruled F1-A) over the `.opencode/opencode.json` **instructions list**; baseline 24 228 tok measured at plan time; root `AGENTS.md` is reported as information under its own `HUB_LIMIT`. Recorded in `status.md`.
3. `pixi run agent-sync` twice — byte-identical (idempotent); `gate-agents` green on all layers.
4. `pixi run agent-tests` — the governance suite green (≥10 files), `ruff` clean.
5. `pixi run mcp-probe` — real handshake against codegraph; serena seat answers a `find_references` call;
   playwright seat stays disabled (F4-A) with a pinned launcher; flipping it on later is a one-line change.
6. Role layer: `agent_lint` green; one planted bad role file turns it red and names the file.
7. Skill registry: 40 skills, TRIGGERS bidirectional coverage green.
8. Every ledger change is reflected in `status.md` in the same commit (C9), and D25 records the program.
9. `AGENTS.md` stays ≤ 24 000 chars with the 40-row skill registry (hard stop `HUB_LIMIT` = 30 000).
10. `.github/workflows/ci.yml` step names resolve to real `pixi` tasks, and the file states plainly that
    the enforcement face is the hook + `pixi run ci-all` (it has never run on a runner, D24 card 2).

## References

- `analysis.md` — gap register R1-R63, negative space §2.10, evidence appendix §6
- `rulings.md` — 10 adjudications with consequences
- `.refinfo/MediaServo` — upstream (skills/agents/teams/rules/scripts/agents)
- `.refinfo/ms_rtc` — hub precedent (targets inherit, commit lint, memory disposition, shell entry)
- `.refinfo/PolyOrch` — `gate-gen.py`, cross-platform pixi bootstraps
- `.agents/memorys/status.md` — F13 (resident budget), D24 cards 1-5
- `.agents/memorys/pitfalls.md` — PIT-6 (save-failure ghosts), PIT-8 (CMake MATCHES), PIT-9 (prose grep)
