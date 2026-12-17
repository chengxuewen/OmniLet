import { defineConfig } from '@playwright/test'

export default defineConfig({
  testDir: 'tests/e2e',
  testMatch: 'console.spec.ts',
  workers: 1,
  fullyParallel: false,
  timeout: 60000,
  expect: {
    toHaveScreenshot: { animations: 'disabled', maxDiffPixelRatio: 0.02 },
  },
  use: {
    headless: true,
    channel: 'chromium',
    baseURL: process.env.CONSOLE_BASE_URL ?? 'http://127.0.0.1:8787',
    viewport: { width: 1280, height: 900 },
    deviceScaleFactor: 1,
    screenshot: 'only-on-failure',
    trace: 'off',
  },
})
