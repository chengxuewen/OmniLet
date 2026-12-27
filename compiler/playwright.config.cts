// Slice-2 Task 9: Playwright config — FIRST browser wiring in this repo
// (devDep @playwright/test pinned exact; chromium installed via
// `playwright install chromium` — proxy-routed, see pitfalls #39/#40 layering).
// testDir = tests/browser/ (its own package.json says commonjs: Playwright 1.52's ESM
// loader path deadlocks under a type:module package — measured 2026-12-14, see the plan's
// evidence note; the .cts config + commonjs subdir keep the runner on its working CJS path); no webServer (each test compiles
// its own package in beforeAll — test-matrix honesty: load the REAL artifact).
import { defineConfig } from '@playwright/test'

export default defineConfig({
  testDir: 'tests/browser',
  testMatch: ['web-behavior.test.ts', 'gallery.spec.ts'],
  // channel 'chromium' = the full build in new-headless mode; the default headless path
  // wants chromium_headless_shell, a separate download this environment does not have.
  use: { headless: true, channel: 'chromium' },
})
