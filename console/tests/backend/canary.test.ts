import { createPublicKey, verify } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { Hono } from 'hono'
import type { AppEnv } from '../../src/backend/app'
import { bucketDevice, selectRelease } from '../../src/backend/release'
import { authHeaders } from '../helpers/http'
import { createTestConsole, loginAs, packageFiles, type TestConsole } from '../helpers/domain'

let ctx: TestConsole
let app: Hono<AppEnv>
let operator: { cookie: string; csrfToken: string }
let reviewer: { cookie: string; csrfToken: string }
let admin: { cookie: string; csrfToken: string }

const PUBLIC_PEM = fileURLToPath(new URL('../../../packages/keys/dev-1.public.pem', import.meta.url))

beforeAll(async () => {
  ctx = await createTestConsole()
  app = ctx.app
  operator = await loginAs(app, 'operator')
  reviewer = await loginAs(app, 'reviewer')
  admin = await loginAs(app, 'admin')
})

afterAll(async () => {
  await ctx.cleanup()
})

async function api(
  method: string,
  path: string,
  actor: { cookie: string; csrfToken: string },
  body?: unknown,
): Promise<{ status: number; body: Record<string, unknown> }> {
  const res = await app.request(path, {
    method,
    headers: {
      ...authHeaders(actor.cookie, actor.csrfToken),
      ...(body === undefined ? {} : { 'content-type': 'application/json' }),
    },
    ...(body === undefined ? {} : { body: JSON.stringify(body) }),
  })
  return { status: res.status, body: (await res.json()) as Record<string, unknown> }
}

async function approvedVersion(appId: string, version: string, html: string): Promise<void> {
  const created = await api('POST', `/api/apps/${appId}/versions`, operator, {
    packageVersion: version,
    files: packageFiles(html),
  })
  expect(created.status).toBe(201)
  const submitted = await api('POST', `/api/apps/${appId}/versions/${version}/submit`, operator)
  expect(submitted.status).toBe(200)
  const approved = await api('POST', `/api/reviews/${Number(submitted.body.reviewId)}/approve`, reviewer)
  expect(approved.status).toBe(200)
}

describe('deterministic canary and release pointers', () => {
  it('buckets deterministically and selects stable when device id is absent', () => {
    const a = bucketDevice('dev.app', '1.0.0', 'device-42')
    expect(a).toBe(bucketDevice('dev.app', '1.0.0', 'device-42'))
    expect(a).toBeGreaterThanOrEqual(0)
    expect(a).toBeLessThan(100)
    const state = {
      appId: 'dev.app',
      stableVersion: '1.0.0',
      previousVersion: null,
      canaryVersion: '1.0.1',
      canaryPercent: 100,
      canaryDevices: ['allow-me'],
    }
    expect(selectRelease(state, undefined)).toEqual({ version: '1.0.0', channel: 'stable' })
    expect(selectRelease(state, 'allow-me')).toEqual({ version: '1.0.1', channel: 'canary' })
    expect(selectRelease({ ...state, canaryPercent: 0, canaryDevices: [] }, 'device-42')).toEqual({
      version: '1.0.0',
      channel: 'stable',
    })
  })

  it('publishes stable, canary, promote, rollback, and signed disable list', async () => {
    await api('POST', '/api/apps', operator, { appId: 'dev.omnilet.canary', name: 'Canary' })
    await approvedVersion('dev.omnilet.canary', '0.1.0', '<p>v1</p>')
    const noStableCanary = await api('POST', '/api/apps/dev.omnilet.canary/versions/0.1.0/publish', operator, {
      channel: 'canary',
      canaryPercent: 10,
    })
    expect(noStableCanary.status).toBe(409)
    expect((noStableCanary.body.error as { code: string }).code).toBe('NO_STABLE_RELEASE')

    const pub1 = await api('POST', '/api/apps/dev.omnilet.canary/versions/0.1.0/publish', operator, {
      channel: 'stable',
    })
    expect(pub1.status).toBe(200)
    const releaseMissing = await api('GET', '/api/apps/dev.omnilet.canary/release', operator)
    expect(releaseMissing.status).toBe(200)
    expect(releaseMissing.body).toMatchObject({ version: '0.1.0', channel: 'stable' })

    await approvedVersion('dev.omnilet.canary', '0.1.1', '<p>v2</p>')
    const pub2 = await api('POST', '/api/apps/dev.omnilet.canary/versions/0.1.1/publish', operator, {
      channel: 'canary',
      canaryPercent: 1,
      canaryDevices: ['allow-device'],
    })
    expect(pub2.status, JSON.stringify(pub2.body)).toBe(200)
    const allow = await api('GET', '/api/apps/dev.omnilet.canary/release?deviceId=allow-device', operator)
    expect(allow.body).toMatchObject({ version: '0.1.1', channel: 'canary' })
    const missing = await api('GET', '/api/apps/dev.omnilet.canary/release', operator)
    expect(missing.body).toMatchObject({ version: '0.1.0', channel: 'stable' })

    let below = ''
    let above = ''
    for (let i = 0; i < 2000 && (!below || !above); i += 1) {
      const device = `dev-${i}`
      const bucket = bucketDevice('dev.omnilet.canary', '0.1.1', device)
      if (bucket < 1 && !below && device !== 'allow-device') below = device
      if (bucket >= 1 && !above && device !== 'allow-device') above = device
    }
    expect(below).not.toBe('')
    expect(above).not.toBe('')
    const belowRes = await api('GET', `/api/apps/dev.omnilet.canary/release?deviceId=${below}`, operator)
    expect(belowRes.body).toMatchObject({ version: '0.1.1', channel: 'canary' })
    const aboveRes = await api('GET', `/api/apps/dev.omnilet.canary/release?deviceId=${above}`, operator)
    expect(aboveRes.body).toMatchObject({ version: '0.1.0', channel: 'stable' })

    const promote = await api('POST', '/api/apps/dev.omnilet.canary/canary/promote', operator)
    expect(promote.status).toBe(200)
    const afterPromote = await api('GET', '/api/apps/dev.omnilet.canary/release?deviceId=allow-device', operator)
    expect(afterPromote.body).toMatchObject({ version: '0.1.1', channel: 'stable' })

    const rollback = await api('POST', '/api/apps/dev.omnilet.canary/rollback', operator)
    expect(rollback.status).toBe(200)
    const afterRollback = await api('GET', '/api/apps/dev.omnilet.canary/release?deviceId=allow-device', operator)
    expect(afterRollback.body).toMatchObject({ version: '0.1.0', channel: 'stable' })
    const rollbackAgain = await api('POST', '/api/apps/dev.omnilet.canary/rollback', operator)
    expect(rollbackAgain.status).toBe(409)
    expect((rollbackAgain.body.error as { code: string }).code).toBe('NO_PREVIOUS_VERSION')

    const disable = await api('POST', '/api/apps/dev.omnilet.canary/versions/0.1.1/disable', operator)
    expect(disable.status, JSON.stringify(disable.body)).toBe(200)
    expect(disable.body.disabled).toEqual(['0.1.1'])
    const listBody = readFileSync(join(ctx.objectDir, 'dev.omnilet.canary', 'disable-list.json'))
    const sig = JSON.parse(readFileSync(join(ctx.objectDir, 'dev.omnilet.canary', 'disable-list.json.sig'), 'utf8')) as {
      algorithm: string
      keyId: string
      value: string
    }
    expect(sig.algorithm).toBe('ed25519')
    expect(sig.keyId).toBe('dev-1')
    const ok = verify(
      null,
      listBody,
      { key: createPublicKey(readFileSync(PUBLIC_PEM)) },
      Buffer.from(sig.value, 'base64'),
    )
    expect(ok).toBe(true)
    expect(JSON.parse(listBody.toString('utf8'))).toEqual({
      schemaVersion: 1,
      disabled: [{ appId: 'dev.omnilet.canary', version: '0.1.1' }],
    })

    const reviewerDisable = await api('POST', '/api/apps/dev.omnilet.canary/versions/0.1.1/disable', reviewer)
    expect(reviewerDisable.status).toBe(403)
    const adminCanary = await api('POST', '/api/apps/dev.omnilet.canary/versions/0.1.1/publish', admin, {
      channel: 'canary',
      canaryPercent: 0,
    })
    expect(adminCanary.status).toBe(403)
  })
})
