# Design: agent-governance

## Architecture

Single source of truth under `.agents/`; a dispatcher fans out to per-layer generators; every generated surface is checked against its source; two gates enforce (local hook at commit time, CI before merge). Chinese lives in AI sessions only (14-B).

```
                         .agents/                      (SINGLE SOURCE)
        memorys/ · rules/ · skills/ · mcp.json (new)
                         │
                         ▼
              scripts/agent-links.py            (thin dispatcher, no logic)
       ┌──────┬──────┬──────┬──────┬──────┬──────┐
       ▼      ▼      ▼      ▼      ▼      ▼      └─ skills-links.py (host skill faces)
  rules-   mcp-  memory-  skills-  constraints-  mcp-file-
  links    links  aggregate index   index        guard
       │      │      │        │         │
       ▼      ▼      ▼        ▼         ▼
  GENERATED SURFACES (tracked: AGENTS.md markers, SKILL.md, .mcp.json, opencode mcp segment)
  (gitignored activation: .qoder/rules/  ← shape decided by probe, batch 3)
                         │
                         ▼
  CHECK COMMANDS  rule-ref-lint · skill-lint · gate-mcp   (each with --self-test)
                         │
         ┌───────────────┴───────────────┐
         ▼                               ▼
  GATE 1: .githooks/pre-commit      GATE 2: CI (both jobs):
  (sync + compare, seconds,         materialize activation layers
   timed once, recorded)             then gate — direct python3 paths
                                     (batch 2) → pixi task names (batch 4)

  Front door: ./omnilet.sh <task> ≡ pixi run <task>   (no command table)
  Red-line page: CONSTRAINTS.md (handwritten anti-gaming + generated gate list)
```

MCP lifecycle: `.agents/mcp.json` (source) + `scripts/mcp-servers.json` (pin registry: pkg/version pinned) + `mcp-launch.sh` (launcher) + `mcp-cli.py` (setup/status/index/sync). server-github deleted (3-B).

## Files to Touch

### Create
| File | Purpose | Neutralization note |
|------|---------|---------------------|
| `scripts/agent_common.py` | shared base incl. hub-budget check | strip predecessor branding; keep exit-code constants |
| `scripts/agent-links.py` | dispatcher over layer generators | header comments re-authored |
| `scripts/rules-links.py` | `.agents/rules/` → host rule layers | emitter inherited-codebuddy for qoder (per blueprint) |
| `scripts/mcp-links.py` | `.agents/mcp.json` → `.mcp.json` + opencode mcp segment | opencode adoption = mcp segment ONLY (12-A) |
| `scripts/memory-aggregate.py` | memorys → AGENTS.md digest region | English filter kept; four ledgers; budget thresholds set for OmniLet |
| `scripts/skills-index.py` | `.agents/skills/` → SKILL.md generated region | status column (inoperative) included |
| `scripts/constraints-index.py` | pixi task list → CONSTRAINTS.md gate list | reads pixi.toml as single source |
| `scripts/mcp-file-guard.py` | guard: no hand-edit of generated mcp files | — |
| `scripts/skills-links.py` | host skill faces (link/copy) | qoder not needed (native discovery) — kept for future hosts |
| `scripts/agents-cli.py` | agent-tool UX entry (sync/check/status) | — |
| `scripts/rule-ref-lint.py` | C/D/PIT citation lint + duplicate scan + `--self-test` | planted-red built in |
| `scripts/skill-lint.py` | TRIGGERS.md bidirectional check | — |
| `scripts/gate-mcp.py` | mcp pin/consistency gate | — |
| `scripts/mcp-cli.py` | mcp lifecycle ops | — |
| `scripts/agent-targets.json` | host declarations: qoder+opencode enabled (optional-field semantics), codebuddy/trae/claude/cursor disabled placeholders | all `notes` rewritten for OmniLet |
| `scripts/skills-targets.json` | skill-face declarations | — |
| `scripts/mcp-servers.json` | pin registry (codegraph etc., versions pinned) | server-github ABSENT (3-B) |
| `scripts/mcp-launch.sh` | pinned-server launcher | — |
| `.agents/mcp.json` | MCP single source | codegraph enabled; disabled entries as placeholders |
| `.agents/skills/TRIGGERS.md` | intent → owner → hand-off matrix | written at skill audit (batch 5) |
| `CONSTRAINTS.md` | handwritten anti-gaming + generated gate list | — |
| `.githooks/pre-commit` | sync + compare, seconds-level | — |
| `omnilet.sh` | thin passthrough + PATH/proxy/TMPDIR fallbacks | — |

### Modify
| File | Change |
|------|--------|
| `AGENTS.md` | generated marker regions (English four-ledger digest); COMMANDS rewritten through `./omnilet.sh`; governance section; pixi.sh vs omnilet.sh one-liner (F15) |
| `SKILL.md` | generated region + per-skill status column (active/inoperative) |
| `.opencode/opencode.json` | mcp segment becomes generated; server-github deleted; instructions stay hand-written + every referenced file existence-checked (12-A) |
| `pixi.toml` | + `python = ">=3.10"` dependency (13-A — lands in batch 2 with the first CI direct-path steps, no window period leaning on system interpreters); task surface: agents / agent-sync / gate-agents / gate-skills / rule-ref / gate-mcp / mcp-setup / mcp-status / hooks-install / ci (depends-on chain) / ci-all (no-early-exit sweep) / language-gate (batch 5) |
| `CMakeLists.txt` | version read from Cargo.toml `[workspace.package]` + FATAL on read-fail/mismatch (5-A); assembly lane re-run after (F7) |
| `.github/workflows/ci.yml` | both jobs gain "materialize + gate" steps; batch 2 wires direct `python3 scripts/...`, batch 4 switches to `pixi run` task names (F5 re-sequencing) |
| `.agents/memorys/decisions.md` | D1–D22 title+body English surgery (diff review + numbering/ref assertions, F10); D2 addendum in English pointing at whitepaper EN/ZH pair |
| `.agents/memorys/pitfalls.md` `conventions.md` `status.md` | same surgery protocol; new C-entry: English-language boundary (14-B) |
| `docs/**` | full English migration (14-B): `whitepaper.md` → EN primary + `whitepaper.zh.md` archived verbatim; tech-whitepaper / architecture / reference 18 files / remaining docs translated |
| `.gitignore` | confirm activation-layer lines already present (no change expected) |

### Delete
| Item | Note |
|------|------|
| server-github entry in opencode.json mcp segment | deprecated package, no token, no use case (3-B) |

## Data Flow

Edit day: contributor changes `.agents/` (the only writable truth) → runs `agent-sync` (or lets pre-commit do it) → generators rewrite marker regions / activation layers byte-stable → gates compare (clean = exit 0). Drift path: someone edits a generated surface by hand → mcp-file-guard / gate-agents exit 2 (guard) or 1 (findings) → hook blocks commit; if bypassed, CI blocks merge. Check-surface day: pixi task list edited → constraints-index regenerates CONSTRAINTS.md gate list → same sync/gate loop. Release check day: `pixi run ci` runs the full chain; `pixi run ci-all` sweeps everything without early exit and reports a table.

## Integration Points

- **Qoder**: native `.agents/skills/` discovery + AGENTS.md injection (in-session proof 2026-11-06) — no skill face needed. Rule face: PROBE FIRST (batch 3, D35 discipline) — place a marked rule under `.qoder/rules/`, observe session behavior, record conclusion in status.md, THEN fix layer shape (full set vs always-on-only).
- **opencode**: instructions list hand-written (existence-checked); mcp segment generated from `.agents/mcp.json` via pin registry.
- **CI**: steps call the same scripts locals call — an automated run exercises exactly what a reader would type.
- **PolyOrch**: untouched. CMake version read happens before `project()` (blueprint shape) — one assembly-lane re-run proves non-interference.
- **pixi.sh vs omnilet.sh**: activation helper vs task passthrough — one doc line each way (F15).

## Stack Specifics

- Python: stdlib ONLY (no pip packages) — predecessor discipline; interpreter guaranteed by pixi `python >=3.10` (13-A).
- Bash: POSIX-ish for omnilet.sh / mcp-launch.sh / pre-commit; no command table in omnilet.sh (10-A).
- Exit-code contract everywhere: 0 clean · 1 findings · 2 guard violation (highest wins; guard aborts the run, nothing written).
- CMake: configure-time `file(READ)` + regex on Cargo.toml; FATAL on miss/mismatch (5-A).
- Marker discipline: BEGIN/END regions are the only rewritable spans; missing END = hard error (predecessor PIT-84); hand-written regions byte-stable across syncs.

## Error Handling

- Gates never "fix" — they report and exit non-zero; repair is always `agent-sync` run by a human/agent.
- Guard violations (hand-edited generated files) exit 2 and write NOTHING — prevents a bad sync from laundering a hand edit.
- FATAL in CMake configure for version authority failure.
- Hook failure = commit blocked with one-line remedy printed ("run: ./omnilet.sh agent-sync").

## Testing Strategy

- [ ] Planted-red self-tests: each gate proven able to fail (rule-ref-lint `--self-test` + one manual drift experiment per surface class).
- [ ] Drift experiment both paths: no-sync edit → hook red; hook bypassed (`--no-verify`) → CI red (both jobs).
- [ ] Translation surgery asserts: numbering unchanged (D/C/PIT id sets equal before/after), zero dangling refs, per-file diff review.
- [ ] Qoder probe: conclusion recorded BEFORE layer shape frozen.
- [ ] Assembly lane re-run green after CMake change.
- [ ] `./omnilet.sh <task>` ≡ `pixi run <task>` spot-check across task kinds.
- [ ] Language gate: CJK scan over repo-tracked prose with explicit functional-CJK exemption list.
- [ ] Manual acceptance (recorded in status.md): fresh Qoder session shows rule layer; hook timing seconds-level.

## Dependencies

None new (node/rust already pinned; python joins pixi as interpreter-only). No third-party Python packages. No submodule changes.
