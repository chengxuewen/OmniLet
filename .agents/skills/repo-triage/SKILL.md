---
name: repo-triage
description: "Layer triage for an ambiguous task in this polyglot repo: map the ask to contract-crates / cef-backend / container / compiler (TS) / runtime (TS) / rule-schema / console / build-infra / docs / agent-governance, name the affected files and the gate that proves the change, then dispatch to the right skill. Use when a task's scope is unclear or it spans crates, TS cells, scripts and docs."
type: tooling
notes: "route a task to the right layer before editing; one intent, one owner"
---

# repo-triage — Which Layer, Which Skill?

> Most slow tasks in this repo are mis-routed tasks: a change landed in the compiler that belongs in
> `rule-schema`, or a doc edited that a generated layer would overwrite. Find the layer first, then
> the skill, then the gate.

## When to use

- The request mixes languages or directories and the boundary is unclear.
- You cannot name the affected file(s) from the ask.
- A change touches more than one of: a contract crate, the cef backend, the container, a TS cell,
  the build graph, docs, or the agent layer.

## The layers (this repo's real map)

| Layer | Paths | Ruleset | Gate that proves it | Usual skills |
|-------|-------|---------|--------------------|--------------|
| **contract crates** | `crates/omnilet-{render,webview,patch,channel,protocol,jsengine}` | `.agents/rules/rust`, `.agents/rules/common` | `cargo test/clippy` | `rust-engineering`, `api-interface-design` |
| **cef backend** | `crates/omnilet-cef` (incl. `cage.rs`, `bridge.rs`) | ditto + `SDD.md` CEF-01..14 | `cargo test -p omnilet-cef`, the lifecycle example | `rust-engineering`, `cef`-aware review |
| **container** | `crates/omnilet-container` (`main.rs`, `verify.rs`) | ditto + `SDD.md` | `cargo test -p omnilet-container`, `--dir` smoke | `rust-engineering`, `security-hardening` |
| **compiler (TS)** | `compiler/` | `.agents/rules/common` + TS conventions | `pnpm test`, the browser tier | `compiler-ts`, `test-driven-development` |
| **runtime (TS)** | `runtime/` | ditto | `pnpm test` | `compiler-ts` |
| **rule-schema** | `packages/rule-schema/` (schemas + tests) | ditto | `pnpm test` (schema suite) | `api-interface-design` |
| **console** | `console/` (code-zero today) | ditto | — (slice not open) | `console-ts`, `browser-testing` |
| **build infra** | `pixi.toml`, `cmake/`, `CMakeLists.txt`, `PolyOrch/` | `.agents/rules/common` | `pixi run ci`, the cmake lane | `build-ci`, `ci-cd-automation` |
| **agent governance** | `.agents/`, `scripts/`, generated layers | `.agents/rules/common` | `pixi run ci-all`, `agent-sync` | `skill-authoring`, `ecosystem-scan`, `docs-governance` |
| **docs** | `docs/`, `AGENTS.md`, `SKILL.md`, `CONSTRAINTS.md` | `.agents/rules/common` | `gate-prose`, `language-gate` | `doc-audit`, `documentation-and-adrs` |

**Reading the table**: a change in one layer needs only that layer's ruleset and gate. A change
across a boundary (compiler → rule-schema, crate → container) needs both rows, and the boundary is
the risk.

## Process

1. **Restate the ask** in one sentence: what changes, for whom.
2. **Map to layer(s)** with the table. If two, name the boundary (e.g. manifest schema shared by
   compiler and container — `packages/rule-schema/schema/manifest.schema.json`).
3. **List affected artifacts**: file(s), the crate/cell they live in, the generated layer if any,
   the gate.
4. **Checkpoint**: you can state layer + artifacts + the gate that proves it.
5. **Dispatch** to the layer skill(s), and load the ruleset via `context-engineering`.
6. **State the verification before editing**: e.g. `pixi run cargo test -p omnilet-container`,
   `pixi run pnpm --dir compiler test`, `pixi run ci-all`.
7. **Exit**: layer + artifacts + gate are named; hand off to the specific skill.

## The three routing traps in this repo

1. **Generator vs source.** `AGENTS.md` skill-registry regions, `SKILL.md`, `CONSTRAINTS.md`,
   `.qoder/rules/`, `.opencode/agents/`, and the `mcp` segment are *generated*. Editing them by hand
   is overwritten by `agent-sync` and reds `gate-generated`. The source is `.agents/`.
2. **Schema ownership.** A manifest field is defined in `packages/rule-schema/schema/`, emitted by
   `compiler/`, and verified by `crates/omnilet-container`. Changing it is a three-layer change, not
   a compiler change.
3. **Doc pair.** `docs/*.zh.md` is the authoritative side (D2) and its `.md` is a rendering; never
   edit the `.zh.md` without a ruling, and keep the pair consistent.

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "just start editing" | Without the layer you load the wrong rules and miss the gate. |
| "it's all one repo, so one layer" | Rust crates, TS cells, a build graph and a generated doc layer have different rulesets and gates. |
| "the ask is clear enough" | Clear asks still cross boundaries; name the artifacts. |
| "I'll find the gate later" | Naming the gate up front is how you avoid a false-green. |
| "I'll edit the AGENTS.md table directly" | It is generated. Edit `.agents/` and run `agent-sync`. |

## Red Flags

- Editing before naming the layer and the gate.
- A manifest change made only in `compiler/` with `rule-schema` and `container` untouched.
- Hand-editing a generated layer (`AGENTS.md` regions, `SKILL.md`, `CONSTRAINTS.md`, `.qoder/`).
- Loading every ruleset instead of the layers the change touches.
- Dispatching to no skill ("just code").

## Verification (evidence)

- The layer → artifacts → gate mapping is stated in the response.
- The chosen skill(s) exist in the `AGENTS.md` SKILL DIRECTORY.
- The gate output is quoted after the change.

## Relations

| Skill | Boundary |
|-------|----------|
| `context-engineering` | file → language → ruleset routing; this skill is layer → skill → gate |
| `skill-router` | intent → skill classification when the intent itself is vague |
| `repo-audit` | surveys the whole repo; this skill routes one task |
| `rust-engineering` / `test-driven-development` | the layer skills this hands to |
