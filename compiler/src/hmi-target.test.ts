import { createHash } from 'node:crypto'
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, relative, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'
import { parseArgs } from './cli'
import { compileProject, type CompileOptions, type CompileResult } from './compileProject'
import { parseHmiCss, resolveHmiStyle } from './codegen/hmi'
import { loadTables } from './tables'
import { webTables } from '../rules/web'

const COMPILER_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const HMI_FIXTURE = join(COMPILER_ROOT, 'tests', 'fixtures', 'hmi-static-card')
const HMI_BASELINE = join(COMPILER_ROOT, 'tests', 'golden-output', 'hmi-static-card-dev')
const SCRUB_ENV = ['RECORD_GOLDEN', 'OMNILET_SIGNING_KEY', 'OMNILET_SIGNING_KEY_ID'] as const

const DEFAULT_TS = `import { reactive } from 'omnilet'
const state = reactive({ ready: true, count: 1 })
export default { state, onLoad() {} }
`
const DEFAULT_APP_TS = `export default { onLaunch() {} }\n`
const ROOT_CSS =
  '.root { display: flex; flex-direction: column; width: 375px; height: 667px; padding: 8px; gap: 8px; background-color: #f0f0f0; }\n'
const BOX_CSS =
  '.a { display: flex; flex-direction: row; width: 40px; height: 24px; padding: 0px; gap: 0px; background-color: #ff0000; color: #112233; font-size: 14px; }\n'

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

function writeProject(
  files: { html?: string; css?: string; ts?: string; appTs?: string | null },
): { root: string; out: string; cleanup: () => void } {
  const base = mkdtempSync(join(tmpdir(), 'omnilet-hmi-src-'))
  const root = join(base, 'src')
  const out = join(base, 'out')
  mkdirSync(join(root, 'pages', 'index'), { recursive: true })
  writeFileSync(join(root, 'app.json'), '{ "pages": ["pages/index/index"] }\n')
  if (files.appTs !== null) writeFileSync(join(root, 'app.ts'), files.appTs ?? DEFAULT_APP_TS)
  writeFileSync(join(root, 'pages', 'index', 'index.html'), files.html ?? '<view class="root"><view class="a"></view></view>\n')
  writeFileSync(join(root, 'pages', 'index', 'index.ts'), files.ts ?? DEFAULT_TS)
  writeFileSync(join(root, 'pages', 'index', 'index.css'), files.css ?? `${ROOT_CSS}${BOX_CSS}`)
  writeFileSync(join(root, 'pages', 'index', 'index.json'), '{ "navigationBarTitleText": "x" }\n')
  return { root, out, cleanup: () => rmSync(base, { recursive: true, force: true }) }
}

async function compileInline(files: { html?: string; css?: string; ts?: string; appTs?: string | null }): Promise<CompileResult> {
  const p = writeProject(files)
  try {
    return await compileClean({ root: p.root, outDir: p.out, target: 'hmi', appId: 'dev.omnilet.hmi' })
  } finally {
    p.cleanup()
  }
}

describe('compiler HMI static target', () => {
  it('compiles the static fixture to exact HMI artifacts deterministically', async () => {
    const tmpA = mkdtempSync(join(tmpdir(), 'omnilet-hmi-a-'))
    const tmpB = mkdtempSync(join(tmpdir(), 'omnilet-hmi-b-'))
    try {
      const a = await compileClean({ root: HMI_FIXTURE, outDir: tmpA, target: 'hmi', appId: 'dev.omnilet.staticcard' })
      const b = await compileClean({ root: HMI_FIXTURE, outDir: tmpB, target: 'hmi', appId: 'dev.omnilet.staticcard' })
      expect(a.diagnostics).toEqual([])
      expect(a.ok).toBe(true)
      expect(a.artifacts).toEqual([
        'manifest.json',
        'manifest.sig',
        'omnilet.d.ts',
        'omnilet.manifest.json',
        'pages/index/index.hmi.bin',
      ])
      expect(readFileSync(join(tmpA, 'pages/index/index.hmi.bin'))).toEqual(
        readFileSync(join(tmpB, 'pages/index/index.hmi.bin')),
      )
      expect(snapshot(tmpA)).toEqual(snapshot(tmpB))
    } finally {
      rmSync(tmpA, { recursive: true, force: true })
      rmSync(tmpB, { recursive: true, force: true })
    }
  })

  it('fixture output matches the checked-in golden baseline and ignores signing env', async () => {
    const tmp = mkdtempSync(join(tmpdir(), 'omnilet-hmi-golden-'))
    const saved = new Map<string, string | undefined>()
    try {
      process.env.OMNILET_SIGNING_KEY = '/nonexistent/other-key.pem'
      process.env.OMNILET_SIGNING_KEY_ID = 'other-key'
      process.env.RECORD_GOLDEN = '1'
      const res = await compileClean({ root: HMI_FIXTURE, outDir: tmp, target: 'hmi', appId: 'dev.omnilet.staticcard' })
      expect(res.diagnostics).toEqual([])
      expect(res.ok).toBe(true)
      expect(snapshot(tmp)).toEqual(snapshot(HMI_BASELINE))
    } finally {
      for (const key of SCRUB_ENV) {
        const value = saved.get(key)
        if (value === undefined) delete process.env[key]
        else process.env[key] = value
      }
      for (const key of SCRUB_ENV) delete process.env[key]
      rmSync(tmp, { recursive: true, force: true })
    }
  })

  it('rejects unsupported dynamic constructs with 215 and writes nothing', async () => {
    const cases = [
      '<view class="root"><view v-if="ready" v-for="(item, i) in list" :key="item.id" class="a"></view></view>',
      '<view class="root"><view v-for="(item, i) in list" class="a"></view></view>',
      '<view class="root"><view :class="cls" class="a"></view></view>',
      '<view class="root"><view v-else class="a"></view></view>',
      '<view class="root"><button class="a" click="inc">+1</button></view>',
      '<view class="root"><button class="a" @tap="inc()">+1</button></view>',
    ]
    for (const html of cases) {
      const p = writeProject({ html })
      try {
        const res = await compileClean({ root: p.root, outDir: p.out, target: 'hmi', appId: 'dev.omnilet.hmi' })
        expect(res.ok).toBe(false)
        expect(res.artifacts).toEqual([])
        expect(res.diagnostics.map((d) => d.code)).toContain(215)
        expect(existsSync(p.out)).toBe(false)
      } finally {
        p.cleanup()
      }
    }
  })

  it('rejects unsupported css with 216', async () => {
    const badCss = [
      `${ROOT_CSS}.a { display: flex; width: 100%; height: 24px; }\n`,
      `${ROOT_CSS}.a { display: flex; width: 40px; height: 24px; margin: 4px; }\n`,
      `${ROOT_CSS}#a { display: flex; width: 40px; height: 24px; }\n`,
      `${ROOT_CSS}.a { display: flex; width: 40px; height: 24px; transform: rotate(1deg); }\n`,
      `${ROOT_CSS}.root .a { display: flex; width: 40px; height: 24px; }\n`,
      `${ROOT_CSS}.a:hover { display: flex; width: 40px; height: 24px; }\n`,
      `${ROOT_CSS}.a { display: flex; width: 40px; height: 24px; .b { width: 10px; height: 10px; } }\n`,
    ]
    for (const css of badCss) {
      const res = await compileInline({ css })
      expect(res.ok).toBe(false)
      expect(res.artifacts).toEqual([])
      expect(res.diagnostics.map((d) => d.code)).toContain(216)
    }
  })

  it('rejects multiple root elements with 216 and writes nothing', async () => {
    const res = await compileInline({
      html: '<view class="root"></view>\n<view class="a"></view>\n',
    })
    expect(res.ok).toBe(false)
    expect(res.artifacts).toEqual([])
    expect(res.diagnostics.map((d) => d.code)).toContain(216)
  })

  it('rejects invalid app TS and unregistered capabilities', async () => {
    const badApp = await compileInline({
      appTs: `enum E { A }\nexport default { onLaunch() {} }\n`,
    })
    expect(badApp.ok).toBe(false)
    expect(badApp.diagnostics.map((d) => d.code)).toContain(204)
    const badCap = await compileInline({
      html: '<view class="root" ol:requires="camera"><view class="a"></view></view>',
    })
    expect(badCap.ok).toBe(false)
    expect(badCap.artifacts).toEqual([])
    expect(badCap.diagnostics.map((d) => d.code)).toContain(401)
  })

  it('rejects missing explicit width/height with 217', async () => {
    const res = await compileInline({
      html: '<view class="root"><view class="a"></view></view>',
      css: `${ROOT_CSS}.a { display: flex; background-color: #ff0000; }\n`,
    })
    expect(res.ok).toBe(false)
    expect(res.diagnostics.map((d) => d.code)).toContain(217)
  })

  it('accepts UTF-8 Chinese text and emits DisplayList v3 bytes', async () => {
    const p = writeProject({ html: '<view class="root"><text class="a">你好</text></view>' })
    try {
      const res = await compileClean({
        root: p.root,
        outDir: p.out,
        target: 'hmi',
        appId: 'dev.omnilet.hmi',
      })
      expect(res.ok).toBe(true)
      expect(res.diagnostics).toEqual([])
      const bytes = readFileSync(join(p.out, 'pages/index/index.hmi.bin'))
      expect(bytes.readUInt16LE(4)).toBe(3)
      expect(bytes.includes(Buffer.from('你好', 'utf8'))).toBe(true)
    } finally {
      p.cleanup()
    }
  })

  it('rejects NUL and overlong UTF-8 text with 218', async () => {
    const nul = await compileInline({
      html: '<view class="root"><text class="a">a\0b</text></view>',
    })
    expect(nul.ok).toBe(false)
    expect(nul.diagnostics.map((d) => d.code)).toContain(218)
    const overlong = await compileInline({
      html: `<view class="root"><text class="a">${'a'.repeat(1025)}</text></view>`,
    })
    expect(overlong.ok).toBe(false)
    expect(overlong.diagnostics.map((d) => d.code)).toContain(218)
    const multibyteOverlong = await compileInline({
      html: `<view class="root"><text class="a">${'你'.repeat(342)}</text></view>`,
    })
    expect(multibyteOverlong.ok).toBe(false)
    expect(multibyteOverlong.diagnostics.map((d) => d.code)).toContain(218)
    const maxUtf8 = await compileInline({
      html: `<view class="root"><text class="a">${'a'.repeat(1024)}</text></view>`,
    })
    expect(maxUtf8.ok).toBe(true)
  })

  it('rejects fractional lengths, overflow, and out-of-range strokes with 219', async () => {
    const fractional = await compileInline({
      css: `${ROOT_CSS}.a { display: flex; width: 40.5px; height: 24px; }\n`,
    })
    expect(fractional.diagnostics.map((d) => d.code)).toContain(219)
    const fractionalRpx = await compileInline({
      css: `${ROOT_CSS}.a { display: flex; width: 1rpx; height: 24px; }\n`,
    })
    expect(fractionalRpx.diagnostics.map((d) => d.code)).toContain(219)
    const overflow = await compileInline({
      html: '<view class="root"><view class="a"></view><view class="a"></view></view>',
      css: `${ROOT_CSS}.a { display: flex; width: 40px; height: 700px; }\n`,
    })
    expect(overflow.diagnostics.map((d) => d.code)).toContain(219)
    const badBorder = await compileInline({
      css: `${ROOT_CSS}.a { display: flex; width: 40px; height: 24px; border: 25px solid #000000; }\n`,
    })
    expect(badBorder.diagnostics.map((d) => d.code)).toContain(219)
  })

  it('rejects invalid page and app TS with existing script diagnostics', async () => {
    const enumTs = `import { reactive } from 'omnilet'\nenum E { A }\nconst state = reactive({})\nexport default { state }\n`
    const enumRes = await compileInline({ ts: enumTs })
    expect(enumRes.ok).toBe(false)
    expect(enumRes.diagnostics.map((d) => d.code)).toContain(204)
    const importRes = await compileInline({
      ts: `import { helper } from 'other-lib'\nconst state = { helper }\nexport default { state }\n`,
    })
    expect(importRes.ok).toBe(false)
    expect(importRes.diagnostics.map((d) => d.code)).toContain(213)
  })

  it('uses shared class prefix and deterministic simple-selector cascade', () => {
    const tables = loadTables(webTables)
    const parseAndResolve = (css: string, tag: string, classes: string[]) => {
      const parsed = parseHmiCss(css, 'test.css', tables)
      expect(parsed.diagnostics).toEqual([])
      return resolveHmiStyle(parsed.rules, { tag, classes })
    }
    const base = 'width: 40px; height: 24px; padding: 0px; gap: 0px;'
    const tagOverridden = parseAndResolve(`div { background-color: #111111; ${base} } .root { background-color: #fff; ${base} }`, 'div', ['omnilet-root'])
    expect(tagOverridden.style.fill).toBe('#ffffff')
    const sourceOrder = parseAndResolve(
      `.root { background-color: #111111; ${base} } .root { background-color: #222222; ${base} }`,
      'div',
      ['omnilet-root'],
    )
    expect(sourceOrder.style.fill).toBe('#222222')
    const classBeatsLaterTag = parseAndResolve(
      `.root { background-color: #111111; ${base} } div { background-color: #444444; ${base} }`,
      'div',
      ['omnilet-root'],
    )
    expect(classBeatsLaterTag.style.fill).toBe('#111111')
    const tagClass = parseAndResolve(
      `.root { background-color: #111111; ${base} } div.root { background-color: #333333; ${base} }`,
      'div',
      ['omnilet-root'],
    )
    expect(tagClass.style.fill).toBe('#333333')
  })

  it('accepts only strict style values and normalizes colors', () => {
    const tables = loadTables(webTables)
    const parse = (css: string) => parseHmiCss(css, 'test.css', tables)
    const ok = parse(
      '.a { display: flex; width: 40px; height: 24px; padding: 0px; gap: 0px; background-color: #FFF; color: #AbCdEf; font-size: 14px; border: 1px solid #0f0; }\n' +
        '.b { display: flex; width: 40px; height: 24px; padding: 0px; gap: 0px; border-width: 2px; border-color: #000000; }\n',
    )
    expect(ok.diagnostics).toEqual([])
    const a = resolveHmiStyle(ok.rules, { tag: 'div', classes: ['omnilet-a'] }).style
    expect(a.fill).toBe('#ffffff')
    expect(a.textColor).toBe('#abcdef')
    expect(a.stroke).toBe('#00ff00')
    expect(a.strokeWidth).toBe(1)
    const b = resolveHmiStyle(ok.rules, { tag: 'div', classes: ['omnilet-b'] }).style
    expect(b.stroke).toBe('#000000')
    expect(b.strokeWidth).toBe(2)

    const bad = [
      '.a { background-color: rgb(0,0,0); }',
      '.a { background-color: red; }',
      '.a { background-color: #ffffffff; }',
      '.a { border: 1px dashed #000; }',
      '.a { border: 1px solid rgba(0,0,0,0.5); }',
      '.a { font-size: 0px; }',
      '.a { font-size: 129px; }',
    ]
    for (const css of bad) {
      const res = parse(css)
      expect(res.diagnostics.map((d) => d.code)).toContain(216)
    }
  })

  it('CLI accepts --target hmi and rejects unknown targets', () => {
    expect(
      parseArgs(['--dir', 'd', '--out', 'o', '--app-id', 'dev.omnilet.hmi', '--target', 'hmi']),
    ).toMatchObject({ target: 'hmi' })
    expect(
      parseArgs(['--dir', 'd', '--out', 'o', '--app-id', 'dev.omnilet.hmi', '--target', 'wechat']),
    ).toBe("--target takes web|hmi (got 'wechat')")
  })

  it('mode does not alter HMI bytes', async () => {
    const tmpDev = mkdtempSync(join(tmpdir(), 'omnilet-hmi-dev-'))
    const tmpProd = mkdtempSync(join(tmpdir(), 'omnilet-hmi-prod-'))
    try {
      const dev = await compileClean({ root: HMI_FIXTURE, outDir: tmpDev, target: 'hmi', mode: 'dev', appId: 'dev.omnilet.staticcard' })
      const prod = await compileClean({ root: HMI_FIXTURE, outDir: tmpProd, target: 'hmi', mode: 'prod', appId: 'dev.omnilet.staticcard' })
      expect(dev.ok && prod.ok).toBe(true)
      expect(snapshot(tmpDev)).toEqual(snapshot(tmpProd))
    } finally {
      rmSync(tmpDev, { recursive: true, force: true })
      rmSync(tmpProd, { recursive: true, force: true })
    }
  })
})
