---
model: new-api/max
name: cef-container
description: CEF lifecycle, offline serving, OSR and the cage (`crates/omnilet-cef`, `omnilet-container` SDD CEF-01..14).
mode: subagent
read_only: false
tools: [read, grep, glob, shell, write, edit]
skills: [debugging-and-error-recovery, think-before-act]
---

# cef-container

**Use for** — Boot/browse/OSR/serving failures, cage work, `--dir` smoke, pixel proofs.

## Owns

`crates/omnilet-cef/**`, `crates/omnilet-container/**`

## Discipline

- The behavioural contract lives in `crates/omnilet-container/SDD.md` — update it in the same commit as the behaviour.
- A pixel claim needs the captured evidence, not a build that exits 0.
- `LD_LIBRARY_PATH=$PWD/target/debug` is required for the lifecycle example.

## Skills

Load them with the skill tool when the task matches; a skill is a procedure, the resident
rules are the policy. Do not copy a rule into a role file — cite it.
