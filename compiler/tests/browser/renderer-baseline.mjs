// A1 (D51/Adjudication 1) baseline helper: resolve the pinned Playwright
// Chromium executable + version for scripts/renderer_benchmark.py.
// Python launches the resolved executable windowed under the same Xvfb display
// and measures it over CDP so both legs use identical process-tree RSS and rAF
// measurement code.
import { createRequire } from 'node:module'
import { execFileSync } from 'node:child_process'
import { existsSync } from 'node:fs'

const require = createRequire(import.meta.url)
const { chromium } = require('@playwright/test')

const executablePath = chromium.executablePath()
if (!executablePath || !existsSync(executablePath)) {
  console.error(`PLAYWRIGHT_CHROMIUM_MISSING: ${executablePath || 'empty path'}`)
  process.exit(3)
}
let version = 'unknown'
try {
  const out = execFileSync(executablePath, ['--version'], { encoding: 'utf8', timeout: 15000 })
  version = out.trim().split(/\s+/).slice(-1)[0] || out.trim()
} catch {
  // Version probe is best-effort; the path is still reported for the harness.
}
process.stdout.write(JSON.stringify({ executablePath, version }) + '\n')
