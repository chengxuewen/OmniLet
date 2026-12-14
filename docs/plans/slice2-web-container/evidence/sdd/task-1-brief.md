### Task 1: splitDirective 行字段扩展（D22 Card 1）+ schema 镜像

**Files:**
- Modify: `packages/rule-schema/schema/table.schema.json`（properties 加 `forItem`/`forIndex`，string，minLength 1）
- Modify: `compiler/src/types.ts`（TableRow 加 `forItem?: string` / `forIndex?: string`）——types.ts 在 [UNCHANGED] 清单**外**（清单只锁 tables/ir/ingest/diag/capabilities/dts），此为 Card 1 唯一允许的类型镜像
- Modify: `compiler/src/rewrite.ts`（splitDirective 原语 ~246 行区域）
- Modify: `compiler/rules/wechat.ts`（v-for 行加 `forItem: 'wx:for-item', forIndex: 'wx:for-index'`）

**Interfaces:**
- Consumes: `PRIMITIVES.splitDirective(job: PrimJob, row: TableRow): PrimResult`（rewrite.ts:227 现签名不变）
- Produces: 行字段 `forItem`（v-for 项别名 attr 名，缺省 `'wx:for-item'`）、`forIndex`（缺省 `'wx:for-index'`）；缺省行为 = 今日字节。wechat 现有行显式写默认值（自证字段通路，字节仍不变）

- [ ] **Step 1: 失败测试**——`compiler/src/primitives.test.ts` 末尾追加 describe（不新建文件，沿用其 `tables`/`compileFragment` 形状；compileFragment 在 rewrite.test.ts:17 同款，primitives.test.ts 已有本地等价 helper，若名不同以其现有导出为准，禁止复制实现）：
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
（`emptySet` 若 primitives.test.ts 无此 helper，就地内联 `tagMap: [], directiveMap: [], eventMap: [], lifecycleMap: [], exprWhitelist: [], styleRules: [], capabilityRules: []`——gates.test.ts:31 形状。）
- [ ] **Step 2: 跑红**：`pixi run pnpm --dir compiler exec vitest run src/primitives.test.ts` → `data-for-item` 期望失败（今日输出恒 `wx:for-item`）
- [ ] **Step 3: 最小实现**——rewrite.ts splitDirective 内两处：
```ts
// 返回 attrs 处（原 :246）：
return {
  attrs: [...gated.attrs,
    { k: row.forItem ?? 'wx:for-item', v: item },
    { k: row.forIndex ?? 'wx:for-index', v: index }],
  diagnostics: [], paths: gated.paths, scope,
}
```
types.ts TableRow 加两个字段（带注释：D22 Card 1，字段名钉死，语义=alias attr 名）；table.schema.json properties 加同名字符串定义（`additionalProperties: true` 本就放行，此步是**合同显式化**——schema 不加行也能跑，但表合同文档必须镜像，types/schema 双源同 commit）。
- [ ] **Step 4: wechat 行显式化**：rules/wechat.ts v-for 行加 `forItem: 'wx:for-item', forIndex: 'wx:for-index'`
- [ ] **Step 5: 字节不变证明**：`pixi run pnpm -r test` 全绿（g001-g030/g100 零漂移即证明）；再跑一次 `pixi run pnpm --dir compiler exec vitest run src/primitives.test.ts src/rewrite.test.ts src/codegen.test.ts`
- [ ] **Step 6: Commit** `feat(compiler): splitDirective reads alias-attr names from row fields (D22 Card 1; wechat bytes unchanged)`

