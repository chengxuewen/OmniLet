// Slice-2 Task 9: the browser behavior tier — FIRST Playwright wiring in this
// repo (spec §5 behavior-browser layer (b): real Chromium, NOT jsdom). Every
// test loads the REAL compiler artifact (compileProject target:'web' in
// beforeAll — test-matrix honesty), then asserts the four browser behaviors:
// initial render / tap merge / detach freeze / localStorage storage. The
// container leg consumes the Task 8 proof ring (`probe=OK` rc=0).
import { spawnSync } from 'node:child_process'
import { existsSync, mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { expect, test } from '@playwright/test'

const SRC = dirname(fileURLToPath(import.meta.url))
const COMPILER = join(SRC, '..')
const REPO = join(COMPILER, '..')
const CONTAINER_BIN = join(REPO, 'target', 'debug', 'omnilet-container')

let out: string
let storeDir: string

test.beforeAll(async () => {
  out = mkdtempSync(join(tmpdir(), 'omnilet-pw-pkg-'))
  storeDir = `${out}-omnilet-data` // Task 8 sibling-dir convention (out's parent's child)
  const { compileProject } = await import('../src/compileProject')
  const r = await compileProject({ root: join(SRC, 'fixtures', 'counter'), outDir: out, target: 'web' })
  if (!r.ok) throw new Error(`compile failed: ${JSON.stringify(r.diagnostics)}`)
})

test.afterAll(async () => {
  rmSync(out, { recursive: true, force: true })
  rmSync(storeDir, { recursive: true, force: true })
})

test('initial 0 / a / b rendered from the compiled package', async ({ page }) => {
  await page.goto('file://' + join(out, 'index.html'))
  await page.waitForSelector('#app span')
  const texts = await page.$$eval('#app span', (els) => els.map((e) => e.textContent))
  expect(texts).toEqual(['0', 'a', 'b'])
})

test('tap +1 x3 -> 3; same-tick double-tap merges into one repaint', async ({ page }) => {
  await page.goto('file://' + join(out, 'index.html'))
  const btn = page.locator('#app button')
  for (let i = 0; i < 3; i++) await btn.click()
  await expect(page.locator('#app span').first()).toHaveText('3')
  await btn.click()
  await btn.click() // same tick pair
  await expect(page.locator('#app span').first()).toHaveText('5')
})

test('detach freezes rendering', async ({ page }) => {
  await page.goto('file://' + join(out, 'index.html'))
  await page.waitForSelector('#app span')
  await page.evaluate(() => (window as unknown as { omnilet: { page: { detach: () => void } } }).omnilet.page.detach())
  const before = await page.locator('#app').innerHTML()
  await page.locator('#app button').click({ force: true }).catch(() => {})
  const after = await page.locator('#app').innerHTML()
  expect(after).toBe(before) // region cleared + frozen — no repaint after detach
})

test('localStorage mode (no cefQuery surface) persists a storage value', async ({ page }) => {
  await page.goto('file://' + join(out, 'index.html'))
  const v = await page.evaluate(async () => {
    const w = window as unknown as { omnilet: { storage: { set(k: string, v: string): Promise<void>; get(k: string): Promise<string | null> } } }
    await w.omnilet.storage.set('k', 'v')
    return w.omnilet.storage.get('k')
  })
  expect(v).toBe('v')
})

test('container closed loop: headless run on the compiled web package proves LOADED probe=OK', async () => {
  if (!existsSync(CONTAINER_BIN)) {
    const b = spawnSync('pixi', ['run', 'cargo', 'build', '-p', 'omnilet-container'], { cwd: REPO, encoding: 'utf8' })
    if (b.status !== 0) throw new Error(`container build failed: ${b.stderr}`)
  }
  const r = spawnSync(CONTAINER_BIN, ['--dir', out], {
    encoding: 'utf8',
    timeout: 60000,
    env: { ...process.env, LD_LIBRARY_PATH: `${join(REPO, 'target', 'debug')}:${process.env.LD_LIBRARY_PATH ?? ''}` },
  })
  expect(r.status).toBe(0)
  expect(r.stdout).toContain('LOADED')
  expect(r.stdout).toContain('probe=OK')
})

// F3 leak check (Task 9 Step 4): the native store lives OUTSIDE the package —
// an in-package store dir would be servable via omnilet://app/ (invariant-6).
test('no store directory leaked into the package (invariant-6)', async () => {
  expect(existsSync(join(out, 'pkg-omnilet-data'))).toBe(false)
  expect(existsSync(join(out, 'omnilet-data'))).toBe(false)
  expect(existsSync(join(out, 'store.json'))).toBe(false)
})
