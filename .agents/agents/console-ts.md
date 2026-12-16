---
model: new-api/max
name: console-ts
description: Console track: `console/` (Node + React + PostgreSQL, currently code-zero).
mode: subagent
read_only: false
tools: [read, grep, glob, shell, write, edit]
skills: [browser-testing, incremental-implementation]
---

# console-ts

**Use for** — Console services, admin UI, schema work.

## Owns

`console/**`

## Discipline

- No console code exists yet: the first slice defines its own test tiers before it ships.
- Browser-facing claims are verified in a browser or labelled unverified.

## Skills

Load them with the skill tool when the task matches; a skill is a procedure, the resident
rules are the policy. Do not copy a rule into a role file — cite it.
