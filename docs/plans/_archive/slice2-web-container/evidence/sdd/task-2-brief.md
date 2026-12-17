### Task 2: rules/web.ts all partitions + g-web golden stubs + table-gate load + breakage probe

> Translation note (2026-12-15): English rendering of the Chinese record written 2026-10-26; counts, paths and decisions are as of that date.

**Files:**
- Create: `compiler/rules/web.ts`, golden directories `compiler/tests/golden/g-web-g001/` through `g-web-g019/` (each directory has `in.html` + `expected.out.txt`, content = real recordings, see Step 3)
- Modify: `compiler/tests/gates.test.ts` (P1/P3 probes add web-namespace variants; full assembly in T10; this task places breakage probes first)

**Interfaces:**
- Produces: `export const webTables: RawTableSet` (seven partitions, vocabulary = spec §3.1 full table); golden namespace `g-web-gNNN` (isolated from the WeChat gNNN prefix, LOW-11)
- Consumes: `loadTables(rules, goldenRoot?)` (tables.ts, unchanged)

**web table rows in full** (spec §3.1 row by row, golden ids parallel to WeChat's; `in.html` uses author fragments of the same shape as WeChat rows):
- tagMap: `view->div` (g-web-g001), `text->span` (g-web-g002), `button->button` passthrough (g-web-g003)
- directiveMap: `v-if->data-if` rename+wrap (g-web-g004), `v-for->data-for` splitDirective+wrap+`forItem:'data-for-item'`+`forIndex:'data-for-index'` (g-web-g005), `:key->data-key` keyTransform (g-web-g006), `:class->class` rename+wrap (g-web-g018), `:style->style` rename+wrap (g-web-g019)
- eventMap: `@tap->click` valueMap (g-web-g007)
- lifecycleMap: onLoad/onShow/onHide/onUnload/onLaunch five lifecyclePassthrough rows (g-web-g026..g030)
- exprWhitelist: **field-for-field identical** to wechat.ts:38-52's ten rows (goldens point to g-web-g008..g017)
- styleRules: `rpx->px` (**primitive omitted** — conversion is code in css.ts consuming this row, basis 750 hard-wired in css.ts, D22 Card 3 honest note; golden g-web-g020), `class->omnilet-` classPrefix (g-web-g021), `selector:class/tag/pseudo` three rows (g-web-g022..g024)
- capabilityRules: `storage->omnilet.storage` (g-web-g025)

- [ ] **Step 1: failing test** — append to `compiler/src/tables.test.ts`:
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
- [ ] **Step 2: run red**: `pixi run pnpm --dir compiler exec vitest run src/tables.test.ts` -> red because the web module does not exist
- [ ] **Step 3: land the table + golden stubs (real recordings, not hand-invented)** — write web.ts with the full table above; create a directory per g-web-gNNN, `in.html` copied from the same-number WeChat volume (g020/g022-g025 are codegen volumes; their in.html = the same css row as g020 `view { padding: 10rpx; }`, the comma vocabulary `storage` etc. — WeChat volumes' in.html has this shape); `expected.out.txt` starts as a single-newline placeholder, then the Step 4 recording loop overwrites it with `serializeAst` measured bytes (rewrite row volumes) or leaves codegen volumes (g-web-g020..g025's expected is recorded by T3's codegen volume tests; this task only puts in.html + non-empty placeholder, the gate only checks non-empty). **Note**: g-web-g020..g025's expected will not match before T3 records them because the non-empty placeholder has no real content — so this task's load test asserts only that `loadTables` does not throw + vocabulary fields (gate 302 checks only non-empty, not content; content comparison is in T3/T4's volume loops).
- [ ] **Step 4: record rewrite row volumes** — run a temporary recording script once (one-off, not committed): `pixi run pnpm --dir compiler exec tsx -e "…"` or temporarily inside tables.test.ts a `process.env.RECORD_WEB_REWRITE='1'` branch writes g-web-g001..g019's expected (= web-table rewrite+serializeAst output, copy the rewrite.test.ts harness pattern); remove the branch after recording and commit the measured bytes. Assert div/span/data-if/data-for/data-for-item/click all appear in their volumes.
- [ ] **Step 5: full gate**: `pixi run pnpm -r test` (WeChat goldens zero drift + web load green)
- [ ] **Step 6: Commit** `feat(compiler): web rule table (7 partitions, spec §3.1) + g-web golden namespace, table-gate proven`
