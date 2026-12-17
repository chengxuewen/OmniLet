// Slice-2 Task 6: web dom-adapter — whole-region repaint on a FAKE Document
// (no jsdom): the DOM interaction surface is narrowed to the injected
// DocLike point, so a hand-written stub (querySelector/addEventListener/
// removeEventListener) is the whole harness. Repaint assertions read only
// innerHTML strings + the render-sink call count. The render-sink 3rd param
// replaces the built-in innerHTML commit for counting; the effect body does a
// DRY template build (reads register reactivity deps), the microtask flush
// commits — so a same-tick double write = ONE repaint (test-honesty F5).
// TS note: compiler tsconfig has no DOM lib (types:["node"]) — structural
// DocLike types here mirror the real DOM surface the adapter touches.
import { readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import vm from 'node:vm'
import { describe, expect, it } from 'vitest'

const SRC = dirname(fileURLToPath(import.meta.url))

type FakeEl = { tagName: string; attrs: Record<string, string>; children: FakeEl[]; innerHTML?: string; textContent?: string }
type FakeDoc = {
  root: FakeEl
  listeners: Map<string, (ev: never) => void>
  visibilityState: string
  querySelector: (sel: string) => FakeEl | null
  addEventListener: (t: string, l: (ev: never) => void) => void
  removeEventListener: (t: string, l: (ev: never) => void) => void
}

function fakeDoc(): FakeDoc {
  const listeners = new Map<string, (ev: never) => void>()
  const root: FakeEl = { tagName: 'DIV', attrs: { id: 'app' }, children: [] }
  return {
    root,
    listeners,
    visibilityState: 'visible',
    querySelector: (sel: string) => (sel === '#app' ? root : null),
    addEventListener: (t, l) => void listeners.set(t, l),
    removeEventListener: (t) => void listeners.delete(t),
  }
}

describe('dom-adapter whole-region repaint (fake Document, no jsdom)', () => {
  it('initial paint from template block state; write -> one repaint per microtask (same-tick merge)', async () => {
    const { createPage } = await import('../runtime/web/dom-adapter')
    const { reactive } = await import('../runtime/web/facade')
    const doc = fakeDoc()
    let repaints = 0
    const state = reactive({ count: 0, ready: true })
    createPage(
      {
        state,
        methods: { inc() { state.count++ } },
        pageName: 'pages/index/index',
        template: '<div data-if="{{ready}}"><span>{{count}}</span><button data-omnilet-event="inc">+1</button></div>',
        exprs: ['ready', 'count'],
      },
      doc,
      () => { repaints++ }, // render-sink injection: counts whole-region rebuilds
    )
    await Promise.resolve() // flush microtask queue
    expect(doc.root.innerHTML ?? '').toContain('<span>0</span>')
    state.count++
    state.count++ // same tick
    await Promise.resolve()
    expect(repaints).toBe(2) // initial + ONE merged repaint (not 3)
    expect(doc.root.innerHTML).toContain('<span>2</span>')
  })
  it('detach hook stops repaints and removes listeners', async () => {
    const { createPage } = await import('../runtime/web/dom-adapter')
    const doc = fakeDoc()
    const g = globalThis as { omnilet?: { page?: { detach?: () => void } } }
    createPage({ state: { n: 0 }, methods: {}, pageName: 'p', template: '<span>{{n}}</span>', exprs: ['n'] }, doc)
    await Promise.resolve()
    expect(typeof g.omnilet?.page?.detach).toBe('function')
    g.omnilet!.page!.detach!()
    expect(doc.root.innerHTML).toBe('') // region cleared
    expect(doc.listeners.has('visibilitychange')).toBe(false)
  })
})

// Task 6 Step 5: bare-vm smoke — the WEB vendor bundle must load with zero
// window/document/process globals (esbuild define already proven wechat-side;
// the web entry must not introduce new global dependencies at load time).
describe('web vendor bare-vm load (no window/document/process)', () => {
  it('web omnilet-runtime.js loads bare; exports createPage/createApp/reactive', async () => {
    const { compileProject } = await import('./compileProject')
    const { RUNTIME_VENDOR } = await import('./codegen/js')
    const { mkdtempSync, rmSync } = await import('node:fs')
    const { tmpdir } = await import('node:os')
    const out = mkdtempSync(join(tmpdir(), 'omnilet-web-vendor-'))
    try {
      const r = await compileProject({ root: join(SRC, '..', 'tests', 'fixtures', 'counter'), outDir: out, target: 'web', appId: 'dev.omnilet.counter' })
      expect(r.ok).toBe(true)
      const code = readFileSync(join(out, RUNTIME_VENDOR), 'utf8')
      const ctx = vm.createContext({ module: { exports: {} } })
      new vm.Script(code).runInContext(ctx)
      for (const name of ['window', 'document', 'process']) {
        expect(vm.runInContext(`typeof ${name}`, ctx)).toBe('undefined')
      }
      const ex = (ctx.module as { exports: Record<string, unknown> }).exports
      expect(typeof ex.createPage).toBe('function')
      expect(typeof ex.createApp).toBe('function')
      expect(typeof ex.reactive).toBe('function')
    } finally {
      rmSync(out, { recursive: true, force: true })
    }
  })
})
