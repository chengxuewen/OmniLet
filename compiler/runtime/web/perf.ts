// D70/D71: lightweight web performance tracker for the Canvas stress HUD.
export type PerfMetrics = {
  mode: 'native' | 'web'
  backend: string
  width: number
  height: number
  dpr: number
  active: boolean
  frames: number
  fps: number | null
  frameMsP50: number | null
  frameMsP95: number | null
  workMsP50: number | null
  workMsP95: number | null
  renderMsP50: number | null
  renderMsP95: number | null
  rasterMsP50: number | null
  rasterMsP95: number | null
}

type Sample = { frameMs: number; workMs: number }
const samples: Sample[] = []
let canvasWidth = 0
let canvasHeight = 0
let canvasDpr = 1
let lastTs: number | null = null
let installed = false
const WINDOW = 120

function pct(values: number[], p: number): number | null {
  if (values.length === 0) return null
  const sorted = values.slice().sort((a, b) => a - b)
  const idx = Math.max(1, Math.ceil((p / 100) * sorted.length)) - 1
  return Math.round(sorted[idx]! * 100) / 100
}

export function setPerfCanvasSize(width: number, height: number, dpr: number): void {
  canvasWidth = Number.isFinite(width) ? Math.round(width) : 0
  canvasHeight = Number.isFinite(height) ? Math.round(height) : 0
  canvasDpr = Number.isFinite(dpr) && dpr > 0 ? dpr : 1
}

function trailingFps(samplesIn: Sample[]): number | null {
  let count = 0
  let total = 0
  for (let i = samplesIn.length - 1; i >= 0; i--) {
    const value = samplesIn[i]!.frameMs
    if (!(value > 0) || !Number.isFinite(value)) continue
    if (count > 0 && total + value > 1000) break
    total += value
    count += 1
  }
  return count > 0 && total > 0 ? Math.round((count * 1000 / total) * 100) / 100 : null
}

function hostInfo(): { mode: 'web'; backend: string } {
  const info = (globalThis as Record<string, unknown>).__omniletHostInfo as { mode?: string; backend?: string } | undefined
  return { mode: 'web', backend: info?.backend ?? 'browser' }
}

export function installPerfTracker(): void {
  if (installed) return
  installed = true
  const g = globalThis as Record<string, unknown>
  const rawRaf = g.requestAnimationFrame as ((cb: (ts: number) => void) => number) | undefined
  if (typeof rawRaf !== 'function') return
  g.requestAnimationFrame = (cb: (ts: number) => void): number => {
    return rawRaf((ts: number) => {
      const start = typeof performance !== 'undefined' && typeof performance.now === 'function' ? performance.now() : Date.now()
      cb(ts)
      const end = typeof performance !== 'undefined' && typeof performance.now === 'function' ? performance.now() : Date.now()
      if (lastTs !== null) {
        samples.push({ frameMs: ts - lastTs, workMs: end - start })
        if (samples.length > WINDOW) samples.shift()
      }
      lastTs = ts
    })
  }
}

export function resetPerfMetrics(): void {
  samples.length = 0
  lastTs = null
}

const perfGlobal = globalThis as Record<string, unknown>
perfGlobal.__omniletGetPerfMetrics = getPerfMetrics
perfGlobal.__omniletResetPerfMetrics = resetPerfMetrics

export function getPerfMetrics(): PerfMetrics {
  const info = hostInfo()
  const frames = samples.length
  const frameVals = samples.map((s) => s.frameMs).filter((v) => v > 0)
  const workVals = samples.map((s) => s.workMs)
  return {
    mode: info.mode,
    backend: info.backend,
    width: canvasWidth,
    height: canvasHeight,
    dpr: canvasDpr,
    active: frames > 0,
    frames,
    fps: trailingFps(samples),
    frameMsP50: pct(frameVals, 50),
    frameMsP95: pct(frameVals, 95),
    workMsP50: pct(workVals, 50),
    workMsP95: pct(workVals, 95),
    renderMsP50: null,
    renderMsP95: null,
    rasterMsP50: null,
    rasterMsP95: null,
  }
}
