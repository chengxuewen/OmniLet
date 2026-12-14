### Task 4: compileProject target 分发 + CLI --target web + 双目标同源红线 + 隔离探针

**Files:**
- Modify: `compiler/src/compileProject.ts`（target: 'wechat' | 'web'；web 分支装载 webTables、ingest platform:'web'、codegen 走 html/css/manifestEnvelope、无 app.json、app.ts→main.js、信封最后生成）
- Modify: `compiler/src/cli.ts`（`--target wechat|web`，缺省 wechat，错误信息沿用 usage 行）
- Create: `compiler/src/same-source.test.ts`
- Create golden: `compiler/tests/golden/g-web-g100-counter-out/`（RECORD_GOLDEN=1 记录）

**Interfaces:**
- Produces: `compileProject({ root, outDir, target: 'web', mode? }): Promise<CompileResult>`——web 产物文件集（spec §2 + 裁缝口 (a)）：`index.html`、`pages/index/index.js`、`pages/index/index.css`、`manifest.json`、`omnilet.manifest.json`、`omnilet.d.ts`、`omnilet-runtime.js`、`main.js`。fail-closed 语义不变：任何诊断 → 零文件写入（信封含内）；信封 = 其他文件字节定稿后生成（artifacts first, envelope second）。
- Consumes: `webTables`（T2）、`emitHtml/emitPageTemplate/emitCss/emitManifestEnvelope/emitAppEntryJs/emitPageJsWeb`（T3）、`buildVendor`（T6 后接 target 参数；本任务先以现状 `buildVendor(mode)` 落位，T6 改签名时同步此处）

- [ ] **Step 1: 失败测试**——`compiler/src/same-source.test.ts`（spec §5 红线 4 具名测试）：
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
（隔离探针的 grep 目标 = compileProject.ts 源文本；`target === 'web'`/`target === 'wechat'` 字符串由本任务实现自带，先写测试即红。rename probe 的字节级证明由 g100 零漂移承担——web.ts 存在与否不触碰 wechat 行。）
- [ ] **Step 2: 跑红**：`pixi run pnpm --dir compiler exec vitest run src/same-source.test.ts` → target:'web' 类型错误/断言红
- [ ] **Step 3: 最小实现**——compileProject.ts：
```ts
target?: 'wechat' | 'web'
// station 1:
const isWeb = (options.target ?? 'wechat') === 'web'
const tables = loadTables(isWeb ? webTables : wechatTables)
const units = ingest(root, { platform: isWeb ? 'web' : 'wechat' })
```
compilePage 加 target 分支：web 时模板走 `emitPageTemplate`（进 index.html 的块）、css 走 emitCss（`${page.name}.css`）、js 走 emitPageJsWeb、page json 不发射；app 层 web 分支无 mergeAppJson、`files.set('main.js', emitAppEntryJs(units.app.ts).code)`（app.ts 缺省时 emitAppEntryJs 传 `export default {}` 缺省源——直接跳过，不写 main.js，web 包无 app 级行为）；末尾 web 分支：
```ts
if (isWeb) {
  const envelopeFiles = [...files.entries()].filter(([rel]) => rel !== ENVELOPE_FILE).map(([path, bytes]) => ({ path, bytes }))
  files.set(ENVELOPE_FILE, emitManifestEnvelope(envelopeFiles, { packageVersion: '0.1.0', minEngineVersion: '0.1.0' }))
}
```
cli.ts：`--target` 解析（`'wechat' | 'web'`，非法值报 usage），透传 compileProject。
- [ ] **Step 4: 记录 web 全链金卷**——`RECORD_GOLDEN=1 pixi run pnpm --dir compiler exec vitest run src/codegen.test.ts` 前先在 codegen.test.ts 追加 web 全链 describe（文件集断言 + 每文件字节比对 g-web-g100-counter-out，模式抄 :262 的 g100 describe；`RECORD_GOLDEN` 分支写盘）；跑一次记录，再跑一次确认零漂移。spot-pin：`index.html` 含 template 块、`pages/index/index.js` 含 `require('../../omnilet-runtime.js')` 与 `createPage(`、`manifest.json` 的 files 数组含全部 7 文件且 hash 前缀 `sha256:`、无 `app.json`。
- [ ] **Step 5: 全门禁**：`pixi run pnpm -r test`（wechat g100 零漂移 + web g-web-g100 绿）
- [ ] **Step 6: Commit** `feat(compiler): --target web end-to-end (target dispatch, CLI flag, g-web-g100 full-chain golden, same-source + isolation red-lines)`

