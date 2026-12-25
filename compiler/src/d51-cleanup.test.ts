import { describe, expect, it } from 'vitest'
import { existsSync, mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { parseArgs } from './cli'
import { compileProject } from './compileProject'

const SRC = dirname(fileURLToPath(import.meta.url))
const COUNTER = join(SRC, '..', 'tests', 'fixtures', 'counter')

describe('D51 cleanup: Web-only compile contract', () => {
  it('defaults to web, requires --app-id, and rejects --target wechat', () => {
    expect(parseArgs(['--dir', 'd', '--out', 'o', '--app-id', 'dev.omnilet.counter'])).toMatchObject({
      target: 'web',
      appId: 'dev.omnilet.counter',
    })
    expect(parseArgs(['--dir', 'd', '--out', 'o'])).toBe('missing --app-id <id>')
    expect(
      parseArgs(['--dir', 'd', '--out', 'o', '--app-id', 'dev.omnilet.counter', '--target', 'wechat']),
    ).toBe("--target takes web|hmi (got 'wechat')")
    expect(
      parseArgs(['--dir', 'd', '--out', 'o', '--app-id', 'dev.omnilet.counter', '--target', 'web']),
    ).toMatchObject({ target: 'web' })
  })

  it('compiles the counter fixture without a target and emits Web artifacts', async () => {
    const out = mkdtempSync(join(tmpdir(), 'omnilet-d51-'))
    try {
      const ok = await compileProject({ root: COUNTER, outDir: out, appId: 'dev.omnilet.counter' })
      expect(ok.ok).toBe(true)
      expect(ok.artifacts).toEqual(
        expect.arrayContaining(['index.html', 'manifest.json', 'manifest.sig', 'omnilet.manifest.json']),
      )
      expect(existsSync(join(out, 'index.html'))).toBe(true)
      expect(existsSync(join(out, 'manifest.json'))).toBe(true)
      expect(existsSync(join(out, 'manifest.sig'))).toBe(true)
    } finally {
      rmSync(out, { recursive: true, force: true })
    }
  })

  it('fails closed with diagnostic 110 and writes no files when appId is missing', async () => {
    const out = join(tmpdir(), `omnilet-d51-bad-${Date.now()}-${Math.random().toString(16).slice(2)}`)
    const bad = await compileProject({ root: COUNTER, outDir: out, appId: '' })
    expect(bad.ok).toBe(false)
    expect(bad.diagnostics.some((d) => d.code === 110)).toBe(true)
    expect(bad.artifacts).toEqual([])
    expect(existsSync(out)).toBe(false)
  })
})
