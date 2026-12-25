import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import vm from 'node:vm'
import { describe, expect, it } from 'vitest'
import { compileProject, type CompileOptions, type CompileResult } from './compileProject'
import { loadTables } from './tables'
import { webTables } from '../rules/web'

const COMPILER_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const SCRUB_ENV = ['RECORD_GOLDEN', 'OMNILET_SIGNING_KEY', 'OMNILET_SIGNING_KEY_ID'] as const
const CSS = `.root { display: flex; flex-direction: column; width: 375px; height: 667px; padding: 8px; gap: 8px; background-color: #f0f0f0; }
.field { display: flex; flex-direction: row; width: 359px; height: 40px; padding: 8px; gap: 0px; background-color: #ffffff; border: 1px solid #cccccc; color: #000000; font-size: 16px; }
`
const TS = `import { reactive } from 'omnilet'
const state = reactive({
  name: 'Ada',
  hint: '',
  show: true,
  items: [{ id: 'a', name: 'A' }, { id: 'b', name: 'B' }],
})
export default {
  state,
  methods: {
    onInput() {},
    onConfirm() {},
    onFocus() {},
    onBlur() {},
    onTap() {},
  },
  onLoad() {},
}
`
const APP_TS = `export default { onLaunch() {} }\n`
const BASE_HTML = '<view class="root"><input class="field" value="{{ name }}" placeholder="Type" @input="onInput" @confirm="onConfirm" @focus="onFocus" @blur="onBlur"></input></view>'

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

function writeProject(html: string): { root: string; out: string; cleanup: () => void } {
  const base = mkdtempSync(join(tmpdir(), 'omnilet-input-hmi-'))
  const root = join(base, 'src')
  const out = join(base, 'out')
  mkdirSync(join(root, 'pages', 'index'), { recursive: true })
  writeFileSync(join(root, 'app.json'), '{ "pages": ["pages/index/index"] }\n')
  writeFileSync(join(root, 'app.ts'), APP_TS)
  writeFileSync(join(root, 'pages', 'index', 'index.html'), html)
  writeFileSync(join(root, 'pages', 'index', 'index.ts'), TS)
  writeFileSync(join(root, 'pages', 'index', 'index.css'), CSS)
  return { root, out, cleanup: () => rmSync(base, { recursive: true, force: true }) }
}

async function compileHtml(html: string, target: 'web' | 'hmi'): Promise<{ res: CompileResult; out: string; cleanup: () => void }> {
  const p = writeProject(html)
  const res = await compileClean({
    root: p.root,
    outDir: p.out,
    target,
    appId: 'dev.omnilet.inputtest',
  })
  return { res, out: p.out, cleanup: p.cleanup }
}

function renderTree(code: string, state: Record<string, unknown>): Record<string, unknown> {
  let renderFn: ((stateJson: string) => string) | null = null
  const sandbox: Record<string, unknown> = {
    require: (id: string) => {
      if (id !== 'omnilet-hmi-runtime.js') throw new Error(`unexpected require ${id}`)
      return {
        createPage: (cfg: unknown) => cfg,
        reactive: <T>(value: T) => value,
        ref: <T>(value: T) => ({ value }),
        computed: <T>(getter: () => T) => ({ get value() { return getter() } }),
        watch: () => () => {},
      }
    },
  }
  vm.createContext(sandbox)
  vm.runInContext(code, sandbox, { filename: 'index.hmi.js' })
  renderFn = sandbox.__omniletRender as (stateJson: string) => string
  if (typeof renderFn !== 'function') throw new Error('__omniletRender missing')
  return JSON.parse(renderFn(JSON.stringify(state))) as Record<string, unknown>
}

type FlatNode = {
  uid: string
  role: string
  tap?: string
  text?: string
  input?: {
    value: string
    placeholder?: string
    input: string
    confirm?: string
    focus?: string
    blur?: string
  }
  children: FlatNode[]
}

function collectByUid(node: FlatNode, map = new Map<string, FlatNode>()): Map<string, FlatNode> {
  map.set(node.uid, node)
  for (const child of node.children) collectByUid(child, map)
  return map
}

describe('compiler HMI/Web input subset', () => {
  it('adds input tag and four @ event rows without changing existing rows', () => {
    const t = loadTables(webTables)
    expect(t.tagMap.find((r) => r.s === 'input')).toMatchObject({
      kind: 'tagMap',
      s: 'input',
      t: 'input',
      primitive: 'passthrough',
      golden: 'g-web-g031',
    })
    for (const [source, target, golden] of [
      ['@input', 'input', 'g-web-g032'],
      ['@confirm', 'confirm', 'g-web-g033'],
      ['@focus', 'focus', 'g-web-g034'],
      ['@blur', 'blur', 'g-web-g035'],
    ] as const) {
      expect(t.eventMap.find((r) => r.s === source)).toMatchObject({
        kind: 'eventMap',
        s: source,
        t: target,
        primitive: 'valueMap',
        golden,
      })
    }
    expect(t.eventMap.find((r) => r.s === '@tap')!.t).toBe('click')
  })

  it('compiles a dynamic HMI input page to deterministic index.hmi.js only', async () => {
    const a = await compileHtml(BASE_HTML, 'hmi')
    const b = await compileHtml(BASE_HTML, 'hmi')
    try {
      expect(a.res.diagnostics).toEqual([])
      expect(a.res.ok).toBe(true)
      expect(a.res.artifacts).toEqual([
        'manifest.json',
        'manifest.sig',
        'omnilet.d.ts',
        'omnilet.manifest.json',
        'pages/index/index.hmi.js',
      ])
      expect(a.res.artifacts).not.toContain('pages/index/index.hmi.bin')
      const rel = join('pages', 'index', 'index.hmi.js')
      const codeA = readFileSync(join(a.out, rel), 'utf8')
      const codeB = readFileSync(join(b.out, rel), 'utf8')
      expect(codeA).toBe(codeB)
      const tree = renderTree(codeA, { name: 'Ada', hint: '', show: true, items: [] }) as unknown as FlatNode
      const byUid = collectByUid(tree)
      const input = byUid.get('2')!
      expect(input.role).toBe('input')
      expect(input.input).toEqual({
        value: 'Ada',
        placeholder: 'Type',
        input: 'onInput',
        confirm: 'onConfirm',
        focus: 'onFocus',
        blur: 'onBlur',
      })
      expect(input.children).toEqual([])
      expect(input.text).toBeUndefined()
      expect(input.tap).toBeUndefined()
    } finally {
      a.cleanup()
      b.cleanup()
    }
  })

  it('supports bind* aliases, missing value default, and conditional empty placeholder', async () => {
    const html =
      '<view class="root"><input class="field" placeholder="{{ hint }}" bindinput="onInput" bindconfirm="onConfirm" bindfocus="onFocus" bindblur="onBlur"></input>' +
      '<input class="field" placeholder="" @input="onInput"></input></view>'
    const c = await compileHtml(html, 'hmi')
    try {
      expect(c.res.diagnostics).toEqual([])
      const code = readFileSync(join(c.out, 'pages', 'index', 'index.hmi.js'), 'utf8')
      const empty = renderTree(code, { name: 'Ada', hint: '', show: true, items: [] }) as unknown as FlatNode
      const emptyNodes = collectByUid(empty)
      expect(emptyNodes.get('2')!.input).toEqual({
        value: '',
        input: 'onInput',
        confirm: 'onConfirm',
        focus: 'onFocus',
        blur: 'onBlur',
      })
      expect(emptyNodes.get('2')!.input!.placeholder).toBeUndefined()
      expect(emptyNodes.get('3')!.input).toEqual({ value: '', input: 'onInput' })
      const filled = renderTree(code, { name: 'Ada', hint: 'Hint', show: true, items: [] }) as unknown as FlatNode
      expect(collectByUid(filled).get('2')!.input!.placeholder).toBe('Hint')
    } finally {
      c.cleanup()
    }
  })

  it('keeps stable uids inside v-if/v-for and emits Web input keys with bind* aliases', async () => {
    const html =
      '<view class="root"><input v-if="show" class="field" @input="onInput"></input>' +
      '<input v-for="(item, idx) in items" :key="item.id" class="field" value="{{ item.name }}" @input="onInput"></input></view>'
    const hmi = await compileHtml(html, 'hmi')
    try {
      expect(hmi.res.diagnostics).toEqual([])
      const code = readFileSync(join(hmi.out, 'pages', 'index', 'index.hmi.js'), 'utf8')
      const tree = renderTree(code, {
        name: '',
        hint: '',
        show: true,
        items: [{ id: 'a', name: 'A' }, { id: 'b', name: 'B' }],
      }) as unknown as FlatNode
      const byUid = collectByUid(tree)
      expect(byUid.get('2')!.role).toBe('input')
      expect(byUid.get('3/a')!.input!.value).toBe('A')
      expect(byUid.get('3/b')!.input!.value).toBe('B')
    } finally {
      hmi.cleanup()
    }
    const webHtml =
      '<view class="root"><input class="field" value="{{ name }}" @input="onInput" bindconfirm="onConfirm"></input></view>'
    const web = await compileHtml(webHtml, 'web')
    try {
      expect(web.res.diagnostics).toEqual([])
      const htmlOut = readFileSync(join(web.out, 'index.html'), 'utf8')
      expect(htmlOut).toContain('data-omnilet-input-key="2"')
      expect(htmlOut).toContain('input="onInput"')
      expect(htmlOut).toContain('bindconfirm="onConfirm"')
      expect(htmlOut).toContain('</input>')
    } finally {
      web.cleanup()
    }
  })

  it('rejects unsupported input forms with 215 and writes zero files', async () => {
    const cases = [
      '<input class="field"></input>',
      '<input class="field" v-model="name" @input="onInput"></input>',
      '<textarea class="field"></textarea>',
      '<select class="field"></select>',
      '<checkbox class="field"></checkbox>',
      '<radio class="field"></radio>',
      '<custom-input class="field"></custom-input>',
      '<input class="field" @input="onInput">child</input>',
      '<input class="field" @input="onInput"><view class="field"></view></input>',
      '<input class="field" @input="onInput" @tap="onTap"></input>',
      '<input class="field" @input="onInput" bindinput="onInput"></input>',
      '<input class="field" @input.stop="onInput"></input>',
      '<input class="field" @input="onInput()"></input>',
      '<input class="field" @input="obj.onInput"></input>',
      '<input class="field" type="text" @input="onInput"></input>',
      '<input class="field" disabled @input="onInput"></input>',
      '<input class="field" readonly @input="onInput"></input>',
      '<input class="field" maxlength="4" @input="onInput"></input>',
      '<input class="field" name="n" @input="onInput"></input>',
      '<input class="field" id="i" @input="onInput"></input>',
      '<input class="field" :value="name" @input="onInput"></input>',
      '<input class="field" @input="onInput" @change="onTap"></input>',
      '<input class="field" @input="onInput" @keydown="onTap"></input>',
      '<input class="field" value="{{ name" @input="onInput"></input>',
      '<input class="field" placeholder="{{ name" @input="onInput"></input>',
    ]
    for (const inner of cases) {
      const c = await compileHtml(`<view class="root">${inner}</view>`, 'hmi')
      try {
        expect(c.res.ok, inner).toBe(false)
        expect(c.res.artifacts, inner).toEqual([])
        expect(c.res.diagnostics.map((d) => d.code), inner).toContain(215)
        expect(existsSync(c.out), inner).toBe(false)
      } finally {
        c.cleanup()
      }
    }
  })
})
