// Track H D2 Task 4 parity scope: roles, nesting, text, and supported static
// style fields (fill/stroke/color/fontSize) are compared. Geometry is verified
// separately by hmi-layout.test.ts literal oracle/D1 numbers; browser runtime
// behavior and events are intentionally NOT compared.
import { createHash } from 'node:crypto'
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, relative, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'
import { compileProject, type CompileOptions, type CompileResult } from './compileProject'
import { snapshotHmiBinary, snapshotWebPackage, type SemNode } from './hmi-semantic'

const COMPILER_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const CARD = join(COMPILER_ROOT, 'tests', 'fixtures', 'semantic-card')
const NESTED = join(COMPILER_ROOT, 'tests', 'fixtures', 'semantic-nested')
const NESTED_BASELINE = join(COMPILER_ROOT, 'tests', 'golden-output', 'semantic-nested-dev')
const SCRUB_ENV = ['RECORD_GOLDEN', 'OMNILET_SIGNING_KEY', 'OMNILET_SIGNING_KEY_ID'] as const
const HMI_ARTIFACTS = [
  'manifest.json',
  'manifest.sig',
  'omnilet.d.ts',
  'omnilet.manifest.json',
  'pages/index/index.hmi.bin',
]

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

function cloneTree(tree: SemNode[]): SemNode[] {
  return JSON.parse(JSON.stringify(tree)) as SemNode[]
}

function findByText(tree: SemNode[], text: string): SemNode | null {
  for (const node of tree) {
    if (node.text === text) return node
    const hit = findByText(node.children, text)
    if (hit) return hit
  }
  return null
}

describe('web-hmi static scene parity', () => {
  it('semantic-card compiles to identical semantic trees and non-vacuous styles', async () => {
    const base = mkdtempSync(join(tmpdir(), 'omnilet-parity-card-'))
    const hmiDir = join(base, 'hmi')
    const webDir = join(base, 'web')
    try {
      const hmi = await compileClean({ root: CARD, outDir: hmiDir, target: 'hmi', appId: 'dev.omnilet.card' })
      const web = await compileClean({ root: CARD, outDir: webDir, target: 'web', appId: 'dev.omnilet.card' })
      expect([...hmi.diagnostics, ...web.diagnostics]).toEqual([])
      expect(hmi.artifacts).toEqual(HMI_ARTIFACTS)
      const hmiBytes = readFileSync(join(hmiDir, 'pages/index/index.hmi.bin'))
      const hmiTree = snapshotHmiBinary(hmiBytes)
      const webTree = snapshotWebPackage(webDir)
      expect(hmiTree).toEqual(webTree)
      const root = hmiTree[0]!
      expect(root.role).toBe('box')
      expect(root.style).toEqual({ fill: '#f0f0f0' })
      const header = root.children.find((c) => c.role === 'box' && c.style?.fill === '#112233')
      expect(header?.style).toEqual({ fill: '#112233', stroke: '#ff0000' })
      const title = findByText(hmiTree, 'Card')
      expect(title).toEqual({ role: 'text', text: 'Card', style: { color: '#ffffff', fontSize: 18 }, children: [] })
      const action = root.children.find((c) => c.role === 'button')
      expect(action?.style).toEqual({ fill: '#3366ff', stroke: '#000000' })
      expect(findByText(hmiTree, 'Go')).toEqual({
        role: 'text',
        text: 'Go',
        style: { color: '#abcdef', fontSize: 16 },
        children: [],
      })
    } finally {
      rmSync(base, { recursive: true, force: true })
    }
  })

  it('semantic-nested parity matches and its HMI package equals the golden baseline', async () => {
    const base = mkdtempSync(join(tmpdir(), 'omnilet-parity-nested-'))
    const hmiDir = join(base, 'hmi')
    const webDir = join(base, 'web')
    try {
      const hmi = await compileClean({ root: NESTED, outDir: hmiDir, target: 'hmi', appId: 'dev.omnilet.nested' })
      const web = await compileClean({ root: NESTED, outDir: webDir, target: 'web', appId: 'dev.omnilet.nested' })
      expect([...hmi.diagnostics, ...web.diagnostics]).toEqual([])
      expect(hmi.artifacts).toEqual(HMI_ARTIFACTS)
      const hmiBytes = readFileSync(join(hmiDir, 'pages/index/index.hmi.bin'))
      const hmiTree = snapshotHmiBinary(hmiBytes)
      const webTree = snapshotWebPackage(webDir)
      expect(hmiTree).toEqual(webTree)
      expect(findByText(hmiTree, 'L')?.style).toEqual({ color: '#ffffff', fontSize: 14 })
      expect(findByText(hmiTree, 'R')?.style).toEqual({ color: '#000000', fontSize: 12 })
      expect(findByText(hmiTree, 'OK')?.style).toEqual({ color: '#ffffff', fontSize: 16 })
      expect(findByText(hmiTree, 'F')?.style).toEqual({ color: '#222222', fontSize: 14 })
      expect(snapshot(hmiDir)).toEqual(snapshot(NESTED_BASELINE))
    } finally {
      rmSync(base, { recursive: true, force: true })
    }
  })

  it('planted-bad text, role, and style mutations fail equality', async () => {
    const base = mkdtempSync(join(tmpdir(), 'omnilet-parity-bad-'))
    const hmiDir = join(base, 'hmi')
    const webDir = join(base, 'web')
    try {
      await compileClean({ root: CARD, outDir: hmiDir, target: 'hmi', appId: 'dev.omnilet.card' })
      await compileClean({ root: CARD, outDir: webDir, target: 'web', appId: 'dev.omnilet.card' })
      const webTree = snapshotWebPackage(webDir)
      const original = snapshotHmiBinary(readFileSync(join(hmiDir, 'pages/index/index.hmi.bin')))

      const badText = cloneTree(original)
      findByText(badText, 'Card')!.text = 'Changed'
      expect(badText).not.toEqual(webTree)

      const badRole = cloneTree(original)
      badRole[0]!.children.find((c) => c.role === 'button')!.role = 'box'
      expect(badRole).not.toEqual(webTree)

      const badFill = cloneTree(original)
      badFill[0]!.style!.fill = '#123456'
      expect(badFill).not.toEqual(webTree)

      const badFont = cloneTree(original)
      findByText(badFont, 'Card')!.style!.fontSize = 99
      expect(badFont).not.toEqual(webTree)
    } finally {
      rmSync(base, { recursive: true, force: true })
    }
  })

  it('standard snapshot reads compiled template and CSS, not fixture sources', async () => {
    const base = mkdtempSync(join(tmpdir(), 'omnilet-parity-source-'))
    const webDir = join(base, 'web')
    try {
      const web = await compileClean({ root: CARD, outDir: webDir, target: 'web', appId: 'dev.omnilet.card' })
      expect(web.diagnostics).toEqual([])
      const original = snapshotWebPackage(webDir)
      const cssPath = join(webDir, 'pages', 'index', 'index.css')
      const css = readFileSync(cssPath, 'utf8')
      writeFileSync(cssPath, css.replace('#112233', '#445566'))
      const changedStyle = snapshotWebPackage(webDir)
      expect(changedStyle).not.toEqual(original)
      expect(changedStyle[0]!.children.some((c) => c.style?.fill === '#445566')).toBe(true)
      const htmlPath = join(webDir, 'index.html')
      const html = readFileSync(htmlPath, 'utf8')
      writeFileSync(htmlPath, html.replace('>Card<', '>Changed<'))
      const changedText = snapshotWebPackage(webDir)
      expect(findByText(changedText, 'Changed')).not.toBeNull()
      expect(findByText(changedText, 'Card')).toBeNull()
    } finally {
      rmSync(base, { recursive: true, force: true })
    }
  })

  it('snapshotHmiBinary rejects malformed binaries', () => {
    const good = Buffer.from(
      readFileSync(join(COMPILER_ROOT, 'tests', 'golden-output', 'hmi-static-card-dev', 'pages', 'index', 'index.hmi.bin')),
    )
    expect(snapshotHmiBinary(good).length).toBe(1)
    const badVersion = Buffer.from(good)
    badVersion.writeUInt16LE(1, 4)
    expect(() => snapshotHmiBinary(badVersion)).toThrow(/version 2/)
    expect(() => snapshotHmiBinary(good.subarray(0, Math.floor(good.length / 2)))).toThrow()

    const tag9InV2 = Buffer.alloc(18 + 4)
    tag9InV2.write('OMDL', 0, 'ascii')
    tag9InV2.writeUInt16LE(2, 4)
    tag9InV2.writeUInt32LE(8, 6)
    tag9InV2.writeUInt32LE(8, 10)
    tag9InV2.writeUInt32LE(1, 14)
    tag9InV2[18] = 9
    expect(() => snapshotHmiBinary(tag9InV2)).toThrow(/version 3/)

    const badFont = Buffer.alloc(18 + 1 + 16 + 4 + 4 + 4 + 4 + 1 + 4)
    badFont.write('OMDL', 0, 'ascii')
    badFont.writeUInt16LE(3, 4)
    badFont.writeUInt32LE(8, 6)
    badFont.writeUInt32LE(8, 10)
    badFont.writeUInt32LE(1, 14)
    let at = 18
    badFont[at++] = 9
    at += 16
    badFont[at + 3] = 255
    at += 4 + 4
    badFont.writeUInt32LE(1, at)
    at += 4
    badFont[at++] = 0x20
    badFont.writeUInt32LE(1, at)
    at += 4
    badFont[at] = 0x41
    expect(() => snapshotHmiBinary(badFont)).toThrow(/font id/)

    const badText = Buffer.alloc(18 + 1 + 16 + 4 + 4 + 4 + 1 + 4 + 2)
    badText.write('OMDL', 0, 'ascii')
    badText.writeUInt16LE(3, 4)
    badText.writeUInt32LE(8, 6)
    badText.writeUInt32LE(8, 10)
    badText.writeUInt32LE(1, 14)
    at = 18
    badText[at++] = 9
    at += 16
    badText[at + 3] = 255
    at += 4 + 4
    badText.writeUInt32LE(1, at)
    at += 4
    badText[at++] = 0x61
    badText.writeUInt32LE(1, at)
    at += 4
    badText[at] = 0x00
    expect(() => snapshotHmiBinary(badText)).toThrow(/text/)

    const orphan = Buffer.alloc(18 + 4 + 4 + 1)
    orphan.write('OMDL', 0, 'ascii')
    orphan.writeUInt16LE(2, 4)
    orphan.writeUInt32LE(8, 6)
    orphan.writeUInt32LE(8, 10)
    orphan.writeUInt32LE(1, 14)
    orphan[18] = 7
    expect(() => snapshotHmiBinary(orphan)).toThrow(/unbalanced/)
  })
})
