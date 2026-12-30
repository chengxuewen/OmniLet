// Slice-2 Task 6 (D64): web dom-adapter — incremental keyed DOM morph with
// whole-region innerHTML fallback for minimal fake docs, named flush scheduler
// (test-honesty F5), root event delegation (survives repaint), detach test hook
// (browser tier freezes via window.omnilet.page.detach()).
//
// Reactivity wiring (DOM-flavored): the vue
// effect body does a DRY template build — every evalExpr read through the
// reactive state registers that path as a dependency — then queues the flush.
// The microtask flush patches existing nodes in place (input identity, focus,
// caret and IME survive) and merges same-tick writes into ONE repaint. Reads in
// the flush itself run untracked (already registered) — that keeps a double
// write from painting twice.
//
// TS note: the compiler tsconfig has no DOM lib (types:["node"]) — the DOM
// surface is expressed as structural DocLike/ElLike types matching exactly
// what this adapter touches; tests inject a fake doc against the same shape.
import { effect } from './facade'
import { evalExpr } from './expr-evaluator'
import { wrapCanvasContext } from './canvas-compat'
import { installPerfTracker, setPerfCanvasSize } from './perf'

type AnyRecord = Record<string, unknown>

/** The event object surface the delegation handler reads. */
type ClosestEl = { getAttribute(name: string): string | null; value?: string }
type EvLike = {
  target?: { closest?: (sel: string) => ClosestEl | null; value?: string } | null
  key?: string
  preventDefault?: () => void
}
type DomAttr = { name: string; value: string }
type DomNodeLike = ElLike & {
  nodeType?: number
  tagName?: string
  nodeValue?: string | null
  childNodes?: ArrayLike<DomNodeLike>
  attributes?: ArrayLike<DomAttr>
  setAttribute?(name: string, value: string): void
  removeAttribute?(name: string): void
  insertBefore?(child: DomNodeLike, reference: DomNodeLike | null): DomNodeLike
  removeChild?(child: DomNodeLike): DomNodeLike
  focus?(): void
}
/** Structural DOM surface consumed by the adapter (see file header). */
export type DocLike = {
  querySelector(selectors: string): ElLike | null
  querySelectorAll?(selectors: string): ArrayLike<ElLike> | ElLike[]
  addEventListener(type: string, listener: (ev: EvLike) => void): void
  removeEventListener(type: string, listener: (ev: EvLike) => void): void
  visibilityState?: string
  activeElement?: ElLike | null
  createElement?(tagName: string): ElLike & { innerHTML?: string; childNodes?: ArrayLike<DomNodeLike> }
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

function canMorph(d: DocLike, host: ElLike | null): host is DomNodeLike {
  const h = host as unknown as DomNodeLike | null
  return (
    isinstance(host) &&
    typeof d.createElement === 'function' &&
    typeof h?.insertBefore === 'function' &&
    typeof h?.removeChild === 'function' &&
    h?.childNodes !== undefined
  )
}

function isinstance(value: unknown): value is ElLike {
  return value !== null && typeof value === 'object'
}

function nodeArray(nodes: ArrayLike<DomNodeLike> | undefined): DomNodeLike[] {
  const out: DomNodeLike[] = []
  if (nodes !== undefined) {
    for (let i = 0; i < nodes.length; i++) out.push(nodes[i]!)
  }
  return out
}

function isElementNode(node: DomNodeLike): boolean {
  return (node.nodeType ?? 1) === 1
}

function tagOf(node: DomNodeLike): string {
  return (node.tagName ?? '').toUpperCase()
}

function identityKey(node: DomNodeLike): string | null {
  if (!isElementNode(node) || typeof node.getAttribute !== 'function') return null
  const tag = tagOf(node)
  const dataKey = node.getAttribute('data-key')
  const inputKey = node.getAttribute('data-omnilet-input-key')
  if (dataKey !== null) return `${tag}\u0000key\u0000${dataKey}\u0000${inputKey ?? ''}`
  if (inputKey !== null) return `${tag}\u0000input\u0000${inputKey}`
  return null
}

function compatible(node: DomNodeLike, next: DomNodeLike): boolean {
  if ((node.nodeType ?? 3) !== (next.nodeType ?? 3)) return false
  return !isElementNode(node) || tagOf(node) === tagOf(next)
}

function nodeContains(parent: DomNodeLike, node: DomNodeLike | null): boolean {
  if (node === null) return false
  if (parent === node) return true
  for (const child of nodeArray(parent.childNodes)) {
    if (nodeContains(child, node)) return true
  }
  return false
}

type MorphState = { focused: DomNodeLike | null; movedFocus: boolean }

function patchAttributes(oldEl: DomNodeLike, newEl: DomNodeLike): void {
  const nextAttrs = new Map<string, string>()
  const attrs = newEl.attributes
  if (attrs !== undefined) {
    for (let i = 0; i < attrs.length; i++) {
      const attr = attrs[i]!
      nextAttrs.set(attr.name, attr.value)
    }
  }
  const oldAttrs = oldEl.attributes
  if (oldAttrs !== undefined) {
    for (let i = 0; i < oldAttrs.length; i++) {
      const name = oldAttrs[i]!.name
      if (!nextAttrs.has(name)) oldEl.removeAttribute?.(name)
    }
  }
  for (const [name, value] of nextAttrs) {
    if (oldEl.getAttribute?.(name) === value) continue
    if (name === 'value' && tagOf(oldEl) === 'INPUT') {
      if ((oldEl.value ?? '') !== value) {
        oldEl.setAttribute?.(name, value)
        oldEl.value = value
      }
    } else {
      oldEl.setAttribute?.(name, value)
    }
  }
}

function patchNode(oldNode: DomNodeLike, newNode: DomNodeLike, state: MorphState): void {
  if (!isElementNode(oldNode)) {
    if ((oldNode.nodeValue ?? '') !== (newNode.nodeValue ?? '')) {
      oldNode.nodeValue = newNode.nodeValue ?? ''
    }
    return
  }
  patchAttributes(oldNode, newNode)
  patchChildren(oldNode, newNode, state)
}

function patchChildren(oldParent: DomNodeLike, newParent: DomNodeLike, state: MorphState): void {
  const oldList = nodeArray(oldParent.childNodes)
  const newList = nodeArray(newParent.childNodes)
  const used = new Set<DomNodeLike>()
  const keyed = new Map<string, DomNodeLike[]>()
  for (const oldNode of oldList) {
    const key = identityKey(oldNode)
    if (key !== null) {
      const bucket = keyed.get(key) ?? []
      bucket.push(oldNode)
      keyed.set(key, bucket)
    }
  }
  const output: DomNodeLike[] = []
  for (let i = 0; i < newList.length; i++) {
    const next = newList[i]!
    let match: DomNodeLike | undefined
    const key = identityKey(next)
    if (key !== null) {
      const bucket = keyed.get(key)
      while (bucket && bucket.length > 0) {
        const candidate = bucket.shift()!
        if (!used.has(candidate) && compatible(candidate, next)) {
          match = candidate
          break
        }
      }
    }
    if (match === undefined) {
      const candidate = oldList[i]
      if (
        candidate !== undefined &&
        !used.has(candidate) &&
        compatible(candidate, next) &&
        identityKey(candidate) === null
      ) {
        match = candidate
      }
    }
    if (match !== undefined) {
      used.add(match)
      patchNode(match, next, state)
      output.push(match)
    } else {
      output.push(next)
    }
  }
  for (let i = 0; i < output.length; i++) {
    const desired = output[i]!
    const current = oldParent.childNodes?.[i] ?? null
    if (current !== desired) {
      if (nodeContains(desired, state.focused)) state.movedFocus = true
      oldParent.insertBefore?.(desired, current)
    }
  }
  while ((oldParent.childNodes?.length ?? 0) > output.length) {
    const last = oldParent.childNodes![(oldParent.childNodes?.length ?? 0) - 1]!
    oldParent.removeChild?.(last)
  }
}

function morphRegion(d: DocLike, host: DomNodeLike, html: string): void {
  const root = d as unknown as { activeElement?: DomNodeLike | null }
  const focused = root.activeElement !== null && root.activeElement !== undefined
    && isElementNode(root.activeElement) ? root.activeElement : null
  const selection = focused?.selectionStart !== undefined && focused.selectionStart !== null
    ? { start: focused.selectionStart, end: focused.selectionEnd ?? focused.selectionStart }
    : null
  const container = d.createElement?.('div')
  if (container === undefined) {
    host.innerHTML = html
    return
  }
  container.innerHTML = html
  const containerNode = container as unknown as DomNodeLike
  const state: MorphState = { focused, movedFocus: false }
  patchChildren(host, containerNode, state)
  if (state.focused !== null && state.movedFocus && nodeContains(host, state.focused)) {
    if (typeof state.focused.focus === 'function') state.focused.focus()
    if (
      selection !== null &&
      typeof state.focused.setSelectionRange === 'function'
    ) {
      const len = (state.focused.value ?? '').length
      const clamp = (n: number): number => Math.max(0, Math.min(len, Number.isFinite(n) ? Math.trunc(n) : 0))
      const start = clamp(selection.start)
      const end = clamp(selection.end)
      state.focused.setSelectionRange(start, Math.max(start, end))
    }
  }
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
  installPerfTracker()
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
  type CanvasEntry = { ctx: AnyRecord; width: number; height: number; el: AnyRecord; handler: string }
  const canvases = new Map<string, CanvasEntry>()
  const canvasElKey = new WeakMap<object, string>()
  const boundCanvases = new WeakSet<object>()
  const syncCanvases = (): void => {
    if (!d.querySelectorAll) return
    const nodes = Array.from(d.querySelectorAll('canvas[data-omnilet-canvas-ready]')) as Array<AnyRecord>
    for (const el of nodes) {
      const handler = el.getAttribute?.('data-omnilet-canvas-ready') as string | null
      if (!handler) continue
      const key = (el.getAttribute?.('data-canvas-key') as string | null) ?? handler
      const rect = typeof el.getBoundingClientRect === 'function'
        ? (el.getBoundingClientRect() as { width?: number; height?: number })
        : { width: Number(el.width ?? 0), height: Number(el.height ?? 0) }
      const width = Math.round(rect.width ?? 0)
      const height = Math.round(rect.height ?? 0)
      if (width <= 0 || height <= 0) continue
      const dpr = typeof (globalThis as AnyRecord).devicePixelRatio === 'number'
        ? ((globalThis as AnyRecord).devicePixelRatio as number)
        : 1
      setPerfCanvasSize(width, height, dpr)
      const prev = canvases.get(key)
      const activeKey = canvasElKey.get(el)
      if (
        prev &&
        prev.el === el &&
        prev.width === width &&
        prev.height === height &&
        prev.handler === handler &&
        activeKey === key
      ) continue
      el.width = Math.round(width * dpr)
      el.height = Math.round(height * dpr)
      const raw = typeof el.getContext === 'function' ? el.getContext('2d') : null
      if (!raw) continue
      const ctx = wrapCanvasContext(raw as AnyRecord, { width, height, devicePixelRatio: dpr }) as AnyRecord
      canvases.set(key, { ctx, width, height, el, handler })
      canvasElKey.set(el, key)
      invoke(handler, [{ ctx, width, height }])
      if (!boundCanvases.has(el) && typeof el.addEventListener === 'function') {
        boundCanvases.add(el)
        const names = ['enter', 'leave', 'down', 'move', 'up'] as const
        let lastX = 0, lastY = 0, down = false
        for (const name of names) {
          const domType = name === 'enter' ? 'pointerenter' : name === 'leave' ? 'pointerleave' : name === 'down' ? 'pointerdown' : name === 'move' ? 'pointermove' : 'pointerup'
          el.addEventListener(domType, (ev: AnyRecord) => {
            const method = el.getAttribute?.(`data-omnilet-pointer-${name}`) as string | null
            if (!method) return
            const rect = typeof el.getBoundingClientRect === 'function' ? (el.getBoundingClientRect() as { left?: number; top?: number }) : {}
            const x = Number(ev.clientX ?? 0) - Number(rect.left ?? 0)
            const y = Number(ev.clientY ?? 0) - Number(rect.top ?? 0)
            const dx = x - lastX, dy = y - lastY
            lastX = x; lastY = y
            if (name === 'down') {
              down = true
              const capture = el.setPointerCapture as ((id: number) => void) | undefined
              if (capture && typeof ev.pointerId === 'number') capture.call(el, ev.pointerId)
            }
            if (name === 'up') down = false
            void down
            invoke(method, [{ x, y, dx, dy }])
          })
        }
      }
    }
  }
  const renderRegion = (): void => {
    // Incremental morph keeps input node identity across renders so a focus
    // switch is not broken by a blur-driven microtask flush; fake docs without
    // DOM APIs fall back to the legacy whole-region innerHTML commit.
    const html = buildRegion()
    suppressEvents = true
    try {
      if (canMorph(d, host)) {
        morphRegion(d, host, html)
      } else {
        const saved = captureFocus()
        if (host) host.innerHTML = html
        restoreFocus(saved)
      }
    } finally {
      suppressEvents = false
    }
    syncCanvases()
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
  bindready: 'data-omnilet-canvas-ready',
  bindpointerenter: 'data-omnilet-pointer-enter',
  bindpointerleave: 'data-omnilet-pointer-leave',
  bindpointerdown: 'data-omnilet-pointer-down',
  bindpointermove: 'data-omnilet-pointer-move',
  bindpointerup: 'data-omnilet-pointer-up',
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
  'data-omnilet-canvas-ready',
  'data-omnilet-pointer-enter',
  'data-omnilet-pointer-leave',
  'data-omnilet-pointer-down',
  'data-omnilet-pointer-move',
  'data-omnilet-pointer-up',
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
