import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import vm from 'node:vm'
import { describe, expect, it } from 'vitest'
import { compileProject } from './compileProject'

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const FIXTURE = join(ROOT, 'tests', 'fixtures', 'typography-parity')

function renderHmi(code: string): { uid: string; style: Record<string, unknown>; children: { uid: string; style: Record<string, unknown>; children: unknown[] }[] } {
  const sandbox: Record<string, unknown> = {
    require: (id: string) => {
      if (id !== 'omnilet-hmi-runtime.js') throw new Error(`unexpected require ${id}`)
      return {
        createPage: (cfg: unknown) => cfg,
        reactive: <T>(value: T) => value,
        ref: <T>(value: T) => ({ value }),
        computed: <T>(getter: () => T) => ({ get value() { return getter() } }),
        watch: () => () => {},
      }
    },
  }
  vm.createContext(sandbox)
  vm.runInContext(code, sandbox, { filename: 'index.hmi.js' })
  const fn = sandbox.__omniletRender
  if (typeof fn !== 'function') throw new Error('__omniletRender missing')
  return JSON.parse((fn as (stateJson: string) => string)('{"label":"X"}'))
}

describe('typography parity fixture', () => {
  it('keeps web CSS declarations and emits matching HMI style fields', async () => {
    for (const target of ['web', 'hmi'] as const) {
      const out = mkdtempSync(join(tmpdir(), `omnilet-typo-${target}-`))
      try {
        const result = await compileProject({
          root: FIXTURE,
          outDir: out,
          target,
          mode: 'dev',
          appId: 'dev.omnilet.typography',
        })
        expect(result.diagnostics).toEqual([])
        expect(result.ok).toBe(true)
        if (target === 'web') {
          const html = readFileSync(join(out, 'index.html'), 'utf8')
          expect(html).toContain('font-weight: 400;')
          expect(html).toContain('font-weight: 700;')
          expect(html).toContain('NotoSansCJKsc-Bold.otf')
          const css = readFileSync(join(out, 'pages/index/index.css'), 'utf8')
          expect(css).toContain('line-height: 1.5')
          expect(css).toContain('letter-spacing: 2px')
          expect(css).toContain('letter-spacing: -1px')
          expect(css).toContain('font-weight: 700')
        } else {
          const code = readFileSync(join(out, 'pages/index/index.hmi.js'), 'utf8')
          const tree = renderHmi(code)
          expect(tree.style.lineHeightMilli).toBeUndefined()
          const byUid = new Map(tree.children.map((child) => [child.uid, child.style]))
          expect(byUid.get('2')).toMatchObject({ lineHeightMilli: 24000 })
          expect(byUid.get('3')).toMatchObject({ letterSpacingMilli: 2000 })
          expect(byUid.get('4')).toMatchObject({
            lineHeightMilli: 24000,
            letterSpacingMilli: -1000,
            fontWeight: 700,
          })
        }
      } finally {
        rmSync(out, { recursive: true, force: true })
      }
    }
  })
})
