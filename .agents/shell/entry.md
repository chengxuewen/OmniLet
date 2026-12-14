# Shell entry — which command namespace am I in?

> Two command namespaces live in this workspace. They are **not** interchangeable,
> and mixing them is the most common mistake when working near the submodule.

| You want | Here (repo root) | Inside `PolyOrch/` |
|---|---|---|
| Run a task | `./omnilet.sh <task>` (or `pixi run <task>`) | `pixi run <task>` with PolyOrch's own `pixi.toml` |
| See the task list | `pixi task list` | `pixi task list` (different list) |
| Governance gates | `pixi run ci` / `pixi run ci-all` | PolyOrch's own `scripts/gate.sh` |
| Regenerate agent layers | `pixi run agent-sync` | not applicable — PolyOrch has its own `.agents/` |

Rules:

- Never pass a PolyOrch task name to `./omnilet.sh`: it is a pure pass-through to
  this repo's `pixi.toml`, so an unknown name fails there, not in PolyOrch.
- Never hand-edit `.qoder/`, `.opencode/agents/`, `AGENTS.md`, `SKILL.md` or
  `CONSTRAINTS.md`: they are generated from `.agents/` (see the ownership table in
  the root `AGENTS.md`).
- The submodule's `.agents/` is its own; this repo does **not** inherit it (card 7-A).
  Run `pixi run drift-report` to see where the two layers differ.
