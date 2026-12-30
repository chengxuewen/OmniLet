// Dump the compiled gallery web layout tree for all 15 sections (two groups) and 10 interactive states
// using real Chromium. Used by scripts/gallery_parity.py.
import { mkdirSync } from 'node:fs'
import { chromium } from '@playwright/test'

const webDir = process.argv[2]
let shotsDir = null
let statesDir = null
if (!webDir) {
  console.error('usage: node compiler/tests/browser/gallery_web_layout.mjs <web-dir> [--shots-dir <dir>] [--states-dir <dir>]')
  process.exit(2)
}
for (let index = 3; index < process.argv.length; index += 2) {
  const flag = process.argv[index]
  const value = process.argv[index + 1]
  if (!value) {
    console.error(`missing value for ${flag ?? 'argument'}`)
    process.exit(2)
  }
  if (flag === '--shots-dir') shotsDir = value
  else if (flag === '--states-dir') statesDir = value
  else {
    console.error(`unknown argument ${flag}`)
    process.exit(2)
  }
}
if (shotsDir) mkdirSync(shotsDir, { recursive: true })
if (statesDir) mkdirSync(statesDir, { recursive: true })

const functionalSections = [
  ['Layout', 'layout'],
  ['Text', 'text'],
  ['Buttons', 'buttons'],
  ['Lists', 'lists'],
  ['State', 'state'],
  ['Input', 'input'],
  ['Updates', 'updates'],
]
const canvasSections = [
  ['Hello', 'hello'],
  ['Colors', 'colors'],
  ['Paths', 'paths'],
  ['Transform', 'transform'],
  ['Font', 'font'],
  ['Align', 'align'],
  ['Stress', 'stress'],
  ['Pointer', 'pointer'],
]
const sections = [
  ...functionalSections.map(([label, name]) => ['Func', label, name]),
  ...canvasSections.map(([label, name]) => ['Canvas', label, name]),
]

async function selectSection(page, group, label, name) {
  await page.getByRole('button', { name: group, exact: true }).click()
  await page.getByRole('button', { name: label, exact: true }).click()
  await page.waitForFunction(
    (expected) =>
      document.querySelector('.omnilet-heading')?.textContent?.trim() ===
      `Gallery section: ${expected}`,
    name,
  )
}

async function waitForLeaves(page, markers, absent) {
  await page.waitForFunction(
    ({ markers, absent }) => {
      const leaves = Array.from(document.querySelectorAll('.omnilet-root *'))
        .filter((el) => el.children.length === 0)
        .map((el) => (el.textContent ?? '').trim())
      return (
        markers.every((marker) => leaves.includes(marker)) &&
        absent.every((text) => !leaves.includes(text))
      )
    },
    { markers, absent },
  )
}

async function dumpTree(page) {
  return page.evaluate(() => {
    const root = document.querySelector('.omnilet-root')
    const dump = (el) => {
      const rect = el.getBoundingClientRect()
      const style = getComputedStyle(el)
      const children = Array.from(el.children)
      const tag = el.tagName.toLowerCase()
      const role = tag === 'button' ? 'button' : tag === 'input' ? 'input' : tag === 'span' ? 'text' : tag === 'canvas' ? 'canvas' : 'box'
      const leafText =
        children.length === 0 && role !== 'input' && role !== 'canvas' ? (el.textContent ?? '').trim() : null
      const hasText = leafText !== null || role === 'input'
      const textRect =
        leafText !== null && leafText !== ''
          ? (() => {
              const pl = parseFloat(style.paddingLeft)
              const pr = parseFloat(style.paddingRight)
              const pt = parseFloat(style.paddingTop)
              const pb = parseFloat(style.paddingBottom)
              return [
                Math.round(rect.x + pl),
                Math.round(rect.y + pt),
                Math.round(rect.width - pl - pr),
                Math.round(rect.height - pt - pb),
              ]
            })()
          : null
      const hexColor = (value) => {
        const m = /rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([0-9.]+))?\)/.exec(value)
        if (!m) return null
        if (m[4] !== undefined && Number(m[4]) === 0) return null
        const hex = (n) => Number(n).toString(16).padStart(2, '0')
        return `#${hex(m[1])}${hex(m[2])}${hex(m[3])}`
      }
      const border = (() => {
        const shadow = style.boxShadow
        if (!shadow || shadow === 'none') return { color: null, width: null }
        const cm = /rgba?\([^)]*\)/.exec(shadow)
        const wm = /0px 0px 0px (\d+)px/.exec(shadow)
        if (!cm || !wm) return { color: null, width: null }
        const color = hexColor(cm[0])
        const width = Number(wm[1])
        if (!color || width <= 0) return { color: null, width: null }
        return { color, width }
      })()
      const outline = (() => {
        if (style.outlineStyle === 'none') return { width: 0, color: null }
        const width = Math.round(parseFloat(style.outlineWidth))
        if (!Number.isFinite(width) || width <= 0) return { width: 0, color: null }
        return { width, color: hexColor(style.outlineColor) }
      })()
      return {
        role,
        text: leafText === '' ? null : leafText,
        rect: [
          Math.round(rect.x),
          Math.round(rect.y),
          Math.round(rect.width),
          Math.round(rect.height),
        ],
        text_rect: textRect,
        background: hexColor(style.backgroundColor),
        border_color: border.color,
        border_width: border.width,
        outline_width: outline.width,
        outline_color: outline.color,
        text_color: hasText ? hexColor(style.color) : null,
        font_size: hasText ? Math.round(parseFloat(style.fontSize)) : null,
        children: children.map(dump),
      }
    }
    return dump(root)
  })
}

const states = [
  {
    name: 'buttons-increment',
    markers: ['Count: 1', 'Echo: increment'],
    absent: [],
    run: async (page) => {
      await selectSection(page, 'Func', 'Buttons', 'buttons')
      await page.getByRole('button', { name: 'Increment', exact: true }).click()
    },
  },
  {
    name: 'buttons-echo',
    markers: ['Echo: tapped'],
    absent: [],
    run: async (page) => {
      await selectSection(page, 'Func', 'Buttons', 'buttons')
      await page.getByRole('button', { name: 'Echo tap', exact: true }).click()
    },
  },
  {
    name: 'buttons-reset',
    markers: ['Count: 0', 'Echo: reset'],
    absent: [],
    run: async (page) => {
      await selectSection(page, 'Func', 'Buttons', 'buttons')
      await page.getByRole('button', { name: 'Increment', exact: true }).click()
      await page.getByRole('button', { name: 'Reset', exact: true }).click()
    },
  },
  {
    name: 'lists-add-toggle',
    markers: ['Item 3', 'Items: 3'],
    absent: ['Conditional panel visible'],
    run: async (page) => {
      await selectSection(page, 'Func', 'Lists', 'lists')
      await page.getByRole('button', { name: 'Add item', exact: true }).click()
      await page.getByRole('button', { name: 'Toggle panel', exact: true }).click()
    },
  },
  {
    name: 'state-reactive-ref',
    markers: ['Reactive count: 1', 'Ref counter: 8', 'Computed doubled: 2', 'Watch log: 0 -> 1'],
    absent: [],
    run: async (page) => {
      await selectSection(page, 'Func', 'State', 'state')
      await page.getByRole('button', { name: 'Reactive +1', exact: true }).click()
      await page.getByRole('button', { name: 'Ref +1', exact: true }).click()
    },
  },
  {
    name: 'state-reset',
    markers: ['Reactive count: 0', 'Ref counter: 0', 'Computed doubled: 0', 'Watch log: 1 -> 0'],
    absent: [],
    run: async (page) => {
      await selectSection(page, 'Func', 'State', 'state')
      await page.getByRole('button', { name: 'Reactive +1', exact: true }).click()
      await page.getByRole('button', { name: 'Ref +1', exact: true }).click()
      await page.getByRole('button', { name: 'Reset', exact: true }).click()
    },
  },
  {
    name: 'input-focused',
    markers: ['Counts: 0/0/1/0'],
    absent: [],
    run: async (page) => {
      await selectSection(page, 'Func', 'Input', 'input')
      await page.getByPlaceholder('First field').click()
    },
  },
  {
    name: 'input-edited',
    markers: ['Echo: blur=Hi', 'Counts: 1/1/1/1'],
    absent: [],
    run: async (page) => {
      await selectSection(page, 'Func', 'Input', 'input')
      const first = page.getByPlaceholder('First field')
      await first.click()
      await first.fill('Hi')
      await first.press('Enter')
      await first.blur()
    },
  },
  {
    name: 'updates-tick',
    markers: ['Updates: 1', 'Partial update note: tick 1'],
    absent: [],
    run: async (page) => {
      await selectSection(page, 'Func', 'Updates', 'updates')
      await page.getByRole('button', { name: 'Tick update', exact: true }).click()
    },
  },
  {
    name: 'updates-reset',
    markers: ['Updates: 0', 'Partial update note: reset'],
    absent: [],
    run: async (page) => {
      await selectSection(page, 'Func', 'Updates', 'updates')
      await page.getByRole('button', { name: 'Tick update', exact: true }).click()
      await page.getByRole('button', { name: 'Reset updates', exact: true }).click()
    },
  },
]

const browser = await chromium.launch({ headless: true, channel: 'chromium' })
try {
  const page = await browser.newPage({ viewport: { width: 1024, height: 712 }, deviceScaleFactor: 1 })
  await page.goto(`file://${webDir}/index.html`)
  await page.waitForSelector('#app .omnilet-root')
  const sectionResult = []
  for (const [group, label, name] of sections) {
    await selectSection(page, group, label, name)
    if (shotsDir) {
      await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))))
      await page.screenshot({ path: `${shotsDir}/${name}.png` })
    }
    sectionResult.push({ section: name, tree: await dumpTree(page) })
  }
  const stateResult = []
  for (const state of states) {
    await page.goto(`file://${webDir}/index.html`)
    await page.waitForSelector('#app .omnilet-root')
    await state.run(page)
    await waitForLeaves(page, state.markers, state.absent)
    await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    if (statesDir) {
      await page.screenshot({
        path: `${statesDir}/${state.name}.png`,
        animations: 'disabled',
        caret: 'hide',
      })
    }
    stateResult.push({ state: state.name, tree: await dumpTree(page) })
  }
  process.stdout.write(JSON.stringify({ sections: sectionResult, states: stateResult }))
} finally {
  await browser.close()
}
