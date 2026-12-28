// Dump the compiled gallery web layout tree for all 7 sections as JSON using real Chromium.
// Used by scripts/gallery_parity.py.
import { mkdirSync } from 'node:fs'
import { chromium } from '@playwright/test'

const webDir = process.argv[2]
let shotsDir = null
if (process.argv[3] === '--shots-dir') shotsDir = process.argv[4]
if (!webDir) {
  console.error('usage: node compiler/tests/browser/gallery_web_layout.mjs <web-dir> [--shots-dir <dir>]')
  process.exit(2)
}
if (shotsDir) mkdirSync(shotsDir, { recursive: true })

const sections = [
  ['Layout', 'layout'],
  ['Text', 'text'],
  ['Buttons', 'buttons'],
  ['Lists', 'lists'],
  ['State', 'state'],
  ['Input', 'input'],
  ['Updates', 'updates'],
]

const browser = await chromium.launch({ headless: true, channel: 'chromium' })
try {
  const page = await browser.newPage({ viewport: { width: 1024, height: 712 }, deviceScaleFactor: 1 })
  await page.goto(`file://${webDir}/index.html`)
  await page.waitForSelector('#app .omnilet-root')
  const result = []
  for (const [label, name] of sections) {
    await page.getByRole('button', { name: label, exact: true }).click()
    await page.waitForFunction(
      (expected) =>
        document.querySelector('.omnilet-heading')?.textContent?.trim() ===
        `Gallery section: ${expected}`,
      name,
    )
    if (shotsDir) {
      await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))))
      await page.screenshot({ path: `${shotsDir}/${name}.png` })
    }
    const tree = await page.evaluate(() => {
      const root = document.querySelector('.omnilet-root')
      const dump = (el) => {
        const rect = el.getBoundingClientRect()
        const style = getComputedStyle(el)
        const children = Array.from(el.children)
        const tag = el.tagName.toLowerCase()
        const role = tag === 'button' ? 'button' : tag === 'input' ? 'input' : tag === 'span' ? 'text' : 'box'
        const leafText =
          children.length === 0 && role !== 'input' ? (el.textContent ?? '').trim() : null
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
          text_color: hasText ? hexColor(style.color) : null,
          font_size: hasText ? Math.round(parseFloat(style.fontSize)) : null,
          children: children.map(dump),
        }
      }
      return dump(root)
    })
    result.push({ section: name, tree })
  }
  process.stdout.write(JSON.stringify(result))
} finally {
  await browser.close()
}
