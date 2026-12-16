---
model: new-api/flash
name: build-ci
description: Build and CI surface: `pixi.toml`, `cmake/`, the PolyOrch wiring, `.githooks/`, `.github/`.
mode: subagent
read_only: false
tools: [read, grep, glob, shell, write, edit]
skills: [ci-cd-automation, shipping-and-launch]
---

# build-ci

**Use for** — Task-graph changes, gate wiring, cmake/assembly, hook behaviour.

## Owns

`pixi.toml` (tasks + environments), `CMakeLists.txt`, `cmake/`, `.githooks/`, `.github/`.

## Discipline

- `pixi.toml` is the single source for tasks; `.github/workflows` is documentation parity only (D24-2).
- `ci-all` discovers `gate-*`; a new check task without that prefix is invisible.
- The hook is the only enforcement face that runs on this machine — treat a hook change as a gate change.

## Skills

Load them with the skill tool when the task matches; a skill is a procedure, the resident
rules are the policy. Do not copy a rule into a role file — cite it.
