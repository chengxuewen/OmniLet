// Slice-2 Task 7: runtime/web storage — dual-mode lazy probe (spec §4: probe
// once, degrade once). Bridge mode = D20 injection surface (window.omnilet.storage
// + window.cefQuery, bridge.rs BOOTSTRAP_JS); bare browser = localStorage.
// NOTE: the BOOTSTRAP_JS facade swallows cefQuery onFailure (console.error only,
// bridge.rs:246) — the runtime arms its own raw cefQuery leg as the FAILURE
// sensor for get (settle-once); a native failure REJECTS, never hangs.
// vi.resetModules between tests: the probe caches its verdict module-level
// (probe-once semantics), each test reinstalls faces and needs a fresh module.
import { readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import vm from 'node:vm'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const SRC = dirname(fileURLToPath(import.meta.url))

type Faces = {
  omnilet?: { storage?: { get(k: string, cb: (v: string) => void): void; set(k: string, v: string): void } }
  cefQuery?: (o: { onSuccess?: (v: string) => void; onFailure?: (c: number, m: string) => void }) => void
  localStorage?: { getItem(k: string): string | null; setItem(k: string, v: string): void }
}

function install(faces: Faces): void {
  const g = globalThis as unknown as Faces
  delete g.omnilet
  delete g.cefQuery
  delete g.localStorage
  Object.assign(g, faces)
}

beforeEach(() => {
  vi.resetModules()
  install({})
})

describe('storage dual-mode lazy probe (spec §4: probe once, degrade once)', () => {
  it('both surfaces present -> bridge mode; get resolves via facade cb, set rides the facade', async () => {
    const calls: string[] = []
    install({
      omnilet: { storage: { get: (k, cb) => { calls.push(`get:${k}`); cb('"7"') }, set: (k, v) => { calls.push(`set:${k}=${v}`) } } },
      cefQuery: () => {},
    })
    const { storage } = await import('../runtime/web/storage')
    await storage.set('probe', '7')
    expect(calls).toContain('set:probe=7')
    expect(await storage.get('probe')).toBe('7')
    expect(calls).toContain('get:probe')
    install({})
  })
  it('surfaces absent -> localStorage fallback; value round-trips (JSON envelope)', async () => {
    const mem = new Map<string, string>()
    install({ localStorage: { getItem: (k) => mem.get(k) ?? null, setItem: (k, v) => void mem.set(k, v) } })
    const { storage } = await import('../runtime/web/storage')
    await storage.set('k', 'v')
    expect(await storage.get('k')).toBe('v')
    install({})
  })
  it('bridge mode failure propagates — NO silent localStorage fallback', async () => {
    install({
      omnilet: { storage: { get: (_k, _cb) => { /* never answers */ }, set: () => {} } },
      cefQuery: (o: { onFailure?: (c: number, m: string) => void }) => { o.onFailure?.(-1, 'boom') },
    })
    const { storage } = await import('../runtime/web/storage')
    await expect(storage.get('x')).rejects.toThrow(/boom/)
    install({})
  })
})

// Task 7 Step 4: bare-vm unit tier (device-detach.test.ts pattern) — the WEB
// vendor loads with zero window/document/process/localStorage globals and the
// first storage.get with NO faces fails LOUD (nowhere to degrade — the probe's
// bare-environment extreme, not a fake success).
describe('web vendor bare-vm: storage export + fail-loud probe', () => {
  it('exports.storage exists; get with no faces rejects with a readable error', async () => {
    const { compileProject } = await import('./compileProject')
    const { RUNTIME_VENDOR } = await import('./codegen/js')
    const { mkdtempSync, rmSync } = await import('node:fs')
    const { tmpdir } = await import('node:os')
    const out = mkdtempSync(join(tmpdir(), 'omnilet-storage-vm-'))
    try {
      const r = await compileProject({ root: join(SRC, '..', 'tests', 'fixtures', 'counter'), outDir: out, target: 'web', appId: 'dev.omnilet.counter' })
      expect(r.ok).toBe(true)
      const code = readFileSync(join(out, RUNTIME_VENDOR), 'utf8')
      const ctx = vm.createContext({ module: { exports: {} } })
      new vm.Script(code).runInContext(ctx)
      for (const name of ['window', 'document', 'process', 'localStorage']) {
        expect(vm.runInContext(`typeof ${name}`, ctx)).toBe('undefined')
      }
      const ex = (ctx.module as { exports: Record<string, unknown> }).exports as unknown as {
        storage: { get(key: string): Promise<string | null>; set(key: string, v: string): Promise<void> }
      }
      expect(typeof ex.storage.get).toBe('function')
      expect(typeof ex.storage.set).toBe('function')
      await expect(ex.storage.get('k')).rejects.toThrow(/omnilet\.storage/)
    } finally {
      rmSync(out, { recursive: true, force: true })
    }
  })
})
