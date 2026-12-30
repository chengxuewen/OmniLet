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

test('gallery web reset and box geometry match the native layout contract', async ({ page }) => {
  await page.setViewportSize({ width: 1024, height: 712 })
  await page.goto('file://' + join(out, 'index.html'))
  await expect(page.getByText('Gallery section: layout')).toBeVisible()
  const data = await page.evaluate(() => {
    const rect = (sel: string) => {
      const el = document.querySelector(sel)
      if (!el) return null
      const r = el.getBoundingClientRect()
      return [Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)]
    }
    const style = (sel: string) => {
      const el = document.querySelector(sel)
      return el ? getComputedStyle(el) : null
    }
    return {
      bodyMargin: getComputedStyle(document.body).margin,
      bodyOverflow: getComputedStyle(document.body).overflow,
      boxSizing: style('.omnilet-section')?.boxSizing,
      buttonBorder: style('.omnilet-menu-btn')?.borderTopWidth,
      fontFamily: getComputedStyle(document.body).fontFamily,
      root: rect('.omnilet-root'),
      menu: rect('.omnilet-menu'),
      section: rect('.omnilet-section'),
      boxA: rect('.omnilet-box-a'),
      boxB: rect('.omnilet-box-b'),
      scroll: [document.documentElement.scrollWidth, document.documentElement.scrollHeight],
    }
  })
  expect(data.bodyMargin).toBe('0px')
  expect(data.bodyOverflow).toBe('hidden')
  expect(data.boxSizing).toBe('border-box')
  expect(data.buttonBorder).toBe('0px')
  expect(data.fontFamily).toContain('Noto Sans CJK SC')
  expect(data.root).toEqual([0, 0, 1024, 712])
  expect(data.menu).toEqual([0, 0, 180, 712])
  expect(data.section).toEqual([200, 62, 804, 630])
  expect(data.boxA).toEqual([222, 84, 374, 90])
  expect(data.boxB).toEqual([608, 84, 374, 90])
  expect(data.scroll).toEqual([1024, 712])
})


test('gallery web canvas group draws pages and handles pointer and animation', async ({ page }) => {
  await page.setViewportSize({ width: 1024, height: 712 })
  await page.goto('file://' + join(out, 'index.html'))
  await expect(page.getByText('Gallery section: layout')).toBeVisible()
  await page.getByRole('button', { name: 'Canvas', exact: true }).click()
  await expect(page.getByText('Gallery section: hello')).toBeVisible()
  const digest = () =>
    page.evaluate(() => {
      const canvas = document.querySelector('canvas')
      if (!canvas) return null
      const ctx = canvas.getContext('2d')
      if (!ctx) return null
      const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data
      let hash = 2166136261
      let nonUniform = 0
      const first = [data[0], data[1], data[2], data[3]]
      for (let i = 0; i < data.length; i += 4) {
        hash = Math.imul(hash ^ data[i], 16777619) >>> 0
        if (nonUniform < 4 && (data[i] !== first[0] || data[i + 1] !== first[1] || data[i + 2] !== first[2])) nonUniform++
      }
      return { hash, nonUniform }
    })
  const canvasPages = [
    ['Hello', 'hello', 'Canvas hello: gradient circle and HELLO CANVAS text'],
    ['Colors', 'colors', 'Canvas colors: solid alpha and linear radial gradients'],
    ['Paths', 'paths', 'Canvas paths: arcs ellipses roundRect bezier and dashes'],
    ['Transform', 'transform', 'Canvas transform: static transforms clips and animation'],
    ['Font', 'font', 'Canvas font: regular bold fill stroke and letter spacing'],
    ['Align', 'align', 'Canvas align: left center right baselines and manual wrap'],
    ['Stress', 'stress', 'Canvas stress: ruler circles lines bars flower'],
    ['Pointer', 'pointer', 'Canvas pointer: hover press drag boxes'],
  ]
  let previous = 0
  for (const [label, name, marker] of canvasPages) {
    await page.getByRole('button', { name: label, exact: true }).click()
    await expect(page.getByText(`Gallery section: ${name}`)).toBeVisible()
    await expect(page.getByText(marker)).toBeVisible()
    const frame = await digest()
    expect(frame).not.toBeNull()
    expect(frame!.nonUniform).toBeGreaterThan(0)
    expect(frame!.hash).not.toBe(previous)
    previous = frame!.hash
  }
  await page.getByRole('button', { name: 'Hello', exact: true }).click()
  await expect(page.getByText('Gallery section: hello')).toBeVisible()
  const first = await digest()
  await page.getByRole('button', { name: 'Font', exact: true }).click()
  await page.getByRole('button', { name: 'Align', exact: true }).click()
  const second = await digest()
  expect(second).not.toEqual(first)
  await page.getByRole('button', { name: 'Stress', exact: true }).click()
  const hud = page.locator('.omnilet-hud-line')
  await expect(hud).toHaveText('HUD idle')
  const stressBefore = await digest()
  await page.getByRole('button', { name: 'Shapes', exact: true }).click()
  await expect.poll(async () => (await digest())!.hash).not.toBe(stressBefore!.hash)
  const marked = await page.evaluate(() => {
    const canvas = document.querySelector('canvas') as (HTMLCanvasElement & { __hudMarker?: string }) | null
    if (!canvas) return false
    canvas.__hudMarker = 'keep'
    return true
  })
  expect(marked).toBe(true)
  await page.getByRole('button', { name: 'Animate', exact: true }).click()
  await expect.poll(async () => (await hud.textContent()) ?? '', { timeout: 4000 }).toMatch(
    /^HUD web\/browser 760x320@1 FPS /,
  )
  const hudText = (await hud.textContent()) ?? ''
  expect(hudText).toContain('render n/a')
  expect(hudText).toContain('raster n/a')
  expect(
    await page.evaluate(
      () => (document.querySelector('canvas') as (HTMLCanvasElement & { __hudMarker?: string }) | null)?.__hudMarker === 'keep',
    ),
  ).toBe(true)
  const tracked = await page.evaluate(() => {
    const g = globalThis as unknown as {
      __omniletGetPerfMetrics?: () => { active: boolean; frames: number; width: number; height: number; renderMsP50: number | null }
      __omniletResetPerfMetrics?: () => void
    }
    const before = g.__omniletGetPerfMetrics?.()
    g.__omniletResetPerfMetrics?.()
    const after = g.__omniletGetPerfMetrics?.()
    return { before, after }
  })
  expect(tracked.before?.active).toBe(true)
  expect(tracked.before?.frames).toBeGreaterThan(0)
  expect(tracked.before?.width).toBe(760)
  expect(tracked.before?.height).toBe(320)
  expect(tracked.before?.renderMsP50).toBeNull()
  expect(tracked.after?.frames).toBe(0)
  expect(tracked.after?.active).toBe(false)
  await page.getByRole('button', { name: 'Animate', exact: true }).click()
  await expect(hud).toHaveText('HUD idle')
  await page.getByRole('button', { name: 'HUD', exact: true }).click()
  await expect(hud).toHaveText('HUD off')
  await page.getByRole('button', { name: 'HUD', exact: true }).click()
  await expect(hud).toHaveText('HUD idle')
  await page.getByRole('button', { name: 'Transform', exact: true }).click()
  const transformBefore = await digest()
  await page.getByRole('button', { name: 'Animate', exact: true }).click()
  await expect.poll(async () => (await digest())!.hash, { timeout: 3000 }).not.toBe(transformBefore!.hash)
  await page.getByRole('button', { name: 'Animate', exact: true }).click()
  await page.getByRole('button', { name: 'Pointer', exact: true }).click()
  await expect(page.getByText('Pointer: idle')).toBeVisible()
  const box = await page.locator('canvas').boundingBox()
  expect(box).not.toBeNull()
  await page.mouse.move(box!.x + box!.width * 0.2, box!.y + box!.height * 0.4)
  await expect(page.getByText('Pointer: move')).toBeVisible()
  await page.mouse.down()
  await expect(page.getByText('Pointer: down')).toBeVisible()
  await page.mouse.move(box!.x + box!.width * 0.3, box!.y + box!.height * 0.5)
  await expect(page.getByText('Pointer: drag')).toBeVisible()
  await page.mouse.up()
  await expect(page.getByText('Pointer: up')).toBeVisible()
})
