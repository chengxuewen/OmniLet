# Development Workflow

The Feature Implementation Workflow describes the development pipeline: research, planning, TDD, code review, and then committing to git.

## Feature Implementation Workflow

0. **Research & Reuse** _(mandatory before any new implementation)_
   - **GitHub code search first:** Run `gh search repos` and `gh search code` to find existing implementations, templates, and patterns before writing anything new.
   - **Library docs second:** Use Context7 or primary vendor docs to confirm API behavior, package usage, and version-specific details before implementing.
   - **Exa only when the first two are insufficient:** Use Exa for broader web research or discovery after GitHub search and primary docs.
   - **Check package registries:** Search npm, PyPI, crates.io, and other registries before writing utility code. Prefer battle-tested libraries over hand-rolled solutions.
   - **Search for adaptable implementations:** Look for open-source projects that solve 80%+ of the problem and can be forked, ported, or wrapped.
   - Prefer adopting or porting a proven approach over writing net-new code when it meets the requirement.

1. **Plan First**
   - Plan in the main session (`writing-plans`); present scope and get confirmation before code

1.5 **Execution Confirmation Gate** _(mandatory — NEVER skip)_
   - **MUST get explicit user confirmation** before executing ANY plan or todo list:
     - Use the `question` tool with a "Proceed with execution?" prompt (interactive confirm)
     - Wait for user's affirmative response ("confirm", "execute", "yes", "proceed")
   - **What requires confirmation**:
     - Creating or deleting crates/workspace members
     - Moving modules between crates
     - Changing directory structures
     - Altering Cargo.toml features (adding/removing features, deps)
     - Modifying CMake build infrastructure
     - Any multi-step todo list execution
   - **What does NOT count as confirmation**:
     - System directives (TODO CONTINUATION, SYSTEM REMINDER)
     - The word "continue" — means "continue discussing" or "continue with trivial/safe work"
     - Silence or timeout
   - **Process**: Present plan → display confirmation prompt → wait for user → execute only after explicit affirmative

2. **TDD Approach**
   - Write tests first (RED), implement minimally (GREEN), refactor (IMPROVE), verify 80%+ coverage

3. **Code Review**
   - Use **code-reviewer** agent immediately after writing code
   - Address CRITICAL and HIGH issues
   - Fix MEDIUM issues when possible

4. **Commit & Push**
   - Detailed commit messages following conventional commits format (see below)
   - Follow the Pull Request Workflow (see below)

5. **Pre-Review Checks**
   - Verify all automated checks (CI/CD) are passing
   - Resolve any merge conflicts
   - Ensure branch is up to date with target branch
   - Only request review after these checks pass

## Commit Message Format
```
<type>: <description>

<optional body>
```

Types: feat, fix, refactor, docs, test, chore, perf, ci   <!-- read by scripts/commit-lint.py -->

Note: Attribution disabled globally via ~/.claude/settings.json.

## Commit-time gates (installed 2026-12-14)

- `.githooks/commit-msg` judges the message being born: `type(scope): summary`, subject <=120
  chars (warn 100), body as bullets, and the memory disposition of the staged set.
- Durable path staged without a staged ledger entry? Add a trailer:
  `- Memory: <entry or file>` or `- Memory: none (<why, 20+ chars>)`. Nothing staged prints
  `skipped`, never a bare pass.
- `pixi run hooks-install` sets `core.hooksPath .githooks`. That switch **shadows `.git/hooks`
  entirely** — any third-party hook tool that installs there will be silently ignored.

## Pull Request Workflow

When creating PRs:
1. Analyze full commit history (not just latest commit)
2. Use `git diff [base-branch]...HEAD` to see all changes
3. Draft comprehensive PR summary
4. Include test plan with TODOs
5. Push with `-u` flag if new branch

## API Changes Ship With Proof (distilled predecessor lesson)

Every public API addition/change should land with a runnable consumer (example, test, or doc snippet) in the same commit — a feature that compiles but is never executed is unverified. Keep the proportion honest: if an automated check cannot cover a surface yet, say so explicitly instead of implying coverage.

## Governed evolution and multi-session discipline

- Evolution: a proposal card (options, recommendation, source, strategy tag, pre-registered recheck criterion) needs a user ruling; batches cite the ruling id; drafts in `evidence/`, solidify via ruled batch + gates + rollback anchor; merge-back updates the pointer in the same commit; recheck closes.
- Execution: plans are self-contained for the coldest executor and reconcile baseline first; delegated review gets two rounds, then revise the plan.
- Multi-session: one task/batch = one worktree + branch + session; one integration lane re-runs gates on the merged tree; config, `.agents/memorys/*`, and `docs/plans/README.md` have one writer (closeout).
