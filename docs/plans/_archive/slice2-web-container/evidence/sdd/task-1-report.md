# Task 1 Report: splitDirective row-field extension (D22 Card 1) + schema mirror

> Translation note (2026-12-15): English rendering of the Chinese record written 2026-10-26; counts, paths and decisions are as of that date.

**Commit:** 0fbee8d `feat(compiler): splitDirective reads alias-attr names from row fields (D22 Card 1; wechat bytes unchanged)`
**Status:** DONE — full gate green, wechat goldens zero drift.

## What changed (5 files, +70/-3)

1. **`compiler/src/rewrite.ts`** (1 line) — splitDirective return attrs:
   `{ k: row.forItem ?? 'wx:for-item', v: item }, { k: row.forIndex ?? 'wx:for-index', v: index }`.
   Signature `(job, row)` untouched (rewrite.ts:227). Comment at :9 kept accurate — emission order unchanged.
2. **`compiler/src/types.ts`** — `TableRow` gains `forItem?: string` / `forIndex?: string` with D22 Card 1 comment (field names pinned, semantics = alias attr name, absent = wechat literals). Allowed: types.ts is outside the kernel-unchanged list.
3. **`packages/rule-schema/schema/table.schema.json`** — `forItem`/`forIndex` added to `properties` (string, minLength 1, descriptions). Contract explicitness mirror; types/schema in same commit per brief.
4. **`compiler/rules/wechat.ts`** — v-for row now carries explicit `forItem: 'wx:for-item', forIndex: 'wx:for-index'` (byte-identical output; self-proves the field pathway).
5. **`compiler/src/primitives.test.ts`** — new describe per brief Step 1.

## TDD trail

- **Red:** appended test -> failed exactly at the alias expectation:
  `expected ... toContain('data-for-item="item"')` but output had `wx:for-item="item"` (hardcoded) — the precise defect D22 Card 1 removes.
- **Green (implementation):** all three expectations pass with row fields AND with defaults.
- Kernel files untouched: verified by diff surface (tables.ts/ir.ts/ingest.ts/diag.ts/capabilities.ts/dts.ts absent from the commit).

## Test evidence (all commands via pixi run)

| Command | Result |
|---|---|
| `pnpm --dir compiler exec vitest run src/primitives.test.ts` | 28 passed (was 27 + new 1) |
| `pnpm --dir compiler exec vitest run src/primitives.test.ts src/rewrite.test.ts src/codegen.test.ts` | 113 passed (brief Step 5 focused set) |
| **`pnpm -r test` (full gate, run twice: pre-commit + post-fix)** | **4 projects, 227 tests, 0 failed** — console 1, runtime 1, rule-schema 18, compiler 15 files / 207 tests |
| `pnpm --dir compiler exec tsc --noEmit` | clean |

Golden g001–g030/g100: zero drift across the full suite = the byte-identity proof for the wechat target.

## Deviations from brief (both test-shape level, flagged)

1. **Test made async→sync.** The brief's snippet used `await import(...)` + `await buildTemplateAst(...)`; primitives.test.ts already static-imports `rewrite`, `serializeAst`, `buildTemplateAst`, `loadTables` (brief's own parenthetical: "if the name differs use its existing export"). Followed the existing exports; `buildTemplateAst` here is sync (verified signature).
2. **`emptySet()` needed real rows.** A bare-empty set tripped gates 208 (`view`/`text` not in tagMap) and 209 (`Identifier` not in exprWhitelist) before the alias assertion could bite. Added minimal rows inside the local helper: `view`/`text` passthrough (g001/g002), `Identifier` whitelist (g008) — same shapes as wechat.ts.
3. **`forRow()` zero-arg** fails tsc (`golden` required in `TableRow`); brief's own body already passed `{ golden: 'g005' }` — kept that literal.

## Concerns

None blocking. One observation for downstream tasks: the new test's `data-for-item` case uses `t: 'data-for'` for the list attr — Tasks 2-3 web rows will supply their own `forItem`/`forIndex` values (e.g. plain `data-for-item` without the wx namespace collision concern does not arise since splitDirective only reads the two new fields).
