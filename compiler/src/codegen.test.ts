// D51 cleanup (Task 2): codegen family + Web full-chain golden + the Babel
// module-boundary redline (spec §2: "@babel may only live in codegen/js.ts").
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, relative, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'
import { assertNormalized } from '../../packages/rule-schema/src/index'
import { emitModuleJs } from './codegen/js'
import { emitManifest } from './codegen/manifest'
import { emitDts } from './codegen/dts'
import { compileProject } from './compileProject'

const SRC = dirname(fileURLToPath(import.meta.url))
const GOLDEN = join(SRC, '..', 'tests', 'golden')

// ------------------------------------------------------- Babel module boundary

describe('redline: @babel imports live only in src/codegen/js.ts', () => {
  const tsFiles = (dir: string): string[] =>
    readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
      e.isDirectory() ? tsFiles(join(dir, e.name)) : e.name.endsWith('.ts') ? [join(dir, e.name)] : [],
    )
  it('scan finds the resident (positive control = the gate can bite)', () => {
    const files = tsFiles(SRC).filter((f) => !f.endsWith('.test.ts')) // redline scope: shipped modules
    const needle = /from '@babel|import\('@babel/
    expect(needle.test(readFileSync(join(SRC, 'codegen', 'js.ts'), 'utf8'))).toBe(true) // self-prove the pattern hits
    const hits = files
      .filter((f) => needle.test(readFileSync(f, 'utf8')))
      .map((f) => relative(SRC, f).split(sep).join('/'))
    expect(hits).toEqual(['codegen/js.ts'])
  })
})

// ------------------------------------------------------------------ emitJs gates

describe('emitJs pre-transform gates (never a silent half-strip)', () => {
  const opts = { file: 'p.ts', factory: 'createPage' as const, runtimeRel: '../omnilet-runtime.js' }
  const page = (body: string) => `import { reactive } from 'omnilet'\nconst state = reactive({})\n${body}\n`
  it('enum -> 204 with kind named, file not emitted', () => {
    const r = emitModuleJs(page('enum E { A }\nexport default { state }'), opts)
    expect(r.code).toBeNull()
    expect(r.diagnostics.map((d) => d.code)).toEqual([204])
    expect(r.diagnostics[0]!.message).toContain('TSEnumDeclaration')
  })
  it('namespace -> 204', () => {
    expect(emitModuleJs(page('namespace N { export const x = 1 }\nexport default { state }'), opts).diagnostics.map((d) => d.code)).toEqual([204])
  })
  it('parameter property -> 204', () => {
    expect(emitModuleJs(page('class C { constructor(private x: number) {} }\nexport default { state }'), opts).diagnostics.map((d) => d.code)).toEqual([204])
  })
  it('multiple kinds -> one 204 per kind', () => {
    expect(emitModuleJs(page('enum E { A }\nnamespace N { export const x = 1 }\nexport default { state }'), opts).diagnostics.length).toBe(2)
  })
  it('import from any other module rejects 213', () => {
    const r = emitModuleJs(`import { x } from 'lodash'\nexport default { x }`, opts)
    expect(r.code).toBeNull()
    expect(r.diagnostics.map((d) => d.code)).toEqual([213])
  })
  it('export default not an object literal rejects 213', () => {
    expect(emitModuleJs(`export default 42`, opts).diagnostics.map((d) => d.code)).toEqual([213])
  })
  it('missing export default rejects 213', () => {
    expect(emitModuleJs(`const a = 1`, opts).diagnostics.map((d) => d.code)).toEqual([213])
  })
  it('type-only imports erase cleanly (no require binding for them)', () => {
    const r = emitModuleJs(`import { reactive, type Foo } from 'omnilet'\nconst s = reactive({})\nexport default { s }`, opts)
    expect(r.diagnostics).toEqual([])
    expect(r.code).toContain("const { reactive, createPage } = require('../omnilet-runtime.js')")
    expect(r.code).not.toContain('Foo')
  })
  it('aliased import keeps the alias in the require destructure', () => {
    const r = emitModuleJs(`import { reactive as r } from 'omnilet'\nconst s = r({})\nexport default { s }`, opts)
    expect(r.code).toContain('const { reactive: r, createPage } = require(')
  })
  it('top-level const shadowing an imported facade word -> 214, not emitted', () => {
    const r = emitModuleJs(`import { reactive } from 'omnilet'\nconst reactive = { a: 1 }\nexport default { reactive }`, opts)
    expect(r.code).toBeNull()
    expect(r.diagnostics.map((d) => d.code)).toEqual([214])
    expect(r.diagnostics[0]!.message).toContain("'reactive'")
  })
  it('destructured / function / factory-name shadows all -> 214', () => {
    expect(emitModuleJs(`const { watch } = api()\nexport default {}`, opts).diagnostics.map((d) => d.code)).toEqual([214])
    expect(emitModuleJs(`const [ref] = xs\nexport default {}`, opts).diagnostics.map((d) => d.code)).toEqual([214])
    expect(emitModuleJs(`function computed() {}\nexport default {}`, opts).diagnostics.map((d) => d.code)).toEqual([214])
    expect(emitModuleJs(`const createPage = 1\nexport default {}`, opts).diagnostics.map((d) => d.code)).toEqual([214])
    expect(emitModuleJs(`const { a, ...reactive } = api()\nexport default {}`, opts).diagnostics.map((d) => d.code)).toEqual([214])
    expect(emitModuleJs(`const { a, ...watch } = api()\nexport default {}`, opts).diagnostics[0]!.message).toContain("'watch'")
    expect(emitModuleJs(`const [first, ...computed] = xs\nexport default {}`, opts).diagnostics.map((d) => d.code)).toEqual([214])
    expect(emitModuleJs(`import { reactive } from 'omnilet'\nconst { a, ...rest } = api()\nexport default { s: reactive(a) }`, opts).diagnostics).toEqual([])
  })
  it('non-facade top-level names stay untouched (no false bite)', () => {
    const r = emitModuleJs(`import { reactive } from 'omnilet'\nconst state = store()\nexport default { state: reactive(state) }`, opts)
    expect(r.diagnostics).toEqual([])
    expect(r.code).toContain('createPage(')
  })
})

// ------------------------------------------------------- manifest + dts

describe('emitManifest / emitDts', () => {
  it('manifest = sorted deduped union, stable keys, 2-space', () => {
    expect(emitManifest(['storage', 'storage'])).toBe(
      '{\n  "omniletManifestVersion": 1,\n  "capabilities": [\n    "storage"\n  ],\n  "builtBy": "omnilet-compiler@0.1.0-slice1"\n}\n',
    )
  })
  it('d.ts declares the dsl-spec §1 facade vocabulary', () => {
    const dts = emitDts()
    for (const word of ["declare module 'omnilet'", 'reactive', 'ref<', 'computed', 'watch', 'getPerfMetrics', 'resetPerfMetrics', 'PerfMetrics']) expect(dts).toContain(word)
    expect(() => assertNormalized(dts)).not.toThrow()
  })
})

// ------------------------------------------------------ web full-chain golden

const WEB_FILES = [
  'index.html',
  'main.js',
  'manifest.json',
  'manifest.sig',
  'omnilet-runtime.js',
  'omnilet.d.ts',
  'omnilet.manifest.json',
  'pages/index/index.css',
  'pages/index/index.js',
]

describe('compileProject(counter) -> g-web-g100-counter-out full-chain golden', () => {
  it('every artifact byte == golden, normalized, spot-pinned, envelope covers the other 7', async () => {
    const tmp = mkdtempSync(join(tmpdir(), 'omnilet-gweb100-'))
    try {
      const result = await compileProject({
        root: join(SRC, '..', 'tests', 'fixtures', 'counter'),
        outDir: tmp,
        appId: 'dev.omnilet.counter',
      })
      expect(result.diagnostics).toEqual([])
      expect(result.ok).toBe(true)
      expect(result.artifacts).toEqual(WEB_FILES)

      const goldenDir = join(GOLDEN, 'g-web-g100-counter-out')
      if (process.env.RECORD_GOLDEN) {
        for (const rel of WEB_FILES) {
          const dst = join(goldenDir, rel)
          mkdirSync(dirname(dst), { recursive: true })
          writeFileSync(dst, readFileSync(join(tmp, rel), 'utf8'))
        }
      }

      for (const rel of WEB_FILES) {
        const produced = readFileSync(join(tmp, rel), 'utf8')
        const stored = readFileSync(join(goldenDir, rel), 'utf8')
        if (rel !== 'omnilet-runtime.js') {
          expect(() => assertNormalized(produced)).not.toThrow()
          expect(() => assertNormalized(stored)).not.toThrow()
        }
        expect({ file: rel, bytes: produced }).toEqual({ file: rel, bytes: stored })
      }

      const html = readFileSync(join(tmp, 'index.html'), 'utf8')
      expect(html).toContain('<div id="app"></div>')
      expect(html).toContain('<script type="text/omnilet-template" data-page="pages/index/index">')
      const pageJs = readFileSync(join(tmp, 'pages/index/index.js'), 'utf8')
      expect(pageJs).toContain("require('../../omnilet-runtime.js')")
      expect(pageJs).toContain('createPage(')
      const envelope = JSON.parse(readFileSync(join(tmp, 'manifest.json'), 'utf8')) as {
        schemaVersion: number
        appId: string
        files: { path: string; hash: string }[]
      }
      expect(envelope.schemaVersion).toBe(1)
      expect(envelope.appId).toBe('dev.omnilet.counter')
      expect(envelope.files.map((f) => f.path)).toEqual(
        WEB_FILES.filter((f) => f !== 'manifest.json' && f !== 'manifest.sig').sort(),
      )
      for (const f of envelope.files) expect(f.hash.startsWith('sha256:')).toBe(true)
    } finally {
      rmSync(tmp, { recursive: true, force: true })
    }
  })
})

// ------------------------------------------------------------ fail-closed e2e

describe('manifest v1 appId gate (D37 card 1)', () => {
  it('empty appId returns 110 and writes nothing', async () => {
    const tmp = mkdtempSync(join(tmpdir(), 'omnilet-noid-'))
    const outDir = join(tmp, 'out')
    try {
      const r = await compileProject({ root: join(SRC, '..', 'tests', 'fixtures', 'counter'), outDir, appId: '' })
      expect(r.ok).toBe(false)
      expect(r.diagnostics.map((d) => d.code)).toEqual([110])
      expect(r.artifacts).toEqual([])
      expect(existsSync(outDir)).toBe(false)
    } finally {
      rmSync(tmp, { recursive: true, force: true })
    }
  })
  it('invalid appId returns 110 and writes nothing', async () => {
    const tmp = mkdtempSync(join(tmpdir(), 'omnilet-badid-'))
    const outDir = join(tmp, 'out')
    try {
      const r = await compileProject({ root: join(SRC, '..', 'tests', 'fixtures', 'counter'), outDir, appId: '../evil' })
      expect(r.ok).toBe(false)
      expect(r.diagnostics.map((d) => d.code)).toEqual([110])
      expect(existsSync(outDir)).toBe(false)
    } finally {
      rmSync(tmp, { recursive: true, force: true })
    }
  })
})

describe('capability refusal blocks the whole emit (4xx before write)', () => {
  it('unregistered requires word -> ok=false, 401, artifacts empty, nothing written', async () => {
    const tmp = mkdtempSync(join(tmpdir(), 'omnilet-badcap-'))
    const outDir = join(tmp, 'out')
    try {
      const r = await compileProject({
        root: join(SRC, '..', 'tests', 'fixtures', 'badcap'),
        outDir,
        appId: 'dev.omnilet.badcap',
      })
      expect(r.ok).toBe(false)
      expect(r.diagnostics.map((d) => d.code)).toEqual([401])
      expect(r.diagnostics[0]!.message).toContain('network')
      expect(r.artifacts).toEqual([])
      expect(existsSync(outDir)).toBe(false)
    } finally {
      rmSync(tmp, { recursive: true, force: true })
    }
  })
})

describe("mode 'prod' = minified vendor, identical js", () => {
  it('prod builds; vendor smaller than dev; page js byte-identical', async () => {
    const tmpDev = mkdtempSync(join(tmpdir(), 'omnilet-mode-dev-'))
    const tmpProd = mkdtempSync(join(tmpdir(), 'omnilet-mode-prod-'))
    try {
      const root = join(SRC, '..', 'tests', 'fixtures', 'counter')
      const dev = await compileProject({ root, outDir: tmpDev, mode: 'dev', appId: 'dev.omnilet.counter' })
      const prod = await compileProject({ root, outDir: tmpProd, mode: 'prod', appId: 'dev.omnilet.counter' })
      expect(dev.ok && prod.ok).toBe(true)
      const devV = readFileSync(join(tmpDev, 'omnilet-runtime.js'), 'utf8')
      const prodV = readFileSync(join(tmpProd, 'omnilet-runtime.js'), 'utf8')
      expect(devV).toContain('/*! omnilet-runtime')
      expect(prodV).toContain('/*! omnilet-runtime')
      expect(prodV.length).toBeLessThan(devV.length)
      expect(readFileSync(join(tmpProd, 'pages/index/index.js'), 'utf8')).toBe(
        readFileSync(join(tmpDev, 'pages/index/index.js'), 'utf8'),
      )
    } finally {
      rmSync(tmpDev, { recursive: true, force: true })
      rmSync(tmpProd, { recursive: true, force: true })
    }
  })
})
