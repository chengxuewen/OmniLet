// Web vendor bundle entry — everything the emitted require('<rel>omnilet-runtime.js')
// head binds; esbuild builds an iife + footer that populates module.exports for tests/vm
// and window.require for the browser shell (see src/vendor.ts).
//
// createPage wrapper (plan Task 6): the author config has no template — the
// compiler rides per-page template blocks in index.html (delivery seam (a)).
// The wrapper extracts the FIRST template block (static single-entry package),
// scans its {{expr}} occurrences into exprs, and hands everything to the
// dom-adapter's explicit-injection createPage. storage (Task 7) joins the
// exports AND the window.omnilet global here — the capability-word surface
// authors reach without an import (d.ts vocabulary stays the four words).
import { createPage as mountPage, type DocLike, type PageDef } from './dom-adapter'
import { storage } from './storage'

export { reactive, ref, computed, watch } from './facade'
export { getPerfMetrics, resetPerfMetrics } from './perf'
export { storage }
export { createPage, createApp }

// window.omnilet namespace install (storage dual-mode lives in ./storage).
// MEASURED 2026-10-28 (container proof ring): when the CEF bridge is present,
// BOOTSTRAP_JS has ALREADY installed a native storage facade — overwriting it
// would make the dual-mode storage's bridge leg call ITSELF (infinite
// recursion, store never written). The native facade IS the bridge mode there;
// the dual-mode module installs only where no facade exists (bare browser/vm).
if (typeof globalThis !== 'undefined') {
  const g = globalThis as { omnilet?: { storage?: unknown }; require?: unknown }
  const nativeFacade = g.omnilet?.storage !== undefined
  g.omnilet = { ...((g.omnilet as object | undefined) ?? {}), ...(nativeFacade ? {} : { storage }) }
}

type AnyRecord = Record<string, unknown>
type AuthorDef = {
  state?: AnyRecord
  methods?: AnyRecord
  onLoad?: () => void
  onShow?: () => void
  onHide?: () => void
  onUnload?: () => void
}

function createPage(def: AuthorDef, doc: DocLike = defaultDoc()): void {
  const block = doc.querySelector('script[type="text/omnilet-template"]')
  const template = (block?.textContent ?? '').trim()
  const pageName = block?.getAttribute?.('data-page') ?? ''
  const def2: PageDef = { ...def, pageName, template, exprs: scanExprs(template) }
  mountPage(def2, doc)
}

// F9: onLaunch fires ONCE at FIRST page mount — the dom-adapter calls
// __omniletOnLaunch when the first page mounts; this registers it.
function createApp(config: AnyRecord): AnyRecord {
  ;(globalThis as { __omniletOnLaunch?: () => void }).__omniletOnLaunch = () => {
    ;(config.onLaunch as (() => void) | undefined)?.call(config)
  }
  return config
}

function defaultDoc(): DocLike {
  const d = (globalThis as { document?: DocLike }).document
  if (!d) throw new Error('omnilet web: no document')
  return d
}

/** Distinct {{expr}} sources in template order — the contract face the
 *  flush/dirty-path work consumes in a later slice (dom-adapter v1 renders
 *  the whole region; exprs ride along). */
function scanExprs(template: string): string[] {
  const out: string[] = []
  for (const m of template.matchAll(/\{\{([^{}]*)\}\}/g)) {
    const e = m[1]!.trim()
    if (e !== '' && !out.includes(e)) out.push(e)
  }
  return out
}
