// HMI gallery demo (Task 1): real Chromium checks of the compiled web package.
import { spawnSync } from 'node:child_process'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { expect, test } from '@playwright/test'

const SRC = __dirname
const COMPILER = join(SRC, '..', '..')
const REPO = join(COMPILER, '..')
let out: string

test.beforeAll(async () => {
  out = mkdtempSync(join(tmpdir(), 'omnilet-gallery-pw-'))
  const r = spawnSync(
    'pixi',
    [
      'run',
      'pnpm',
      '--dir',
      'compiler',
      'exec',
      'tsx',
      'src/cli.ts',
      '--dir',
      join(REPO, 'examples', 'hmi-gallery'),
      '--out',
      out,
      '--target',
      'web',
      '--app-id',
      'dev.omnilet.gallery',
    ],
    { cwd: REPO, encoding: 'utf8' },
  )
  if (r.status !== 0) throw new Error(`compile failed: ${r.stdout ?? ''}${r.stderr ?? ''}`)
})

test.afterAll(async () => {
  rmSync(out, { recursive: true, force: true })
})

test('gallery web sections and input', async ({ page }) => {
  await page.goto('file://' + join(out, 'index.html'))
  await expect(page.getByText('Gallery section: layout')).toBeVisible()
  await expect(page.getByText('Row box A')).toBeVisible()

  await page.getByRole('button', { name: 'Text', exact: true }).click()
  await expect(page.getByText('Gallery section: text')).toBeVisible()
  await expect(page.getByText('ASCII 12345 and CJK')).toBeVisible()

  await page.getByRole('button', { name: 'Buttons', exact: true }).click()
  await page.getByRole('button', { name: 'Increment', exact: true }).click()
  await page.getByRole('button', { name: 'Increment', exact: true }).click()
  await expect(page.getByText('Count: 2')).toBeVisible()
  await page.getByRole('button', { name: 'Echo tap', exact: true }).click()
  await expect(page.getByText('Echo: tapped')).toBeVisible()

  await page.getByRole('button', { name: 'Lists', exact: true }).click()
  await expect(page.getByText('Conditional panel visible')).toBeVisible()
  await page.getByRole('button', { name: 'Add item', exact: true }).click()
  await expect(page.getByText('Item 3')).toBeVisible()
  await expect(page.getByText('Items: 3')).toBeVisible()
  await page.getByRole('button', { name: 'Remove', exact: true }).first().click()
  await expect(page.getByText('Item 3')).toBeHidden()
  await page.getByRole('button', { name: 'Toggle panel', exact: true }).click()
  await expect(page.getByText('Conditional panel visible')).toBeHidden()

  await page.getByRole('button', { name: 'State', exact: true }).click()
  await page.getByRole('button', { name: 'Reactive +1', exact: true }).click()
  await expect(page.getByText('Reactive count: 1')).toBeVisible()
  await expect(page.getByText('Computed doubled: 2')).toBeVisible()
  await expect(page.getByText('Watch log: 0 -> 1')).toBeVisible()
  await page.getByRole('button', { name: 'Ref +1', exact: true }).click()
  await expect(page.getByText('Ref counter: 8')).toBeVisible()

  await page.getByRole('button', { name: 'Input', exact: true }).click()
  const first = page.getByPlaceholder('First field')
  await first.click()
  await first.fill('Hi')
  await expect(page.getByText('Echo: input=Hi')).toBeVisible()
  await first.press('Enter')
  await expect(page.getByText('Echo: confirm=Hi')).toBeVisible()
  const second = page.getByPlaceholder('Second field')
  await second.click()
  await second.fill('Yo')
  await expect(page.getByText('Echo: input=Yo')).toBeVisible()
  await second.blur()
  await expect(page.getByText('Echo: blur=Yo')).toBeVisible()

  await page.getByRole('button', { name: 'Updates', exact: true }).click()
  await page.getByRole('button', { name: 'Tick update', exact: true }).click()
  await expect(page.getByText('Updates: 1')).toBeVisible()
  await expect(page.getByText('Partial update note: tick 1')).toBeVisible()
})
