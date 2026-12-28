// Track H D7 Task 7: shared Web/HMI input semantic parity. The Web side compiles
// the fixture with target:'web' and drives index.js + omnilet-runtime.js in jsdom.
import { createRequire } from 'node:module'
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'
import { compileProject, type CompileOptions, type CompileResult } from './compileProject'
import { parseHmiCss, resolveHmiStyle } from './codegen/hmi'
import { restoreHmiBorderShorthand } from './hmi-semantic'
import { loadTables } from './tables'
import { webTables } from '../rules/web'
const COMPILER_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const FIXTURE = join(COMPILER_ROOT, 'tests', 'fixtures', 'input-hmi-card')
const GOLDEN = join(COMPILER_ROOT, 'tests', 'golden-output', 'd7-input-parity.json')
const SCRUB_ENV = ['RECORD_GOLDEN', 'OMNILET_SIGNING_KEY', 'OMNILET_SIGNING_KEY_ID'] as const
const RECORD_ENV = 'OMNILET_RECORD_D7_PARITY'
type DomNodeLike = {
  nodeType: number
  textContent: string | null
  tagName?: string
  getAttribute?: (name: string) => string | null
  childNodes?: ArrayLike<DomNodeLike>
  value?: string
  dispatchEvent?: (event: unknown) => boolean
  focus?: () => void
  blur?: () => void
  setSelectionRange?: (start: number, end: number) => void
}
type DomDocumentLike = {
  querySelector: (selector: string) => DomNodeLike | null
  querySelectorAll: (selector: string) => ArrayLike<DomNodeLike> & Iterable<DomNodeLike>
  activeElement?: DomNodeLike | null
}
type DomWindowLike = {
  document: DomDocumentLike
  eval: (code: string) => unknown
  Event: new (type: string, init?: { bubbles?: boolean }) => unknown
  KeyboardEvent: new (
    type: string,
    init?: { key?: string; bubbles?: boolean; cancelable?: boolean },
  ) => unknown
}
type JsdomCtor = new (html: string, options: Record<string, unknown>) => { window: DomWindowLike }
const { JSDOM } = createRequire(import.meta.url)('jsdom') as { JSDOM: JsdomCtor }
type SemStyle = { fill?: string; stroke?: string; color?: string; fontSize?: number }
type SemInput = { value: string; placeholder?: string }
type SemNode = {
  role: 'box' | 'text' | 'button' | 'input'
  text?: string
  style?: SemStyle
  input?: SemInput
  children: SemNode[]
}
type StateSnapshot = { name: string; tree: SemNode[]; focus: number | null }
async function compileClean(options: CompileOptions): Promise<CompileResult> {
  const saved = new Map<string, string | undefined>()
  for (const key of SCRUB_ENV) {
    saved.set(key, process.env[key])
    delete process.env[key]
  }
  try {
    return await compileProject(options)
  } finally {
    for (const [key, value] of saved) {
      if (value === undefined) delete process.env[key]
      else process.env[key] = value
    }
  }
}
async function tick(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0))
}
function snapshotElement(
  el: DomNodeLike,
  rules: ReturnType<typeof parseHmiCss>['rules'],
): SemNode {
  const tag = (el.tagName ?? '').toLowerCase()
  const role =
    tag === 'div'
      ? 'box'
      : tag === 'span'
        ? 'text'
        : tag === 'button'
          ? 'button'
          : tag === 'input'
            ? 'input'
            : null
  if (role === null) throw new Error(`unsupported DOM tag <${tag}>`)
  const classes = (el.getAttribute?.('class') ?? '').trim().split(/\s+/).filter((s) => s !== '')
  const resolved = resolveHmiStyle(rules, { tag, classes })
  if (resolved.diagnostics.length > 0) throw new Error(resolved.diagnostics[0]!.message)
  const css = resolved.style
  const style: SemStyle = {}
  if (css.fill !== undefined) style.fill = css.fill
  if (css.stroke !== undefined) style.stroke = css.stroke
  const own = Object.keys(style).length > 0 ? style : undefined
  if (role === 'input') {
    const input: SemInput = {
      value:
        typeof el.value === 'string' ? el.value : (el.getAttribute?.('value') ?? ''),
    }
    const placeholder = el.getAttribute?.('placeholder')
    if (placeholder !== null && placeholder !== undefined) input.placeholder = placeholder
    return {
      role: 'input',
      ...(own ? { style: own } : {}),
      input,
      children: [],
    }
  }
  const children: SemNode[] = []
  const textParts: string[] = []
  const childNodes = el.childNodes
  const count = childNodes?.length ?? 0
  for (let i = 0; i < count; i++) {
    const child = childNodes![i]!
    if (child.nodeType === 1) children.push(snapshotElement(child, rules))
    else if (child.nodeType === 3) textParts.push(child.textContent ?? '')
  }
  const text = textParts.join('').trim()
  if (text !== '') {
    children.unshift({
      role: 'text',
      text,
      style: { color: css.textColor ?? '#000000', fontSize: css.fontSize ?? 16 },
      children: [],
    })
  }
  return { role, ...(own ? { style: own } : {}), children }
}
function snapshotDom(
  doc: DomDocumentLike,
  rules: ReturnType<typeof parseHmiCss>['rules'],
): SemNode[] {
  const app = doc.querySelector('#app')
  if (!app) throw new Error('missing #app mount')
  const roots: SemNode[] = []
  const childNodes = app.childNodes
  const count = childNodes?.length ?? 0
  for (let i = 0; i < count; i++) {
    const child = childNodes![i]!
    if (child.nodeType === 1) roots.push(snapshotElement(child, rules))
  }
  return roots
}
function inputElements(doc: DomDocumentLike): DomNodeLike[] {
  return Array.from(doc.querySelectorAll('#app input'))
}
function focusIndex(doc: DomDocumentLike): number | null {
  const index = inputElements(doc).findIndex((el) => el === doc.activeElement)
  return index >= 0 ? index : null
}
function snapshot(doc: DomDocumentLike, rules: ReturnType<typeof parseHmiCss>['rules'], name: string): StateSnapshot {
  return { name, tree: snapshotDom(doc, rules), focus: focusIndex(doc) }
}
function setInputValue(
  win: DomWindowLike,
  el: DomNodeLike,
  value: string,
): void {
  if (!el.dispatchEvent) throw new Error('input cannot dispatch')
  el.value = value
  el.dispatchEvent(new win.Event('input', { bubbles: true }))
}
async function recordWebStates(webDir: string): Promise<StateSnapshot[]> {
  const table = loadTables(webTables)
  const cssText = readFileSync(join(webDir, 'pages', 'index', 'index.css'), 'utf8')
  const css = parseHmiCss(restoreHmiBorderShorthand(cssText), 'index.css', table)
  expect(css.diagnostics).toEqual([])
  const dom = new JSDOM(readFileSync(join(webDir, 'index.html'), 'utf8'), {
    runScripts: 'dangerously',
    url: 'https://omnilet.test/',
  })
  const win = dom.window
  win.eval(readFileSync(join(webDir, 'omnilet-runtime.js'), 'utf8'))
  win.eval(readFileSync(join(webDir, 'pages', 'index', 'index.js'), 'utf8'))
  const mainPath = join(webDir, 'main.js')
  if (existsSync(mainPath)) win.eval(readFileSync(mainPath, 'utf8'))
  await tick()
  const states: StateSnapshot[] = []
  states.push(snapshot(win.document, css.rules, 'initial'))

  const first = inputElements(win.document)[0]
  if (!first?.focus) throw new Error('first input missing')
  first.focus()
  await tick()
  states.push(snapshot(win.document, css.rules, 'after_focus_first'))

  setInputValue(win, inputElements(win.document)[0]!, 'ab')
  await tick()
  states.push(snapshot(win.document, css.rules, 'after_input_ascii'))

  setInputValue(win, inputElements(win.document)[0]!, 'ab\u{4f60}')
  await tick()
  states.push(snapshot(win.document, css.rules, 'after_ime_commit'))

  setInputValue(win, inputElements(win.document)[0]!, 'ab')
  await tick()
  states.push(snapshot(win.document, css.rules, 'after_backspace'))

  const second = inputElements(win.document)[1]
  if (!second?.focus) throw new Error('second input missing')
  second.focus()
  await tick()
  states.push(snapshot(win.document, css.rules, 'after_tab_second'))

  setInputValue(win, inputElements(win.document)[1]!, 'cd')
  await tick()
  states.push(snapshot(win.document, css.rules, 'after_input_second'))

  const activeSecond = inputElements(win.document)[1]
  if (!activeSecond?.dispatchEvent) throw new Error('active second input missing')
  activeSecond.dispatchEvent(
    new win.KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }),
  )
  await tick()
  states.push(snapshot(win.document, css.rules, 'after_confirm'))

  const blurSecond = inputElements(win.document)[1]
  if (!blurSecond?.blur) throw new Error('blur target missing')
  blurSecond.blur()
  await tick()
  states.push(snapshot(win.document, css.rules, 'after_blur'))
  return states
}
describe('web/hmi input semantic parity', () => {
  it('fixture web snapshots match the shared D7 golden', async () => {
    const base = mkdtempSync(join(tmpdir(), 'omnilet-d7-parity-'))
    const webDir = join(base, 'web')
    try {
      const web = await compileClean({
        root: FIXTURE,
        outDir: webDir,
        target: 'web',
        appId: 'dev.omnilet.inputcard',
      })
      expect(web.diagnostics).toEqual([])
      expect(web.ok).toBe(true)
      const states = await recordWebStates(webDir)
      expect(states.map((state) => state.name)).toEqual([
        'initial',
        'after_focus_first',
        'after_input_ascii',
        'after_ime_commit',
        'after_backspace',
        'after_tab_second',
        'after_input_second',
        'after_confirm',
        'after_blur',
      ])
      expect(states[0]!.focus).toBeNull()
      expect(states[1]!.focus).toBe(0)
      expect(states[3]!.tree[0]!.children[0]!.input).toEqual({
        value: 'ab\u{4f60}',
        placeholder: 'First',
      })
      expect(states[5]!.focus).toBe(1)
      expect(states[7]!.tree[0]!.children[1]!.input).toEqual({
        value: 'cd',
        placeholder: 'Second',
      })
      expect(states[8]!.focus).toBeNull()
      const text = `${JSON.stringify({ states }, null, 2)}\n`
      if (process.env[RECORD_ENV] === '1') writeFileSync(GOLDEN, text)
      else expect(JSON.parse(text)).toEqual(JSON.parse(readFileSync(GOLDEN, 'utf8')))
    } finally {
      rmSync(base, { recursive: true, force: true })
    }
  })
})
