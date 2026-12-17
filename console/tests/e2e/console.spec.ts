import { expect, test, type Page } from '@playwright/test'
import AxeBuilder from '@axe-core/playwright'

const OPERATOR = process.env.CONSOLE_OPERATOR_USERNAME ?? ''
const OPERATOR_PASSWORD = process.env.CONSOLE_OPERATOR_PASSWORD ?? ''
const REVIEWER = process.env.CONSOLE_REVIEWER_USERNAME ?? ''
const REVIEWER_PASSWORD = process.env.CONSOLE_REVIEWER_PASSWORD ?? ''
const ADMIN = process.env.CONSOLE_ADMIN_USERNAME ?? ''
const ADMIN_PASSWORD = process.env.CONSOLE_ADMIN_PASSWORD ?? ''

test.beforeAll(() => {
  for (const [name, value] of [
    ['CONSOLE_OPERATOR_USERNAME', OPERATOR],
    ['CONSOLE_OPERATOR_PASSWORD', OPERATOR_PASSWORD],
    ['CONSOLE_REVIEWER_USERNAME', REVIEWER],
    ['CONSOLE_REVIEWER_PASSWORD', REVIEWER_PASSWORD],
    ['CONSOLE_ADMIN_USERNAME', ADMIN],
    ['CONSOLE_ADMIN_PASSWORD', ADMIN_PASSWORD],
  ]) {
    if (!value) throw new Error(`${name} is required for console E2E`)
  }
})

async function expectNoSeriousA11y(page: Page): Promise<void> {
  const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze()
  const bad = results.violations.filter((item) => item.impact === 'serious' || item.impact === 'critical')
  expect(bad, JSON.stringify(bad.map((item) => ({ id: item.id, nodes: item.nodes.length })))).toEqual([])
}

async function signIn(page: Page, username: string, password: string): Promise<void> {
  await page.goto('/')
  await page.getByLabel('Username').fill(username)
  await page.getByLabel('Password').fill(password)
  await page.getByRole('button', { name: 'Sign in' }).click()
  await expect(page.getByRole('button', { name: 'Sign out' })).toBeVisible()
}

async function signOut(page: Page): Promise<void> {
  await page.getByRole('button', { name: 'Sign out' }).click()
  await expect(page.getByRole('button', { name: 'Sign in' })).toBeVisible()
}

async function createApp(page: Page, appId: string, name: string): Promise<void> {
  await page.getByLabel('App ID').fill(appId)
  await page.getByLabel('App name').fill(name)
  await page.getByRole('button', { name: 'Create app' }).click()
  await expect(page.getByText(`Created ${appId}`)).toBeVisible()
  await page.getByRole('button', { name: `Open ${appId}` }).click()
  await expect(page.getByRole('heading', { name })).toBeVisible()
}

async function createVersion(page: Page, version: string): Promise<void> {
  await page.getByLabel('Package version').fill(version)
  await page.getByLabel('Package files').setInputFiles([
    { name: 'index.html', mimeType: 'text/html', buffer: Buffer.from(`<h1>${version}</h1>`) },
    {
      name: 'omnilet.manifest.json',
      mimeType: 'application/json',
      buffer: Buffer.from(JSON.stringify({ omniletManifestVersion: 1, capabilities: [] })),
    },
  ])
  await page.getByRole('button', { name: 'Create version' }).click()
  await expect(page.getByText('Version draft created')).toBeVisible()
  await expect(page.getByRole('heading', { name: `Selected version ${version} (draft)` })).toBeVisible()
}

async function submitVersion(page: Page, version: string): Promise<void> {
  await page.getByRole('button', { name: `Version ${version} (draft)` }).click()
  await page.getByRole('button', { name: 'Submit for review' }).click()
  await expect(page.getByText('Submitted for review')).toBeVisible()
}

async function approveAsReviewer(page: Page, appId: string, version: string): Promise<void> {
  await signOut(page)
  await signIn(page, REVIEWER, REVIEWER_PASSWORD)
  await page.getByRole('button', { name: 'Review' }).click()
  await expect(page.getByRole('heading', { name: `${appId} ${version}` })).toBeVisible()
  await page.getByRole('button', { name: `Approve ${appId} ${version}` }).click()
  await expect(page.getByText('Review approved')).toBeVisible()
}

test('login page is accessible, rejects bad credentials, and matches screenshot', async ({ page }) => {
  await page.goto('/')
  await expect(page.getByRole('heading', { name: 'OmniLet Console' })).toBeVisible()
  await expectNoSeriousA11y(page)
  await expect(page).toHaveScreenshot('login.png', { fullPage: true })
  await page.getByLabel('Username').fill(OPERATOR)
  await page.getByLabel('Password').fill('wrong-password')
  await page.getByRole('button', { name: 'Sign in' }).click()
  await expect(page.getByRole('alert')).toContainText('invalid username or password')
  await page.getByLabel('Password').fill(OPERATOR_PASSWORD)
  await page.getByRole('button', { name: 'Sign in' }).click()
  await expect(page.getByRole('button', { name: 'Sign out' })).toBeVisible()
  await expect(page.getByText(`${OPERATOR} (operator)`)).toBeVisible()
  await expectNoSeriousA11y(page)
})

test('operator creates and submits, reviewer approves, operator publishes stable', async ({ page }) => {
  const appId = 'dev.omnilet.ui-main'
  await signIn(page, OPERATOR, OPERATOR_PASSWORD)
  await createApp(page, appId, 'UI Main App')
  await createVersion(page, '0.1.0')
  await submitVersion(page, '0.1.0')
  await approveAsReviewer(page, appId, '0.1.0')
  await signOut(page)
  await signIn(page, OPERATOR, OPERATOR_PASSWORD)
  await page.getByRole('button', { name: `Open ${appId}` }).click()
  await page.getByRole('button', { name: 'Version 0.1.0 (approved)' }).click()
  await page.getByRole('button', { name: 'Publish stable' }).click()
  await expect(page.getByText('Published stable')).toBeVisible()
  await expect(page.getByText(/Stable: 0\.1\.0/)).toBeVisible()
  await expectNoSeriousA11y(page)
  await expect(page).toHaveScreenshot('app-published.png', { fullPage: true })
})

test('review rejection requires a reason and role-gated controls stay hidden', async ({ page }) => {
  const appId = 'dev.omnilet.ui-reject'
  await signIn(page, OPERATOR, OPERATOR_PASSWORD)
  await createApp(page, appId, 'UI Reject App')
  await createVersion(page, '0.1.0')
  await submitVersion(page, '0.1.0')
  await signOut(page)
  await signIn(page, REVIEWER, REVIEWER_PASSWORD)
  await page.getByRole('button', { name: 'Review' }).click()
  await page.getByRole('button', { name: `Reject ${appId} 0.1.0` }).click()
  await expect(page.getByRole('alert')).toContainText('rejection reason is required')
  await page.getByLabel(`Rejection reason for ${appId} 0.1.0`).fill('missing icon')
  await page.getByRole('button', { name: `Reject ${appId} 0.1.0` }).click()
  await expect(page.getByText('Review rejected')).toBeVisible()
  await page.getByRole('button', { name: 'Apps' }).click()
  await expect(page.getByRole('heading', { name: 'Apps' })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Create app' })).toHaveCount(0)
  await expectNoSeriousA11y(page)
  await signOut(page)
  await signIn(page, ADMIN, ADMIN_PASSWORD)
  await expect(page.getByRole('button', { name: 'Key settings' })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Audit' })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Create app' })).toHaveCount(0)
})

test('canary publish, promote, rollback, and disable run through the UI', async ({ page }) => {
  const appId = 'dev.omnilet.ui-canary'
  await signIn(page, OPERATOR, OPERATOR_PASSWORD)
  await createApp(page, appId, 'UI Canary App')
  await createVersion(page, '0.1.0')
  await submitVersion(page, '0.1.0')
  await approveAsReviewer(page, appId, '0.1.0')
  await signOut(page)
  await signIn(page, OPERATOR, OPERATOR_PASSWORD)
  await page.getByRole('button', { name: `Open ${appId}` }).click()
  await page.getByRole('button', { name: 'Version 0.1.0 (approved)' }).click()
  await page.getByRole('button', { name: 'Publish stable' }).click()
  await expect(page.getByText('Published stable')).toBeVisible()

  await createVersion(page, '0.1.1')
  await submitVersion(page, '0.1.1')
  await approveAsReviewer(page, appId, '0.1.1')
  await signOut(page)
  await signIn(page, OPERATOR, OPERATOR_PASSWORD)
  await page.getByRole('button', { name: `Open ${appId}` }).click()
  await page.getByRole('button', { name: 'Version 0.1.1 (approved)' }).click()
  await page.getByLabel('Canary percent').fill('25')
  await page.getByLabel('Canary devices').fill('ui-device')
  await page.getByRole('button', { name: 'Publish canary' }).click()
  await expect(page.getByText('Published canary')).toBeVisible()
  await expect(page.getByText(/Canary: 0\.1\.1 \(25%, devices: ui-device\)/)).toBeVisible()

  await page.getByRole('button', { name: 'Promote canary' }).click()
  await expect(page.getByText('Canary promoted')).toBeVisible()
  await expect(page.getByText(/Stable: 0\.1\.1/)).toBeVisible()
  await page.getByRole('button', { name: 'Rollback' }).click()
  await expect(page.getByText('Rolled back')).toBeVisible()
  await expect(page.getByText(/Stable: 0\.1\.0/)).toBeVisible()
  await page.getByRole('button', { name: 'Version 0.1.1 (published)' }).click()
  await page.getByRole('button', { name: 'Disable version' }).click()
  await expect(page.getByText('Version disabled')).toBeVisible()
})

test('admin manages key settings and reads audit events accessibly', async ({ page }) => {
  await signIn(page, ADMIN, ADMIN_PASSWORD)
  await page.getByRole('button', { name: 'Key settings' }).click()
  await expect(page.getByLabel('Key ID')).toHaveValue('dev-1')
  const signerUrl = await page.getByLabel('Signer URL').inputValue()
  expect(signerUrl).toMatch(/^http:\/\/127\.0\.0\.1:/)
  await page.getByRole('button', { name: 'Save key settings' }).click()
  await expect(page.getByText('Key settings saved')).toBeVisible()
  await expectNoSeriousA11y(page)
  await page.getByRole('button', { name: 'Audit' }).click()
  await expect(page.getByRole('heading', { name: 'Audit events' })).toBeVisible()
  await expect(page.getByRole('cell', { name: 'key.update' }).first()).toBeVisible()
  await expect(page.getByRole('cell', { name: 'version.publish' }).first()).toBeVisible()
})
