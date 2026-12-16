---
name: deprecation-and-migration
description: Deprecate and migrate OmniLet surfaces safely: mark the old surface, publish a migration path, keep an alias until consumers move, then remove it with a guard. Use for Rust APIs, WS messages, REST endpoints, config keys, UI contracts.
---

> **Ported** from the same-lineage upstream governance repo (`.refinfo/MediaServo`, MIT).
> Mechanism kept; product-specific content adapted to this repo. Where a command or a path
> below is generic, treat it as an example — the authority is this repo's own rules and
> `AGENTS.md` COMMANDS (`pixi run <task>`, `./omnilet.sh <task>`).

# Deprecation and Migration

> Mark, migrate, then remove. Never delete a public surface silently.

## Trigger Conditions

- Removing or renaming a Rust public API, trait, or config key.
- Changing a wire frame shape (`DownFrame` / `EventFrame`) or a `Patch` op.
- Replacing a compiler CLI surface (`compiler/src/cli.ts`) or a generated runtime API (`omnilet-runtime.js`).
- A consumer-facing behavior needs a compatibility window.
- 用户说“弃用 / 迁移 / 移除旧接口 / 兼容窗口” <!-- c1:allow:trigger -->

## Do Not Use

- An internal refactor with no external consumer: simplify directly.
- A bug fix that keeps the contract: use `debugging-and-error-recovery`.
- A new API design from scratch: use `api-interface-design` first.

## Migration Contract

Every deprecation needs five parts:

1. **Old surface**: exact symbol, message, field, or route.
2. **New surface**: exact replacement.
3. **Detection**: how a consumer knows it is on the old path (warning, log, metric, compile error).
4. **Window**: when removal is allowed and who owns the migration.
5. **Proof**: a test that the old path works during the window and fails after removal.

## Workflow

### 1. Inventory consumers

```bash
rg "<old_symbol_or_field>" crates www scripts docs
```

- Separate in-repo consumers from external ones.
- For wire/schema changes, check `docs/architecture.md` section 3, `packages/rule-schema/schema/`, and both sides: compiler emits, container verifies.
- For config keys, check sample configs and deployment docs.

### 2. Choose the mechanism

| Surface | Mechanism |
|---|---|
| Rust API | `#[deprecated(note = "...")]`, re-export alias, or a shim |
| Wire frame | accept both shapes; emit the new shape; log the old one |
| Manifest schema field | accept old + new in the verifier; warn once; document precedence |
| Config key | accept old + new; warn once; document precedence |
| CLI verb | alias to the new verb; print a one-line warning |

### 3. Publish the migration path

- Add a short migration note with before/after examples.
- Record the decision in `.agents/memorys/decisions.md` (D-series) if it changes a public contract.
- Update the architecture/protocol doc and the changelog.
- Name the removal condition; "later" is not a condition.

### 4. Implement the compatibility layer

- One source of truth for the new behavior; the old surface delegates to it.
- Do not fork the logic; a shim that drifts is worse than no shim.
- Emit a warning once per process/session, not per message.

### 5. Test both sides

- Old surface: still accepted during the window.
- New surface: the canonical path.
- Removal guard: a test or gate that fails when the old surface is reintroduced after the removal date.

### 6. Remove

- Delete the shim and the old docs in one change.
- Run the full gates; search for residuals.
- Record the removal in the same D-entry or a follow-up.

## Anti-Patterns

| Smell | Fix |
|---|---|
| Silent removal | Mark + window + migration note. |
| Forever alias | Set a removal condition and a guard. |
| Two implementations | Old delegates to new; one source of truth. |
| "Deprecated" with no replacement | Publish the new surface first. |
| Only in-repo search | Check external consumers and protocol docs. |

## Exit Criteria

- Old and new surfaces both tested.
- Migration note + decision record exist.
- Warning/detection is observable.
- Removal condition and owner are explicit.
- Gates green; no residual references without a reason.

## Boundaries

- `api-interface-design`: decides the new contract; this skill migrates consumers.
- `incremental-implementation`: slices the rollout; this skill defines compatibility.
- `documentation-and-adrs`: records the decision; this skill executes the migration.

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "No one uses the old surface, I'll delete it" | Prove it: `rg` the symbol across crates, www, scripts, docs. "No one" is a claim, not an inventory. |
| "The alias is permanent" | An alias has a window and an owner. Say when it comes out and who moves the consumers. |
| "The migration note is in the commit" | A commit is not a migration path. Publish it where the consumer looks. |
| "I'll remove the old path in the same commit as the new one" | Then there is no window and no proof the old path worked during it. |
| "It's internal, no need for the contract" | Internal consumers are still consumers; the five-part contract still applies. |

## Red Flags

- A public symbol removed with no deprecation window.
- An alias with no removal date or owner.
- No test that the old path works during the window and fails after removal.
- Protocol docs or sample configs still naming the removed key with no note.
- A "temporary" alias from three releases ago.

## Verification (evidence)

- The consumer inventory output (`rg ...`) is in the reply.
- The five-part contract is written: old, new, detection, window, proof.
- The window test exists and its two states are shown (works now, fails after removal).
- Docs/sample configs updated to the new surface, or carry the deprecation note.
