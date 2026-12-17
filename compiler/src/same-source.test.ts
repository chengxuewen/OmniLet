// Slice-2 Task 4: spec §5 red-lines 4+5 as NAMED tests (test-honesty F2/F4-minor).
// Red-line 4: the SAME counter fixture compiles clean on BOTH targets in one
// run, fixture bytes untouched between compiles — `--target` is the only delta
// (causal proof, not narrative).
// Red-line 5: compileProject's wechat dispatch region must not reference
// webTables (cross-table isolation grep); the byte-level half (wechat output
// identical with web tables present vs absent) is carried by the wechat g100
// golden zero-drift.
import { createHash } from 'node:crypto'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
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
    const hash = () =>
      createHash('sha256')
        .update(
          `${fixture}:` +
            ['app.json', 'app.ts', 'pages/index/index.html', 'pages/index/index.ts', 'pages/index/index.css', 'pages/index/index.json']
              .map((f) => readFileSync(join(fixture, f)))
              .join('|'),
        )
        .digest('hex')
    const before = hash()
    const wx = await compileProject({ root: fixture, outDir: dirs[0]!, target: 'wechat' })
    const web = await compileProject({ root: fixture, outDir: dirs[1]!, target: 'web', appId: 'dev.omnilet.counter' })
    expect(wx.ok).toBe(true)
    expect(web.ok).toBe(true)
    expect(hash()).toBe(before)
    expect(web.artifacts).toContain('index.html')
    expect(web.artifacts).toContain('manifest.json')
    expect(web.artifacts).not.toContain('app.json')
  })

  it("red-line 5: wechat dispatch region does not reference webTables (source grep)", () => {
    const src = readFileSync(join(SRC, 'compileProject.ts'), 'utf8')
    // wechat dispatch region = compileProject start .. first web-target literal;
    // the web dispatch (tables/codegen) lives after that point in the file.
    const wxRegion = src.slice(src.indexOf('function compileProject'), src.indexOf("target === 'web'"))
    expect(wxRegion.includes('webTables')).toBe(false)
  })
})
