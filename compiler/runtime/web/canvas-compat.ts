// D68/D71: Web canvas context wrapper. Drawing and measureText delegate to the
// native CanvasRenderingContext2D unchanged; only DPR base scaling is applied
// around the logical transform surface so page coordinates stay logical px.
type AnyCtx = Record<string, unknown> & {
  measureText?: (text: string) => unknown
  setTransform?: (...args: number[]) => void
  resetTransform?: () => void
  save?: () => void
  restore?: () => void
}

export type WrapCanvasOptions = { width: number; height: number; devicePixelRatio: number }

export function wrapCanvasContext(native: AnyCtx, opts: WrapCanvasOptions): AnyCtx {
  const dpr = Number.isFinite(opts.devicePixelRatio) && opts.devicePixelRatio > 0 ? opts.devicePixelRatio : 1
  if (dpr === 1) return native
  const logical = { a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 }
  const apply = (): void => {
    native.setTransform?.(
      logical.a * dpr, logical.b * dpr, logical.c * dpr,
      logical.d * dpr, logical.e * dpr, logical.f * dpr,
    )
  }
  const multiply = (a: number, b: number, c: number, d: number, e: number, f: number): void => {
    const L = logical
    logical.a = L.a * a + L.c * b
    logical.b = L.b * a + L.d * b
    logical.c = L.a * c + L.c * d
    logical.d = L.b * c + L.d * d
    logical.e = L.a * e + L.c * f + L.e
    logical.f = L.b * e + L.d * f + L.f
    apply()
  }
  const restoreStack: Array<typeof logical> = []
  const wrapped: AnyCtx = new Proxy(native, {
    get(target, prop, receiver) {
      if (prop === 'translate') return (x: number, y: number) => { multiply(1, 0, 0, 1, x, y) }
      if (prop === 'scale') return (x: number, y: number) => { multiply(x, 0, 0, y, 0, 0) }
      if (prop === 'rotate') return (angle: number) => { const c = Math.cos(angle), s = Math.sin(angle); multiply(c, s, -s, c, 0, 0) }
      if (prop === 'transform') return (a: number, b: number, c: number, d: number, e: number, f: number) => { multiply(a, b, c, d, e, f) }
      if (prop === 'setTransform') {
        return (a: number, b: number, c: number, d: number, e: number, f: number) => {
          logical.a = a; logical.b = b; logical.c = c; logical.d = d; logical.e = e; logical.f = f; apply()
        }
      }
      if (prop === 'resetTransform') {
        return () => { logical.a = 1; logical.b = 0; logical.c = 0; logical.d = 1; logical.e = 0; logical.f = 0; apply() }
      }
      if (prop === 'save') {
        return () => { restoreStack.push({ ...logical }); target.save?.() }
      }
      if (prop === 'restore') {
        return () => {
          const prev = restoreStack.pop()
          if (prev) Object.assign(logical, prev)
          target.restore?.()
          apply()
        }
      }
      const value = Reflect.get(target, prop, receiver)
      return typeof value === 'function' ? value.bind(target) : value
    },
  })
  apply()
  return wrapped
}
