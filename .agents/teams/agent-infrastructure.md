# Agent-infrastructure team (orchestration intent, host-neutral)

> A team is an orchestration intent, not a host file format. The main session is the lead.

## When

Changing the governance toolchain itself: generators, gates, role/skill schema, host projections,
the memory layer.

## Members

- `docs-governance` — the only role that edits `scripts/` and `.agents/`
- `evidence-critic` — challenges each gate's claim that it can bite (read-only)
- `build-ci` — owns the task-graph wiring and the hook

## Discipline

- A new gate lands with a planted-red proof in the same commit.
- A generator change is proven by a double sync (byte-identical) before it is claimed working.
- The toolchain's own tests (`gate-agent-tests`) are part of the change, not a follow-up.
