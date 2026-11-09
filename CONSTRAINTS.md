# CONSTRAINTS — what "done" means here

Single source of truth for the local quality gate. Two parts:

1. **Anti-gaming rules** (hand-written below) — behaviours that are never allowed to make a gate green.
2. **The CI gate list** — GENERATED from `pixi.toml` (`[tasks] ci` depends-on). Edit `pixi.toml`, not the marker region.

## Anti-gaming rules (hand-written)

(agent-governance batch 3 writes this section — until then the ledger rules in
`.agents/memorys/conventions.md` apply as-is.)

## Verification discipline (hand-written)

(batch 3 of agent-governance writes this section too.)

<!-- BEGIN:ci-gates -->

## CI gates (generated from `pixi.toml` -> `[tasks] ci` depends-on; edit pixi.toml, not this block)

`pixi run ci` runs, in order:

1. `gate-agents`
2. `gate-mcp`
3. `rule-ref`
<!-- END:ci-gates -->
