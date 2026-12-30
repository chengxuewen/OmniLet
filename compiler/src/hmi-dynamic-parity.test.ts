// Track H D5 Task 5: web/HMI dynamic semantic parity. The web side compiles the
// fixture with target:'web' and runs the real index.js + omnilet-runtime.js in
// jsdom; HMI output is asserted against the same golden by the Rust host test.
import { createHash } from 'node:crypto'
import { createRequire } from 'node:module'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, relative, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'
import { compileProject, type CompileOptions, type CompileResult } from './compileProject'
import { parseHmiCss, resolveHmiStyle } from './codegen/hmi'
import { restoreHmiBorderShorthand } from './hmi-semantic'
import { loadTables } from './tables'
import { webTables } from '../rules/web'
import type { SemNode, SemStyle } from './hmi-semantic'

const COMPILER_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const FIXTURE = join(COMPILER_ROOT, 'tests', 'fixtures', 'dynamic-hmi-card')
const GOLDEN = join(COMPILER_ROOT, 'tests', 'golden-output', 'd5-dynamic-parity.json')
const STATIC_FIXTURE = join(COMPILER_ROOT, 'tests', 'fixtures', 'hmi-static-card')
const STATIC_BASELINE = join(COMPILER_ROOT, 'tests', 'golden-output', 'hmi-static-card-dev')
const SCRUB_ENV = ['RECORD_GOLDEN', 'OMNILET_SIGNING_KEY', 'OMNILET_SIGNING_KEY_ID'] as const
const RECORD_ENV = 'OMNILET_RECORD_D5_PARITY'

type DomNodeLike = {
  nodeType: number
  textContent: string | null
  tagName?: string
  getAttribute?: (name: string) => string | null
  childNodes?: ArrayLike<DomNodeLike>
  dispatchEvent?: (event: unknown) => boolean
}
type DomDocumentLike = {
  querySelector(selector: string): DomNodeLike | null
  querySelectorAll(selector: string): ArrayLike<DomNodeLike>
}
type DomWindowLike = {
  document: DomDocumentLike
  eval(code: string): unknown
  MouseEvent: new (type: string, init?: { bubbles?: boolean }) => unknown
}
type JsdomCtor = new (html: string, options: Record<string, unknown>) => { window: DomWindowLike }
const { JSDOM } = createRequire(import.meta.url)('jsdom') as { JSDOM: JsdomCtor }

type StateSnapshot = { name: string; tree: SemNode[] }

function walk(root: string): string[] {
  return readdirSync(root, { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory() ? walk(join(root, entry.name)) : [join(root, entry.name)],
  )
}

function snapshotDir(root: string): Record<string, string> {
  const out: Record<string, string> = {}
  for (const abs of walk(root).sort()) {
    const rel = relative(root, abs).split(sep).join('/')
    out[rel] = createHash('sha256').update(readFileSync(abs)).digest('hex')
  }
  return out
}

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

function snapshotElement(el: DomNodeLike, rules: ReturnType<typeof parseHmiCss>['rules']): SemNode {
  const tag = (el.tagName ?? '').toLowerCase()
  const role = tag === 'div' ? 'box' : tag === 'span' ? 'text' : tag === 'button' ? 'button' : null
  if (role === null) throw new Error(`unsupported DOM tag <${tag}>`)
  const classes = (el.getAttribute?.('class') ?? '').trim().split(/\s+/).filter((s) => s !== '')
  const resolved = resolveHmiStyle(rules, { tag, classes })
  if (resolved.diagnostics.length > 0) throw new Error(resolved.diagnostics[0]!.message)
  const css = resolved.style
  const style: SemStyle = {}
  if (css.fill !== undefined) style.fill = css.fill
  if (css.stroke !== undefined) style.stroke = css.stroke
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
  const own = Object.keys(style).length > 0 ? style : undefined
  return { role, ...(own ? { style: own } : {}), children }
}

function snapshotDom(doc: DomDocumentLike, rules: ReturnType<typeof parseHmiCss>['rules']): SemNode[] {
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

function clickClass(win: DomWindowLike, className: string, which: 'first' | 'last' = 'first'): void {
  const els = win.document.querySelectorAll(`#app .${className}`)
  if (els.length === 0) throw new Error(`no .${className} element`)
  const el = which === 'last' ? els[els.length - 1]! : els[0]!
  if (!el.dispatchEvent) throw new Error(`.${className} cannot dispatch`)
  el.dispatchEvent(new win.MouseEvent('click', { bubbles: true }))
}

async function tick(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0))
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
  states.push({ name: 'initial', tree: snapshotDom(win.document, css.rules) })
  clickClass(win, 'omnilet-inc')
  await tick()
  states.push({ name: 'after_tap_1', tree: snapshotDom(win.document, css.rules) })
  clickClass(win, 'omnilet-inc')
  await tick()
  states.push({ name: 'after_tap_2', tree: snapshotDom(win.document, css.rules) })
  clickClass(win, 'omnilet-add')
  await tick()
  states.push({ name: 'after_list_add', tree: snapshotDom(win.document, css.rules) })
  clickClass(win, 'omnilet-del', 'last')
  await tick()
  states.push({ name: 'after_list_remove', tree: snapshotDom(win.document, css.rules) })
  return states
}

describe('web/hmi dynamic semantic parity', () => {
  it('fixture compiles to dynamic HMI JS and web jsdom snapshots match the shared golden', async () => {
    const base = mkdtempSync(join(tmpdir(), 'omnilet-d5-parity-'))
    const webDir = join(base, 'web')
    const hmiDir = join(base, 'hmi')
    try {
      const web = await compileClean({ root: FIXTURE, outDir: webDir, target: 'web', appId: 'dev.omnilet.dynamiccard' })
      const hmi = await compileClean({ root: FIXTURE, outDir: hmiDir, target: 'hmi', appId: 'dev.omnilet.dynamiccard' })
      expect(web.diagnostics).toEqual([])
      expect(hmi.diagnostics).toEqual([])
      expect(web.ok && hmi.ok).toBe(true)
      expect(hmi.artifacts).toContain('pages/index/index.hmi.js')
      expect(hmi.artifacts).not.toContain('pages/index/index.hmi.bin')
      const hmiJs = readFileSync(join(hmiDir, 'pages/index/index.hmi.js'), 'utf8')
      expect(hmiJs).toContain("require('omnilet-hmi-runtime.js')")
      expect(hmiJs).toContain('globalThis.__omniletRender = function (stateJson, viewport)')

      const states = await recordWebStates(webDir)
      expect(states.map((s) => s.name)).toEqual([
        'initial',
        'after_tap_1',
        'after_tap_2',
        'after_list_add',
        'after_list_remove',
      ])
      expect(states[0]!.tree[0]!.role).toBe('box')
      expect(JSON.stringify(states[1]!.tree)).toContain('Count: 1')
      expect(JSON.stringify(states[2]!.tree)).toContain('Count: 2')
      expect(JSON.stringify(states[3]!.tree)).toContain('"text":"B"')
      expect(JSON.stringify(states[4]!.tree)).not.toContain('"text":"B"')

      const text = `${JSON.stringify({ states }, null, 2)}\n`
      if (process.env[RECORD_ENV] === '1') writeFileSync(GOLDEN, text)
      else expect(text).toBe(readFileSync(GOLDEN, 'utf8'))
    } finally {
      rmSync(base, { recursive: true, force: true })
    }
  })

  it('rejects unsupported dynamic syntax with 215 and writes nothing', async () => {
    const base = mkdtempSync(join(tmpdir(), 'omnilet-d5-parity-neg-'))
    const root = join(base, 'src')
    const out = join(base, 'out')
    mkdirSync(join(root, 'pages', 'index'), { recursive: true })
    writeFileSync(join(root, 'app.json'), '{ "pages": ["pages/index/index"] }\n')
    writeFileSync(join(root, 'pages', 'index', 'index.html'), '<view class="root"><view :class="cls" class="a"></view></view>\n')
    writeFileSync(join(root, 'pages', 'index', 'index.ts'), "import { reactive } from 'omnilet'\nconst state = reactive({ cls: 'x' })\nexport default { state }\n")
    writeFileSync(join(root, 'pages', 'index', 'index.css'), '.root { display: flex; flex-direction: column; width: 375px; height: 667px; padding: 8px; gap: 8px; background-color: #f0f0f0; }\n.a { display: flex; flex-direction: row; width: 40px; height: 24px; padding: 0px; gap: 0px; background-color: #ff0000; }\n')
    try {
      const res = await compileClean({ root, outDir: out, target: 'hmi', appId: 'dev.omnilet.dynamiccard' })
      expect(res.ok).toBe(false)
      expect(res.artifacts).toEqual([])
      expect(res.diagnostics.map((d) => d.code)).toContain(215)
      expect(existsSync(out)).toBe(false)
    } finally {
      rmSync(base, { recursive: true, force: true })
    }
  })

  it('leaves the static HMI golden package unchanged', async () => {
    const base = mkdtempSync(join(tmpdir(), 'omnilet-d5-parity-static-'))
    try {
      const res = await compileClean({ root: STATIC_FIXTURE, outDir: base, target: 'hmi', appId: 'dev.omnilet.staticcard' })
      expect(res.ok).toBe(true)
      expect(res.artifacts).toEqual([
        'manifest.json',
        'manifest.sig',
        'omnilet.d.ts',
        'omnilet.manifest.json',
        'pages/index/index.hmi.bin',
      ])
      expect(snapshotDir(base)).toEqual(snapshotDir(STATIC_BASELINE))
    } finally {
      rmSync(base, { recursive: true, force: true })
    }
  })
})
