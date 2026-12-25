// Slice-2 Task 6: web dom-adapter — whole-region repaint (spec §3, 3A), named
// flush scheduler (test-honesty F5), root event delegation (survives repaint),
// detach test hook (browser tier freezes via window.omnilet.page.detach()).
//
// Reactivity wiring (DOM-flavored): the vue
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
type ClosestEl = { getAttribute(name: string): string | null; value?: string }
type EvLike = {
  target?: { closest?: (sel: string) => ClosestEl | null; value?: string } | null
  key?: string
  preventDefault?: () => void
}
/** Structural DOM surface consumed by the adapter (see file header). */
export type DocLike = {
  querySelector(selectors: string): ElLike | null
  querySelectorAll?(selectors: string): ArrayLike<ElLike> | ElLike[]
  addEventListener(type: string, listener: (ev: EvLike) => void): void
  removeEventListener(type: string, listener: (ev: EvLike) => void): void
  visibilityState?: string
  activeElement?: ElLike | null
}
type ElLike = {
  innerHTML?: string
  textContent?: string
  value?: string
  selectionStart?: number | null
  selectionEnd?: number | null
  getAttribute?(name: string): string | null
  focus?(): void
  blur?(): void
  setSelectionRange?(start: number, end: number): void
}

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
  let suppressEvents = false
  const methods = (def.methods ?? {}) as Record<string, ((...args: unknown[]) => void) | undefined>
  const invoke = (name: string, args: unknown[] = []): void => {
    const fn = methods[name]
    if (typeof fn === 'function') fn(...args)
  }

  const buildRegion = (): string => renderTemplate(def.template, state, def.methods ?? {})
  const inputFocusKey = (el: ElLike | null | undefined): string | null => {
    if (!el?.getAttribute) return null
    const inputKey = el.getAttribute('data-omnilet-input-key')
    if (inputKey === null) return null
    const dataKey = el.getAttribute('data-key')
    return dataKey === null ? inputKey : `${inputKey}\u0000${dataKey}`
  }
  const captureFocus = (): { key: string; start: number; end: number } | null => {
    const active = d.activeElement
    const key = inputFocusKey(active)
    if (key === null) return null
    const start = typeof active?.selectionStart === 'number' ? active.selectionStart : 0
    const end = typeof active?.selectionEnd === 'number' ? active.selectionEnd : start
    return { key, start, end }
  }
  const restoreFocus = (saved: { key: string; start: number; end: number } | null): void => {
    if (!saved) return
    const nodes = d.querySelectorAll ? Array.from(d.querySelectorAll('input[data-omnilet-input-key]')) : []
    const match = nodes.find((el) => inputFocusKey(el) === saved.key)
    if (!match) {
      const active = d.activeElement
      if (active && typeof active.blur === 'function') active.blur()
      return
    }
    if (typeof match.focus === 'function') match.focus()
    if (typeof match.setSelectionRange === 'function') {
      const len = (match.value ?? '').length
      const clamp = (n: number): number => Math.max(0, Math.min(len, Number.isFinite(n) ? Math.trunc(n) : 0))
      const start = clamp(saved.start)
      const end = clamp(saved.end)
      match.setSelectionRange(start, Math.max(start, end))
    }
  }
  const renderRegion = (): void => {
    // whole-region rebuild: data-if falsy drops the node; data-for repeats with
    // data-for-item/index aliases in the evalExpr scope; {{expr}} evaluated.
    const saved = captureFocus()
    suppressEvents = true
    try {
      if (host) host.innerHTML = buildRegion()
      restoreFocus(saved)
    } finally {
      suppressEvents = false
    }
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
  const eventTarget = (ev: EvLike, selector: string): ClosestEl | null => ev?.target?.closest?.(selector) ?? null
  const targetValue = (ev: EvLike, t: ClosestEl | null): string => {
    if (t && typeof t.value === 'string') return t.value
    if (typeof ev?.target?.value === 'string') return ev.target.value
    return ''
  }
  // root-level delegations: bound ONCE, survive innerHTML rebuilds
  const onClick = (ev: EvLike): void => {
    const t = eventTarget(ev, '[data-omnilet-event]')
    const method = t?.getAttribute('data-omnilet-event')
    if (method) invoke(method)
  }
  const onInput = (ev: EvLike): void => {
    if (suppressEvents) return
    const t = eventTarget(ev, '[data-omnilet-input]')
    const method = t?.getAttribute('data-omnilet-input')
    if (method) invoke(method, [{ type: 'input', value: targetValue(ev, t) }])
  }
  const onKeyDown = (ev: EvLike): void => {
    if (suppressEvents || ev.key !== 'Enter') return
    const t = eventTarget(ev, '[data-omnilet-confirm]')
    const method = t?.getAttribute('data-omnilet-confirm')
    if (!method) return
    if (typeof ev.preventDefault === 'function') ev.preventDefault()
    invoke(method, [{ type: 'confirm', value: targetValue(ev, t) }])
  }
  const onFocusIn = (ev: EvLike): void => {
    if (suppressEvents) return
    const t = eventTarget(ev, '[data-omnilet-focus]')
    const method = t?.getAttribute('data-omnilet-focus')
    if (method) invoke(method, [{ type: 'focus', value: targetValue(ev, t) }])
  }
  const onFocusOut = (ev: EvLike): void => {
    if (suppressEvents) return
    const t = eventTarget(ev, '[data-omnilet-blur]')
    const method = t?.getAttribute('data-omnilet-blur')
    if (method) invoke(method, [{ type: 'blur', value: targetValue(ev, t) }])
  }
  d.addEventListener('click', onClick)
  d.addEventListener('input', onInput)
  d.addEventListener('keydown', onKeyDown)
  d.addEventListener('focusin', onFocusIn)
  d.addEventListener('focusout', onFocusOut)
  ;(g.omnilet as AnyRecord).page = {
    detach: () => {
      if (stopped) return
      stopped = true
      runner.effect.stop()
      d.removeEventListener('visibilitychange', onVis)
      d.removeEventListener('beforeunload', onUnload)
      d.removeEventListener('click', onClick)
      d.removeEventListener('input', onInput)
      d.removeEventListener('keydown', onKeyDown)
      d.removeEventListener('focusin', onFocusIn)
      d.removeEventListener('focusout', onFocusOut)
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

const EVENT_ATTRS: Record<string, string> = {
  click: 'data-omnilet-event',
  bindtap: 'data-omnilet-event',
  input: 'data-omnilet-input',
  bindinput: 'data-omnilet-input',
  confirm: 'data-omnilet-confirm',
  bindconfirm: 'data-omnilet-confirm',
  focus: 'data-omnilet-focus',
  bindfocus: 'data-omnilet-focus',
  blur: 'data-omnilet-blur',
  bindblur: 'data-omnilet-blur',
}
const HOOK_ATTRS = new Set([
  'data-omnilet-event',
  'data-omnilet-input',
  'data-omnilet-confirm',
  'data-omnilet-focus',
  'data-omnilet-blur',
])
function escapeAttr(value: string): string {
  return value
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#x27;')
}
function evalKeyToken(raw: string, item: unknown, index: number): string {
  if (raw === '*this') return coerce(item)
  if (raw === 'index') return String(index)
  if (item !== null && typeof item === 'object' && raw in (item as AnyRecord)) {
    return coerce((item as AnyRecord)[raw])
  }
  return raw
}
function renderElement(tag: string, attrs: Attr[], inner: string, scope: AnyRecord, methods: AnyRecord): string {
  const forAttr = attrs.find(([k]) => k === 'data-for')
  if (forAttr) {
    const list = evalExpr(exprOf(forAttr[1]), scope)
    const itemK = attrs.find(([k]) => k === 'data-for-item')?.[1] ?? 'item'
    const idxK = attrs.find(([k]) => k === 'data-for-index')?.[1] ?? 'index'
    const keyRaw = attrs.find(([k]) => k === 'data-key')?.[1]
    const rest = attrs.filter(([k]) => !k.startsWith('data-for'))
    const arr = Array.isArray(list) ? list : []
    return arr
      .map((v, idx) => {
        const scoped =
          keyRaw === undefined
            ? rest
            : rest.map(([k, val]): Attr => (k === 'data-key' ? ['data-key', evalKeyToken(keyRaw, v, idx)] : [k, val]))
        return renderElement(tag, scoped, inner, { ...scope, [itemK]: v, [idxK]: idx }, methods)
      })
      .join('')
  }
  const ifAttr = attrs.find(([k]) => k === 'data-if')
  if (ifAttr && !evalExpr(exprOf(ifAttr[1]), scope)) return ''
  const rest = attrs.filter(([k]) => k !== 'data-if')
  const rendered = rest
    .map(([k, v]) => {
      const hook = EVENT_ATTRS[k]
      if (hook) return ` ${hook}="${escapeAttr(renderInterp(v, scope))}"`
      if (HOOK_ATTRS.has(k)) return ` ${k}="${escapeAttr(renderInterp(v, scope))}"`
      return ` ${k}="${escapeAttr(renderInterp(v, scope))}"`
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
