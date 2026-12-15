---
name: writing-plans
description: "Write an implementation plan a fresh engineer could execute without having seen the codebase or the spec: the plan header, global constraints, review focus, Interfaces blocks, bite-sized RED-GREEN steps with exact commands, and a self-review pass. Use when a spec or design exists and a multi-step task needs a plan before code, or when a round needs a PLAN.md under docs/plans/<slug>/."
type: process
notes: "authors docs/plans/<slug>/PLAN.md per D28; executing-plans runs the result"
---

# Writing Plans

> Ported mechanism (obra/superpowers `skills/writing-plans`, MIT; re-scoped by the OpenDIADS
> lineage). The plan header, Global Constraints, Review Focus, Interfaces blocks, bite-sized TDD
> tasks, self-review. Re-scoped here to D28's plan shape and this repo's gates.

## Overview

Write a plan for an engineer who has not seen this codebase or this spec. Assume they write
idiomatic Rust and TypeScript once they know the exact interface and the exact test, and that they
will make a reasonable choice wherever the plan leaves one open. What they cannot know is what you
decided: which files, which names and signatures, which values from the spec, which tests prove each
task. Document those. Give them the whole plan as bite-sized tasks. DRY. YAGNI. TDD. Frequent
commits.

## Where the plan lives (D28)

- The plan is **one main document**: `docs/plans/<slug>/PLAN.md`.
- `design.md`, `tasks.md`, `proposal.md` are **attachments**, only when length earns them. Most
  rounds run on `PLAN.md` alone.
- The header carries the status and the rulings; `docs/plans/README.md` gets one index row. State is
  judged by the header, never by checkbox counts (D28).
- A delivered round moves to `docs/plans/_archive/<slug>/` by `git mv`.

## Scope check

Before writing, check the spec covers one implementable unit. If it is several independent systems,
say so, and propose splitting it into several plans, each its own round. One plan that needs three
weeks of context is a plan nobody executes.

## Plan document header

Every plan starts with this header:

```markdown
# <Feature> Implementation Plan

> Status: ⏳ planned | opened <YYYY-MM-DD>
> Goal: <one sentence: what this builds>
> Attachments: <design.md / tasks.md, or "none — PLAN.md only">
> Rulings: <the D-entries this plan is authorized by>
> Execution gate: **NOT opened** — nothing below runs until the user says go.

## Global Constraints

<One line each, exact values copied verbatim from the spec/manifest: edition 2024, the gate
commands, the 800-line file cap, the English-only boundary (C4/D27), the ten-method
WebViewBackend freeze, the plan-shape rule (D28). Every task's requirements implicitly include
this block.>

## Review Focus

<The five failure modes the spec implies but no task's tests cover that are most likely to bite a
real user — one line each, naming the input or condition and the behavior a reasonable person
would expect, most likely first. Then, for each, add the test that pins it, to the task that owns
the code.>

---
```

The `Execution gate: NOT opened` line is not decoration. This repo's rule is that no batch starts
without explicit user authorization (always-on constraint 4), and the header is where that state is
recorded.

## Task structure

````markdown
### Task N: <Component name>

**Files:**
- Create: `exact/path/to/file.rs`
- Modify: `exact/path/to/existing.rs`
- Test: `crates/<crate>/tests/<name>.rs`

**Interfaces:**
- Consumes: <what this task uses from earlier tasks, exact signatures>
- Produces: <what later tasks rely on — exact names, parameter and return types. A task's
  implementer sees only their own task; this block is how they learn their neighbours' names.>

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn specific_behavior() {
    let result = function(input);
    assert_eq!(result, expected);
}
```

- [ ] **Step 2: Run it and watch it fail**

Run: `pixi run cargo test -p <crate> specific_behavior`
Expected: FAIL — "function not found" (a compile failure, not the assertion).

- [ ] **Step 3: Implement `function(input: InputType) -> ResultType` in `exact/path/to/file.rs`**

One line on the approach when the signature and the test leave a choice; a code block only for an
algorithm they do not determine.

- [ ] **Step 4: Run it and watch it pass**

Run: `pixi run cargo test -p <crate> specific_behavior`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/<crate>/src/file.rs
git commit -m "feat(<scope>): <summary>"
```
````

## What a step contains

A step is done when the implementer can write exactly one reasonable thing from it. That is the
whole requirement: **unambiguous, not complete.**

- **A test step**: the test's name and assertions, as code, with the spec's exact values in them.
- **A code step**: the exact signature (name, parameters, return type), the file, and the values the
  spec pins. The implementer writes the body. A body appears only for an algorithm the signature and
  tests do not determine.
- **A verification step**: the command, and the output that means it passed.
- **A reference to another task**: that task's Interfaces block says what to use; do not repeat its
  code.

A plan is the set of decisions the implementer cannot make alone. A plan longer than the code it
describes has written the code instead. Lines that decide nothing ("TBD", "handle edge cases", "add
appropriate validation", "write tests for the above", a type no task defines) are the opposite
failure — the self-review catches both.

## Task right-sizing

A task is one reviewable commit. If a task needs more than ~5 steps or touches more than ~3 files,
split it. If a step cannot fail in a way you can observe, it is not a step.

## Self-review

After the complete plan exists, read the spec again with fresh eyes and check the plan against it —
yourself, not a subagent:

- [ ] Every spec requirement maps to a task, or is named in a non-goal.
- [ ] Every task has a test that fails first.
- [ ] Every "Produces" name appears in a later task's "Consumes".
- [ ] Every command in a verification step is a real task in `pixi.toml` (not invented).
- [ ] No step decides nothing; no plan section writes the code instead of specifying it.
- [ ] The Global Constraints carry the exact values, copied, not summarized.
- [ ] Review Focus lines each have a test pinned to an owning task.

## Execution handoff

The plan is complete when a fresh implementer could run it. Hand off by name:

- `executing-plans` — the implementer works inline, task by task, in the current session.
- `parallel-subagent-delivery` — several independent tasks dispatched to fresh subagents.

Both start only after the user opens the execution gate. The plan says so in its header; honour it.

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "I'll write the plan after I start coding" | Then the plan is a description of what you did, not a set of decisions a fresh implementer can run. |
| "The implementer can figure out the signature" | A task's implementer sees only their task. Unnamed signatures are where parallel delivery breaks. |
| "TBD is fine, we'll decide at execution" | TBD is the plan refusing to do its job. Decide it or name who decides and when. |
| "More detail is safer" | A plan longer than the code has written the code. Specify decisions, not keystrokes. |
| "I'll add a design.md and tasks.md too, to be thorough" | D28: attachments only when length earns them. Most rounds are PLAN.md alone. |
| "The gate line is bureaucracy" | Constraint 4 is explicit user authorization before a batch; the header records it. |

## Red Flags

- A plan with no test step before a code step.
- A "Produces" name that no later task consumes, or a "Consumes" name no earlier task produces.
- A verification command that is not a real `pixi` task.
- Checkbox counts used to judge plan state (D28 says the header is the authority).
- A plan whose tasks are not independently committable.
- An execution gate line missing, or opened by the agent rather than the user.

## Verification (evidence)

- The plan file exists at `docs/plans/<slug>/PLAN.md` with the header block quoted back.
- One index row added to `docs/plans/README.md`.
- The self-review checklist above, each item marked with what confirmed it.
- Every `pixi run` command in the plan resolves: `pixi task list` contains it.

## Relations

| Skill | Boundary |
|-------|----------|
| `brainstorming` | produces the approved design this plan implements; the gate hands off here |
| `executing-plans` | runs this plan inline, task by task |
| `parallel-subagent-delivery` | dispatches this plan's independent tasks |
| `plan-brief` | compresses a finished plan for browsing; does not author it |
| `incremental-implementation` | the slice discipline a plan's tasks follow |
| `documentation-and-adrs` | records the D-entries the plan header cites |
