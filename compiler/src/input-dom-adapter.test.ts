import { createRequire } from 'node:module'
import { describe, expect, it } from 'vitest'
import { createPage, type DocLike } from '../runtime/web/dom-adapter'
import { reactive } from '../runtime/web/facade'

type InputEl = {
  value: string
  selectionStart: number | null
  selectionEnd: number | null
  focus(): void
  setSelectionRange(start: number, end: number): void
  getAttribute(name: string): string | null
  blur(): void
  dispatchEvent(event: Event): boolean
}
type JsDomDoc = DocLike & {
  body: InputEl
  activeElement: InputEl | null
  querySelectorAll: (selector: string) => ArrayLike<InputEl> & Iterable<InputEl>
}
type JsDomWindow = {
  document: JsDomDoc
  Event: new (type: string, init?: { bubbles?: boolean }) => Event
  KeyboardEvent: new (
    type: string,
    init?: { key?: string; bubbles?: boolean; cancelable?: boolean },
  ) => Event & { key: string }
}
type JsdomCtor = new (html: string, options?: Record<string, unknown>) => { window: JsDomWindow }
const { JSDOM } = createRequire(import.meta.url)('jsdom') as { JSDOM: JsdomCtor }

async function tick(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0))
}

function mount(
  template: string,
  state: Record<string, unknown>,
  methods: Record<string, (...args: unknown[]) => void>,
): {
  doc: JsDomDoc
  win: JsDomWindow
  host: { innerHTML: string; querySelectorAll: (selector: string) => ArrayLike<InputEl> & Iterable<InputEl> }
  state: Record<string, unknown>
} {
  const dom = new JSDOM('<!doctype html><html><body><div id="app"></div></body></html>', {
    url: 'https://omnilet.test/',
  })
  const win = dom.window
  const doc = win.document
  const host = doc.querySelector('#app') as unknown as {
    innerHTML: string
    querySelectorAll: (selector: string) => ArrayLike<InputEl> & Iterable<InputEl>
  }
  const reactiveState = reactive(state)
  createPage(
    {
      state: reactiveState,
      methods,
      pageName: 'pages/index/index',
      template,
      exprs: [],
    },
    doc as unknown as DocLike,
  )
  return { doc, win, host, state: reactiveState }
}

describe('web dom-adapter input delegation and focus retention', () => {
  it('calls input handler with {type,value} and preserves focus/selection across repaint', async () => {
    const payloads: Record<string, unknown>[] = []
    const { doc, win, host, state } = mount(
      '<div><input value="{{ first }}" input="onInput" data-omnilet-input-key="2"></input></div>',
      { first: '' },
      {
        onInput(ev) {
          const e = ev as { type: string; value: string }
          payloads.push(e)
          state.first = e.value
        },
      },
    )
    await tick()
    const first = host.querySelectorAll('input')[0]!
    first.focus()
    first.value = 'abc'
    first.setSelectionRange(2, 2)
    payloads.length = 0
    first.dispatchEvent(new win.Event('input', { bubbles: true }))
    await tick()
    expect(payloads).toHaveLength(1)
    expect(Object.keys(payloads[0]!)).toEqual(['type', 'value'])
    expect(payloads[0]).toEqual({ type: 'input', value: 'abc' })
    const fresh = host.querySelectorAll('input')[0]!
    expect(doc.activeElement).toBe(fresh)
    expect(fresh.value).toBe('abc')
    expect(fresh.selectionStart).toBe(2)
    expect(fresh.selectionEnd).toBe(2)
  })

  it('escapes special characters and never treats method-name values as events', async () => {
    const calls: unknown[] = []
    const { doc, host } = mount(
      '<div>' +
        '<input value="{{ v }}" placeholder="{{ p }}" input="onInput" data-omnilet-input-key="2"></input>' +
        '<input value="{{ suspicious }}" data-omnilet-input-key="3"></input>' +
        '<div title="{{ suspicious }}"></div>' +
        '</div>',
      { v: 'a"&<>b', p: 'p"&<>\'q', suspicious: 'onInput' },
      { onInput() { calls.push('input') } },
    )
    await tick()
    const inputs = [...host.querySelectorAll('input')]
    expect(inputs).toHaveLength(2)
    expect(inputs[0]!.value).toBe('a"&<>b')
    expect(inputs[0]!.getAttribute('placeholder')).toBe('p"&<>\'q')
    expect(inputs[1]!.value).toBe('onInput')
    expect(inputs[1]!.getAttribute('data-omnilet-event')).toBeNull()
    const title = doc.querySelector('#app div div') as unknown as { getAttribute(name: string): string | null }
    expect(title.getAttribute('title')).toBe('onInput')
  })

  it('delivers focus/blur payloads once per transition across repaint', async () => {
    const payloads: Record<string, unknown>[] = []
    const { doc, win, host, state } = mount(
      '<div>' +
        '<input value="{{ first }}" input="onInput" focus="onFocus" blur="onBlur" data-omnilet-input-key="2"></input>' +
        '<input value="{{ second }}" input="onInput" focus="onFocus" blur="onBlur" data-omnilet-input-key="3"></input>' +
        '<div>{{ focusCount }}:{{ blurCount }}</div>' +
        '</div>',
      { first: 'A', second: 'B', focusCount: 0, blurCount: 0 },
      {
        onInput(ev) {
          const e = ev as { type: string; value: string }
          payloads.push(e)
          state.first = e.value
        },
        onFocus(ev) {
          const e = ev as { type: string; value: string }
          payloads.push(e)
          state.focusCount = (state.focusCount as number) + 1
        },
        onBlur(ev) {
          const e = ev as { type: string; value: string }
          payloads.push(e)
          state.blurCount = (state.blurCount as number) + 1
        },
      },
    )
    await tick()
    let inputs = [...host.querySelectorAll('input')]
    inputs[0]!.focus()
    await tick()
    expect(payloads).toEqual([{ type: 'focus', value: 'A' }])
    expect(state.focusCount).toBe(1)
    expect(doc.activeElement).toBe(host.querySelectorAll('input')[0])
    payloads.length = 0
    inputs = [...host.querySelectorAll('input')]
    inputs[1]!.focus()
    await tick()
    expect(payloads).toEqual([
      { type: 'blur', value: 'A' },
      { type: 'focus', value: 'B' },
    ])
    expect(state.blurCount).toBe(1)
    expect(state.focusCount).toBe(2)
    expect(doc.activeElement).toBe(host.querySelectorAll('input')[1])
    expect(host.querySelectorAll('input')[1]!.value).toBe('B')
  })

  it('keeps input node identity when blur-driven state flush happens before second focus', async () => {
    const payloads: Record<string, unknown>[] = []
    const { doc, host, state } = mount(
      '<div>' +
        '<input value="{{ first }}" input="onInput" focus="onFocus" blur="onBlur" data-omnilet-input-key="2"></input>' +
        '<input value="{{ second }}" input="onInput" focus="onFocus" blur="onBlur" data-omnilet-input-key="3"></input>' +
        '<div>{{ focusCount }}:{{ blurCount }}</div>' +
        '</div>',
      { first: 'A', second: 'B', focusCount: 0, blurCount: 0 },
      {
        onInput(ev) { payloads.push(ev as Record<string, unknown>) },
        onFocus(ev) {
          payloads.push(ev as Record<string, unknown>)
          state.focusCount = (state.focusCount as number) + 1
        },
        onBlur(ev) {
          payloads.push(ev as Record<string, unknown>)
          state.blurCount = (state.blurCount as number) + 1
        },
      },
    )
    await tick()
    let inputs = [...host.querySelectorAll('input')]
    inputs[0]!.focus()
    await tick()
    inputs = [...host.querySelectorAll('input')]
    const first = inputs[0]!
    const second = inputs[1]!
    expect(doc.activeElement).toBe(first)
    payloads.length = 0
    state.focusCount = 0
    // Mobile WebView can dispatch blur and flush its microtask before the new
    // input receives focus. The second input node must survive that repaint.
    first.blur()
    await tick()
    expect(payloads).toEqual([{ type: 'blur', value: 'A' }])
    expect(state.blurCount).toBe(1)
    const firstAfter = host.querySelectorAll('input')[0]!
    const secondAfter = host.querySelectorAll('input')[1]!
    expect(firstAfter).toBe(first)
    expect(secondAfter).toBe(second)
    secondAfter.focus()
    await tick()
    expect(doc.activeElement).toBe(secondAfter)
    expect(payloads).toEqual([
      { type: 'blur', value: 'A' },
      { type: 'focus', value: 'B' },
    ])
    expect(state.focusCount).toBe(1)
  })

  it('supports @* and bind* aliases, Enter confirm, and bindtap zero-arg click', async () => {
    const calls: Record<string, unknown>[] = []
    let tapArgs = -1
    const { doc, win, host, state } = mount(
      '<div>' +
        '<input value="{{ first }}" input="onInput" confirm="onConfirm" focus="onFocus" blur="onBlur" data-omnilet-input-key="2"></input>' +
        '<input value="{{ second }}" bindinput="onInput" bindconfirm="onConfirm" bindfocus="onFocus" bindblur="onBlur" data-omnilet-input-key="3"></input>' +
        '<button bindtap="tap">tap</button>' +
        '<button data-omnilet-event="tap">tap2</button>' +
        '</div>',
      { first: 'one', second: 'two' },
      {
        onInput(ev) {
          const e = ev as { type: string; value: string }
          calls.push(e)
          if (e.type === 'input') state.first = e.value
        },
        onConfirm(ev) { calls.push(ev as Record<string, unknown>) },
        onFocus(ev) { calls.push(ev as Record<string, unknown>) },
        onBlur(ev) { calls.push(ev as Record<string, unknown>) },
        tap(...args: unknown[]) {
          tapArgs = args.length
          calls.push({ type: 'tap', value: tapArgs })
        },
      },
    )
    await tick()
    let inputs = [...host.querySelectorAll('input')]
    inputs[0]!.focus()
    inputs[0]!.value = 'x'
    inputs[0]!.dispatchEvent(new win.Event('input', { bubbles: true }))
    const enter = new win.KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true })
    inputs[0]!.dispatchEvent(enter)
    expect((enter as unknown as { defaultPrevented: boolean }).defaultPrevented).toBe(true)
    const other = new win.KeyboardEvent('keydown', { key: 'a', bubbles: true, cancelable: true })
    inputs[0]!.dispatchEvent(other)
    expect((other as unknown as { defaultPrevented: boolean }).defaultPrevented).toBe(false)
    await tick()
    expect(calls.filter((c) => (c as { type: string }).type === 'input')).toEqual([
      { type: 'input', value: 'x' },
    ])
    expect(calls.filter((c) => (c as { type: string }).type === 'focus')).toEqual([
      { type: 'focus', value: 'one' },
    ])
    expect(calls.filter((c) => (c as { type: string }).type === 'confirm')).toEqual([
      { type: 'confirm', value: 'x' },
    ])
    calls.length = 0
    inputs = [...host.querySelectorAll('input')]
    inputs[1]!.focus()
    inputs[1]!.value = 'y'
    inputs[1]!.dispatchEvent(new win.Event('input', { bubbles: true }))
    const enterSecond = new win.KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true })
    inputs[1]!.dispatchEvent(enterSecond)
    expect((enterSecond as unknown as { defaultPrevented: boolean }).defaultPrevented).toBe(true)
    await tick()
    expect(calls).toEqual([
      { type: 'blur', value: 'x' },
      { type: 'focus', value: 'two' },
      { type: 'input', value: 'y' },
      { type: 'confirm', value: 'y' },
    ])
    calls.length = 0
    for (const button of [...(host as unknown as { querySelectorAll: (s: string) => Iterable<Element> }).querySelectorAll('button')]) {
      ;(button as unknown as { dispatchEvent(e: Event): void }).dispatchEvent(new win.Event('click', { bubbles: true }))
    }
    expect(tapArgs).toBe(0)
    expect(calls.filter((c) => (c as { type: string }).type === 'tap')).toHaveLength(2)
    void doc
  })

  it('clears focus when focused v-if input disappears and keeps keyed v-for focus across reorder', async () => {
    const removed = mount(
      '<div>' +
        '<input data-if="{{show}}" value="{{ first }}" input="onInput" data-omnilet-input-key="2"></input>' +
        '<input value="{{ second }}" input="onInput" data-omnilet-input-key="3"></input>' +
        '</div>',
      { show: true, first: 'A', second: 'B' },
      { onInput() {} },
    )
    await tick()
    removed.host.querySelectorAll('input')[0]!.focus()
    expect(removed.doc.activeElement).toBe(removed.host.querySelectorAll('input')[0])
    removed.state.show = false
    await tick()
    expect(removed.host.querySelectorAll('input')).toHaveLength(1)
    expect(removed.doc.activeElement).not.toBe(removed.host.querySelectorAll('input')[0])
    const reordered = mount(
      '<div><input data-for="{{ items }}" data-for-item="item" data-for-index="idx" data-key="id" value="{{ item.name }}" input="onInput" data-omnilet-input-key="3"></input></div>',
      { items: [{ id: 'a', name: 'A' }, { id: 'b', name: 'B' }] },
      { onInput() {} },
    )
    await tick()
    const before = [...reordered.host.querySelectorAll('input')]
    expect(before.map((el) => el.getAttribute('data-key'))).toEqual(['a', 'b'])
    before[1]!.focus()
    before[1]!.setSelectionRange(1, 1)
    reordered.state.items = [{ id: 'b', name: 'B' }, { id: 'a', name: 'A' }]
    await tick()
    const after = [...reordered.host.querySelectorAll('input')]
    expect(after.map((el) => el.value)).toEqual(['B', 'A'])
    expect(reordered.doc.activeElement).toBe(after[0])
    expect(after[0]!.selectionStart).toBe(1)
    void removed.win
  })

  it('detach removes delegated input/focus/confirm listeners and clears the host', async () => {
    const calls: string[] = []
    const g = globalThis as { omnilet?: { page?: { detach?: () => void } } }
    const { doc, win, host } = mount(
      '<div><input value="v" input="onInput" confirm="onConfirm" focus="onFocus" blur="onBlur" data-omnilet-input-key="2"></input>' +
        '<button bindtap="tap">tap</button></div>',
      {},
      {
        onInput() { calls.push('input') },
        onConfirm() { calls.push('confirm') },
        onFocus() { calls.push('focus') },
        onBlur() { calls.push('blur') },
        tap() { calls.push('tap') },
      },
    )
    await tick()
    g.omnilet!.page!.detach!()
    expect(host.innerHTML).toBe('')
    host.innerHTML =
      '<input value="z" data-omnilet-input="onInput" data-omnilet-confirm="onConfirm" data-omnilet-focus="onFocus" data-omnilet-blur="onBlur">' +
      '<button data-omnilet-event="tap">tap</button>'
    const input = host.querySelectorAll('input')[0]!
    input.focus()
    input.value = 'q'
    input.dispatchEvent(new win.Event('input', { bubbles: true }))
    input.dispatchEvent(new win.Event('focusin', { bubbles: true }))
    input.dispatchEvent(new win.Event('focusout', { bubbles: true }))
    input.dispatchEvent(new win.KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }))
    const button = doc.querySelector('#app button') as unknown as Element
    button.dispatchEvent(new win.Event('click', { bubbles: true }))
    await tick()
    expect(calls).toEqual([])
  })
})
