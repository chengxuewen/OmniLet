### Task 4: compileProject target dispatch + CLI --target web + dual-target same-source red line + isolation probe

> Translation note (2026-12-15): English rendering of the Chinese record written 2026-10-26; counts, paths and decisions are as of that date.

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
