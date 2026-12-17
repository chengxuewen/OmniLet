### Task 1: splitDirective row-field extension (D22 Card 1) + schema mirror

> Translation note (2026-12-15): English rendering of the Chinese record written 2026-10-26; counts, paths and decisions are as of that date.

**Files:**
- Modify: `packages/rule-schema/schema/table.schema.json` (properties add `forItem`/`forIndex`, string, minLength 1)
- Modify: `compiler/src/types.ts` (TableRow adds `forItem?: string` / `forIndex?: string`) — types.ts is **outside** the [UNCHANGED] list (the list locks only tables/ir/ingest/diag/capabilities/dts); this is Card 1's only allowed type mirror
- Modify: `compiler/src/rewrite.ts` (splitDirective primitive ~246-line region)
- Modify: `compiler/rules/wechat.ts` (v-for row adds `forItem: 'wx:for-item', forIndex: 'wx:for-index'`)

**Interfaces:**
- Consumes: `PRIMITIVES.splitDirective(job: PrimJob, row: TableRow): PrimResult` (rewrite.ts:227 current signature unchanged)
- Produces: row fields `forItem` (v-for item alias attr name, default `'wx:for-item'`) and `forIndex` (default `'wx:for-index'`); default behaviour = today's bytes. Existing WeChat rows explicitly write defaults (self-proving the field path, bytes still unchanged)

- [ ] **Step 1: failing test** — append a describe at the end of `compiler/src/primitives.test.ts` (do not create a new file; reuse its `tables`/`compileFragment` shape; compileFragment at rewrite.test.ts:17 is the same shape, primitives.test.ts already has a local equivalent helper; if the name differs use its existing export, do not copy the implementation):
```ts
describe('splitDirective row-field extension (D22 Card 1)', () => {
  const forRow = (over: Partial<TableRow>): TableRow => ({
    kind: 'directiveMap', s: 'v-for', t: 'data-for', primitive: 'splitDirective', wrap: true, golden: 'g005', ...over,
  })
  it('forItem/forIndex fields rename the alias attrs; defaults = wx: literals', async () => {
    const { loadTables } = await import('../src/tables')
    const { rewrite } = await import('../src/rewrite')
    const { buildTemplateAst } = await import('../src/ir')
    const { serializeAst } = await import('../src/rewrite')
    const html = '<view v-for="(item, idx) in list"><text>{{ item }}</text></view>'
    const t1 = loadTables({ ...emptySet(), directiveMap: [forRow({ golden: 'g005', forItem: 'data-for-item', forIndex: 'data-for-index' })] })
    const r1 = rewrite((await buildTemplateAst(html, 'f')).ast, t1)
    expect(r1.diagnostics).toEqual([])
    expect(serializeAst(r1.outAst)).toContain('data-for-item="item"')
    expect(serializeAst(r1.outAst)).toContain('data-for-index="idx"')
    const t2 = loadTables({ ...emptySet(), directiveMap: [forRow({ golden: 'g005' })] })
    const r2 = rewrite((await buildTemplateAst(html, 'f')).ast, t2)
    expect(serializeAst(r2.outAst)).toContain('wx:for-item="item"')
    expect(serializeAst(r2.outAst)).toContain('wx:for-index="idx"')
  })
})
```
(If primitives.test.ts has no `emptySet` helper, inline `tagMap: [], directiveMap: [], eventMap: [], lifecycleMap: [], exprWhitelist: [], styleRules: [], capabilityRules: []` — gates.test.ts:31 shape.)
- [ ] **Step 2: run red**: `pixi run pnpm --dir compiler exec vitest run src/primitives.test.ts` -> the `data-for-item` expectation fails (today's output is always `wx:for-item`)
- [ ] **Step 3: minimal implementation** — two places inside rewrite.ts splitDirective:
```ts
// at the attrs return (original :246):
return {
  attrs: [...gated.attrs,
    { k: row.forItem ?? 'wx:for-item', v: item },
    { k: row.forIndex ?? 'wx:for-index', v: index }],
  diagnostics: [], paths: gated.paths, scope,
}
```
Add two fields to TableRow in types.ts (with comment: D22 Card 1, field names pinned, semantics = alias attr names); add same-name string definitions to table.schema.json properties (`additionalProperties: true` already allows them; this step is **contract explicitness** — the schema can run without the rows, but the table-contract doc must mirror them, types/schema dual source in the same commit).
- [ ] **Step 4: make WeChat rows explicit**: rules/wechat.ts v-for row adds `forItem: 'wx:for-item', forIndex: 'wx:for-index'`
- [ ] **Step 5: byte-unchanged proof**: `pixi run pnpm -r test` all green (g001-g030/g100 zero drift is the proof); then run `pixi run pnpm --dir compiler exec vitest run src/primitives.test.ts src/rewrite.test.ts src/codegen.test.ts` once more
- [ ] **Step 6: Commit** `feat(compiler): splitDirective reads alias-attr names from row fields (D22 Card 1; wechat bytes unchanged)`
