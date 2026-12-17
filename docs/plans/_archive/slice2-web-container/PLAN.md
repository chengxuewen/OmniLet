# compile-slice-2 (web / owned-container target + container closed loop) Implementation Plan

> Translation note (2026-12-15): English rendering of the Chinese record written 2026-10-26; counts, paths and decisions are as of that date.
> Status: ✅ delivered 2026-12-17 (archived; machine acceptance red-lines covered by the 2026-12-14 green logs; residual T4/manual browser-matrix items tracked in mvp-checklist).

> **For agentic workers:** REQUIRED SUB-SKILL: Use parallel-subagent-delivery (recommended) or executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the same `counter` source (zero source changes) with `--target web` emits a static web package; the same package stays alive in both a bare-browser consumer (localStorage) and a CEF container consumer (native bridge storage) — the "author DSL -> compile -> owned container -> alive" closed loop all green (container verdict = non-blank pixel frame + DOM-state probe readback of the initial value).

**Architecture:** second rule table `web.ts` (same RawTableSet seven partitions) loaded through the existing three gates; zero kernel behaviour change except `splitDirective` reads row fields (D22 Card 1, WeChat artifact bytes unchanged); web-side codegen = new html.ts/css.ts + manifest envelope generator (files/sha256/minEngineVersion) + appjson web branch + js.ts call-site parameterization; web runtime self-contained vendor (facade/expr-evaluator/dom-adapter/storage/vendor-entry), storage dual-mode lazy probe (bridge surface preferred, no fallback on failure); container headless proof loop reuses the T7 bridge + echo mode (eval result channel does not exist, native side polls for the verdict).

**Tech Stack:** TypeScript + Node (>=22, pixi environment), @vue/compiler-dom, @vue/reactivity 3.5.44, @babel/core (preset-typescript), postcss, esbuild, ajv, vitest (+jsdom+node:vm), Playwright (first wiring in this repo, devDep); Rust: cef-rs (signatures always read from vendored bindings), serde_json, sha2 (new in omnilet-cef).

**Spec:** `docs/plans/_archive/slice2-web-container/design.md` (D22 revised edition; executors and reviewers both read it; this plan's tasks reference its §1 red lines, §3.1 vocabulary, §4 zero new diagnostics, §5 acceptance matrix, §7 deferred minors, §8 reopen triggers).

## Global Constraints

- All commands go through `pixi run` (D11 single environment source); pnpm runs as `pixi run pnpm …`
- **Per-task closing gate**: `pixi run pnpm -r test` full green (WeChat side fresh-run, numbers per that run — LOW-8 forbids citing static 206) + with `RECORD_GOLDEN` unset WeChat goldens byte-zero drift (g001-g030 + g100-counter-out)
- **Kernel [UNCHANGED]**: `tables.ts`, `ir.ts`, `ingest.ts`, `diag.ts`, `capabilities.ts`, `codegen/dts.ts` zero changes in this slice (any diff = review rejection); `rewrite.ts` allows only the D22 Card 1 row-field extension (splitDirective reads item/index names, defaults = current literals)
- **Zero new diagnostic codes**: illegal web table rows go through 301-303 table gates, out-of-bounds words through 201-205/209, capabilities 401, TS forms 122/123/204 (spec §4; "adding a target needs no new diagnostic code" is itself the D5 validation)
- rpx->px basis 750 hard-wired (1rpx=0.5px @375px, D22 Card 3); dsl-spec §4 already synced, no further change
- web v1 event modifiers unsupported (`.stop` silently dropped, D22 Card 6); expression whitelist identical to WeChat (`?.`/`??`/calls absent — widening = expr.ts kernel revision, not a table row, spec §8)
- CEF/cef-rs API signatures always copied from vendored bindings / existing `bridge.rs`/`lib.rs` usage; writing from memory is forbidden (#22 discipline)
- C2: replies and docs ban circled-number glyphs (U+2460-24FF); use 1. 2. 3. / A / B / -
- C3: old-text sync for any ruling-related wording lands in the same commit as the spec revision (this slice's dsl-spec §4 already landed with D22; no new ruling surface during plan execution)
- deferred minors: spec §7's 17 slice-1 tails fold into "clean up when touching that file", no dedicated task; new web event-modifier gap recorded in README (T10)
- File-form red line: artifacts LF, 2 spaces, no timestamps/absolute paths (NORMALIZATION.md); manifest envelope = hash the finalized artifacts (artifacts first, envelope second, no cycle)
- Container-side red line: eval result channel does not exist (lib.rs:499 hard-codes "null") — **no test may assert the return value of `backend.eval(...)`**; assertions go only through native storage observation (echo mode, D22 Card 4)
- Proxy routing: Playwright browser download goes through the system proxy (#39/#40; measured working on this machine with `http_proxy=10.144.0.1:7897`), `--noproxy '*'` is forbidden

## File Structure

```
compiler/
├── package.json                                        (T9: +playwright devDep)
├── rules/
│   ├── wechat.ts                                       (T1: add forItem/forIndex fields to the v-for row)
│   └── web.ts                                          [NEW] (T2)
├── src/
│   ├── rewrite.ts                                      (T1: splitDirective row fields)
│   ├── compileProject.ts                               (T4: target dispatch)
│   ├── cli.ts                                          (T4: --target)
│   ├── vendor.ts                                       (T6: target parameter)
│   ├── codegen/
│   │   ├── html.ts                                     [NEW] (T3)
│   │   ├── css.ts                                      [NEW] (T3)
│   │   ├── manifest.ts                                 (T3: envelope emitManifestEnvelope)
│   │   ├── appjson.ts                                  (T3: web branch)
│   │   ├── js.ts                                       (T3: web call site)
│   │   └── wxml.ts wxss.ts dts.ts                      [UNCHANGED]
├── runtime/
│   ├── wechat/                                         [UNCHANGED]
│   └── web/
│       ├── facade.ts                                   [NEW] (T5)
│       ├── expr-evaluator.ts                           [NEW] (T5)
│       ├── dom-adapter.ts                              [NEW] (T6)
│       ├── storage.ts                                  [NEW] (T7)
│       └── vendor-entry.ts                             [NEW] (T6)
├── tests/
│   ├── fixtures/counter/                               [REUSED, zero changes]
│   ├── golden/g-web-g001..g-web-gNNN/                  [NEW] (T2/T3/T4, RECORD_GOLDEN=1)
│   ├── web-behavior.test.ts                            [NEW] (T9, Playwright)
│   └── out-web/                                        (T10 human-eye tier artifact directory)
crates/omnilet-cef/
├── Cargo.toml                                          (T8: +sha2 serde_json)
├── src/bridge.rs                                       (T8: storage handlers + store_root)
└── src/lib.rs                                          (T8: validate_manifest_version)
crates/omnilet-container/
└── src/main.rs                                         (T8: proof-loop extension)
```

---

### Task 1: splitDirective row-field extension (D22 Card 1) + schema mirror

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

### Task 2: rules/web.ts all partitions + g-web golden stubs + table-gate load + breakage probe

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

### Task 3: web codegen family (html/css/manifest envelope/appjson branch/js call site)

**Files:**
- Create: `compiler/src/codegen/html.ts`, `compiler/src/codegen/css.ts`, `compiler/src/codegen/css.test.ts`, `compiler/src/codegen/html.test.ts`
- Modify: `compiler/src/codegen/manifest.ts` (append `emitManifestEnvelope`; the original `emitManifest` untouched — zero change on the WeChat side)
- Modify: `compiler/src/codegen/appjson.ts` (append the web branch `emitAppEntryJs`)
- Modify: `compiler/src/codegen/js.ts` (append `emitPageJsWeb(ts, pageName): JsResult` — web call site: factory still `createPage`, runtimeRel relative path unchanged, only the require target is the same `omnilet-runtime.js`; one-line body forwarding to `emitModuleJs`)

**Interfaces:**
- Produces:
  - `emitHtml(pages: readonly { name: string }[], opts: { title: string }): string` — shell: `<div id="app"></div>` mount point + one `<script type="text/omnilet-template" data-page="<name>">` template block per page (the template delivery tailoring point, see reconciliation (a) at the end) + `<script src="./omnilet-runtime.js"></script>` + `<script src="./main.js"></script>`
  - `emitPageTemplate(pageName: string, outAst: readonly OutNode[]): string` — content of a single page's `text/omnilet-template` block (reuses wxml.ts's render logic shape, but emits real div/span tags + data-* attributes + `{{expr}}` interpolation kept as-is)
  - `emitCss(css: string, file: string, tables: TableSet): CssResult` — `{ code: string; diagnostics: Diag[] }`; rpx->px (1rpx=0.5px, basis 750 constant `RPX_BASIS = 750`); selector whitelist goes through `selectorWhitelist(tables)` + `classPrefixPolicy(tables)` (existing tables.ts exports, **shared not copied**)
  - `emitManifestEnvelope(files: readonly { path: string; bytes: string | Uint8Array }[], pkg: { packageVersion: string; minEngineVersion: string }): string` — `{ schemaVersion: 1, minEngineVersion, packageVersion, files: [{ path, hash: 'sha256:<hex>', size }] }` sorted by path; hash over final bytes (String encoded UTF-8); **no signature value** (placeholder object `{ "algorithm": "ed25519", "value": "" }`, spec §1 non-goal)
  - `emitAppEntryJs(ts: string): JsResult` — web branch: `emitModuleJs(ts, { file: 'app.ts', factory: 'createApp', runtimeRel: './omnilet-runtime.js' })`; output written as `main.js` (file-name attribution is T4 assembly; this function only produces code)
- Consumes: `OutNode` (rewrite.ts), `TableSet`/`selectorWhitelist`/`classPrefixPolicy` (tables.ts/rewrite.ts), `emitModuleJs` (js.ts:87)

- [ ] **Step 1: failing test** — `compiler/src/codegen/html.test.ts`:
```ts
import { describe, expect, it } from 'vitest'
import { emitHtml, emitPageTemplate } from './html'
import type { OutNode } from '../rewrite'

describe('emitHtml web shell', () => {
  it('mount point + one template block per page + runtime/main script tags', () => {
    const html = emitHtml([{ name: 'pages/index/index' }], { title: 'counter' })
    expect(html).toContain('<div id="app"></div>')
    expect(html).toContain('<script type="text/omnilet-template" data-page="pages/index/index">')
    expect(html).toContain('<script src="./omnilet-runtime.js"></script>')
    expect(html).toContain('<script src="./main.js"></script>')
  })
  it('template block carries emitted elements verbatim; braces preserved', () => {
    const tpl = emitPageTemplate('pages/index/index', [
      { kind: 'el', tag: 'div', attrs: [{ k: 'data-if', v: '{{ready}}' }], children: [{ kind: 'interp', raw: 'count' }] },
    ] satisfies OutNode[])
    expect(tpl).toContain('<div data-if="{{ready}}">')
    expect(tpl).toContain('{{count}}')
  })
})
```
`compiler/src/codegen/css.test.ts`:
```ts
import { describe, expect, it } from 'vitest'
import { emitCss } from './css'
import { loadTables } from '../tables'
import { webTables } from '../../rules/web'

const t = loadTables(webTables)

describe('emitCss rpx->px (basis 750) + shared whitelist', () => {
  it('10rpx -> 5px; class prefixed via classPrefixPolicy (same-source row)', () => {
    const r = emitCss('.box { color: #333; padding: 10rpx; }', 't.css', t)
    expect(r.diagnostics).toEqual([])
    expect(r.code).toBe('.omnilet-box { color: #333; padding: 5px; }\n')
  })
  it('id selector rejects 212 — same band, zero new codes', () => {
    expect(emitCss('#top { color: red; }', 't.css', t).diagnostics.map((d) => d.code)).toEqual([212])
  })
  it('at-rules reject 212 (parity with wxss whitelist philosophy)', () => {
    expect(emitCss('@media screen { .a { color: red; } }', 't.css', t).diagnostics.map((d) => d.code)).toEqual([212])
  })
})
```
- [ ] **Step 2: run red**: `pixi run pnpm --dir compiler exec vitest run src/codegen/html.test.ts src/codegen/css.test.ts` -> module does not exist
- [ ] **Step 3: minimal implementation** — css.ts structure copies wxss.ts (postcss parse -> walkAtRules/walkRules -> same rejectReason/prefixClasses logic; rpx replacement at the declaration layer: `value.replace(/(-?\d+(?:\.\d+)?)rpx/g, (_, n) => `${Number(n) * 0.5}px`)`, constant `const RPX_PX = 0.5 // 1rpx=0.5px @375px viewport, basis 750 (D22 Card 3)`); html.ts builds the shell with template strings + `render` copies wxml.ts's switch shape (tags are already real tags after the web table mapping, attributes as-is, `{{}}` as-is). manifest.ts appends:
```ts
import { createHash } from 'node:crypto'
export const ENVELOPE_FILE = 'manifest.json'
export function emitManifestEnvelope(
  files: readonly { path: string; bytes: string | Uint8Array }[],
  pkg: { packageVersion: string; minEngineVersion: string },
): string {
  const list = [...files].sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0)).map((f) => {
    const bytes = typeof f.bytes === 'string' ? Buffer.from(f.bytes, 'utf8') : f.bytes
    return { path: f.path, hash: `sha256:${createHash('sha256').update(bytes).digest('hex')}`, size: bytes.length }
  })
  return `${JSON.stringify({ schemaVersion: 1, minEngineVersion: pkg.minEngineVersion, packageVersion: pkg.packageVersion, files: list, signature: { algorithm: 'ed25519', value: '' } }, null, 2)}\n`
}
```
appjson.ts appends `emitAppEntryJs` (one line forwarding to emitModuleJs as above).
- [ ] **Step 4: manifest volume recording** — overwrite `g-web-g025`'s expected with the measured bytes of `emitManifestEnvelope([{path:'index.html',bytes:'x'}], {packageVersion:'0.1.0',minEngineVersion:'0.1.0'})` (do volume comparison in css.test.ts or a new manifest-web describe, copying codegen.test.ts:112's VOLUMES loop pattern); overwrite g-web-g020 with the measured `emitCss('view { padding: 10rpx; }','t.css',t).code` (`view { padding: 5px; }`).
- [ ] **Step 5: full gate**: `pixi run pnpm -r test`
- [ ] **Step 6: Commit** `feat(compiler): web codegen family — html shell+template blocks, css rpx->px basis-750, manifest envelope (files+sha256+minEngineVersion)`

### Task 4: compileProject target dispatch + CLI --target web + dual-target same-source red line + isolation probe

**Files:**
- Modify: `compiler/src/compileProject.ts` (target: 'wechat' | 'web'; web branch loads webTables, ingest platform:'web', codegen goes through html/css/manifestEnvelope, no app.json, app.ts->main.js, envelope generated last)
- Modify: `compiler/src/cli.ts` (`--target wechat|web`, default wechat, error message reuses the usage line)
- Create: `compiler/src/same-source.test.ts`
- Create golden: `compiler/tests/golden/g-web-g100-counter-out/` (RECORD_GOLDEN=1 recording)

**Interfaces:**
- Produces: `compileProject({ root, outDir, target: 'web', mode? }): Promise<CompileResult>` — web artifact file set (spec §2 + tailoring point (a)): `index.html`, `pages/index/index.js`, `pages/index/index.css`, `manifest.json`, `omnilet.manifest.json`, `omnilet.d.ts`, `omnilet-runtime.js`, `main.js`. fail-closed semantics unchanged: any diagnostic -> zero file writes (envelope included); envelope = generated after all other file bytes are finalized (artifacts first, envelope second).
- Consumes: `webTables` (T2), `emitHtml/emitPageTemplate/emitCss/emitManifestEnvelope/emitAppEntryJs/emitPageJsWeb` (T3), `buildVendor` (T6 adds the target parameter later; this task initially places `buildVendor(mode)` as today, synced when T6 changes the signature)

- [ ] **Step 1: failing test** — `compiler/src/same-source.test.ts` (spec §5 red line 4 named test):
```ts
import { createHash } from 'node:crypto'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterAll, describe, expect, it } from 'vitest'
import { compileProject } from './compileProject'

const SRC = dirname(fileURLToPath(import.meta.url))
const fixture = join(SRC, '..', 'tests', 'fixtures', 'counter')
const dirs = [mkdtempSync(join(tmpdir(), 'omnilet-same-wx-')), mkdtempSync(join(tmpdir(), 'omnilet-same-web-'))]
afterAll(() => dirs.forEach((d) => rmSync(d, { recursive: true, force: true })))

describe('red-line 4: same source compiles clean on BOTH targets, --target is the only delta', () => {
  it('fixture hash unchanged between compiles; both ok', async () => {
    const hash = () => createHash('sha256').update(`${fixture}:` + ['app.json', 'app.ts', 'pages/index/index.html', 'pages/index/index.ts', 'pages/index/index.css', 'pages/index/index.json'].map((f) => require('node:fs').readFileSync(join(fixture, f))).join('|')).digest('hex')
    const before = hash()
    const wx = await compileProject({ root: fixture, outDir: dirs[0]!, target: 'wechat' })
    const web = await compileProject({ root: fixture, outDir: dirs[1]!, target: 'web' })
    expect(wx.ok).toBe(true)
    expect(web.ok).toBe(true)
    expect(hash()).toBe(before)
    expect(web.artifacts).toContain('index.html')
    expect(web.artifacts).toContain('manifest.json')
    expect(web.artifacts).not.toContain('app.json')
  })
  it('red-line 5: wechat dispatch does not import webTables; rename probe keeps wechat output byte-identical', async () => {
    const src = await import('node:fs').then((fs) => fs.readFileSync(join(SRC, 'compileProject.ts'), 'utf8'))
    const webBranch = src.slice(src.indexOf("target === 'web'"), src.indexOf("target === 'wechat'") + 2000)
    // wechat dispatch region must not reference web tables (cross-table isolation grep)
    const wxRegion = src.slice(src.indexOf('function compileProject'), src.indexOf("target === 'web'")) + src.slice(src.indexOf("target === 'wechat'"))
    expect(wxRegion.includes('webTables')).toBe(false)
    void webBranch
  })
})
```
(The isolation probe's grep target = compileProject.ts source text; the `target === 'web'`/`target === 'wechat'` strings come from this task's own implementation, so writing the test first is red. The rename probe's byte-level proof is carried by g100 zero drift — whether web.ts exists or not never touches WeChat rows.)
- [ ] **Step 2: run red**: `pixi run pnpm --dir compiler exec vitest run src/same-source.test.ts` -> target:'web' type error/assertion red
- [ ] **Step 3: minimal implementation** — compileProject.ts:
```ts
target?: 'wechat' | 'web'
// station 1:
const isWeb = (options.target ?? 'wechat') === 'web'
const tables = loadTables(isWeb ? webTables : wechatTables)
const units = ingest(root, { platform: isWeb ? 'web' : 'wechat' })
```
compilePage adds a target branch: for web, templates go through `emitPageTemplate` (into index.html's block), css through emitCss (`${page.name}.css`), js through emitPageJsWeb, page json not emitted; the app-level web branch has no mergeAppJson and does `files.set('main.js', emitAppEntryJs(units.app.ts).code)` (when app.ts is absent, emitAppEntryJs gets `export default {}` default source — skip directly, write no main.js, the web package has no app-level behaviour); at the end the web branch:
```ts
if (isWeb) {
  const envelopeFiles = [...files.entries()].filter(([rel]) => rel !== ENVELOPE_FILE).map(([path, bytes]) => ({ path, bytes }))
  files.set(ENVELOPE_FILE, emitManifestEnvelope(envelopeFiles, { packageVersion: '0.1.0', minEngineVersion: '0.1.0' }))
}
```
cli.ts: `--target` parsing (`'wechat' | 'web'`, illegal value reports usage), passed through to compileProject.
- [ ] **Step 4: record the web full-chain golden** — before `RECORD_GOLDEN=1 pixi run pnpm --dir compiler exec vitest run src/codegen.test.ts`, append a web full-chain describe in codegen.test.ts (file-set assertion + per-file byte comparison against g-web-g100-counter-out, copy :262's g100 describe pattern; the `RECORD_GOLDEN` branch writes to disk); run once to record, run again to confirm zero drift. spot-pin: `index.html` contains the template block, `pages/index/index.js` contains `require('../../omnilet-runtime.js')` and `createPage(`, `manifest.json`'s files array contains all 7 files with hash prefix `sha256:`, no `app.json`.
- [ ] **Step 5: full gate**: `pixi run pnpm -r test` (WeChat g100 zero drift + web g-web-g100 green)
- [ ] **Step 6: Commit** `feat(compiler): --target web end-to-end (target dispatch, CLI flag, g-web-g100 full-chain golden, same-source + isolation red-lines)`

### Task 5: runtime/web facade + expr-evaluator + one-way contract test

**Files:**
- Create: `compiler/runtime/web/facade.ts`, `compiler/runtime/web/expr-evaluator.ts`, `compiler/src/web-expr.test.ts`

**Interfaces:**
- Produces:
  - facade.ts: `export { reactive, ref, computed, watch, effect, toRaw } from '@vue/reactivity'` (same four author words, the same two lines as wechat/facade.ts)
  - expr-evaluator.ts: `evalExpr(raw: string, scope: Record<string, unknown>): unknown` — dsl-spec §1 grammar (data reads/arithmetic/comparison/three primitives/literals; no calls/`?.`/`??`); paths drill into scope by `.`; for-alias scope is passed in by dom-adapter (`data-for-item`/`data-for-index` name bindings)
- Consumes: dsl-spec §1 grammar (same grammar as src/expr.ts — the runtime is a **superset implementation of the compile-time whitelist and must be equal**, a one-way contract)

- [ ] **Step 1: failing test** — `compiler/src/web-expr.test.ts`:
```ts
import { describe, expect, it } from 'vitest'

describe('runtime expr-evaluator (dsl-spec §1 grammar)', () => {
  it('path / arithmetic / comparison / ternary / literals', async () => {
    const { evalExpr } = await import('../runtime/web/expr-evaluator')
    const scope = { count: 3, list: ['a', 'b'], item: 'a', ready: true }
    expect(evalExpr('count', scope)).toBe(3)
    expect(evalExpr('count + 1', scope)).toBe(4)
    expect(evalExpr('count * 2 >= 6', scope)).toBe(true)
    expect(evalExpr("ready ? 'y' : 'n'", scope)).toBe('y')
    expect(evalExpr('item', scope)).toBe('a')
    expect(evalExpr('!ready', scope)).toBe(false)
  })
  it('one-way contract: every compile-accepted sample evaluates; call/optional-chain rejected', async () => {
    const { evalExpr } = await import('../runtime/web/expr-evaluator')
    expect(() => evalExpr('foo(1)', {})).toThrow(/call|whitelist/i)
    expect(() => evalExpr('a?.b', {})).toThrow(/whitelist|chaining/i)
    expect(() => evalExpr('a ?? b', {})).toThrow(/whitelist/i)
  })
})
```
- [ ] **Step 2: run red**: `pixi run pnpm --dir compiler exec vitest run src/web-expr.test.ts` -> module does not exist
- [ ] **Step 3: minimal implementation** — expr-evaluator.ts: port src/expr.ts's tokenize+ExprParser (**copy and trim rather than import** — src/ is compile-time, runtime/ gets bundled into artifacts, importing a compile-time module would pull node:fs into the bundle; file-header comment states "copy of src/expr.ts grammar, sync obligation = one-way contract test"); after ExprNode traversal add `evaluate(node, scope)`: path -> drill, lit -> JSON value, bin/log/un/cond -> direct JS operator mapping.
- [ ] **Step 4: one-way contract test** — append to web-expr.test.ts: enumerate 10 positive cases with src/expr.ts's `parseExpr` (one-to-one with wechat.ts exprWhitelist's ten rows), assert `parseExpr(x).ok === true` and `evalExpr(x, scope)` does not throw and the value matches hand calculation; 3 negative cases (call/`?.`/`??`) rejected on both sides.
- [ ] **Step 5: full gate**: `pixi run pnpm -r test`
- [ ] **Step 6: Commit** `feat(runtime): web facade (same 4 words) + expr-evaluator with one-way compile>=runtime contract test`

### Task 6: dom-adapter (whole-region repaint/microtask queue/event delegation/detach hook) + vendor-entry (require shim) + buildVendor target

**Files:**
- Create: `compiler/runtime/web/dom-adapter.ts`, `compiler/runtime/web/vendor-entry.ts`, `compiler/src/dom-adapter.test.ts`
- Modify: `compiler/src/vendor.ts` (`buildVendor(mode, target: CompileTarget = 'wechat')` — ENTRY switches on target between `runtime/wechat|web/vendor-entry.ts`; cache key adds target; `RUNTIME_VERSION = '0.1.0-slice2'`)
- Modify: `compiler/src/compileProject.ts` (web branch `buildVendor(mode, 'web')`)

**Interfaces:**
- Produces:
  - `createPage(def: PageDef): void` (web version) — def shape = codegen/js.ts contract (`{ state, methods, onLoad, onShow, onHide, onUnload }`); first call: state->reactive, render effect registered onto the microtask flush queue, `data-page` template block read -> `evalExpr` evaluates data-if/data-for -> whole-region innerHTML rebuild inside `#app`, root-level event delegation (click -> nearest `[data-omnilet-event]` -> methods); lifecycle: onLoad called on page load (once), onShow/onHide hook `document.visibilitychange`, onUnload hooks detach + `beforeunload`, onLaunch called once when the first page mounts (module-level `launched` flag, F9)
  - `window.omnilet.page.detach(): void` — stop effects, detach visibilitychange/beforeunload, clear `#app` (the hook for the browser-tier detach-freeze assertion)
  - flush queue: `queueFlush(render)` microtask coalescing (double write in one tick -> one repaint, named scheduler = test-honesty F5)
  - `buildVendor(mode: CompileMode, target?: 'wechat' | 'web'): Promise<string>`
- Consumes: `evalExpr` (T5), `omnilet.storage` (T7's storage.ts attached to vendor-entry globals), `@vue/reactivity` (stop effect = `runner.effect.stop()`, same API shape as adapter.ts:28)

**Testability key** (this task's TDD panel): the DOM interaction surface converges to injection points — `createPage(def, doc?: Document)`'s second parameter defaults to `globalThis.document`; tests pass a fake Document (hand-written minimal stub: createElement/querySelectorAll/addEventListener/removeEventListener), no jsdom needed. Repaint assertions look only at the `innerHTML` string and queue call count.

- [ ] **Step 1: failing test** — `compiler/src/dom-adapter.test.ts`:
```ts
import { describe, expect, it } from 'vitest'

type FakeEl = { tagName: string; attrs: Record<string, string>; children: FakeEl[]; innerHTML?: string; textContent?: string }
function fakeDoc(): Document & { root: FakeEl; querySelAll: FakeEl[]; listeners: Map<string, EventListener> } {
  const listeners = new Map<string, EventListener>()
  const root: FakeEl = { tagName: 'DIV', attrs: { id: 'app' }, children: [] }
  const doc = {
    root, listeners, querySelAll: [] as FakeEl[],
    createElement: (tag: string): FakeEl => ({ tagName: tag.toUpperCase(), attrs: {}, children: [] }),
    querySelector: (sel: string) => (sel === '#app' ? (root as unknown as Element) : null),
    querySelectorAll: () => doc.querySelAll as unknown as Element[],
    addEventListener: (t: string, l: EventListener) => void listeners.set(t, l),
    removeEventListener: (t: string) => void listeners.delete(t),
    visibilityState: 'visible',
  }
  return doc as never
}

describe('dom-adapter whole-region repaint (fake Document, no jsdom)', () => {
  it('initial paint from template block state; write -> one repaint per microtask (same-tick merge)', async () => {
    const { createPage } = await import('../runtime/web/dom-adapter')
    const { reactive } = await import('../runtime/web/facade')
    const doc = fakeDoc()
    let repaints = 0
    const state = reactive({ count: 0 })
    createPage(
      {
        state,
        methods: { inc() { state.count++ } },
        pageName: 'pages/index/index',
        template: '<div data-if="{{ready}}"><span>{{count}}</span><button data-omnilet-event="inc">+1</button></div>',
        exprs: ['ready', 'count'],
      },
      doc as unknown as Document,
      () => { repaints++ }, // render-sink injection: counts whole-region rebuilds
    )
    await Promise.resolve() // flush microtask queue
    expect((doc.root.innerHTML ?? '').toContain('<span>0</span>')).toBe(true)
    state.count++
    state.count++ // same tick
    await Promise.resolve()
    expect(repaints).toBe(2) // initial + ONE merged repaint (not 3)
    expect(doc.root.innerHTML).toContain('<span>2</span>')
  })
  it('detach hook stops repaints and removes listeners', async () => {
    const { createPage } = await import('../runtime/web/dom-adapter')
    const doc = fakeDoc()
    const g = globalThis as { omnilet?: { page?: { detach?: () => void } } }
    createPage({ state: { n: 0 }, methods: {}, pageName: 'p', template: '<span>{{n}}</span>', exprs: ['n'] }, doc as unknown as Document)
    await Promise.resolve()
    expect(typeof g.omnilet?.page?.detach).toBe('function')
    const paints = doc.root.innerHTML
    g.omnilet!.page!.detach!()
    expect(doc.root.innerHTML).toBe('') // region cleared
    expect(doc.listeners.has('visibilitychange')).toBe(false)
    void paints
  })
})
```
(`template`/`exprs`/`pageName` are explicit injection parameters — vendor-entry's createPage wrapper reads the template block from the DOM and calls it; fake-doc tests need no real DOM. The render-sink third parameter defaults to the built-in innerHTML rebuild.)
- [ ] **Step 2: run red**: `pixi run pnpm --dir compiler exec vitest run src/dom-adapter.test.ts` -> module does not exist
- [ ] **Step 3: minimal implementation** — dom-adapter.ts (~150 lines):
```ts
// runtime/web/dom-adapter.ts — whole-region repaint (spec §3, 3A), named flush
// scheduler (test-honesty F5), root event delegation (survives repaint),
// detach test hook (browser tier freezes via window.omnilet.page.detach()).
import { effect } from './facade'
import { evalExpr } from './expr-evaluator'

type AnyRecord = Record<string, unknown>
type PageDef = { state?: AnyRecord; methods?: AnyRecord; pageName: string; template: string; exprs: string[] }
let launched = false // F9: onLaunch fires ONCE at FIRST page mount

export function createPage(def: PageDef, doc: Document = globalThis.document, repaint?: () => void): void {
  const g = globalThis as { omnilet?: AnyRecord }
  g.omnilet = g.omnilet ?? {}
  const state = (def.state ?? {}) as AnyRecord
  const host = doc.querySelector('#app') as { innerHTML: string } | null
  let stopped = false
  let queued = false
  const renderRegion = (): void => {
    // whole-region rebuild: data-if falsy drops the node; data-for repeats with
    // data-for-item/index aliases fed into evalExpr scope; {{expr}} unwrapped.
    host!.innerHTML = renderTemplate(def.template, state, def.methods ?? {})
    if (repaint) repaint()
  }
  const runner = effect(() => {
    void state // observe: touch every top-level key via render reads
    renderRegion()
    if (!queued) {
      queued = true
      Promise.resolve().then(() => { queued = false; renderRegion() })
    }
  })
  const onVis = (): void => { /* onShow/onHide per doc.visibilityState */ }
  doc.addEventListener('visibilitychange', onVis)
  const onUnload = (): void => { def.onUnload?.() }
  doc.addEventListener('beforeunload', onUnload)
  ;(g.omnilet as AnyRecord).page = {
    detach: () => {
      if (stopped) return
      stopped = true
      runner.effect.stop()
      doc.removeEventListener('visibilitychange', onVis)
      doc.removeEventListener('beforeunload', onUnload)
      if (host) host.innerHTML = ''
    },
  }
  def.onLoad?.()
  if (!launched) { launched = true; (globalThis as AnyRecord).__omniletOnLaunch?.() }
  // root-level click delegation: bound ONCE, survives innerHTML rebuilds
  doc.addEventListener('click', (ev: Event) => {
    const t = (ev.target as { closest?: (s: string) => Element | null })?.closest?.('[data-omnilet-event]')
    const method = t?.getAttribute('data-omnilet-event')
    if (method) (def.methods as AnyRecord)[method as string]?.()
  })
  void onVis
}
// renderTemplate: template -> region string. data-if="{{x}}" strip -> falsy omit;
// data-for + data-for-item/index -> repeat; {{e}} -> evalExpr(e, scopeWithAliases).
// (implementation ~40 lines, string-building only — no DOM mutation inside)
function renderTemplate(tpl: string, state: AnyRecord, methods: AnyRecord): string { void tpl; void state; void methods; return '' /* replaced in this step */ }
```
(Inside Step 3, complete renderTemplate: regex slicing of `data-if="{{…}}"` / `data-for="{{…}}"` / `{{…}}` three marker kinds; event attrs emitted as `data-omnilet-event="inc"`; the exprs array is unused by this implementation and may stay as a contract surface.)
- [ ] **Step 4: vendor-entry + buildVendor** — `runtime/web/vendor-entry.ts`:
```ts
// F4: the browser require shim for emitted CJS require-heads is owned HERE —
// emitted pages are CJS (`const { reactive, createPage } = require('../../omnilet-runtime.js')`)
// but <script> tags give the bundle only a global. vendor-entry installs both faces:
export { reactive, ref, computed, watch } from './facade'
export { createPage } from './dom-adapter'
export { storage } from './storage'
// --- global + require shim (esbuild platform=neutral keeps `module` free) ---
declare const module: { exports: Record<string, unknown> }
const api = { reactive, ref, computed, watch, createPage, storage }
if (typeof globalThis !== 'undefined') {
  (globalThis as Record<string, unknown>).omnilet = { ...(globalThis as Record<string, unknown>).omnilet as object, storage }
}
if (typeof module !== 'undefined' && module.exports) Object.assign(module.exports, api)
```
vendor.ts: ENTRY becomes `const ENTRY = (target) => resolve(dirname(fileURLToPath(import.meta.url)), '..', 'runtime', target === 'web' ? 'web' : 'wechat', 'vendor-entry.ts')`; `buildVendor(mode, target = 'wechat')` cache key `` `${target}:${mode}` ``; banner adds `target=${target}`.
- [ ] **Step 5: bare vm smoke** — append to dom-adapter.test.ts: after loading the web-target artifact `omnilet-runtime.js` in a node:vm bare context (device-detach.test.ts:20 loadVendorBareVm shape), `typeof module.exports.createPage === 'function'` and it loads successfully with window/document/process undefined (esbuild define NODE_ENV already proven by WeChat T11; the web entry must not introduce new global dependencies).
- [ ] **Step 6: full gate + Commit**: `pixi run pnpm -r test`; `feat(runtime): web dom-adapter (whole-region repaint, microtask flush, delegation, detach hook) + vendor-entry require shim + buildVendor(target)`

### Task 7: storage.ts dual-mode probe + bare vm unit tier (device-detach mode)

**Files:**
- Create: `compiler/runtime/web/storage.ts`, `compiler/src/storage.test.ts`

**Interfaces:**
- Produces: `export const storage: { get(key: string): Promise<string | null>; set(key: string, value: string): Promise<void> }`
  - Lazy probe (once on first call): `typeof window.omnilet?.storage?.get === 'function' && typeof window.cefQuery === 'function'` -> bridge mode (get wraps `window.omnilet.storage.get(key, cb)` into a Promise, set calls `set` + rejects on failure); otherwise localStorage mode (get/set direct mapping, JSON values).
  - **No silent fallback after probing**: onFailure on a bridge-mode call -> Promise reject (the console.error surface is already in bridge.rs BOOTSTRAP_JS; spec §4 "probe once, degrade once").
- Consumes: `window.omnilet.storage` (bridge.rs BOOTSTRAP_JS:232 injection surface), `window.localStorage` (bare browser)

- [ ] **Step 1: failing test** — `compiler/src/storage.test.ts`:
```ts
import { describe, expect, it } from 'vitest'

type Faces = { omnilet?: { storage?: { get(k: string, cb: (v: string) => void): void; set(k: string, v: string): void } }; cefQuery?: (o: unknown) => void; localStorage?: { getItem(k: string): string | null; setItem(k: string, v: string): void } }

function install(faces: Faces): void {
  const g = globalThis as unknown as Faces
  delete g.omnilet
  delete g.cefQuery
  delete g.localStorage
  Object.assign(g, faces)
}

describe('storage dual-mode lazy probe (spec §4: probe once, degrade once)', () => {
  it('both surfaces present -> bridge mode; get resolves via cefQuery onSuccess', async () => {
    const calls: string[] = []
    install({
      omnilet: { storage: { get: (k, cb) => { calls.push(`get:${k}`); cb('"7"') }, set: (k, v) => { calls.push(`set:${k}=${v}`) } } },
      cefQuery: () => {},
    })
    const { storage } = await import('../runtime/web/storage')
    await storage.set('probe', '7')
    expect(calls).toContain('set:probe=7')
    expect(await storage.get('probe')).toBe('7')
    expect(calls).toContain('get:probe')
    install({})
  })
  it('surfaces absent -> localStorage fallback; value round-trips', async () => {
    const mem = new Map<string, string>()
    install({ localStorage: { getItem: (k) => mem.get(k) ?? null, setItem: (k, v) => void mem.set(k, v) } })
    const { storage } = await import('../runtime/web/storage')
    await storage.set('k', 'v')
    expect(await storage.get('k')).toBe('v')
    install({})
  })
  it('bridge mode failure propagates — NO silent localStorage fallback', async () => {
    install({
      omnilet: { storage: { get: (_k, _cb) => { /* never answers */ }, set: () => {} } },
      cefQuery: (o: { onFailure?: (c: number, m: string) => void }) => { o.onFailure?.(-1, 'boom') },
    })
    const { storage } = await import('../runtime/web/storage')
    await expect(storage.get('x')).rejects.toThrow(/boom/)
    install({})
  })
})
```
- [ ] **Step 2: run red**: `pixi run pnpm --dir compiler exec vitest run src/storage.test.ts`
- [ ] **Step 3: minimal implementation** — storage.ts (~60 lines): module-level `let mode: 'bridge' | 'local' | null = null`; `probe()` judges both surfaces on first call (Interfaces predicate above); `get`/`set` branch by mode; bridge get wraps onSuccess/onFailure into a Promise.
- [ ] **Step 4: bare vm unit tier** — append to storage.test.ts (device-detach.test.ts pattern): load the compileProject web artifact vendor in `vm.createContext({ module: { exports: {} } })` bare context (no window/document/process/localStorage), assert `exports.storage` exists and the first `get` with no surface at all **throws a readable error** (both surfaces absent = nowhere to degrade, fail-loud rather than fake success — this is the bare-environment extreme case of the probe semantics).
- [ ] **Step 5: full gate**: `pixi run pnpm -r test`
- [ ] **Step 6: Commit** `feat(runtime): web storage dual-mode (lazy both-surface probe, no silent fallback) + bare-vm unit tier`

### Task 8: Rust bridge storage handlers + manifest version check + container headless proof loop

**Files:**
- Modify: `crates/omnilet-cef/src/bridge.rs` (`register_storage_handlers(dir: &Path)`: two handlers `omnilet.storage.get/.set`; store root = `<dir>-omnilet-data/` (a sibling directory **outside** the package root, invariant-6 by construction); single JSON file `store.json`; temp+rename atomic write; create_dir_all on first write)
- Modify: `crates/omnilet-cef/src/lib.rs` (`pub fn validate_manifest_version(manifest_bytes: &str, engine: &str) -> Result<(), String>` — parses schemaVersion/minEngineVersion, minEngineVersion > engine version segment -> Err refuse load; the load_offline_dir call site is wired by the T9 container loop; this task only lands the function + unit test)
- Modify: `crates/omnilet-cef/Cargo.toml` (+`sha2`; leave `serde_json` untouched if already present)
- Modify: `crates/omnilet-container/src/main.rs` (`load_headless` proof-loop extension)

**Interfaces:**
- Consumes: `bridge_registry()` (bridge.rs:26), `SharedBridge = Arc<dyn Fn(BridgeRequest) + Send + Sync>` (bridge.rs:32), `BridgeRequest { method, payload, responder }` + `BridgeResponder::respond(BridgeResult)` (lib.rs omnilet-webview, exactly once), `BOOTSTRAP_JS` wire format `{"m":"omnilet.storage.set","a":"[\"k\",\"v\"]"}` / `{"m":"omnilet.storage.get","a":"k"}` (bridge.rs:237-247 verbatim)
- Produces:
  - `pub(crate) fn register_storage_handlers(root: &std::path::Path)` — idempotent (registry insert overwrites same key); get: read store.json (missing file -> `"null"`), payload is the key, `responder.respond(Ok(value_json))` **exactly once** (T7's set handler is the counter-example lesson: dropped responder = JS silently hangs); set: deserialize payload `["k","v"]` array, write store.json (serde_json Map, temp file + `std::fs::rename` atomic replacement), responder exactly once `Ok("{}")`.
  - `pub fn validate_manifest_version(manifest_bytes: &str, engine: &str) -> Result<(), String>`
  - main.rs proof loop: the pump loop condition expands to three legs — (1) `backend.painted() && backend.offline_served() > 0` (existing); (2) pixel non-blank: `backend.center_pixel()` has seen any `Some((r,g,b))` not all `(0,0,0)`; (3) DOM-state probe: page JS has written back via `omnilet.storage.set('probe', document.querySelector('#app span').textContent)` — native side polls store.json for a `"probe"` key with value `"0"`. verdict line: `LOADED <dir> painted served=N probe=OK` rc=0 (three legs all true), any leg times out (15s) -> rc=1 with the missing leg name.

**HANDLER discipline** (read before coding): handler bodies run under the browser UI thread's registry read lock — **do not re-enter the registry**, do not consume the responder twice (FnOnce already prevents it on the type level), synchronous file I/O is acceptable at this volume (spec §3 F4).

- [ ] **Step 1: failing test** — append to `crates/omnilet-cef/src/bridge.rs` `#[cfg(test)]` (store root uses tempdir):
```rust
#[cfg(test)]
mod storage_handler_tests {
    use super::*;
    use omnilet_webview::BridgeRequest;

    fn temp_store_root(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("omnilet-store-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn set_then_get_roundtrips_through_store_json() {
        let root = temp_store_root("roundtrip");
        register_storage_handlers(&root);
        let set_val = std::sync::Arc::new(std::sync::Mutex::new(None::<String>));
        let sv = set_val.clone();
        // call the registered handler directly through the registry (read-lock contract)
        let reg = bridge_registry().read().unwrap();
        let set_h = reg.get("omnilet.storage.set").expect("set handler registered").clone();
        let payload = serde_json::to_string(&["probe".to_string(), "0".to_string()]).unwrap();
        set_h(BridgeRequest {
            method: "omnilet.storage.set".into(),
            payload,
            responder: omnilet_webview::BridgeResponder::new(move |res| {
                assert!(res.is_ok());
            }),
        });
        let get_h = reg.get("omnilet.storage.get").expect("get handler registered").clone();
        let gh = get_h.clone();
        let rx = std::sync::mpsc::channel();
        let tx = rx.0;
        std::thread::spawn(move || {
            gh(BridgeRequest {
                method: "omnilet.storage.get".into(),
                payload: "probe".into(),
                responder: omnilet_webview::BridgeResponder::new(move |res| {
                    let _ = tx.send(res);
                }),
            });
        });
        let answered = rx.1.recv_timeout(std::time::Duration::from_secs(5)).expect("get answered exactly once");
        assert_eq!(answered.unwrap(), "\"0\"");
        let raw = std::fs::read_to_string(root.join("store.json")).unwrap();
        assert!(raw.contains("\"probe\""));
        drop(reg);
        let _ = std::fs::remove_dir_all(&root);
        let _ = set_val; let _ = sv;
    }

    #[test]
    fn get_of_missing_key_answers_null_exactly_once() {
        let root = temp_store_root("miss");
        register_storage_handlers(&root);
        let reg = bridge_registry().read().unwrap();
        let get_h = reg.get("omnilet.storage.get").unwrap().clone();
        let (tx, rx) = std::sync::mpsc::channel();
        get_h(BridgeRequest {
            method: "omnilet.storage.get".into(),
            payload: "nope".into(),
            responder: omnilet_webview::BridgeResponder::new(move |res| {
                let _ = tx.send(res);
            }),
        });
        assert_eq!(rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap().unwrap(), "null");
        drop(reg);
        let _ = std::fs::remove_dir_all(&root);
    }
}
```
(If a direct handler call crosses threads and trips the UI-thread assertion, extract a pure `storage_handle(root, method, payload) -> BridgeResult` function + one-line delegation in the handler body — follow the first cargo test run's result, pick one of the two shapes, assertions unchanged.)
- [ ] **Step 2: run red**: `pixi run cargo test -p omnilet-cef storage_handler` -> compile red because `register_storage_headers` is undefined
- [ ] **Step 3: minimal implementation** — bridge.rs:
```rust
/// Per-package native store root: OUTSIDE the package (sibling <dir>-omnilet-data/)
/// — load_offline_dir serves ANY file under the package root (F3), so an in-package
/// store would leak via omnilet://app/ and pollute the served-count proof.
static STORE_ROOT: OnceLock<std::path::PathBuf> = OnceLock::new();

pub(crate) fn register_storage_handlers(root: &std::path::Path) {
    let _ = STORE_ROOT.set(root.join(format!("{}-omnilet-data", root.file_name().and_then(|n| n.to_str()).unwrap_or("pkg"))));
    let store_path = STORE_ROOT.get().unwrap().join("store.json");
    bridge_registry().write().unwrap().insert(
        "omnilet.storage.set".to_string(),
        std::sync::Arc::new(move |req: BridgeRequest| {
            // payload = JSON ["k","v"]; temp+rename atomic; responder EXACTLY once.
            let val: Result<(String, String), _> = serde_json::from_str(&req.payload);
            let res = match val {
                Ok((k, v)) => storage_write(&store_path, &k, &v),
                Err(e) => Err(format!("bad set payload: {e}")),
            };
            req.responder.respond(res.map(|_| "{}".to_string()));
        }),
    );
    bridge_registry().write().unwrap().insert(
        "omnilet.storage.get".to_string(),
        std::sync::Arc::new(move |req: BridgeRequest| {
            let v = storage_read(&store_path, &req.payload);
            req.responder.respond(Ok(v));
        }),
    );
}

fn store_map(path: &std::path::Path) -> serde_json::Map<String, serde_json::Value> {
    std::fs::read_to_string(path).ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn storage_write(path: &std::path::Path, key: &str, value: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() { std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; }
    let mut map = store_map(path);
    map.insert(key.to_string(), serde_json::Value::String(value.to_string()));
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string(&map).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn storage_read(path: &std::path::Path, key: &str) -> String {
    store_map(path).get(key).map(|v| v.to_string()).unwrap_or_else(|| "null".into())
}
```
(serde_json Map/Value is already in the Cargo dependency surface — if omnilet-cef does not directly depend on serde_json, add `serde_json = "1"` per current Cargo.toml, no new ecosystem.)
- [ ] **Step 4: validate_manifest_version** — append to lib.rs + unit test:
```rust
/// Envelope version gate (D22 Card 2): schemaVersion must be 1 and
/// minEngineVersion must be <= engine (semver-ish segment compare on dots).
pub fn validate_manifest_version(manifest_bytes: &str, engine: &str) -> Result<(), String> {
    let v: serde_json::Value = serde_json::from_str(manifest_bytes).map_err(|e| format!("manifest.json unreadable: {e}"))?;
    let schema = v.get("schemaVersion").and_then(|x| x.as_i64()).ok_or("schemaVersion missing")?;
    if schema != 1 { return Err(format!("schemaVersion {schema} unsupported (engine speaks 1)")); }
    let min = v.get("minEngineVersion").and_then(|x| x.as_str()).ok_or("minEngineVersion missing")?;
    let seg = |s: &str| -> Vec<u64> { s.split('.').map(|p| p.parse().unwrap_or(0)).collect() };
    let (mins, engs) = (seg(min), seg(engine));
    for i in 0..mins.len().max(engs.len()) {
        let m = mins.get(i).copied().unwrap_or(0);
        let e = engs.get(i).copied().unwrap_or(0);
        if m > e { return Err(format!("package needs engine >= {min}, this engine is {engine}")); }
        if m < e { return Ok(()); }
    }
    Ok(())
}

#[cfg(test)]
mod manifest_gate_tests {
    #[test]
    fn min_engine_gate_bites_and_passes() {
        let ok = r#"{"schemaVersion":1,"minEngineVersion":"0.1.0","packageVersion":"0.1.0","files":[]}"#;
        assert!(super::validate_manifest_version(ok, "0.1.0").is_ok());
        assert!(super::validate_manifest_version(ok, "0.2.0").is_ok());
        assert!(super::validate_manifest_version(ok, "0.0.9").is_err());
        assert!(super::validate_manifest_version(r#"{"schemaVersion":2}"#, "0.1.0").is_err());
        assert!(super::validate_manifest_version("not json", "0.1.0").is_err());
    }
}
```
- [ ] **Step 5: container proof loop** — main.rs `load_headless`: call `omnilet_cef::bridge::register_storage_handlers(dir)` before `load_offline_dir` (requires lifting `pub(crate)` to `pub` or re-exporting via `omnilet_cef` — choose re-export, zero expansion of the frozen surface: not the trait surface); loop changes to the three-leg verdict + store.json polling:
```rust
let store = dir.join(format!("{}-omnilet-data", dir.file_name().and_then(|n| n.to_str()).unwrap_or("pkg"))).join("store.json");
let mut pixel_ok = false;
let mut probe_ok = false;
// in the existing pump loop, after painted/served check:
if let Some((r, g, b)) = backend.center_pixel() {
    if (r, g, b) != (0, 0, 0) { pixel_ok = true; }
}
if let Ok(raw) = std::fs::read_to_string(&store) {
    if raw.contains("\"probe\"") && raw.contains("\"0\"") { probe_ok = true; }
}
```
timeout 10s->15s; verdict: three legs -> `println!("LOADED {dir:?} painted served={} probe=OK", backend.offline_served())` rc 0; otherwise `eprintln!("error: proof incomplete painted={} served={} pixel={} probe={}", …)` rc 1. main.rs existing unit tests (help/missing-dir/manifest-fail) stay green.
- [ ] **Step 6: full gate + Commit**: `pixi run cargo test --workspace && pixi run cargo clippy --workspace --all-targets -- -D warnings`; `feat(cef): native storage handlers (out-of-root store, atomic write, exactly-once responder) + manifest version gate + container proof loop (pixel/DOM-probe legs)`

### Task 9: Playwright first wiring + browser behavior tier + container closed-loop leg

**Files:**
- Modify: `compiler/package.json` (devDeps + `"@playwright/test"` exact pin; scripts + `"test:browser": "playwright test"`)
- Create: `compiler/playwright.config.ts`, `compiler/tests/web-behavior.test.ts` (Playwright spec)
- Modify: `compiler/src/compileProject.ts` (the load_offline_dir side is not in this crate — here only confirm the web artifact `manifest.json` for container consumption; if no code change, record "no change")

**Interfaces:**
- Consumes: `compileProject({target:'web'})` artifact directory (T4), `npx playwright install chromium` (proxy route #39), container binary `target/debug/omnilet-container --dir <pkg>` (T8 proof loop)
- Produces: browser-tier four assertions (spec §1.2): initial 0/a/b; tap +1 x3 -> 3; double tap in the same tick -> one coalesced repaint; detach freeze. Container leg: run the binary and assert `LOADED … probe=OK` rc=0.

- [ ] **Step 1: wiring (one-off bring-up, ~0.5 task booked as risk in spec §6.3)**: `pixi run pnpm --dir compiler add -D @playwright/test` (lock exact version back into package.json); `pixi run pnpm --dir compiler exec playwright install chromium` (through the system proxy; if download fails record in pitfalls and retry once — #39 layered diagnosis: direct vs proxy). `playwright.config.ts`: `testDir: 'tests'`, `testMatch: 'web-behavior.test.ts'`, `use: { headless: true }`, no `webServer` (tests compile first).
- [ ] **Step 2: failing test** — `compiler/tests/web-behavior.test.ts`:
```ts
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { expect, test } from '@playwright/test'

const SRC = dirname(fileURLToPath(import.meta.url))
let out: string
test.beforeAll(async () => {
  out = mkdtempSync(join(tmpdir(), 'omnilet-pw-'))
  // run through the REAL compiler, then load the artifact (test-matrix honesty)
  const { compileProject } = await import('../src/compileProject')
  const r = await compileProject({ root: join(SRC, 'fixtures', 'counter'), outDir: out, target: 'web' })
  if (!r.ok) throw new Error(`compile failed: ${JSON.stringify(r.diagnostics)}`)
})
test.afterAll(() => rmSync(out, { recursive: true, force: true }))

test('initial 0 / a / b rendered from the compiled package', async ({ page }) => {
  await page.goto('file://' + join(out, 'index.html'))
  await page.waitForSelector('#app span')
  const texts = await page.$$eval('#app span', (els) => els.map((e) => e.textContent))
  expect(texts).toEqual(['0', 'a', 'b'])
})

test('tap +1 x3 -> 3; same-tick double-tap merges into one repaint', async ({ page }) => {
  await page.goto('file://' + join(out, 'index.html'))
  const btn = page.locator('#app button')
  for (let i = 0; i < 3; i++) { await btn.click() }
  await expect(page.locator('#app span').first()).toHaveText('3')
  await btn.click({ clickCount: 1 }); await btn.click({ clickCount: 1 }) // same tick pair
  await expect(page.locator('#app span').first()).toHaveText('5')
})

test('detach freezes rendering', async ({ page }) => {
  await page.goto('file://' + join(out, 'index.html'))
  await page.waitForSelector('#app span')
  await page.evaluate(() => (window as { omnilet: { page: { detach: () => void } } }).omnilet.page.detach())
  const before = await page.locator('#app').innerHTML()
  await page.locator('#app button').click({ force: true }).catch(() => {})
  const after = await page.locator('#app').innerHTML()
  expect(after).toBe(before) // region cleared + frozen — no repaint after detach
})

test('localStorage mode (no cefQuery surface) persists a storage value', async ({ page }) => {
  await page.goto('file://' + join(out, 'index.html'))
  const v = await page.evaluate(async () => {
    const w = window as unknown as { omnilet: { storage: { set(k: string, v: string): Promise<void>; get(k: string): Promise<string | null> } } }
    await w.omnilet.storage.set('k', 'v')
    return w.omnilet.storage.get('k')
  })
  expect(v).toBe('v')
})

test('container closed loop: headless run on the compiled web package proves LOADED probe=OK', async () => {
  const { spawnSync } = await import('node:child_process')
  const bin = join(SRC, '..', '..', 'target', 'debug', 'omnilet-container')
  const r = spawnSync(bin, ['--dir', out], { encoding: 'utf8', timeout: 60000 })
  expect(r.status).toBe(0)
  expect(r.stdout).toContain('LOADED')
  expect(r.stdout).toContain('probe=OK')
})
```
(The container leg belongs to the TS-side consumption of T8's proof loop; if target/debug/omnilet-container does not exist -> the test runs `cargo build -p omnilet-container` once (spawnSync cargo), failure is red — honestly exposing the environment gap.)
- [ ] **Step 3: run red -> fix**: `pixi run pnpm --dir compiler exec playwright test`; fix dom-adapter/storage real-browser behavior differences assertion by assertion (blind spots of fake-doc tests: real click coalescing, template-block reading under file://). Allowed real-gap fix: vendor-entry adds template-block parsing (`document.querySelector('script[type="text/omnilet-template"][data-page="pages/index/index"]').textContent` -> createPage's template parameter — this step lands the real implementation replacing T6's injected-parameter default path).
- [ ] **Step 4: dual-surface storage assertion** (cefQuery surface inside the container) is already covered by the container leg's probe=OK (page JS goes through `omnilet.storage.set` -> bridge mode) — this step checks that the leg's artifact store.json sits in `<pkg>-omnilet-data/` (outside the package) not inside it: in `test.afterAll`, `existsSync(join(out, 'omnilet-data'))` must be false (regression guard against F3 leakage).
- [ ] **Step 5: full gate**: `pixi run pnpm -r test` + `pixi run pnpm --dir compiler exec playwright test` both green
- [ ] **Step 6: Commit** `feat(compiler): Playwright browser tier + container closed-loop leg green (first browser wiring, proxy-routed install)`

### Task 10: web four-probe gate assembly + structure probe + README runbook + docs ledger

**Files:**
- Modify: `compiler/tests/gates.test.ts` (web-side P1-P4 variants)
- Create: `compiler/src/structure-web.test.ts` (structure probe group)
- Modify: `compiler/README.md` (web target runbook section + measured bytes table + deferred minor registration)
- Modify: `.agents/memorys/status.md` (phase row + next steps)
- Modify: `docs/mvp-checklist.md` (if the B0 row applies to the web consumption surface, add a note line; do not add entries)
- Create: `compiler/tests/out-web/` (human-eye tier artifacts; if tests/out is already gitignored, treat the same — first check `git check-ignore compiler/tests/out`)

**Interfaces:**
- Consumes: green surfaces from all preceding tasks
- Produces: gate probes made permanent (each = deliberately break -> must red)

- [ ] **Step 1: web four probes** — append to gates.test.ts:
  - P1-web: change one webTables row's golden to `g-web-g999-no-such` -> `loadTables` throws 302 (copy P1 shape gates.test.ts:51)
  - P3-web: add `ol:slot` and `v-slot` rows to the web table -> 303 (copy P3)
  - P4-web: DCE ordering also holds on web dispatch — reuse gates.test.ts P4's fixture, `compileProject({target:'web'})` asserts zero regenerator + no dead bytes leaked (REGEN_RE existing)
  - P2 (copy mutation) is target-independent; no web variant (one comment line)
- [ ] **Step 2: structure probe** — structure-web.test.ts:
```ts
import { createHash } from 'node:crypto'
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { compileProject } from './compileProject'

const SRC = dirname(fileURLToPath(import.meta.url))
const out = mkdtempSync(join(tmpdir(), 'omnilet-struct-web-'))
let files: string[]
beforeAll(async () => {
  const r = await compileProject({ root: join(SRC, '..', 'tests', 'fixtures', 'counter'), outDir: out, target: 'web' })
  expect(r.ok).toBe(true)
  files = readdirSync(out, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? [e.name + '/'] : [e.name])).sort()
})
afterAll(() => rmSync(out, { recursive: true, force: true }))

describe('web structural tier (spec §5 structural row)', () => {
  it('package tree is EXACT: shell + pages js/css + main.js + envelope + sidecars + runtime', () => {
    expect(files).toEqual(['index.html', 'main.js', 'manifest.json', 'omnilet-runtime.js', 'omnilet.d.ts', 'omnilet.manifest.json', 'pages/'].sort())
  })
  it('envelope files list == disk; every sha256 matches the bytes on disk', () => {
    const env = JSON.parse(readFileSync(join(out, 'manifest.json'), 'utf8')) as { schemaVersion: number; minEngineVersion: string; files: { path: string; hash: string; size: number }[] }
    expect(env.schemaVersion).toBe(1)
    const onDisk = files.filter((f) => f.endsWith('.html') || f.endsWith('.js') || f.endsWith('.css')).sort()
    expect(env.files.map((f) => f.path).sort()).toEqual(onDisk)
    for (const f of env.files) {
      const bytes = readFileSync(join(out, f.path))
      expect(createHash('sha256').update(bytes).digest('hex')).toBe(f.hash.replace('sha256:', ''))
      expect(bytes.length).toBe(f.size)
    }
  })
  it('require-heads point at the package-root runtime (../../ depth for pages/index)', () => {
    const pageJs = readFileSync(join(out, 'pages', 'index', 'index.js'), 'utf8')
    expect(pageJs).toContain("require('../../omnilet-runtime.js')")
  })
  it('shell carries one template block per page (delivery seam (a))', () => {
    const html = readFileSync(join(out, 'index.html'), 'utf8')
    expect(html).toContain('data-page="pages/index/index"')
    expect(html).toContain('id="app"')
  })
  it('fail-closed: envelope absent when a diag blocks (401 shape, nothing written)', async () => {
    const bad = mkdtempSync(join(tmpdir(), 'omnilet-struct-web-bad-'))
    const outBad = join(bad, 'pkg')
    try {
      const { writeFileSync, mkdirSync } = await import('node:fs')
      mkdirSync(join(bad, 'pages', 'index'), { recursive: true })
      writeFileSync(join(bad, 'pages', 'index', 'index.html'), '<view ol:requires="network"><text>x</text></view>')
      writeFileSync(join(bad, 'pages', 'index', 'index.ts'), "import { reactive } from 'omnilet'\nexport default { state: reactive({}) }")
      const r = await compileProject({ root: bad, outDir: outBad, target: 'web' })
      expect(r.ok).toBe(false)
      expect(r.diagnostics.map((d) => d.code)).toEqual([401])
      expect(existsSync(outBad)).toBe(false)
    } finally {
      rmSync(bad, { recursive: true, force: true })
    }
  })
})
```
(The envelope files assertion surface = index.html + pages js/css + main.js + omnilet-runtime.js; sidecars omnilet.manifest.json / omnilet.d.ts / manifest.json itself are not in the files list — consistent with T4's envelopeFiles filter; if T4 chose another filter surface, this test is the contract and the implementation aligns to it; test-first means red.)
- [ ] **Step 3: full gate**: `pixi run pnpm -r test` + `pixi run pnpm --dir compiler exec playwright test`
- [ ] **Step 4: README runbook** — append a `## web target (slice 2)` section to compiler/README.md: CLI usage (`--target web`); artifact composition table (8 files); measured bytes (web vendor dev/prod measured, compared with the WeChat 49,868/17,451 table); human-eye tier steps (open `tests/out-web/index.html` directly in a browser + container `pixi run cargo run -p omnilet-container -- --dir tests/out-web`); deferred minor registration: web v1 event modifier `.stop` silently dropped (D22 Card 6, reopen trigger = a fixture needing `.stop` appears -> compile-time rejection gate or a tStop row field); eval result channel reopen trigger reference ("text readable" red line).
- [ ] **Step 5: docs ledger (C3 same round)**: status.md phase row adds slice-2 green + test counts (fresh-run actual numbers); next steps tick off the web/container slice, leave winmac-wry / HMI-Renderer / compile-slice2 human-eye tier; mvp-checklist adds a note if B0 has a web consumption row (otherwise leave it, no fabrication). spec header status line adds "implemented by plan 2026-10-26-slice2-web-container.md" (follow any established format).
- [ ] **Step 6: Commit** `test(compiler): web gate assembly (P1/P3/P4 web probes, structural tier) + README web runbook + docs closeout`

---

## Spec coverage mapping (spec §1-§8 -> tasks)

| spec item | Tasks |
|---|---|
| §1.1 same-source dual target (--target sole delta) | T4 (same-source.test.ts red line 4 named) |
| §1.2 browser behavior tier (Playwright real Chromium, not jsdom) | T9 (+T7 bare vm layer) |
| §1.3 container two-leg verdict (pixels non-blank + DOM probe) | T8 (proof loop) + T9 (closed-loop leg) |
| §1.4 bridge storage roundtrip (native observation, no eval return) | T7 (dual mode) + T8 (handler + store polling) |
| §1.5 WeChat regression red line (fresh-run + zero drift) | per-task gate + Global Constraints |
| §2 file layout / D15-4 reconciliation (self-contained + minEngineVersion) | T3 (envelope) + T8 (validate_manifest_version) |
| §3 component list (NEW/MOD full table) | T1-T9 Files surface |
| §3.1 vocabulary (4A full width) | T2 (web.ts full table) |
| §4 zero new diagnostic codes + degradation semantics | T2/T3 (reuse 301/302/303/212) + T7 (probe once degrade once) |
| §5 acceptance matrix (structural/behavioral two layers) | T9 (two layers) + T10 (structure) |
| §5 red lines 4/5 named tests | T4 (same-source + isolation grep) |
| §6 risks (repaint queue naming, Playwright wiring accounting, probe timing) | T6 (microtask queue) + T9 Step 1 + T7 (lazy probe) |
| §7 deferred minors fold-in | Global Constraints + T10 Step 4 |
| §8 reopen triggers | T10 Step 4/5 registration |

## Plan Self-Review record

- **Coverage**: spec §1-§8 mapped item by item in the table above yes; all six D22 cards land (Card 1->T1, Card 2->T3/T8, Card 3->T3 css.ts, Card 4->T8/T9, Card 5->T9+T7, Card 6->T10 registration) yes
- **Placeholder scan**: every code block is runnable; T6 renderTemplate's function body is completed in Step 3 as a declared contract (the legitimate RED-stage shape of test-first, not TBD) yes
- **Type consistency**: `TableRow.forItem/forIndex` (T1 defined, T2 consumed) yes; `emitManifestEnvelope` (T3 defined, T4 consumed) yes; `buildVendor(mode, target)` (T6 defined, T4 reference notes sync at T6) yes; `createPage(def, doc?, repaint?)` (T6 defined, T9 consumed) yes; `storage.get/set` Promise surface (T7 defined, T9 localStorage assertion consumed) yes; Rust `register_storage_handlers(&Path)` / `validate_manifest_version(&str, &str)` (self-consistent in T8) yes
- **Diagnostic codes**: new diagnostics in the whole plan = 0 (301/302/303/212/401/402 reused) yes

## Spec-code reconciliation notes

1. **Page-template delivery channel** (spec §2 file list contains no page-template file): spec §2's web package file list (index.html / pages/*/index.js|css / manifest.json / two sidecars / omnilet-runtime.js) is a byte-pinned frozen surface (golden + structure probe), but dom-adapter needs a per-page template (the DOM shape rewritten with data-if/data-for/data-key). Tailoring point: **inline templates into the shell** — `index.html` has one `<script type="text/omnilet-template" data-page="<name>">` block per page (T3 emitHtml / T4 assembly / T6 vendor-entry parsing / T10 structure probe `data-page=` assertion). Reason: zero file-list expansion (no new pages/*/index.html artifact files); no fetch/CORS surface (file:// and omnilet:// both stay alive — fetch relative paths under the omnilet:// custom scheme need serving cooperation, inline avoids it entirely); template bytes are still pinned by the web golden (g-web-g100's index.html contains the block contents). Cost: the single-file shell grows — irrelevant at counter scale; multi-page large-template reshuffling is a reopen-trigger-level future topic.
2. **splitDirective row-field naming** (spec §0/§2 says "item/index attr names from the row" without pinning identifiers): landed as `forItem` / `forIndex` (TableRow optional string, same-name schema mirror). Reason: one-to-one with WeChat `wx:for-item`/`wx:for-index` semantics, consistent with existing short row-field style `t`/`wrap`/`exempt`; defaults = current literals, WeChat rows explicitly write defaults and zero byte change is backed by existing goldens.
3. **Probe surface detail** (spec §2 says the `window.cefQuery` surface while the D22 review fold-in changed it to the omnilet.storage surface): follow the revised predicate in spec §3/§4 — `window.omnilet?.storage?.get === 'function' && window.cefQuery === 'function'` must both be true to take the bridge (T7 implementation matches); no conflict with spec §2's shorthand "runtime detects no window.cefQuery" (that is a single-surface summary).
4. **Rust handler registration timing** (spec §3 says "registration inside browser_router() get_or_init (race-free) or before first pump"): landed as **explicit registration at load_offline_dir** (before-first-pump route) — the store root depends on the runtime `--dir` argument, unavailable inside get_or_init; idempotence is guaranteed by registry insert overwrite semantics, compatible with the two-option allowance.
