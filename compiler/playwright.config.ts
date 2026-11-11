// Slice-2 Task 9: Playwright config — FIRST browser wiring in this repo
// (devDep @playwright/test pinned exact; chromium installed via
// `playwright install chromium` — proxy-routed, see pitfalls #39/#40 layering).
// testDir = tests/, only the web-behavior spec; no webServer (each test compiles
// its own package in beforeAll — test-matrix honesty: load the REAL artifact).
import { defineConfig } from '@playwright/test'

export default defineConfig({
  testDir: 'tests',
  testMatch: 'web-behavior.test.ts',
  use: { headless: true },
})
