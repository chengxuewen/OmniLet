---
name: debugging-and-error-recovery
description: Systematic debugging for OmniLet: reproduce, capture evidence, localize the layer, narrow with bisect or a minimal input, fix minimally, add a regression guard, and roll back safely. Use when a test, build, gate, or runtime behavior is wrong.
---

> **Ported** from the same-lineage upstream governance repo (`.refinfo/MediaServo`, MIT).
> Mechanism kept; product-specific content adapted to this repo. Where a command or a path
> below is generic, treat it as an example — the authority is this repo's own rules and
> `AGENTS.md` COMMANDS (`pixi run <task>`, `./omnilet.sh <task>`).

# Debugging and Error Recovery

> Reproduce before you fix. A fix without a reproduction is a guess.

## Trigger Conditions

- A test, build, clippy, or `pixi run ci` / `all-gates` segment is red.
- Runtime behavior is wrong but nothing crashes (silent bug).
- A compiled web package misbehaves in the browser, or the CEF container paints/serves/probes wrongly, with no stack trace.
- A browser-tier spec regresses.
- 用户说“调试 / 复现 / 定位根因 / 回归 / 先别改” <!-- c1:allow:trigger -->

## Do Not Use

- Design or scope decisions: use `think-before-act` or `brainstorming`.
- Pure performance tuning: use `performance-optimization`.
- A known style/lint failure with an obvious fix: fix it directly and run the gate.

## Workflow

### 1. Reproduce deterministically

```bash
pixi run lint
pixi run test
cargo test -p <crate> <test_name> -- --nocapture
RUST_BACKTRACE=1 cargo test -p <crate> <test_name>
```

- Write the exact command and the exact failure text.
- If it is intermittent, record the rate and the conditions (package, browser, viewport, timing).
- For browser-tier symptoms, capture the failing spec and the compiled package before changing code.

### 2. Capture evidence before editing

- Full error, not the last line.
- Logs and spans around the failure; include timestamps and IDs.
- `git log --oneline -10`, `git diff`, and the last known-good commit.
- The gate or test that should have caught it.

### 3. Localize the layer

| Layer | Typical evidence | First probe |
|---|---|---|
| Rust crate | panic, type error, failing unit test | `cargo test -p <crate>` |
| C ABI / FFI | crash at the boundary, ABI mismatch | no ABI gate exists yet — `pixi run test` + a hand diff of the bindgen output |
| CEF container | boot/serving/OSR regression | `cargo run -p omnilet-cef --example cef_lifecycle` (SDD CEF-01..14) |
| Console surface | network error, stale UI | browser devtools (the console slice has not started) |
| Agent/tooling | generator drift, gate red | `pixi run gate-agents` |
| Browser tier | compiled web package misbehaves | the Playwright spec under `compiler/tests/browser/` |

### 4. Narrow

- Shrink the input: one stream, one codec, one frame, one route, one config key.
- Use `git bisect` when the regression window is known.
- Disable one variable at a time; never change two layers in one probe.

### 5. Fix minimally

- Change the smallest surface that removes the cause.
- Do not refactor while debugging; park cleanups for a separate change.
- If the fix is risky, prefer a reversible change or a feature flag over a rewrite.

### 6. Add a regression guard

- Rust: unit test for the exact failure; `proptest` for input-space bugs; `insta` for output shape.
- Protocol: a WS/REST contract test.
- UI: a deterministic browser check or a data-path assertion.
- Gate: a planted-failure self-test if the bug was in a guard.

The guard must fail without the fix and pass with it.

### 7. Verify and recover

```bash
pixi run lint
pixi run test
pixi run ci
```

- Quote the before/after evidence.
- If the fix is not safe, document the rollback and stop; do not leave a half-fix.

## Exit Criteria

- Reproducible on demand, or nondeterminism quantified.
- Root cause stated in one sentence.
- Minimal fix + regression guard, both verified.
- Relevant gates green; no unrelated changes in the diff.

## Anti-Patterns

| Excuse | Reality |
|---|---|
| "I'll change this and see" | Without a reproduction you cannot tell whether it is fixed or moved. |
| "The test is flaky, ignore it" | Flakiness is a bug; capture the rate and root-cause it. |
| "Skip the test to get green" | Hiding the symptom breaks the gate's meaning. |
| "It only fails on my machine" | Compare the pixi environment and the exact profile. |
| "No time for a regression test" | The test is the proof; without it the bug returns. |

## Boundaries

- `think-before-act`: decides whether to act; this skill runs the debugging loop.
- `performance-optimization`: measures and tunes; this skill fixes correctness.
- `test-harness`: generates coverage skeletons; this skill proves one failure.

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "I know what it is, let me just fix it" | A fix without a reproduction is a guess. Reproduce first. |
| "It's flaky, ignore it" | Flaky means a real non-determinism. Find it or record the 5-run evidence. |
| "The env is broken, not the code" | This repo burned a month on an untested "environmental" cause (PIT-18). Bisect before blaming the env. |
| "I'll add a regression test after" | The guard is part of the fix. A fix with no guard regresses silently. |
| "Fixed on retry, moving on" | A retry that passes is the bug hiding. Capture why the first failed. |

## Red Flags

- A fix landed with no reproduced failure.
- An environmental cause asserted without a probe that confirms it.
- A regression guard skipped "because it's obvious".
- The same error twice in a session with no pitfall written.
- A `--no-verify` or gate bypass used to get past a red.

## Verification (evidence)

- The reproduction command and its output, before the fix.
- The failing layer named (test / gate / runtime / env) with the evidence that localized it.
- The minimal fix, and the same reproduction now passing.
- The regression guard test exists and was observed failing before the fix.
- A PIT entry if the session took >3 attempts or the cause was non-obvious.
