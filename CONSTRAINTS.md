# CONSTRAINTS — what "done" means here

Single source of truth for the local quality gate. Two parts:

1. **Anti-gaming rules** (hand-written below) — behaviours that are never allowed to make a gate green.
2. **The CI gate list** — GENERATED from `pixi.toml` (`[tasks] ci` depends-on). Edit `pixi.toml`, not the marker region.

## Anti-gaming rules (hand-written)

These apply to every agent and human, in every gate (pre-commit hook, CI,
manual runs). A gate exists to catch a class of failure; making it green
without removing that class is the failure it guards against.

1. **Never `--no-verify`.** The pre-commit hook is seconds-cheap (measured
   0.057s). If it blocks, the remedy line names the fix; if the fix is wrong,
   the gate is wrong — fix the gate in a commit, not around it.
2. **Never strip or weaken an assertion to go green.** Deleting a check,
   loosening a regex, or allowlisting an unresolved id without a source note
   is a red finding wearing a green costume. Gate changes ship as their own
   reviewed diff.
3. **Fix the cause, not the gate.** When a gate fires, the first move is the
   source (run `agent-links.py sync`, fix the citing line, correct the
   manifest) — never editing the gate's expectation to match the drift.
4. **Never hand-edit generated layers.** `AGENTS.md` marker regions,
   `SKILL.md` registry, `CONSTRAINTS.md` ci-gates block, `.opencode/opencode.json`
   mcp segment, and `.qoder/rules/` are machine-written from
   `scripts/agent-targets.json` + canonical sources. Hand edits are silently
   overwritten by the next sync and turn `check` red — edit the source, run
   sync.

## Verification discipline (hand-written)

- A claimed green carries its command and exit code in the same turn (claims
  ahead of evidence are findings, not results).
- A new gate ships with a planted-red proof: show it failing on a real drift,
  then passing after the fix (the breakage-probe discipline).
- Numbers entering any ledger/doc are measured the same turn they are written
  (timings, sizes, counts).

<!-- BEGIN:ci-gates -->

## CI gates (generated from `pixi.toml` -> `[tasks] ci` depends-on; edit pixi.toml, not this block)

`pixi run ci` runs, in order:

1. `gate-agents`
2. `gate-mcp`
3. `rule-ref`
4. `gate-skills`
5. `language-gate`
6. `gate-generated`
7. `gate-rules-lint`
8. `gate-memory-budget`
9. `gate-numbering`
10. `gate-prose`
11. `gate-no-parent`
12. `gate-scripts-lint`
13. `gate-agent-lint`
14. `gate-mcp-probe`
15. `gate-agent-tests`
16. `gate-testlab`
17. `gate-cargo-deny`
18. `gate-citations`
19. `gate-ruling-evidence`
20. `gate-promises`
21. `gate-memory-ledger`
22. `gate-memory-index`
23. `gate-quotas`
24. `gate-gallery-parity`
<!-- END:ci-gates -->
