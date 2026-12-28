// Phase 5 Task 5.2 (R3): pinned fixture compile must be byte-deterministic and
// match the checked-in output baseline; the whitelist is schema-checked here
// and its enforcement is exercised by scripts/test_check_goldens.py.
import { createHash } from 'node:crypto'
import { cpSync, mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, relative, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'
import { compileProject } from './compileProject'

const COMPILER_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const FIXTURE = join(COMPILER_ROOT, 'tests', 'fixtures', 'counter')
const BASELINE = join(COMPILER_ROOT, 'tests', 'golden-output', 'counter-web-dev')
const WHITELIST = join(COMPILER_ROOT, 'tests', 'golden-whitelist.json')
const COMPILE_OPTIONS = {
  root: FIXTURE,
  target: 'web' as const,
  mode: 'dev' as const,
  appId: 'dev.omnilet.counter',
  packageVersion: '0.1.0',
}

function walk(root: string): string[] {
  return readdirSync(root, { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory() ? walk(join(root, entry.name)) : [join(root, entry.name)],
  )
}

function snapshot(root: string): Record<string, string> {
  const out: Record<string, string> = {}
  for (const abs of walk(root).sort()) {
    const rel = relative(root, abs).split(sep).join('/')
    out[rel] = createHash('sha256').update(readFileSync(abs)).digest('hex')
  }
  return out
}

describe('R3 output baseline and whitelist', () => {
  it('fixed counter web/dev compile is byte-deterministic and equals the baseline', async () => {
    const tmpA = mkdtempSync(join(tmpdir(), 'omnilet-r3-a-'))
    const tmpB = mkdtempSync(join(tmpdir(), 'omnilet-r3-b-'))
    try {
      const a = await compileProject({ ...COMPILE_OPTIONS, outDir: tmpA })
      const b = await compileProject({ ...COMPILE_OPTIONS, outDir: tmpB })
      expect(a.diagnostics).toEqual([])
      expect(b.diagnostics).toEqual([])
      expect(a.ok && b.ok).toBe(true)
      const baseline = snapshot(BASELINE)
      expect(Object.keys(baseline).sort()).toEqual([
        'index.html',
        'main.js',
        'manifest.json',
        'manifest.sig',
        'omnilet-runtime.js',
        'omnilet.d.ts',
        'omnilet.manifest.json',
        'pages/index/index.css',
        'pages/index/index.js',
      ])
      if (process.env.RECORD_GOLDEN) {
        rmSync(BASELINE, { recursive: true, force: true })
        cpSync(tmpA, BASELINE, { recursive: true })
        return
      }
      expect(snapshot(tmpA)).toEqual(baseline)
      expect(snapshot(tmpB)).toEqual(baseline)
    } finally {
      rmSync(tmpA, { recursive: true, force: true })
      rmSync(tmpB, { recursive: true, force: true })
    }
  })

  it('checked-in whitelist matches the documented schema with unique safe entries', () => {
    const parsed = JSON.parse(readFileSync(WHITELIST, 'utf8')) as {
      schemaVersion: number
      entries: unknown[]
    }
    expect(parsed.schemaVersion).toBe(1)
    expect(Array.isArray(parsed.entries)).toBe(true)
    const seen = new Set<string>()
    for (const raw of parsed.entries) {
      expect(typeof raw).toBe('object')
      const entry = raw as Record<string, unknown>
      for (const field of ['path', 'sha256', 'reason', 'approvedBy', 'approvedAt']) {
        expect(typeof entry[field]).toBe('string')
        expect((entry[field] as string).trim().length).toBeGreaterThan(0)
      }
      const path = entry.path as string
      expect(path.startsWith('/')).toBe(false)
      expect(path.includes('\\')).toBe(false)
      expect(path.split('/').some((part) => part === '' || part === '.' || part === '..')).toBe(false)
      expect(entry.sha256 as string).toMatch(/^[0-9a-f]{64}$/)
      expect(seen.has(path)).toBe(false)
      seen.add(path)
    }
  })
})
