import { defineConfig } from 'vitest/config'

export default defineConfig({
  test: {
    environment: 'node',
    // simulate-based cases opt in per-file via `// @vitest-environment jsdom`
    testTimeout: 20000,
    // web-behavior.test.ts is the Playwright tier (`playwright test`); vitest
    // must not pick it up (its @playwright/test imports + container leg are
    // not vitest-shaped).
    exclude: ['**/node_modules/**', 'tests/web-behavior.test.ts'],
  },
})
