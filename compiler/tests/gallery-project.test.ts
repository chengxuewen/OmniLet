// HMI gallery demo (Task 0): the single gallery source compiles to both the
// web target and the HMI target with deterministic artifacts and zero
// diagnostics. Existing fixture outputs must stay untouched.
import { createHash } from 'node:crypto'
import { existsSync, mkdtempSync, readdirSync as readdir, readFileSync, rmSync, statSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterAll, describe, expect, it } from 'vitest'
import { compileProject } from '../src/compileProject'

const COMPILER_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const REPO_ROOT = resolve(COMPILER_ROOT, '..')
const GALLERY = join(REPO_ROOT, 'examples', 'hmi-gallery')
const dirs = [
  mkdtempSync(join(tmpdir(), 'omnilet-gallery-a-')),
  mkdtempSync(join(tmpdir(), 'omnilet-gallery-b-')),
]
afterAll(() => dirs.forEach((d) => rmSync(d, { recursive: true, force: true })))

function treeHash(dir: string, rel = ''): string {
  const h = createHash('sha256')
  const walk = (prefix: string, entries: string[]): void => {
    for (const e of entries.sort()) {
      const p = join(dir, prefix, e)
      const st = statSync(p)
      const relPath = prefix === '' ? e : `${prefix}/${e}`
      if (st.isDirectory()) {
        h.update(`D:${relPath}\n`)
        walk(relPath, readdir(p))
      } else {
        h.update(`F:${relPath}:${readFileSync(p).toString('base64')}\n`)
      }
    }
  }
  walk(rel, readdir(dir))
  return h.digest('hex')
}

describe('HMI gallery source dual-target build', () => {
  it('gallery_project_dual_target_artifacts: web and HMI emit expected artifacts with zero diagnostics', async () => {
    const webOut = join(dirs[0]!, 'web')
    const hmiOut = join(dirs[0]!, 'hmi')
    const web = await compileProject({
      root: GALLERY,
      outDir: webOut,
      target: 'web',
      appId: 'dev.omnilet.gallery',
    })
    expect(web.diagnostics).toEqual([])
    expect(web.ok).toBe(true)
    const webArtifacts = web.artifacts
    expect(webArtifacts).toContain('index.html')
    expect(webArtifacts).toContain('pages/index/index.js')
    expect(existsSync(join(webOut, 'index.html'))).toBe(true)
    expect(existsSync(join(webOut, 'pages', 'index', 'index.js'))).toBe(true)
    const webHtml = readFileSync(join(webOut, 'index.html'), 'utf8')
    expect(webHtml).toContain('data-omnilet-canvas-ready="drawHello"')
    expect(webHtml).toContain('data-omnilet-canvas-ready="drawStress"')
    expect(webHtml).toContain('data-canvas-key=')
    const webJs = readFileSync(join(webOut, 'pages', 'index', 'index.js'), 'utf8')
    expect(webJs).toContain('drawPointer')
    expect(webJs).toContain('selectGroupCanvas')

    const hmi = await compileProject({
      root: GALLERY,
      outDir: hmiOut,
      target: 'hmi',
      appId: 'dev.omnilet.gallery',
    })
    expect(hmi.diagnostics).toEqual([])
    expect(hmi.ok).toBe(true)
    expect(hmi.artifacts).toContain('pages/index/index.hmi.js')
    expect(hmi.artifacts).not.toContain('pages/index/index.hmi.bin')
    expect(existsSync(join(hmiOut, 'pages', 'index', 'index.hmi.js'))).toBe(true)
    expect(existsSync(join(hmiOut, 'pages', 'index', 'index.hmi.bin'))).toBe(false)
    const hmiJs = readFileSync(join(hmiOut, 'pages', 'index', 'index.hmi.js'), 'utf8')
    expect(hmiJs).toContain('__omniletCanvasFor')
    expect(hmiJs).toContain('drawStress')
    expect(hmiJs).toContain('selectGroupCanvas')
  })

  it('gallery_project_build_is_deterministic: repeated builds are byte-identical', async () => {
    const webA = join(dirs[1]!, 'web-a')
    const webB = join(dirs[1]!, 'web-b')
    const hmiA = join(dirs[1]!, 'hmi-a')
    const hmiB = join(dirs[1]!, 'hmi-b')
    for (const out of [webA, webB]) {
      const r = await compileProject({ root: GALLERY, outDir: out, target: 'web', appId: 'dev.omnilet.gallery' })
      expect(r.ok).toBe(true)
    }
    for (const out of [hmiA, hmiB]) {
      const r = await compileProject({ root: GALLERY, outDir: out, target: 'hmi', appId: 'dev.omnilet.gallery' })
      expect(r.ok).toBe(true)
    }
    expect(treeHash(webA)).toBe(treeHash(webB))
    expect(treeHash(hmiA)).toBe(treeHash(hmiB))
  })
})
