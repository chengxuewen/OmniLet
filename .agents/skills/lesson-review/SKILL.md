---
name: lesson-review
description: "Batch session review: systematically extract lessons learned, write them to project memory. Use after long debugging sessions (>1h or >3 failed attempts), when user corrects multiple errors, after build fixes, on '总结经验'/'更新记忆'/'记录教训'/'回顾会话', or via the /lesson-review command."  # <!-- c1:allow:trigger -->
---

# lesson-review — Batch Lesson Consolidation

## Trigger Conditions

- The user says "总结经验" / "更新记忆" / "记录教训" / "回顾会话" (summarize experience / update memory / record lessons / review the session) <!-- c1:allow:trigger -->
- A long debugging session ends (>1h or >3 failed attempts)
- After the user points out multiple errors
- After solving a problem that took >30min
- The `/lesson-review` command

## Relation to Rules and Skills

```
think-before-act  →  [action]  →  lesson-memory  →  doc-audit
   (consult)                      (instant capture)     (periodic audit)
                    lesson-review ← batch gap-fill
```

| | `lesson-memory` rule (C9) | `lesson-review` skill |
|---|---|---|
| Timing | instant (after every error, auto-triggered) | batch (session end / user-triggered) |
| Method | reflex | interactive review |
| Granularity | single lesson | full-session scan |
| Complement | first line of defense (miss nothing) | second line of defense (no misjudgment + categorization) |

- `think-before-act` (consultation): check existing lessons before acting, avoid repeats
- `lesson-memory` (C9 rule): write **instantly and automatically** after every error, no user request needed
- `lesson-review` (this skill): **batch review** at session end, fill gaps, categorize and archive
- `doc-audit` (audit): periodically check memory-file self-consistency

## Flow

### Step 1: Scan the session

Review which moments in this session triggered the rule but may have been missed:

- compile/build failures
- >1 failed attempt before locating the root cause
- user corrections of approach/preference
- surprise discoveries ("原来如此" / "没想到" — so-that's-how / didn't-expect-that) <!-- c1:allow:trigger -->
- problems that took >30min
- post-edit syntax corruption (unbalanced braces, duplicate lines, etc.)

### Step 2: Extract one by one (5-question checklist)

For each finding, complete:

1. **What went wrong?** (symptom description)
2. **Why did it go wrong?** (root-cause analysis)
3. **What's the right way?** (solution)
4. **How to prevent it?** (check command / constraint)
5. **Where to store it?** (per the storage-target table)

### Step 3: Write

Write using the target file's template format.

- Important lessons → full template (symptom + root cause + solution, three elements)
- Trivial fixes (1 line / no branch / no side effects) → 1-line capture, no full template

### Step 4: Verify

- [ ] every pitfall has a verify field (check command — how to confirm the fix)
- [ ] every convention is grep/lint verifiable
- [ ] no duplicates with existing entries (confirm by grepping the target file)
- [ ] decisions.md numbering is contiguous (no gaps)
- [ ] cross-references correct (e.g. pitfalls citing conventions)
- [ ] high-frequency/high-cost lessons flagged for CI-gate upgrade if needed

## Output Format

```markdown
## Session lessons summary — YYYY-MM-DD

### Recorded (N items)
1. [title] → pitfalls.md
2. [title] → conventions.md
...

### Not recorded (no need)
- [reason: one-off issue / already recorded / environment-specific]

### Upgrade suggestions
- [a lesson suggests adding a CI gate, reason: repeated 3+ times / cost >1h]
```

## Storage targets (per project config)

Applies to any project; just adjust the paths:

```
- technical pitfalls → {pitfall_log}      # this repo: .agents/memorys/pitfalls.md
- dev constraints    → {conventions}       # this repo: .agents/memorys/conventions.md
- architecture decisions → {decisions}     # this repo: .agents/memorys/decisions.md
- runnable checks  → {checks}              # this repo: .agents/rules/common/edit-safety.md
- testing rules    → {test_rules}          # this repo: .agents/rules/common/testing.md
- security rules   → {security_rules}      # this repo: .agents/rules/common/security.md
- Rust coding      → {rust_coding_style}   # this repo: .agents/rules/rust/coding-style.md
- project status   → {status}              # this repo: .agents/memorys/status.md
```

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "Nothing worth recording this session" | Every session with a correction, a surprise, or a failed attempt has a lesson. Scan before concluding nothing. |
| "I'll write it next time" | The session's context is the thing that evaporates. Write it now. |
| "One-line fix, no need for the template" | Trivial-fix capture is one line, not zero. Record the line. |
| "The lesson is obvious, everyone knows it" | Then the pitfall already exists — grep for it. If it does not, it is not obvious enough. |
| "A rule file edit is enough" | A rule without a runnable check is advice. Add the command. |

## Red Flags

- A session with >3 failed attempts and an empty "Recorded" list.
- A pitfall with no Verification line.
- A convention with no grep/lint command behind it.
- A new entry that duplicates one already in the file (grep missed).
- A repeated, high-cost lesson with no CI-gate upgrade suggestion.

## Verification (evidence)

- The session summary lists N recorded items with their target file.
- Each pitfalls entry has symptom / root cause / solution / verification.
- `grep` confirms no duplicate id (the numbering gates enforce this on commit).
- `pixi run ci-all` still green after the memory edits.
