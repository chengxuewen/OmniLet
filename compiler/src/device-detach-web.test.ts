import { describe, expect, it } from 'vitest'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import vm from 'node:vm'
import { RUNTIME_VENDOR } from './codegen/js'
import { compileProject } from './compileProject'

const SRC = dirname(fileURLToPath(import.meta.url))
const tick = () => new Promise((r) => setTimeout(r, 5))

type Listener = (ev: unknown) => void

function makeDoc() {
  const listeners = new Map<string, Listener[]>()
  let html = ''
  const host = {
    get innerHTML() {
      return html
    },
    set innerHTML(v: string) {
      html = v
    },
  }
  const block = {
    textContent: '<div>{{ count }}</div>',
    getAttribute: (name: string) => (name === 'data-page' ? 'pages/index/index' : null),
  }
  const doc = {
    querySelector: (sel: string) =>
      sel === '#app' ? host : sel === 'script[type="text/omnilet-template"]' ? block : null,
    addEventListener: (type: string, l: Listener) => {
      const list = listeners.get(type) ?? []
      list.push(l)
      listeners.set(type, list)
    },
    removeEventListener: (type: string, l: Listener) => {
      listeners.set(type, (listeners.get(type) ?? []).filter((x) => x !== l))
    },
    visibilityState: 'visible',
  }
  return { doc, host, listeners }
}

describe('D51 device-shaped bare-vm detach leg (Web runtime)', () => {
  it('bundle evaluates and detaches clean without window/document/process', async () => {
    const out = mkdtempSync(join(tmpdir(), 'omnilet-web-detach-'))
    try {
      const r = await compileProject({
        root: join(SRC, '..', 'tests', 'fixtures', 'counter'),
        outDir: out,
        mode: 'prod',
        appId: 'dev.omnilet.counter',
      })
      expect(r.ok).toBe(true)
      const code = readFileSync(join(out, RUNTIME_VENDOR), 'utf8')

      const ctx = vm.createContext({ module: { exports: {} } })
      new vm.Script(code).runInContext(ctx)
      for (const name of ['window', 'document', 'process', 'stop']) {
        expect(vm.runInContext(`typeof ${name}`, ctx)).toBe('undefined')
      }
      const ex = (ctx.module as { exports: Record<string, unknown> }).exports as unknown as {
        createPage: (def: Record<string, unknown>, doc?: unknown) => void
        reactive: <T extends object>(o: T) => T
      }
      const { doc, host, listeners } = makeDoc()
      const state = ex.reactive({ count: 0 })
      let loads = 0
      let unloads = 0
      ex.createPage(
        {
          state,
          methods: {},
          onLoad: () => {
            loads++
          },
          onUnload: () => {
            unloads++
          },
        },
        doc,
      )
      expect(loads).toBe(1)
      await tick()
      expect(host.innerHTML).toContain('0')
      state.count++
      await tick()
      expect(host.innerHTML).toContain('1')
      for (const listener of listeners.get('beforeunload') ?? []) listener({})
      expect(unloads).toBe(1)
      const g = ctx as unknown as { omnilet?: { page?: { detach: () => void } } }
      expect(typeof g.omnilet?.page?.detach).toBe('function')
      g.omnilet!.page!.detach()
      expect(host.innerHTML).toBe('')
      state.count++
      await tick()
      expect(host.innerHTML).toBe('')
    } finally {
      rmSync(out, { recursive: true, force: true })
    }
  })
})
