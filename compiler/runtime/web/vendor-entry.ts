// Slice-2 Task 6: web vendor bundle entry — everything the emitted
// require('<rel>omnilet-runtime.js') head binds (same shape as the wechat
// entry; esbuild format=cjs populates module.exports — no manual shim).
//
// createPage wrapper (plan Task 6): the author config has no template — the
// compiler rides per-page template blocks in index.html (delivery seam (a)).
// The wrapper extracts the FIRST template block (static single-entry package),
// scans its {{expr}} occurrences into exprs, and hands everything to the
// dom-adapter's explicit-injection createPage. storage joins the omnilet
// global + exports in Task 7 (dual-mode module lands there).
import { createPage as mountPage, type DocLike, type PageDef } from './dom-adapter'

export { reactive, ref, computed, watch } from './facade'
export { createPage, createApp }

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
