### Task 3: web codegen family (html/css/manifest envelope/appjson branch/js call site)

> Translation note (2026-12-15): English rendering of the Chinese record written 2026-10-26; counts, paths and decisions are as of that date.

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
