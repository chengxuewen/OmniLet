# Code Edit Safety

> **Target audience**: AI agents editing this repository's source code.
> **Violation of these rules causes token waste from repeated fix cycles.**
> **Provenance**: rules distilled from the predecessor project's editing rounds (full history: `.refinfo/VisiaEngine/.agents/rules/common/edit-safety.md`). Lessons are project-agnostic; example paths/commands cited inside entries may reference predecessor files — treat those as illustrations, not as paths that exist here.
> **Violation of these rules causes token waste from repeated fix cycles.**

## Tool Selection

| Change Size | Tool | Reason |
|-------------|------|--------|
| Rewrite entire function/file | `write` | Guarantees brace balance, no stale lines |
| ≤20 line single-location edit | `edit` | Minimal diff, safe for small changes |
| Structural pattern replacement | `ast_grep_replace` | Syntax-aware, preserves matching |
| Complex multi-file refactor | Delegate to subagent | Isolated context, verify independently |

## Forbidden Patterns

| Anti-Pattern | Why |
|--------------|-----|
| `sed` for code modification | Quote escaping errors, regex silent failures |
| Multiple sequential `edit` calls without re-reading | Line numbers drift, stale hash IDs |
| Deleting a line by replacing with empty `lines: []` and assuming brace count is still correct | May leave unbalanced braces |
| Appending `}` to "fix" an unclosed delimiter without counting braces first | Masks root cause, may create double-close |

## Verify Immediately

After EVERY code change (edit, write, or ast_grep_replace):

```
Rust:   cargo check -p <crate>       (5-15s)
TS/TSX: npx tsc --noEmit             (3-5s)
YAML:   docker compose config --quiet (compose files)
Shell:  bash -n <script>             (shell scripts)
```

## Brace Safety Checklist

Before marking any multi-line edit complete, verify:
- [ ] Every `{` has a matching `}` at the same indent level
- [ ] Every `(` has a matching `)`
- [ ] Every `[` has a matching `]`
- [ ] No duplicate function definitions or closing braces
- [ ] `cargo check` / `tsc --noEmit` passes

## When to Delegate

Delegate to a `deep` category subagent when:
- The change touches 3+ files
- The change requires understanding cross-module dependencies
- You've failed the same edit 2+ times

The subagent gets a clean context, reads the files fresh, and applies all changes atomically.

## Architectural Decision Gate (NON-NEGOTIABLE)

Before implementing ANY architectural change (protocol, data flow, transport mode, API contract):
- **ALWAYS ask the user first** using the `question` tool with explicit options
- **NEVER fall back to an alternative architecture** without user approval
- **NEVER silently switch** from the agreed architecture (e.g., CEF → wry on Linux — D16/D18 retired that) even if it seems "easier"
- **NEVER implement a workaround** that changes the system's design without explicit user consent

If the agreed approach fails, report the failure and ask: "Approach X failed because of Y. Suggest switching to Z. Proceed?"

## Test Execution Constraint (NON-NEGOTIABLE)

After claiming tests are written or features are working:
- **ALWAYS run the tests** against the live system. Writing test files without executing them is a violation.
- **ALWAYS report actual test output** — pass/fail counts, error messages. Never claim "tests pass" without evidence.
- **E2E tests MUST run against the actual running service**, not mocked endpoints.
- If tests fail, fix them in the same turn. Do not defer to "later".

## Verification Honesty (NON-NEGOTIABLE)

- **NEVER claim a feature works based on a partial test.** A Python WS test passing does NOT mean the browser flow works.
- **ALWAYS verify at the actual user-facing layer.** If the feature is browser-based, test in the browser. If it's API-based, test with curl.
- **ALWAYS report exactly what was tested and what was NOT tested.** Example: "Python WS test passed. Browser flow NOT yet verified."
- **NEVER present a component test as end-to-end proof.** Each layer must be verified independently.
- **If you cannot verify at the user-facing layer, say so explicitly.** Do not imply success.

## Feature Flag Discipline

- **ALL required features MUST be in `default` features** in Cargo.toml — never require manual `--features` for core functionality
- **Build commands in docs MUST include all features** — never document `cargo build` without required features
- **Before running server, ALWAYS verify**: `cargo build -p <app-crate>` (with defaults) produces working binary
- **If a feature is optional, it must be explicitly opt-out** (disable with `--no-default-features`)

## Self-Verification Requirement (NON-NEGOTIABLE)

- **ALWAYS verify browser-based features yourself using Playwright MCP tools** (`local-playwright_browser_navigate`, `local-playwright_browser_evaluate`, etc.)
- **NEVER ask the user to test what you can test yourself.** If Playwright is available, use it.
- **After fixing a browser bug, ALWAYS re-test in the browser** before reporting the fix.
- **Report the actual browser console output** as evidence of verification.

## User Confirmation Before Edit (NON-NEGOTIABLE)

- **NEVER start editing files without explicit user approval.** Describing a plan ≠ approval to execute.
- **When user asks 'what can be done' or 'is it possible to...', they are asking a question, not giving an instruction to edit.** Answer the question. Do NOT edit files.
- **Before editing, present the plan AND use the `question` tool to confirm.** Wait for affirmative response before touching files.
- **Silence / 'continue' / timeout ≠ approval.** Only explicit 'yes' / 'do it' / 'execute' counts.

## Process Management (shell)

- **NEVER use `pgrep -f` / `pkill -f` with a pattern that matches your own shell command line** (e.g. `pgrep -f "<my-binary>"` from a bash tool whose command string contains that literal) — it kills the shell itself, hanging the tool. Use `pgrep -x <exact-process-name>` (matches process name only, e.g. `<my-binary>`), or exclude own PID.
- **Killing + relaunching in one shell command** can kill the just-started process (SIGTERM/SIGHUP to the process group on tool timeout). Launch with `setsid nohup ... < /dev/null & disown` and verify with `pgrep -x` in a separate call.
- **Port-in-use on relaunch** (e.g. `Failed to bind 0.0.0.0:9801`) almost always means the old process survived the kill — verify with `ss -tlnp | grep <port>` and kill by PID.
- **Container-recreated services lose apt-installed tools** (gdb etc.) — install debug tools in the Dockerfile dev target, not per-container.

**Source**: debugging round (2026-08-04: pgrep -f self-kill, container rebuild loses gdb)

## Network Tooling (bash)

- **curl to localhost must use --noproxy**: when the bash environment has `http_proxy` set, `curl http://127.0.0.1:5173` routes through the proxy → timeout/hang (manifests as "Vite unresponsive"). Use `curl --noproxy "*" http://127.0.0.1:PORT/`.
- **Container tcpdump filtering beware of NAT**: packets from host to container subnet (172.18.0.2) have their source IP rewritten to the gateway (172.18.0.1) — `not host 172.18.0.1` filters out the local browser/application traffic too. Distinguish by **source port** (host fixed port vs browser random port), not by source IP.

**Source**: debugging round (2026-08-04)

## Git Recovery Operations

- **Batch `git restore <paths>` to recover staged deletions may not fully write back all directories** — `git ls-files` (index) has files but the disk (worktree) is empty, and grep returns nothing for that directory. Root cause: `restore` is incomplete for staged-deletion paths. **Prefer `git checkout HEAD -- <paths>`** (forces write-back from HEAD to the worktree).
- **Verification must be exhaustive, not sampled**: after recovering/deleting N directories, check each one with `for d in ...; do echo "[$d] index=$(git ls-files $d/ | wc -l) worktree=$(ls $d/ 2>/dev/null | wc -l)"; done` — index and worktree counts must all match. Checking only some directories = missed (precedent: 10 directories recovered but only 7 actually written back, 3 empty on disk went undetected).

**Source**: 2026-08-06 .agents trim recovery round

### 9. Grep current state before consecutive edits in the same area

**Rule**: when making consecutive edits to the same file/function/area, run `grep -c "<anchor line content>" <file>` before each edit to confirm uniqueness;

**Blocking condition**: making a 2nd consecutive edit to the same function without grep verification; committing with duplicate insertions still present.

(full case: [edit-safety-cases.md](edit-safety-cases.md) §9)

### 12. Forbidden: running cargo fmt indiscriminately — workspace format drift

**Rule**: forbidden to run `cargo fmt` / `pixi run cargo fmt` without arguments or with `-- <path>` — cargo fmt's `--` parameter is **NOT path filtering**; it formats the entire workspace; and this workspace has rustfmt version drift (historical files' format disagrees with current rustfmt expectations; a full fmt produces a 112-file / 3000+ line diff). For single-file formatting use `rustfmt --edition 2024 <file>` (the rustfmt CLI supports single files), or maintain style manually.

**Blocking condition**: attempting single-file formatting with cargo fmt; not verifying the diff scope after fmt.

(full case: [edit-safety-cases.md](edit-safety-cases.md) §12)

### 19. Gate commands must not end in a pipe (the tail program eats rc) — shipped-broken, proven 2026-09-16

**Rule**: the exit code of `cmd | tail -1 && next` is **tail's** (always 0) — after a red gate is swallowed by the pipe, commit/chaining proceeds as usual (this case: cmake-smoke's syntax was broken yet after `| tail -1` it still ran `&& git add`; the broken script entered the repo and took a follow-up entry to square the books). Discipline: (1) gate assertions use bare commands (`cmd > log 2>&1; rc=$?`; display with `tail log` as a separate statement); (2) when chaining is mandatory use `set -o pipefail` or `${PIPESTATUS[0]}`; (3) before judging green from `grep -cE '<word-list>'`, prove the word list covers every failure shape of that step (same blind spot as `Diff in` missing from the fmt assertion vocabulary — fmt failure prints neither ✗ nor error).
**Precedent**: the 2026-09-16 B1d band (two files in the fmt segment were never rustfmt-ed; the assertion vocabulary lacked `Diff in` → a false-green "FAILED=0" entered the repo; closed at 4dc7f4f).
**Verification**: `bash -c 'false | tail -1 && echo BAD'` must print BAD — the counter-example on record; eyeball every gate call site with `grep -nE '\| *(tail|head).*&&'`.
**Blocking condition**: a newly added gate command ends in a pipe without pipefail.

(full case: [edit-safety-cases.md](edit-safety-cases.md) §19)

### 41. Subagent report = claim, disk = truth — verify BOTH directions (2026-10-21, proven by the spec-review team failing in both directions)

**Rule**: when a subagent/background-task report mentions files, verify with `git status --short` (snapshot before dispatch → compare after recovery) in **both directions** before trusting it: ① claims "written to disk" but the disk shows nothing (in one session the librarian produced 5 profiles verbally across two rounds with zero git changes — a "config valid"-style fake completion); ② claims "read-only, untouched" but the disk gained files (the compiler-tech-audit wrote an internals file against its read-only mandate — the file happened to be a treasure, but procedurally it is still drift). Report narrative never enters adjudication; disk diffs do. The dispatch prompt says "read-only" or "write to path X" explicitly; recovery checks against those words.
**Verification**: the controller's next command after task recovery = `git status --short` (sample `test -f` on each file the report claims to touch).
**Blocking condition**: committing work based on a subagent's "I wrote it" claim without seeing the file on disk; or skipping the status check based on an "I didn't touch it" claim.

(full case: [edit-safety-cases.md](edit-safety-cases.md) §41)

## Case index — full text in [edit-safety-cases.md](edit-safety-cases.md)

- batch edits — verify each operation separately
- 8. Multi-line edit replacement must verify l...
- 9. Grep current state before consecutive edi...
- 10. Python batch replacement scripts must wri...
- 11. Large markdown appends use heredoc, not e...
- 12. Forbidden: running cargo fmt indiscrimina...
- 13. Batch edit hits hash mismatch → full re-r...
- 14. Repo-level renames/batch edits are agent-...
- 15. Bash script cleanup pkill/pgrep + set -e
- 16. pkill/pgrep -f pattern containing own cmd...
- 17. After a heredoc python block comes a comm...
- 18. Insert-style rewrites must consume the ol...
- 19. Gate commands must not end in a pipe
- 20. rustfmt only eats the .ts/.rs whitelist
- 21. team_create inline long JSON specs fail p...
- 22. Writing IR construction code from memory...
- 23. Root of pixel-predicate false greens: the...
- 24. Self-proof samples must take lines from t...
- 25. Semantic refactors must first check "time...
- 26. A batch script's self-description must ma...
- 27. Long markdown/script writes: the outer he...
- 28. Re-anchor every check that greps a transl...
- 29. Directory moves re-derive every CARGO_MAN...
- 30. Supplier logic changes need the build tre...
- 31. A FORCE/override/knob-composite mechanism...
- 32. Command-embedded scripts must be single-l...
- 33. Redundancy claims need a delete-probe, no...
- 34. Renaming/moving a file must sweep LIVE ex...
- 35. A generated-text assertion is decoration...
- 36. Before an audit claim enters any table, e...
- 37. Announced work MUST carry its tool call i...
- 38. Repo state has a ONE-TURN shelf life -- r...
- 39. Proxy routing: --noproxy '*' is for LOCAL...
- 40. crates.io: use the China mirror
- 41. Subagent report = claim, disk = truth
