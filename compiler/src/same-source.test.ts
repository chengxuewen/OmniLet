// D51 cleanup (Task 2): same-source determinism for the one live target.
// The counter fixture compiles clean twice with the same appId; the fixture bytes
// stay untouched and both compiles produce the same Web artifact names/content.
// Red-line 5: compileProject has no WeChat dispatch/table reference left.
import { createHash } from 'node:crypto'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterAll, describe, expect, it } from 'vitest'
import { compileProject } from './compileProject'

const SRC = dirname(fileURLToPath(import.meta.url))
const fixture = join(SRC, '..', 'tests', 'fixtures', 'counter')
const dirs = [mkdtempSync(join(tmpdir(), 'omnilet-same-a-')), mkdtempSync(join(tmpdir(), 'omnilet-same-b-'))]
afterAll(() => dirs.forEach((d) => rmSync(d, { recursive: true, force: true })))

describe('D51 same-source: Web package compiles deterministically from one source', () => {
  it('fixture hash unchanged between compiles; both ok and artifacts Web-only', async () => {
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
    const a = await compileProject({ root: fixture, outDir: dirs[0]!, appId: 'dev.omnilet.counter' })
    const b = await compileProject({ root: fixture, outDir: dirs[1]!, appId: 'dev.omnilet.counter' })
    expect(a.ok).toBe(true)
    expect(b.ok).toBe(true)
    expect(hash()).toBe(before)
    expect(a.artifacts).toEqual(b.artifacts)
    expect(a.artifacts).toContain('index.html')
    expect(a.artifacts).toContain('manifest.json')
    expect(a.artifacts).not.toContain('app.json')
    expect(a.artifacts.some((p) => p.endsWith('.wxml') || p.endsWith('.wxss'))).toBe(false)
    expect(readFileSync(join(dirs[0]!, 'index.html'), 'utf8')).toBe(readFileSync(join(dirs[1]!, 'index.html'), 'utf8'))
    expect(readFileSync(join(dirs[0]!, 'manifest.json'), 'utf8')).toBe(readFileSync(join(dirs[1]!, 'manifest.json'), 'utf8'))
  })

  it('compileProject has no WeChat table/target reference after D51 cleanup', () => {
    const src = readFileSync(join(SRC, 'compileProject.ts'), 'utf8')
    expect(src.includes('wechatTables')).toBe(false)
    expect(src.includes("target === 'wechat'")).toBe(false)
    expect(src.includes("'wechat'")).toBe(false)
  })
})
