// D51 cleanup (Task 2): STRUCTURAL tier over the Web-only package — file tree +
// manifest schema + signed envelope + zero-#ifdef grep + TYPE-tier tsc
// consumption of the emitted .d.ts + CLI exit-code shell.
import { spawnSync } from 'node:child_process'
import { existsSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { beforeAll, afterAll, describe, expect, it } from 'vitest'
import Ajv2020 from 'ajv/dist/2020'
import { compileProject } from './compileProject'

const SRC = dirname(fileURLToPath(import.meta.url))
const PKG = join(SRC, '..')
const SCHEMA = join(PKG, '..', 'packages', 'rule-schema', 'schema')

const EXPECTED_TREE = [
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

function walk(dir: string, prefix = ''): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? walk(join(dir, e.name), `${prefix}${e.name}/`) : [`${prefix}${e.name}`],
  )
}

describe('structural tier over the counter build', () => {
  const out = mkdtempSync(join(tmpdir(), 'omnilet-struct-'))

  beforeAll(async () => {
    const r = await compileProject({
      root: join(PKG, 'tests', 'fixtures', 'counter'),
      outDir: out,
      appId: 'dev.omnilet.counter',
    })
    expect(r.ok).toBe(true)
  })
  afterAll(() => rmSync(out, { recursive: true, force: true }))

  it('file tree is EXACT (nothing extra, nothing missing)', () => {
    expect(walk(out).sort()).toEqual(EXPECTED_TREE)
  })

  it('manifest.json validates against manifest-v1 schema and manifest.sig is present', () => {
    const ajv = new Ajv2020({ allErrors: true })
    const validate = ajv.compile(JSON.parse(readFileSync(join(SCHEMA, 'manifest.schema.json'), 'utf8')))
    const manifest = JSON.parse(readFileSync(join(out, 'manifest.json'), 'utf8'))
    expect(validate(manifest)).toBe(true)
    expect(manifest.appId).toBe('dev.omnilet.counter')
    expect(manifest.files.some((f: { path: string }) => f.path === 'index.html')).toBe(true)
    expect(readFileSync(join(out, 'manifest.sig'), 'utf8').trim().length).toBeGreaterThan(0)
    // bite probe: schema rejects an invalid appId
    expect(validate({ ...manifest, appId: '../evil' })).toBe(false)
  })

  it('index.html carries the compiled DOM template and artifacts contain zero WeChat file shapes', () => {
    const html = readFileSync(join(out, 'index.html'), 'utf8')
    expect(html).toContain('data-page="pages/index/index"')
    expect(html).toContain('omnilet-')
    for (const rel of EXPECTED_TREE) {
      expect(rel.endsWith('.wxml')).toBe(false)
      expect(rel.endsWith('.wxss')).toBe(false)
      expect(rel.endsWith('.json') && rel.includes('pages/')).toBe(false)
    }
  })

  it('zero #ifdef across every emitted byte (redline-1 machine form)', () => {
    const re = /#if(def)?\b|#else\b|#endif\b|@ifdef\b/
    // gate self-prove both directions: real conditional markers DO match...
    expect(re.test('<!-- #ifdef wechat -->\n<view/>\n<!-- #endif -->')).toBe(true)
    expect(re.test('x = y /* @ifdef web */ z')).toBe(true)
    expect(re.test('#ifdefx is not a marker')).toBe(false)
    // ...and CSS/JS hash-color text does NOT (the old unbounded '#if' over-matched)
    expect(re.test('.a { color: #333; background: #ffffff; }')).toBe(false)
    for (const rel of EXPECTED_TREE) expect(re.test(readFileSync(join(out, rel), 'utf8'))).toBe(false)
  })

  it('manifest sidecar = valid JSON with the storage capability (D17 audit word)', () => {
    const m = JSON.parse(readFileSync(join(out, 'omnilet.manifest.json'), 'utf8')) as {
      omniletManifestVersion: number
      capabilities: string[]
    }
    expect(m.omniletManifestVersion).toBe(1)
    expect(m.capabilities).toContain('storage')
  })

  it('TYPE tier: emitted omnilet.d.ts passes tsc --noEmit for a facade consumer', () => {
    const probe = mkdtempSync(join(tmpdir(), 'omnilet-types-'))
    const tsc = join(PKG, 'node_modules', 'typescript', 'bin', 'tsc')
    try {
      writeFileSync(join(probe, 'omnilet.d.ts'), readFileSync(join(out, 'omnilet.d.ts')))
      writeFileSync(
        join(probe, 'consumer.ts'),
        "import { reactive, getPerfMetrics, resetPerfMetrics } from 'omnilet'\nconst s = reactive({ n: 1 })\ns.n = s.n + 1\nconst m = getPerfMetrics()\nm.fps === null\nresetPerfMetrics()\n",
      )
      const good = spawnSync(process.execPath, [tsc, '--noEmit', '--strict', 'omnilet.d.ts', 'consumer.ts'], {
        cwd: probe,
        encoding: 'utf8',
      })
      expect(good.status).toBe(0)
      // bite probe: the same command must REJECT a vocabulary word off the facade
      writeFileSync(join(probe, 'consumer.ts'), "import { notAWord } from 'omnilet'\nexport const x = notAWord\n")
      const bad = spawnSync(process.execPath, [tsc, '--noEmit', '--strict', 'omnilet.d.ts', 'consumer.ts'], {
        cwd: probe,
        encoding: 'utf8',
      })
      expect(bad.status).not.toBe(0)
    } finally {
      rmSync(probe, { recursive: true, force: true })
    }
  })
})

describe('CLI thin shell (exit codes + diagnostic text)', () => {
  const tsx = join(PKG, 'node_modules', '.bin', 'tsx')
  const cli = join(SRC, 'cli.ts')

  it('--dir/--out/--app-id happy path exits 0 and lists artifacts', () => {
    const out = mkdtempSync(join(tmpdir(), 'omnilet-cli-'))
    try {
      const r = spawnSync(
        tsx,
        [cli, '--dir', join(PKG, 'tests', 'fixtures', 'counter'), '--out', out, '--app-id', 'dev.omnilet.counter', '--mode', 'dev'],
        { encoding: 'utf8', cwd: PKG },
      )
      expect(r.status).toBe(0)
      expect(r.stdout).toContain('OK')
      expect(r.stdout).toContain('omnilet.manifest.json')
    } finally {
      rmSync(out, { recursive: true, force: true })
    }
  })

  it('unregistered capability exits 1 with the 401 line + hint', () => {
    const out = join(mkdtempSync(join(tmpdir(), 'omnilet-cli-bad-')), 'pkg')
    mkdirSync(dirname(out), { recursive: true })
    try {
      const r = spawnSync(
        tsx,
        [cli, '--dir', join(PKG, 'tests', 'fixtures', 'badcap'), '--out', out, '--app-id', 'dev.omnilet.badcap'],
        { encoding: 'utf8', cwd: PKG },
      )
      expect(r.status).toBe(1)
      expect(r.stderr).toContain('401')
      expect(r.stderr).toContain('hint:')
      expect(existsSync(out)).toBe(false)
    } finally {
      rmSync(dirname(out), { recursive: true, force: true })
    }
  })

  it('arg misuse exits 1 with usage, compiles nothing', () => {
    const r = spawnSync(tsx, [cli, '--dir'], { encoding: 'utf8', cwd: PKG })
    expect(r.status).toBe(1)
    expect(r.stderr).toContain('usage:')
  })

  it('nonexistent project root exits 1 with named error and writes nothing', () => {
    const out = join(mkdtempSync(join(tmpdir(), 'omnilet-cli-missing-root-')), 'pkg')
    try {
      const r = spawnSync(
        tsx,
        [
          cli,
          '--dir',
          join(PKG, 'tests', 'fixtures', 'DOES-NOT-EXIST'),
          '--out',
          out,
          '--app-id',
          'dev.omnilet.missing',
        ],
        { encoding: 'utf8', cwd: PKG },
      )
      expect(r.status).toBe(1)
      expect(r.stderr).toContain('IngestError')
      expect(r.stderr).toContain('DOES-NOT-EXIST')
      expect(existsSync(out)).toBe(false)
    } finally {
      rmSync(dirname(out), { recursive: true, force: true })
    }
  })

  it('missing --app-id exits 1 with named error and writes nothing', () => {
    const out = join(mkdtempSync(join(tmpdir(), 'omnilet-cli-noid-')), 'pkg')
    try {
      const r = spawnSync(tsx, [cli, '--dir', join(PKG, 'tests', 'fixtures', 'counter'), '--out', out], {
        encoding: 'utf8',
        cwd: PKG,
      })
      expect(r.status).toBe(1)
      expect(r.stderr).toContain('missing --app-id <id>')
      expect(existsSync(out)).toBe(false)
    } finally {
      rmSync(dirname(out), { recursive: true, force: true })
    }
  })
})
