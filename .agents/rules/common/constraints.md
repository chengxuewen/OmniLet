# Development Constraints

> This is a stub file. Docker & network constraints split to a topic file for on-demand loading.
>
> - [docker.md](docker.md) — Docker & network constraints (volume mounts, UDP port ranges, proxy pitfalls)

<!-- BEGIN:always-on-core -->

## Always-On Core (bottom-line constraints, card T1.1)

The five constraints below are the always-on layer: they hold in every turn, in every role, and
are never traded for speed. Machine-read by `scripts/rules-lint.py` — edit here, never in a host
directory.

| # | Constraint | Why always-on |
|---|------------|---------------|
| 1 | Verify immediately after every change; on failure STOP, re-read, restore — never stack a fix on an unverified failure. | The largest measured token-waste source in this repo's history. |
| 2 | Never weaken, skip or bypass a gate to make a change pass. | Gates are the constitution; weakening one hides the failure it exists to catch. |
| 3 | Never hand-edit a generated layer; edit the source, then `pixi run agent-sync`. | Hand edits are overwritten and corrupt the projection contract (`gate-generated` enforces the shape). |
| 4 | No batch starts without the user's explicit authorization; silence or "continue" is not approval. | Stage gates prevent scope creep and cross-batch mixing. |
| 5 | Every conclusion carries evidence (file:line or a reproducible command); unproven claims are labelled unverified. | Every review and audit role in this repo depends on that standard. |

<!-- END:always-on-core -->

## Git Commit Rules

### Cargo.lock Must Be Committed
**ALWAYS** commit `Cargo.lock` along with dependency changes. This file tracks exact dependency versions and must be in sync with `Cargo.toml`.

Common mistake: Forgetting to `git add Cargo.lock` after `Cargo.toml` changes. This causes build failures for other developers.

**Checklist before committing:**
- [ ] `Cargo.toml` changes committed
- [ ] `Cargo.lock` changes committed (if dependencies changed)
- [ ] `git status` shows clean working tree

## Lockfile Discipline

ALWAYS commit the project's lockfile (`Cargo.lock` / `pixi.lock` / `package-lock.json` / `uv.lock`, whichever applies) along with dependency changes. It tracks exact dependency versions and must stay in sync with the manifest.

Common mistake: forgetting to `git add <lockfile>` after manifest changes — causes build failures for other developers and CI.

**Checklist before committing:**
- [ ] Manifest changes committed
- [ ] Lockfile changes committed (if dependencies changed)
- [ ] `git status` shows clean working tree

## No Stack-Specific Discipline Yet

Environment-management / toolchain conventions will be written here at the stack decisions (D3 engine toolchain / D5 compile-side; toolchain pins land at scaffold — doc-audit G2). Nothing is assumed before that.
