### Task 2: rules/web.ts 全分区 + g-web 金卷桩 + 表闸装载 + 破坏探针

**Files:**
- Create: `compiler/rules/web.ts`、golden 目录 `compiler/tests/golden/g-web-g001/` 到 `g-web-g019/`（每目录 `in.html` + `expected.out.txt`，内容=真实记录，见 Step 3）
- Modify: `compiler/tests/gates.test.ts`（P1/P3 探针加 web 命名空间变体，T10 再总装，本任务先放破坏探针）

**Interfaces:**
- Produces: `export const webTables: RawTableSet`（七分区，词表 = spec §3.1 全表）；golden 命名空间 `g-web-gNNN`（与 wechat gNNN 前缀隔离，LOW-11）
- Consumes: `loadTables(rules, goldenRoot?)`（tables.ts，不变）

**web 表行全文**（spec §3.1 逐行落表，golden id 与 wechat 同号并行；`in.html` 用与 wechat 行同形的作者片段）：
- tagMap: `view->div` (g-web-g001)、`text->span` (g-web-g002)、`button->button` passthrough (g-web-g003)
- directiveMap: `v-if->data-if` rename+wrap (g-web-g004)、`v-for->data-for` splitDirective+wrap+`forItem:'data-for-item'`+`forIndex:'data-for-index'` (g-web-g005)、`:key->data-key` keyTransform (g-web-g006)、`:class->class` rename+wrap (g-web-g018)、`:style->style` rename+wrap (g-web-g019)
- eventMap: `@tap->click` valueMap (g-web-g007)
- lifecycleMap: onLoad/onShow/onHide/onUnload/onLaunch 五行 lifecyclePassthrough (g-web-g026..g030)
- exprWhitelist: 与 wechat.ts:38-52 十行**逐字段相同**（golden 指向 g-web-g008..g017）
- styleRules: `rpx->px`（**primitive 缺省**——换算是 css.ts 代码消费此行，basis 750 写死在 css.ts，D22 Card 3 诚实注；golden g-web-g020）、`class->omnilet-` classPrefix (g-web-g021)、`selector:class/tag/pseudo` 三行 (g-web-g022..g024)
- capabilityRules: `storage->omnilet.storage` (g-web-g025)

- [ ] **Step 1: 失败测试**——`compiler/src/tables.test.ts` 追加：
```ts
describe('web table loads through the same three gates (slice 2)', () => {
  it('webTables passes schema/golden/vocab gates and exposes the web vocab', async () => {
    const { webTables } = await import('../rules/web')
    const { loadTables } = await import('../src/tables')
    const t = loadTables(webTables)
    expect(t.tagMap.find((r) => r.s === 'view')!.t).toBe('div')
    expect(t.directiveMap.find((r) => r.s === 'v-for')!.t).toBe('data-for')
    expect(t.directiveMap.find((r) => r.s === 'v-for')!.forItem).toBe('data-for-item')
    expect(t.eventMap.find((r) => r.s === '@tap')!.t).toBe('click')
    expect(t.styleRules.find((r) => r.s === 'rpx')!.t).toBe('px')
    expect(t.capabilityRules.map((r) => r.s)).toEqual(['storage'])
  })
  it('web v-for row is breakage-probed: renaming forItem moves the emitted attr', async () => {
    const { webTables } = await import('../rules/web')
    const { loadTables } = await import('../src/tables')
    const { rewrite } = await import('../src/rewrite')
    const { buildTemplateAst } = await import('../src/ir')
    const { serializeAst } = await import('../src/rewrite')
    const mutated = { ...webTables, directiveMap: webTables.directiveMap.map((r) => r.s === 'v-for' ? { ...r, forItem: 'probe-item' } : r) }
    const r = rewrite((await buildTemplateAst('<view v-for="(i, ix) in xs"></view>', 'p')).ast, loadTables(mutated))
    expect(serializeAst(r.outAst)).toContain('probe-item="i"')
  })
})
```
- [ ] **Step 2: 跑红**：`pixi run pnpm --dir compiler exec vitest run src/tables.test.ts` → web 模块不存在即红
- [ ] **Step 3: 落表 + 金卷桩（真实记录，非手写臆造）**——web.ts 按上文全表落盘；每个 g-web-gNNN 建目录，`in.html` 抄 wechat 同号卷的 in.html（g020/g022-g025 是 codegen 卷，in.html 分别 = g020 同款 css 行 `view { padding: 10rpx; }`、逗号词表 `storage` 等——wechat 卷的 in.html 就是这个形状）；`expected.out.txt` 先写占位单换行再由 Step 4 的记录循环覆盖为 `serializeAst` 实测字节（rewrite 行卷）或留 codegen 卷（g-web-g020..g025 的 expected 由 T3 的 codegen 卷测试记录，本任务先放 in.html + 非空占位，gate 只查非空）。**注意**：g-web-g020..g025 的 expected 在 T3 记录前会因非空但内容空转不匹配——所以本任务装载测试只断言 `loadTables` 不抛 + 词表字段（gate 302 只验非空，不比对内容；内容比对在 T3/T4 的卷循环）。
- [ ] **Step 4: 记录 rewrite 行卷**——临时脚本跑一遍记录（一次性，不入库）：`pixi run pnpm --dir compiler exec tsx -e "…"` 或直接在 tables.test.ts 里临时 `process.env.RECORD_WEB_REWRITE='1'` 分支写入 g-web-g001..g019 的 expected（=web 表 rewrite+serializeAst 输出，模式抄 rewrite.test.ts 的 harness）；记录后移除分支、提交实测字节。断言 div/span/data-if/data-for/data-for-item/click 全部出现在对应卷里。
- [ ] **Step 5: 全门禁**：`pixi run pnpm -r test`（wechat goldens 零漂移 + web 装载绿）
- [ ] **Step 6: Commit** `feat(compiler): web rule table (7 partitions, spec §3.1) + g-web golden namespace, table-gate proven`

