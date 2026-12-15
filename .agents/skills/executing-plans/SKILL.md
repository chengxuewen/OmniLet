---
name: executing-plans
description: "Execute an implementation plan inline, task by task, in the current session: the ledger that survives compaction, the per-task completion contract, TDD on every step, and one final whole-branch review. Use when the user chose inline execution, or when no subagent tool is available, and a PLAN.md with an opened execution gate is waiting."
type: process
notes: "runs a plan written by writing-plans; the inline twin of parallel-subagent-delivery"
---

# Executing Plans

> Ported mechanism (obra/superpowers `skills/executing-plans`, MIT; re-scoped by the OpenDIADS
> lineage). The ruling-not-stalling discipline, the per-task completion contract, the ledger that
> survives compaction, the single final review pass. Donor scripts re-scoped to manual equivalents:
> the ledger is a file, the briefs are plan sections.

Execute the plan yourself, task by task, in this session: no implementer subagent per task. This is
the inline executor. Its twin, `parallel-subagent-delivery`, dispatches tasks to fresh contexts and
shares the same ledger format, so a plan can change executors mid-flight.

## When to use

- A `docs/plans/<slug>/PLAN.md` exists, its execution gate is **open** (the user said go), and the
  user chose inline execution.
- No subagent tool is available.
- **Not** before the gate opens: this repo's constraint 4 requires explicit user authorization
  before a batch. A plan with `Execution gate: NOT opened` is not executable, no matter how good it
  looks.

## Setup

1. **Confirm the gate.** The plan header must say the user opened execution. If it does not, stop and
   ask. Do not open it yourself.
2. **Workspace and ledger.** Conversation memory does not survive compaction; an inline executor
   that loses its place re-implements tasks whose commits already exist. Track progress in a ledger
   file, not only in todos. Harness todos are a live view; the ledger is the record.
   - Each plan owns `<repo-root>/.agents/tmp/sdd/<plan-basename>/` (git-ignored scratch). Every
     artifact for THIS plan lives there: ledger, briefs, review package. Another plan's directory is
     never yours to read or write.
   - Create the ledger with its identity as the first line:
     `# SDD ledger — plan: <plan file path>`.
   - A task with a `Task <N>: complete` line is DONE — do not redo it; resume at the first task
     without one. Its commit exists in git even when your context no longer remembers making it.
     After compaction, trust the ledger and `git log` over your own recollection.
   - A ledger whose first line names a *different* plan is another plan's progress: leave it, start
     yours fresh.
3. **Read the plan once.** Note its Global Constraints and create a todo per task. If the plan names
   a spec, read that too — the spec is the authority the plan argues from, and conflicts inside the
   plan resolve against it. A plan with no reachable spec gets a ledger note saying so; rulings made
   without one are provisional.
4. **Load `test-driven-development`** before Task 1. It governs every step below; a plan whose steps
   already say "write the failing test first" does not exempt you.
5. **Pre-flight interface scan.** For every task that consumes what an earlier task produces, add a
   ledger row: the two tasks, what one produces against what the other consumes, and what you found.
   Tasks that share nothing get no row; a plan whose tasks share nothing gets the single line
   `Pre-flight: no shared interfaces`. Rule on each conflict a row surfaces, with the spec as the
   binding authority, record the ruling beside its row, and start Task 1. A task's own text is
   checked when you read its brief, not here.

## The task loop

Everything you print and every tool result stays resident for the rest of the session. Redirect long
test output to a file in the workspace and read its tail; read the task brief, not the whole plan.
Bookkeeping rides along with work — a ledger append in the same call as the commit, never in a call
of its own.

For each task:

1. Read its brief (Files / Interfaces / steps) from the plan.
2. **RED**: write the failing test, run it, read the output, see it fail for the right reason.
3. **GREEN**: the minimal implementation that passes.
4. **Run the plan's verification command** for the task and compare against its `Expected:` line.
5. **Commit** by explicit pathspec — this repo's habit: `git add <paths> && git commit`. Do not
   `git add -A`.
6. **Ledger line** in the same call as the commit: `Task <N>: complete — <command> → <result>`.

### The completion contract

Before a task's ledger line, all of the following are true, **with evidence in this session** — not
inferred from the diff looking right:

- Every test the brief names exists and ran in this task, and you read the output.
- The final test run for the task passed; task-done is that run, and it writes the command and result
  into the ledger line.
- Every `Expected:` line in the brief was compared against real output.
- Every deviation from the brief has a `Ruling:` line in the ledger.

If any item is missing, the task is not complete — finish it. A failing run records nothing.

## Final review

Cut the review range from the branch's start commit (`git merge-base master HEAD`), assemble the diff
plus the plan/spec paths and the ledger's `Ruling:` lines into a review package (a file in the
workspace), and review from there.

**With a subagent tool**: dispatch the reviewer on the most capable available model — the whole-branch
review is a judgment task — following `code-review-and-quality` (five axes, severity labels,
verdicts). Give it: the package path, the plan and spec paths, the plan's Review Focus section
verbatim, and a pointer to the `Ruling:` lines so it can weigh your calls. Specify the model
explicitly; an omitted model inherits the session's, which may not be the most capable. This is the
one fresh context the whole run buys. Do not skip it, and do not replace it with your own read.

**Without a subagent tool**: read `code-review-and-quality` and perform that review yourself against
the package, as a separate pass after the last task's ledger line. Write
`Final review: self-review (no subagent tool)` to the ledger, and say so in your final message — a
self-review by the author is weaker than a fresh reviewer, and the user decides whether that is
enough.

## Finish

- Reload the plan and tick the checkboxes that its commits actually closed. The header's status
  line and the `docs/plans/README.md` index row are the authority (D28), not the checkbox count.
- A delivered round moves to `docs/plans/_archive/<slug>/` by `git mv`, and the index row flips to
  delivered with the measured outcome.
- Do not delete the ledger; it is the record the next session resumes from.

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "The gate is implied, they said continue" | Constraint 4: "continue" is not authorization. Ask, or stop. |
| "I remember finishing task 3" | After compaction, trust the ledger and `git log`. Memory is the thing that failed. |
| "The diff looks right, I'll skip the run" | The completion contract requires output you read this session. "Looks right" records nothing. |
| "I'll batch the commits at the end" | A task is one committable unit; batching destroys the resume point and the review range. |
| "The task's expected output differs, close enough" | A deviation needs a `Ruling:` line, not a shrug. |
| "I'll skip the final review, tests pass" | Tests prove behaviour, not that the change is right. Run the review pass. |

## Red Flags

- Starting Task 1 with no ledger identity line.
- A task marked complete with no quoted test output.
- `git add -A` or `git add .` instead of explicit paths.
- A deviation with no `Ruling:` line.
- Final review replaced by "tests are green" with no review pass at all.
- A plan archived while tasks are still uncommitted.
- Ticking checkboxes by hand to make the plan look done.

## Verification (evidence)

- The ledger exists, its first line names the plan, and every task has a `complete` line with its
  command and result.
- `git log` shows one commit per task (or a recorded ruling explaining a merge).
- The review package exists and the final review was performed (subagent or declared self-review).
- The plan header and the `docs/plans/README.md` row reflect the real outcome, quoted.
- `pixi run ci-all` green after the last task.

## Relations

| Skill | Boundary |
|-------|----------|
| `writing-plans` | authors the plan this skill executes |
| `parallel-subagent-delivery` | the dispatch twin; same ledger format, fresh contexts per task |
| `test-driven-development` | governs every step; load it before Task 1 |
| `code-review-and-quality` | the final review's method, whether subagent or self |
| `incremental-implementation` | the slice discipline each task follows |
| `branch-isolation-and-closeout` | when the round should run in a worktree and how it closes |
