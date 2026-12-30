import { afterEach, describe, expect, it, vi } from 'vitest'

type Frame = { cb: (ts: number) => void }
let now = 0
const queue = new Map<number, Frame>()
let nextId = 1

function installFakeRaf(): void {
  now = 0
  queue.clear()
  nextId = 1
  vi.stubGlobal('requestAnimationFrame', (cb: (ts: number) => void): number => {
    const id = nextId++
    queue.set(id, { cb })
    return id
  })
  vi.stubGlobal('cancelAnimationFrame', (id: number): void => { queue.delete(id) })
  vi.stubGlobal('performance', { now: () => now })
  vi.stubGlobal('devicePixelRatio', 1)
}

function fire(ts: number): void {
  const first = queue.entries().next()
  if (first.done) throw new Error('no rAF callback queued')
  const [id, frame] = first.value
  queue.delete(id)
  frame.cb(ts)
}

async function loadPerf(): Promise<typeof import('./perf')> {
  vi.resetModules()
  const mod = await import('./perf')
  installFakeRaf()
  mod.installPerfTracker()
  return mod
}

afterEach(() => {
  vi.unstubAllGlobals()
  delete (globalThis as Record<string, unknown>).__omniletHostInfo
  delete (globalThis as Record<string, unknown>).__omniletGetPerfMetrics
  delete (globalThis as Record<string, unknown>).__omniletResetPerfMetrics
})

describe('web perf tracker', () => {
  it('matches pinned synthetic vectors and resets cleanly', async () => {
    const perf = await loadPerf()
    perf.setPerfCanvasSize(760, 420, 1)
    ;(globalThis as Record<string, unknown>).__omniletHostInfo = { mode: 'web', backend: 'cef-osr' }
    const empty = perf.getPerfMetrics()
    expect(empty).toMatchObject({
      mode: 'web', backend: 'cef-osr', width: 760, height: 420, dpr: 1,
      active: false, frames: 0, fps: null, frameMsP50: null, frameMsP95: null,
      workMsP50: null, workMsP95: null, renderMsP50: null, renderMsP95: null,
      rasterMsP50: null, rasterMsP95: null,
    })
    const runs = [
      { ts: 16, work: 0 },
      { ts: 32, work: 2 },
      { ts: 48, work: 2 },
      { ts: 68, work: 4 },
      { ts: 108, work: 6 },
    ]
    for (const run of runs) {
      globalThis.requestAnimationFrame(() => { now += run.work })
      fire(run.ts)
    }
    const metrics = perf.getPerfMetrics()
    expect(metrics.mode).toBe('web')
    expect(metrics.backend).toBe('cef-osr')
    expect(metrics.width).toBe(760)
    expect(metrics.height).toBe(420)
    expect(metrics.dpr).toBe(1)
    expect(metrics.active).toBe(true)
    expect(metrics.frames).toBe(4)
    expect(metrics.fps).toBe(43.48)
    expect(metrics.frameMsP50).toBe(16)
    expect(metrics.frameMsP95).toBe(40)
    expect(metrics.workMsP50).toBe(2)
    expect(metrics.workMsP95).toBe(6)
    expect(metrics.renderMsP50).toBeNull()
    expect(metrics.renderMsP95).toBeNull()
    expect(metrics.rasterMsP50).toBeNull()
    expect(metrics.rasterMsP95).toBeNull()
    perf.resetPerfMetrics()
    const after = perf.getPerfMetrics()
    expect(after.active).toBe(false)
    expect(after.frames).toBe(0)
    expect(after.fps).toBeNull()
  })

  it('is idempotent and reads backend host info dynamically', async () => {
    const perf = await loadPerf()
    perf.installPerfTracker()
    perf.installPerfTracker()
    expect(perf.getPerfMetrics().backend).toBe('browser')
    ;(globalThis as Record<string, unknown>).__omniletHostInfo = { mode: 'web', backend: 'wkwebview' }
    expect(perf.getPerfMetrics().backend).toBe('wkwebview')
    globalThis.requestAnimationFrame(() => {})
    const ids = queue.size
    expect(ids).toBe(1)
  })
})
