// Slice-2 Task 7: dual-mode storage — lazy probe on FIRST use (spec §4: probe
// once, degrade once; no re-probing, no silent mode switches afterwards).
//
// Bridge mode (container): the D20 injection surface — window.omnilet.storage
// (bridge.rs BOOTSTRAP_JS) + window.cefQuery. The facade is the SUCCESS channel
// (get(k, onSuccess) / set(k, v)); its BOOTSTRAP_JS swallows cefQuery onFailure
// (console.error only, bridge.rs:246), so get arms a SECOND, raw cefQuery leg
// with our own onFailure as the failure sensor (settle-once — whichever leg
// answers first wins; a native failure REJECTS, never hangs). set resolves when
// the facade dispatch returns (BOOTSTRAP_JS set is void); its failure surface is
// the T7+ event-slice extension, not this module.
// Local mode (bare browser): localStorage with a JSON value envelope.
// Neither surface: fail LOUD (rejected promise) — a bare environment has
// nowhere to degrade; a fake success would corrupt author data silently.
type BridgeStorage = {
  get(key: string, onSuccess: (value: string) => void): void
  set(key: string, value: string): void
}
type CefQueryObj = {
  request: string
  onSuccess: (value: string) => void
  onFailure: (code: number, message: string) => void
}
type G = {
  omnilet?: { storage?: BridgeStorage }
  cefQuery?: (o: CefQueryObj) => void
  localStorage?: { getItem(key: string): string | null; setItem(key: string, value: string): void }
}

let mode: 'bridge' | 'local' | null = null

function probe(): 'bridge' | 'local' {
  if (mode !== null) return mode
  const g = globalThis as G
  if (
    typeof g.omnilet?.storage?.get === 'function' &&
    typeof g.omnilet.storage.set === 'function' &&
    typeof g.cefQuery === 'function'
  ) {
    mode = 'bridge'
  } else if (typeof g.localStorage?.getItem === 'function' && typeof g.localStorage.setItem === 'function') {
    mode = 'local'
  } else {
    throw new Error(
      'omnilet.storage: no bridge (window.omnilet.storage + window.cefQuery) and no localStorage — nowhere to degrade (fail-loud, spec §4)',
    )
  }
  return mode
}

export const storage = {
  async get(key: string): Promise<string | null> {
    return probe() === 'bridge' ? bridgeGet(key) : localGet(key)
  },
  async set(key: string, value: string): Promise<void> {
    return probe() === 'bridge' ? bridgeSet(key, value) : localSet(key, value)
  },
}

// ------------------------------------------------------------------- bridge

function bridgeGet(key: string): Promise<string | null> {
  const g = globalThis as G
  return new Promise((resolve, reject) => {
    let settled = false
    const settle = (fn: () => void): void => {
      if (!settled) {
        settled = true
        fn()
      }
    }
    // success channel: the D20 facade (probe already proved both surfaces)
    g.omnilet!.storage!.get(key, (v: string) => settle(() => resolve(parseVal(v))))
    // failure sensor: raw cefQuery leg with our own onFailure (facade swallows it)
    g.cefQuery!({
      request: JSON.stringify({ m: 'omnilet.storage.get', a: key }),
      onSuccess: (v: string) => settle(() => resolve(parseVal(v))),
      onFailure: (_c: number, m: string) => settle(() => reject(new Error(m))),
    })
  })
}

function bridgeSet(key: string, value: string): Promise<void> {
  const g = globalThis as G
  // fire-and-forget write through the facade (void per BOOTSTRAP_JS); the CEF
  // dispatch ordering guarantee covers it. Failure reject = T7+ event slice.
  g.omnilet!.storage!.set(key, value)
  return Promise.resolve()
}

/** Bridge values are JSON-encoded (BOOTSTRAP_JS JSON.stringify family); a raw
 *  non-JSON string passes through unchanged. */
function parseVal(v: string): string | null {
  try {
    const p: unknown = JSON.parse(v)
    if (p === null || typeof p === 'string') return p
  } catch {
    // not JSON — raw passthrough
  }
  return v
}

// --------------------------------------------------------------------- local

async function localGet(key: string): Promise<string | null> {
  const g = globalThis as G
  const v = g.localStorage!.getItem(key)
  return v === null ? null : parseVal(v)
}

async function localSet(key: string, value: string): Promise<void> {
  const g = globalThis as G
  g.localStorage!.setItem(key, JSON.stringify(value))
}
