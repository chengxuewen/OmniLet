import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, relative, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import vm from 'node:vm'
import { describe, expect, it } from 'vitest'
import { compileProject, type CompileOptions, type CompileResult } from './compileProject'

const COMPILER_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const HMI_FIXTURE = join(COMPILER_ROOT, 'tests', 'fixtures', 'hmi-static-card')
const HMI_BASELINE = join(COMPILER_ROOT, 'tests', 'golden-output', 'hmi-static-card-dev')
const SCRUB_ENV = ['RECORD_GOLDEN', 'OMNILET_SIGNING_KEY', 'OMNILET_SIGNING_KEY_ID'] as const

const DEFAULT_TS = `import { reactive } from 'omnilet'
const state = reactive({
  count: 0,
  label: '+1',
  show: true,
  title: 'Hello',
  list: [{ id: 'a', name: 'A' }],
})
export default {
  state,
  methods: {
    inc() { state.count++ },
    remove() { state.list = [] },
  },
  onLoad() {},
}
`
const DEFAULT_APP_TS = `export default { onLaunch() {} }\n`
const DYNAMIC_HTML = `<view class="root">
  <text class="title">Count: {{ count }}</text>
  <button class="inc" bindtap="inc">{{ label }}</button>
  <view v-if="show" class="panel"><text class="msg">{{ title }}</text></view>
  <view v-for="(item, idx) in list" :key="item.id" class="row">
    <text class="item">{{ item.name }}</text>
    <button class="del" @tap="remove">-</button>
  </view>
</view>
`
const DYNAMIC_CSS = `.root { display: flex; flex-direction: column; width: 375px; height: 667px; padding: 8px; gap: 8px; background-color: #f0f0f0; }
.title { display: flex; flex-direction: column; width: 359px; height: 32px; padding: 0px; gap: 0px; color: #112233; font-size: 16px; }
.inc { display: flex; flex-direction: row; width: 359px; height: 40px; padding: 0px; gap: 0px; background-color: #3366ff; color: #ffffff; font-size: 16px; }
.panel { display: flex; flex-direction: row; width: 359px; height: 40px; padding: 0px; gap: 0px; background-color: #ffffff; }
.msg { display: flex; flex-direction: column; width: 359px; height: 40px; padding: 0px; gap: 0px; color: #000000; font-size: 14px; }
.row { display: flex; flex-direction: row; width: 359px; height: 32px; padding: 0px; gap: 8px; background-color: #eeeeee; }
.item { display: flex; flex-direction: column; width: 200px; height: 32px; padding: 0px; gap: 0px; color: #222222; font-size: 14px; }
.del { display: flex; flex-direction: row; width: 100px; height: 32px; padding: 0px; gap: 0px; background-color: #cc0000; color: #ffffff; font-size: 14px; }
`

function walk(root: string): string[] {
  return readdirSync(root, { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory() ? walk(join(root, entry.name)) : [join(root, entry.name)],
  )
}

function snapshot(root: string): Record<string, string> {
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

function writeProject(files: { html?: string; css?: string; ts?: string; appTs?: string | null }): {
  root: string
  out: string
  cleanup: () => void
} {
  const base = mkdtempSync(join(tmpdir(), 'omnilet-hmi-dyn-'))
  const root = join(base, 'src')
  const out = join(base, 'out')
  mkdirSync(join(root, 'pages', 'index'), { recursive: true })
  writeFileSync(join(root, 'app.json'), '{ "pages": ["pages/index/index"] }\n')
  if (files.appTs !== null) writeFileSync(join(root, 'app.ts'), files.appTs ?? DEFAULT_APP_TS)
  writeFileSync(join(root, 'pages', 'index', 'index.html'), files.html ?? DYNAMIC_HTML)
  writeFileSync(join(root, 'pages', 'index', 'index.ts'), files.ts ?? DEFAULT_TS)
  writeFileSync(join(root, 'pages', 'index', 'index.css'), files.css ?? DYNAMIC_CSS)
  writeFileSync(join(root, 'pages', 'index', 'index.json'), '{ "navigationBarTitleText": "dynamic" }\n')
  return { root, out, cleanup: () => rmSync(base, { recursive: true, force: true }) }
}

async function compileDynamic(files: { html?: string; css?: string; ts?: string }): Promise<CompileResult> {
  const p = writeProject(files)
  try {
    return await compileClean({ root: p.root, outDir: p.out, target: 'hmi', appId: 'dev.omnilet.hmi' })
  } finally {
    p.cleanup()
  }
}

function runGeneratedRender(code: string): {
  render: (stateJson: string) => string
  config: unknown
} {
  let config: unknown = null
  const sandbox: Record<string, unknown> = {
    require: (id: string) => {
      if (id !== 'omnilet-hmi-runtime.js') throw new Error(`unexpected require ${id}`)
      return {
        createPage: (cfg: unknown) => {
          config = cfg
          return cfg
        },
        reactive: <T>(value: T) => value,
        ref: <T>(value: T) => ({ value }),
        computed: <T>(getter: () => T) => ({ get value() { return getter() } }),
        watch: () => () => {},
      }
    },
  }
  vm.createContext(sandbox)
  vm.runInContext(code, sandbox, { filename: 'index.hmi.js' })
  const fn = sandbox.__omniletRender
  if (typeof fn !== 'function') throw new Error('__omniletRender missing')
  return { render: (stateJson: string) => fn(stateJson) as string, config }
}

describe('compiler HMI dynamic subset', () => {
  it('compiles a dynamic page to deterministic index.hmi.js artifacts', async () => {
    const tmpA = mkdtempSync(join(tmpdir(), 'omnilet-hmi-dyn-a-'))
    const tmpB = mkdtempSync(join(tmpdir(), 'omnilet-hmi-dyn-b-'))
    const pA = writeProject({})
    const pB = writeProject({})
    try {
      const a = await compileClean({ root: pA.root, outDir: tmpA, target: 'hmi', appId: 'dev.omnilet.dyn' })
      const b = await compileClean({ root: pB.root, outDir: tmpB, target: 'hmi', appId: 'dev.omnilet.dyn' })
      expect(a.diagnostics).toEqual([])
      expect(a.ok).toBe(true)
      expect(a.artifacts).toEqual([
        'manifest.json',
        'manifest.sig',
        'omnilet.d.ts',
        'omnilet.manifest.json',
        'pages/index/index.hmi.js',
      ])
      const code = readFileSync(join(tmpA, 'pages/index/index.hmi.js'), 'utf8')
      expect(code).toContain("require('omnilet-hmi-runtime.js')")
      expect(code).toContain('createPage(')
      expect(code).toContain('globalThis.__omniletRender = function (stateJson, viewport)')
      expect(readFileSync(join(tmpA, 'pages/index/index.hmi.js'))).toEqual(
        readFileSync(join(tmpB, 'pages/index/index.hmi.js')),
      )
      expect(snapshot(tmpA)).toEqual(snapshot(tmpB))
      expect(existsSync(join(tmpA, 'pages/index/index.hmi.bin'))).toBe(false)
    } finally {
      pA.cleanup()
      pB.cleanup()
      rmSync(tmpA, { recursive: true, force: true })
      rmSync(tmpB, { recursive: true, force: true })
    }
  })

  it('renders dynamic tree JSON with stable uids, bindtap alias, and literal+interp text', async () => {
    const tmp = mkdtempSync(join(tmpdir(), 'omnilet-hmi-dyn-render-'))
    const p = writeProject({})
    try {
      const res = await compileClean({ root: p.root, outDir: tmp, target: 'hmi', appId: 'dev.omnilet.dyn' })
      expect(res.ok).toBe(true)
      const code = readFileSync(join(tmp, 'pages/index/index.hmi.js'), 'utf8')
      const { render, config } = runGeneratedRender(code)
      expect(config).toBeTruthy()
      const state = JSON.stringify({
        count: 2,
        label: '+1',
        show: true,
        title: 'Hello',
        list: [{ id: 'a', name: 'A' }, { id: 'b/1:2%', name: 'B' }],
      })
      type FlatNode = { uid: string; role: string; text?: string; tap?: string; children: FlatNode[] }
      const tree = JSON.parse(render(state)) as FlatNode
      expect(tree.uid).toBe('1')
      expect(tree.role).toBe('box')
      const byUid = new Map<string, FlatNode>()
      const collect = (node: FlatNode): void => {
        byUid.set(node.uid, node)
        for (const child of node.children) collect(child)
      }
      collect(tree)
      expect(byUid.get('2')?.text).toBe('Count: 2')
      expect(byUid.get('3')?.text).toBe('+1')
      expect(byUid.get('3')?.tap).toBe('inc')
      expect(byUid.get('5')?.text).toBe('Hello')
      expect(byUid.get('6/a')?.children.length).toBe(2)
      expect(byUid.get('7/a')?.text).toBe('A')
      expect(byUid.get('8/a')?.tap).toBe('remove')
      expect(byUid.get('6/b%2F1%3A2%25')?.children.length).toBe(2)
      expect(byUid.get('7/b%2F1%3A2%25')?.text).toBe('B')
    } finally {
      rmSync(tmp, { recursive: true, force: true })
      p.cleanup()
    }
  })

  it('emits line-height, letter-spacing and font-weight styles from CSS', async () => {
    const css = DYNAMIC_CSS
      .replace('.title { display: flex; flex-direction: column; width: 359px; height: 32px; padding: 0px; gap: 0px; color: #112233; font-size: 16px; }',
        '.title { display: flex; flex-direction: column; width: 359px; height: 32px; padding: 0px; gap: 0px; color: #112233; font-size: 16px; line-height: 1.5; letter-spacing: 1px; font-weight: bold; }')
      .replace('.msg { display: flex; flex-direction: column; width: 359px; height: 40px; padding: 0px; gap: 0px; color: #000000; font-size: 14px; }',
        '.msg { display: flex; flex-direction: column; width: 359px; height: 40px; padding: 0px; gap: 0px; color: #000000; font-size: 14px; line-height: 24px; letter-spacing: 0.1em; }')
    const tmp = mkdtempSync(join(tmpdir(), 'omnilet-hmi-dyn-type-'))
    const p = writeProject({ css })
    try {
      const res = await compileClean({ root: p.root, outDir: tmp, target: 'hmi', appId: 'dev.omnilet.dyn' })
      expect(res.ok).toBe(true)
      const { render } = runGeneratedRender(readFileSync(join(tmp, 'pages/index/index.hmi.js'), 'utf8'))
      const state = JSON.stringify({ count: 1, label: '+1', show: true, title: 'Hello', list: [] })
      type Node = { uid: string; style?: Record<string, unknown>; children: Node[] }
      const tree = JSON.parse(render(state)) as Node
      const byUid = new Map<string, Node>()
      const collect = (node: Node): void => {
        byUid.set(node.uid, node)
        for (const child of node.children) collect(child)
      }
      collect(tree)
      expect(byUid.get('2')?.style).toMatchObject({
        lineHeightMilli: 24000,
        letterSpacingMilli: 1000,
        fontWeight: 700,
      })
      expect(byUid.get('5')?.style).toMatchObject({
        lineHeightMilli: 24000,
        letterSpacingMilli: 1400,
      })
      expect(byUid.get('5')?.style?.fontWeight).toBeUndefined()
      expect(byUid.get('3')?.style?.lineHeightMilli).toBeUndefined()
    } finally {
      rmSync(tmp, { recursive: true, force: true })
      p.cleanup()
    }
  })

  it('rejects unsupported typography values with diagnostic 216', async () => {
    const cases = [
      '.title { width: 359px; height: 32px; font-size: 16px; line-height: 0; }',
      '.title { width: 359px; height: 32px; font-size: 16px; line-height: 4; }',
      '.title { width: 359px; height: 32px; font-size: 16px; letter-spacing: 33px; }',
      '.title { width: 359px; height: 32px; font-size: 16px; font-weight: 500; }',
      '.title { width: 359px; height: 32px; font-size: 16px; font-weight: 600; }',
    ]
    for (const extra of cases) {
      const css = DYNAMIC_CSS + `\n${extra}\n`
      const res = await compileDynamic({ css })
      expect(res.ok).toBe(false)
      expect(res.diagnostics.map((d) => d.code)).toContain(216)
    }
  })

  it('fails runtime render closed on undefined, empty, and duplicate keys', async () => {
    const tmp = mkdtempSync(join(tmpdir(), 'omnilet-hmi-dyn-keys-'))
    const p = writeProject({})
    try {
      const res = await compileClean({ root: p.root, outDir: tmp, target: 'hmi', appId: 'dev.omnilet.dyn' })
      expect(res.ok).toBe(true)
      const { render } = runGeneratedRender(readFileSync(join(tmp, 'pages/index/index.hmi.js'), 'utf8'))
      const base = { count: 0, label: '+1', show: false, title: 'H', list: [] as unknown[] }
      expect(() => render(JSON.stringify({ ...base, list: [{ name: 'x' }] }))).toThrow(/empty v-for key/)
      expect(() => render(JSON.stringify({ ...base, list: [{ id: '' }] }))).toThrow(/empty v-for key/)
      expect(() =>
        render(JSON.stringify({ ...base, list: [{ id: 'a' }, { id: 'a' }] })),
      ).toThrow(/duplicate v-for key/)
    } finally {
      rmSync(tmp, { recursive: true, force: true })
      p.cleanup()
    }
  })

  it('rejects unsupported dynamic syntax with 215 and writes nothing', async () => {
    const cases = [
      '<view class="root"><view v-if="ready" v-for="item in list" :key="item.id" class="item"></view></view>',
      '<view class="root"><view v-for="(item, i) in list" class="item"></view></view>',
      '<view class="root"><view v-for="item of list" :key="item.id" class="item"></view></view>',
      '<view class="root"><view v-for="item in list" :key="item.id + 1" class="item"></view></view>',
      '<view class="root"><view :key="item.id" class="item"></view></view>',
      '<view class="root"><view v-if="ready" class="item"></view><view v-else class="item"></view></view>',
      '<view class="root"><view v-show="ready" class="item"></view></view>',
      '<view class="root"><view :class="cls" class="item"></view></view>',
      '<view class="root"><view :style="sty" class="item"></view></view>',
      '<view class="root"><template v-if="ready"><view class="item"></view></template></view>',
      '<view class="root"><div v-if="ready" class="item"></div></view>',
      '<view class="root"><button class="inc" @tap.stop="inc">x</button></view>',
      '<view class="root"><button class="inc" @tap="inc()">x</button></view>',
      '<view class="root"><button class="inc" @click="inc">x</button></view>',
      '<view class="root"><button class="inc" click="inc">x</button></view>',
      '<view class="root"><button class="inc" bindtap="inc()">x</button></view>',
      '<view class="root"><text class="title" title="{{x}}">x</text></view>',
    ]
    for (const html of cases) {
      const p = writeProject({ html })
      try {
        const res = await compileClean({ root: p.root, outDir: p.out, target: 'hmi', appId: 'dev.omnilet.hmi' })
        expect(res.ok, html).toBe(false)
        expect(res.artifacts, html).toEqual([])
        expect(res.diagnostics.map((d) => d.code), html).toContain(215)
        expect(existsSync(p.out), html).toBe(false)
      } finally {
        p.cleanup()
      }
    }
  })

  it('rejects expressions outside the whitelist with existing expression diagnostic', async () => {
    const html = '<view class="root"><text class="title">{{ count() }}</text></view>'
    const res = await compileDynamic({ html })
    expect(res.ok).toBe(false)
    expect(res.artifacts).toEqual([])
    expect(res.diagnostics.map((d) => d.code)).toContain(209)
  })

  it('leaves static HMI fixture on index.hmi.bin with unchanged golden bytes', async () => {
    const tmp = mkdtempSync(join(tmpdir(), 'omnilet-hmi-dyn-static-'))
    try {
      const res = await compileClean({
        root: HMI_FIXTURE,
        outDir: tmp,
        target: 'hmi',
        appId: 'dev.omnilet.staticcard',
      })
      expect(res.ok).toBe(true)
      expect(res.artifacts).toContain('pages/index/index.hmi.bin')
      expect(res.artifacts).not.toContain('pages/index/index.hmi.js')
      expect(snapshot(tmp)).toEqual(snapshot(HMI_BASELINE))
    } finally {
      rmSync(tmp, { recursive: true, force: true })
    }
  })
})
