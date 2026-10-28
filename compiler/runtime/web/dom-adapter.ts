// Slice-2 Task 6: web dom-adapter — whole-region repaint (spec §3, 3A), named
// flush scheduler (test-honesty F5), root event delegation (survives repaint),
// detach test hook (browser tier freezes via window.omnilet.page.detach()).
//
// Reactivity wiring (mirrors runtime/wechat/adapter.ts, DOM-flavored): the vue
// effect body does a DRY template build — every evalExpr read through the
// reactive state registers that path as a dependency — then queues the flush.
// The microtask flush commits host.innerHTML (the whole-region repaint) and
// merges same-tick writes into ONE repaint. Reads in the flush itself run
// untracked (already registered) — that is what keeps a double write from
// painting twice.
//
// TS note: the compiler tsconfig has no DOM lib (types:["node"]) — the DOM
// surface is expressed as structural DocLike/ElLike types matching exactly
// what this adapter touches; tests inject a fake doc against the same shape.
import { effect } from './facade'
import { evalExpr } from './expr-evaluator'

type AnyRecord = Record<string, unknown>

/** The event object surface the delegation handler reads. */
type EvLike = { target?: { closest?: (sel: string) => { getAttribute(name: string): string | null } | null } | null }
/** Structural DOM surface consumed by the adapter (see file header). */
export type DocLike = {
  querySelector(selectors: string): ElLike | null
  addEventListener(type: string, listener: (ev: EvLike) => void): void
  removeEventListener(type: string, listener: (ev: EvLike) => void): void
  visibilityState?: string
}
type ElLike = { innerHTML?: string; textContent?: string; getAttribute?(name: string): string | null }

/** Page definition = codegen/js.ts contract (author config) + the vendor-entry
 *  wrapper's explicit template injections (pageName/template/exprs). */
export type PageDef = {
  state?: AnyRecord
  methods?: AnyRecord
  onLoad?: () => void
  onShow?: () => void
  onHide?: () => void
  onUnload?: () => void
  pageName: string
  template: string
  exprs: string[]
}

// F9: onLaunch fires ONCE at FIRST page mount — app-level word on a static
// single-entry package. vendor-entry's createApp registers the author onLaunch
// as __omniletOnLaunch; the first mounted page fires it.
let launched = false

export function createPage(def: PageDef, doc?: DocLike, repaint?: () => void): void {
  const d = doc ?? defaultDoc()
  const g = globalThis as { omnilet?: AnyRecord }
  g.omnilet = g.omnilet ?? {}
  const state = (def.state ?? {}) as AnyRecord
  const host = d.querySelector('#app')
  let stopped = false
  let queued = false

  const buildRegion = (): string => renderTemplate(def.template, state, def.methods ?? {})
  const renderRegion = (): void => {
    // whole-region rebuild: data-if falsy drops the node; data-for repeats with
    // data-for-item/index aliases in the evalExpr scope; {{expr}} evaluated.
    if (host) host.innerHTML = buildRegion()
    if (repaint) repaint()
  }
  const queueFlush = (): void => {
    if (queued || stopped) return
    queued = true
    Promise.resolve().then(() => {
      queued = false
      renderRegion()
    })
  }
  // effect body = dry build (reads register deps) + flush schedule. vue effect
  // is sync by default: each author write re-runs it; the queue merges.
  const runner = effect(() => {
    void buildRegion()
    queueFlush()
  })
  queueFlush() // initial paint

  const onVis = (): void => {
    if (d.visibilityState === 'visible') def.onShow?.()
    else def.onHide?.()
  }
  d.addEventListener('visibilitychange', onVis)
  const onUnload = (): void => { def.onUnload?.() }
  d.addEventListener('beforeunload', onUnload)
  // root-level click delegation: bound ONCE, survives innerHTML rebuilds
  d.addEventListener('click', (ev: EvLike) => {
    const t = ev?.target?.closest?.('[data-omnilet-event]')
    const method = t?.getAttribute('data-omnilet-event')
    if (method) (def.methods as Record<string, () => void>)[method]?.()
  })
  ;(g.omnilet as AnyRecord).page = {
    detach: () => {
      if (stopped) return
      stopped = true
      runner.effect.stop()
      d.removeEventListener('visibilitychange', onVis)
      d.removeEventListener('beforeunload', onUnload)
      if (host) host.innerHTML = ''
    },
  }
  def.onLoad?.()
  if (!launched) {
    launched = true
    ;(globalThis as { __omniletOnLaunch?: () => void }).__omniletOnLaunch?.()
  }
}

function defaultDoc(): DocLike {
  const d = (globalThis as { document?: DocLike }).document
  if (!d) throw new Error('omnilet web: no document (createPage needs a DOM or an injected doc)')
  return d
}

// ------------------------------------------------------------------ template
// renderTemplate: template string -> region string. Pure string-building — no
// DOM mutation. Input grammar = compiler-emitted template blocks (always-paired
// tags, double-quoted attrs) plus the dsl-spec markers: data-if="{{x}}" strip
// -> falsy omits the whole element; data-for="{{list}}" + data-for-item/index
// -> repeat with alias scope; {{e}} -> evalExpr; an attr whose VALUE names a
// method emits as data-omnilet-event (the delegation hook).
type Attr = [string, string]

function renderTemplate(tpl: string, scope: AnyRecord, methods: AnyRecord): string {
  return renderNodes(tpl, scope, methods)
}

function renderNodes(src: string, scope: AnyRecord, methods: AnyRecord): string {
  let out = ''
  let i = 0
  while (i < src.length) {
    const lt = src.indexOf('<', i)
    const textEnd = lt < 0 ? src.length : lt
    out += renderText(src.slice(i, textEnd), scope)
    if (lt < 0) break
    if (src.startsWith('</', lt)) {
      // closing tag dropped — children were rendered inline already
      i = src.indexOf('>', lt) + 1
      continue
    }
    const t = parseTag(src, lt)
    if (!t) {
      out += '&lt;'
      i = lt + 1
      continue
    }
    const close = findClose(src, t.end, t.tag)
    const inner = close < 0 ? src.slice(t.end) : src.slice(t.end, close - t.tag.length - 3)
    out += renderElement(t.tag, t.attrs, inner, scope, methods)
    i = close < 0 ? src.length : close
  }
  return out
}

function renderElement(tag: string, attrs: Attr[], inner: string, scope: AnyRecord, methods: AnyRecord): string {
  const forAttr = attrs.find(([k]) => k === 'data-for')
  if (forAttr) {
    const list = evalExpr(exprOf(forAttr[1]), scope)
    const itemK = attrs.find(([k]) => k === 'data-for-item')?.[1] ?? 'item'
    const idxK = attrs.find(([k]) => k === 'data-for-index')?.[1] ?? 'index'
    const rest = attrs.filter(([k]) => !k.startsWith('data-for'))
    const arr = Array.isArray(list) ? list : []
    return arr
      .map((v, idx) => renderElement(tag, rest, inner, { ...scope, [itemK]: v, [idxK]: idx }, methods))
      .join('')
  }
  const ifAttr = attrs.find(([k]) => k === 'data-if')
  if (ifAttr && !evalExpr(exprOf(ifAttr[1]), scope)) return ''
  const rest = attrs.filter(([k]) => k !== 'data-if')
  const rendered = rest
    .map(([k, v]) => {
      if (k === 'data-omnilet-event') return ` ${k}="${v}"`
      // event binding: the attr VALUE names a method (compiler eventMap emits
      // e.g. click="inc"); plain attrs (class/style/data-key) pass through.
      if (typeof methods[v] === 'function') return ` data-omnilet-event="${v}"`
      return ` ${k}="${renderInterp(v, scope)}"`
    })
    .join('')
  return `<${tag}${rendered}>${renderNodes(inner, scope, methods)}</${tag}>`
}

/** `{{ a }} and {{b}}` -> evaluated text; undefined/null renders empty (same
 *  convention as the wechat runtime). Non-interp text passes verbatim. */
function renderText(text: string, scope: AnyRecord): string {
  return text.replace(/\{\{([^{}]*)\}\}/g, (_, e: string) => coerce(evalExpr(e, scope)))
}

/** Interpolation inside attribute values (same coercion as renderText). */
function renderInterp(value: string, scope: AnyRecord): string {
  return value.replace(/\{\{([^{}]*)\}\}/g, (_, e: string) => coerce(evalExpr(e, scope)))
}

function coerce(v: unknown): string {
  return v === undefined || v === null ? '' : String(v)
}

/** `{{ expr }}` marker value -> the expr source for evalExpr. */
function exprOf(marker: string): string {
  const inner = marker.replace(/^\{\{/, '').replace(/\}\}$/, '')
  return inner.trim()
}

function parseTag(src: string, start: number): { tag: string; attrs: Attr[]; end: number } | null {
  const m = /^<([a-zA-Z][\w-]*)((?:\s[^=><\s]+="[^"]*")*)\s*>/.exec(src.slice(start))
  if (!m) return null
  const attrs: Attr[] = []
  for (const a of m[2]!.matchAll(/([^\s=]+)="([^"]*)"/g)) attrs.push([a[1]!, a[2]!])
  return { tag: m[1]!, attrs, end: start + m[0].length }
}

/** Index just past the matching `</tag>` — same-tag nesting counted (view>view
 *  is legal compiler output; a naive indexOf('</tag>') would cut early). */
function findClose(src: string, from: number, tag: string): number {
  let depth = 1
  let i = from
  for (;;) {
    const close = src.indexOf(`</${tag}>`, i)
    if (close < 0) return -1
    const open = src.indexOf(`<${tag}`, i)
    if (open >= 0 && open < close && isOpenTagAt(src, open, tag)) {
      depth++
      i = open + tag.length + 1
      continue
    }
    depth--
    if (depth === 0) return close + tag.length + 3
    i = close + tag.length + 3
  }
}

function isOpenTagAt(src: string, at: number, tag: string): boolean {
  const c = src[at + 1 + tag.length]
  return c === ' ' || c === '\t' || c === '\n' || c === '>' || c === '\r'
}
