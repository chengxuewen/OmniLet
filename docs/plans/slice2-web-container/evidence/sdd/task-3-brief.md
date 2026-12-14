### Task 3: web codegen 家族（html/css/manifest 信封/appjson 分支/js 调用点）

**Files:**
- Create: `compiler/src/codegen/html.ts`、`compiler/src/codegen/css.ts`、`compiler/src/codegen/css.test.ts`、`compiler/src/codegen/html.test.ts`
- Modify: `compiler/src/codegen/manifest.ts`（追加 `emitManifestEnvelope`，原 `emitManifest` 不动——wechat 侧零变化）
- Modify: `compiler/src/codegen/appjson.ts`（追加 `emitAppEntryJs` web 分支）
- Modify: `compiler/src/codegen/js.ts`（追加 `emitPageJsWeb(ts, pageName): JsResult`——web 调用点：factory 仍 `createPage`，runtimeRel 相对路径不变，仅 require 目标同为 `omnilet-runtime.js`；函数体一行转发 `emitModuleJs`）

**Interfaces:**
- Produces:
  - `emitHtml(pages: readonly { name: string }[], opts: { title: string }): string`——shell：`<div id="app"></div>` 挂载点 + 每页一个 `<script type="text/omnilet-template" data-page="<name>">` 模板块（模板交付裁缝口，见文末 reconciliation (a)）+ `<script src="./omnilet-runtime.js"></script>` + `<script src="./main.js"></script>`
  - `emitPageTemplate(pageName: string, outAst: readonly OutNode[]): string`——单页模板的 `text/omnilet-template` 块内容（复用 wxml.ts 的 render 逻辑形状，但 emit div/span 实标签 + data-* 属性 + `{{expr}}` 插值原样保留）
  - `emitCss(css: string, file: string, tables: TableSet): CssResult`——`{ code: string; diagnostics: Diag[] }`；rpx→px（1rpx=0.5px，basis 750 常量 `RPX_BASIS = 750`）；selector 白名单走 `selectorWhitelist(tables)` + `classPrefixPolicy(tables)`（tables.ts 现有导出，**共享不复制**）
  - `emitManifestEnvelope(files: readonly { path: string; bytes: string | Uint8Array }[], pkg: { packageVersion: string; minEngineVersion: string }): string`——`{ schemaVersion: 1, minEngineVersion, packageVersion, files: [{ path, hash: 'sha256:<hex>', size }] }` 按 path 排序；hash 对最终字节（String 用 UTF-8 编码）；**不含 signature 实值**（占位对象 `{ "algorithm": "ed25519", "value": "" }`，spec §1 非目标）
  - `emitAppEntryJs(ts: string): JsResult`——web 分支：`emitModuleJs(ts, { file: 'app.ts', factory: 'createApp', runtimeRel: './omnilet-runtime.js' })` 输出写为 `main.js`（文件名归属 T4 组装，本函数只产代码）
- Consumes: `OutNode`（rewrite.ts）、`TableSet`/`selectorWhitelist`/`classPrefixPolicy`（tables.ts/rewrite.ts）、`emitModuleJs`（js.ts:87）

- [ ] **Step 1: 失败测试**——`compiler/src/codegen/html.test.ts`：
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
`compiler/src/codegen/css.test.ts`：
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
- [ ] **Step 2: 跑红**：`pixi run pnpm --dir compiler exec vitest run src/codegen/html.test.ts src/codegen/css.test.ts` → 模块不存在
- [ ] **Step 3: 最小实现**——css.ts 结构抄 wxss.ts（postcss parse → walkAtRules/walkRules → 同款 rejectReason/prefixClasses 逻辑，rpx 替换在 declaration 层：`value.replace(/(-?\d+(?:\.\d+)?)rpx/g, (_, n) => `${Number(n) * 0.5}px`)`，常量 `const RPX_PX = 0.5 // 1rpx=0.5px @375px viewport, basis 750 (D22 Card 3)`）；html.ts 用模板串拼 shell + `render` 复制 wxml.ts 的 switch 形状（tag 已是 web 表映射后实标签，属性原样、`{{}}` 原样）。manifest.ts 追加：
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
appjson.ts 追加 `emitAppEntryJs`（一行转发 emitModuleJs 如上）。
- [ ] **Step 4: manifest 卷记录**——`g-web-g025` 的 expected 覆写为 `emitManifestEnvelope([{path:'index.html',bytes:'x'}], {packageVersion:'0.1.0',minEngineVersion:'0.1.0'})` 实测字节（在 css.test.ts 或新 manifest-web describe 里做卷比对，模式抄 codegen.test.ts:112 的 VOLUMES 循环）；g-web-g020 覆写为 `emitCss('view { padding: 10rpx; }','t.css',t).code` 实测（`view { padding: 5px; }`）。
- [ ] **Step 5: 全门禁**：`pixi run pnpm -r test`
- [ ] **Step 6: Commit** `feat(compiler): web codegen family — html shell+template blocks, css rpx->px basis-750, manifest envelope (files+sha256+minEngineVersion)`

