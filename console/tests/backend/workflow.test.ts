import { createPublicKey, verify } from 'node:crypto'
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { AppEnv } from '../../src/backend/app'
import { authHeaders } from '../helpers/http'
import {
  createTestConsole,
  loginAs,
  packageFiles,
  publicKeyB64,
  setSignerUrl,
  type TestConsole,
} from '../helpers/domain'
import type { Hono } from 'hono'

let ctx: TestConsole
let app: Hono<AppEnv>
let admin: { cookie: string; csrfToken: string }
let operator: { cookie: string; csrfToken: string }
let reviewer: { cookie: string; csrfToken: string }

beforeAll(async () => {
  ctx = await createTestConsole()
  app = ctx.app
  admin = await loginAs(app, 'admin')
  operator = await loginAs(app, 'operator')
  reviewer = await loginAs(app, 'reviewer')
})

afterAll(async () => {
  await ctx.cleanup()
})

async function api(
  method: string,
  path: string,
  actor: { cookie: string; csrfToken: string },
  body?: unknown,
): Promise<{ status: number; body: Record<string, unknown>; res: Response }> {
  const res = await app.request(path, {
    method,
    headers: {
      ...authHeaders(actor.cookie, actor.csrfToken),
      ...(body === undefined ? {} : { 'content-type': 'application/json' }),
    },
    ...(body === undefined ? {} : { body: JSON.stringify(body) }),
  })
  const parsed = (await res.json()) as Record<string, unknown>
  return { status: res.status, body: parsed, res }
}

async function createSubmittedVersion(appId: string, version: string, html: string): Promise<number> {
  const created = await api('POST', `/api/apps/${appId}/versions`, operator, {
    packageVersion: version,
    files: packageFiles(html),
  })
  expect(created.status, JSON.stringify(created.body)).toBe(201)
  const submitted = await api('POST', `/api/apps/${appId}/versions/${version}/submit`, operator)
  expect(submitted.status, JSON.stringify(submitted.body)).toBe(200)
  return Number(submitted.body.reviewId)
}

async function createApprovedVersion(appId: string, version: string, html: string): Promise<number> {
  const reviewId = await createSubmittedVersion(appId, version, html)
  const approved = await api('POST', `/api/reviews/${reviewId}/approve`, reviewer)
  expect(approved.status, JSON.stringify(approved.body)).toBe(200)
  return reviewId
}

describe('console workflow: apps, versions, review, signing, publish', () => {
  it('supports app CRUD and rejects invalid inputs', async () => {
    const created = await api('POST', '/api/apps', operator, { appId: 'dev.omnilet.workflow', name: 'Workflow App' })
    expect(created.status).toBe(201)
    const duplicate = await api('POST', '/api/apps', operator, { appId: 'dev.omnilet.workflow', name: 'Dup' })
    expect(duplicate.status).toBe(409)
    expect((duplicate.body.error as { code: string }).code).toBe('APP_EXISTS')
    const bad = await api('POST', '/api/apps', operator, { appId: '../bad', name: 'Bad' })
    expect(bad.status).toBe(400)
    const forbidden = await api('POST', '/api/apps', reviewer, { appId: 'dev.omnilet.r', name: 'R' })
    expect(forbidden.status).toBe(403)

    const patched = await api('PATCH', '/api/apps/dev.omnilet.workflow', operator, { name: 'Renamed' })
    expect(patched.status).toBe(200)
    expect((patched.body.app as { name: string }).name).toBe('Renamed')
    const listed = await api('GET', '/api/apps', admin)
    expect((listed.body.apps as Array<{ appId: string }>).some((item) => item.appId === 'dev.omnilet.workflow')).toBe(
      true,
    )

    const draft = await api('POST', '/api/apps/dev.omnilet.workflow/versions', operator, {
      packageVersion: '0.1.0',
      files: packageFiles('<p>v1</p>'),
    })
    expect(draft.status).toBe(201)
    const pathBad = await api('POST', '/api/apps/dev.omnilet.workflow/versions', operator, {
      packageVersion: '0.1.1',
      files: [{ path: '../escape.txt', contentBase64: 'eA==' }],
    })
    expect(pathBad.status).toBe(400)
    expect((pathBad.body.error as { code: string }).code).toBe('INVALID_PATH')
    const reserved = await api('POST', '/api/apps/dev.omnilet.workflow/versions', operator, {
      packageVersion: '0.1.2',
      files: [{ path: 'manifest.json', contentBase64: 'eA==' }],
    })
    expect(reserved.status).toBe(400)
    expect((reserved.body.error as { code: string }).code).toBe('RESERVED_FILE_PATH')
    const duplicateVersion = await api('POST', '/api/apps/dev.omnilet.workflow/versions', operator, {
      packageVersion: '0.1.0',
      files: packageFiles('<p>dup</p>'),
    })
    expect(duplicateVersion.status).toBe(409)

    const hasVersions = await api('DELETE', '/api/apps/dev.omnilet.workflow', operator)
    expect(hasVersions.status).toBe(409)
    const updated = await api('PATCH', '/api/apps/dev.omnilet.workflow/versions/0.1.0', operator, {
      files: packageFiles('<p>v1-edited</p>'),
    })
    expect(updated.status).toBe(200)
    const deleted = await api('DELETE', '/api/apps/dev.omnilet.workflow/versions/0.1.0', operator)
    expect(deleted.status).toBe(200)

    const empty = await api('POST', '/api/apps', operator, { appId: 'dev.omnilet.empty', name: 'Empty' })
    expect(empty.status).toBe(201)
    const removed = await api('DELETE', '/api/apps/dev.omnilet.empty', operator)
    expect(removed.status).toBe(200)
  })

  it('locks submitted content and enforces review roles and self-approval refusal', async () => {
    await api('POST', '/api/apps', operator, { appId: 'dev.omnilet.review', name: 'Review' })
    const reviewId = await createSubmittedVersion('dev.omnilet.review', '0.1.0', '<p>review</p>')
    const edit = await api('PATCH', '/api/apps/dev.omnilet.review/versions/0.1.0', operator, {
      files: packageFiles('<p>tamper</p>'),
    })
    expect(edit.status).toBe(409)
    expect((edit.body.error as { code: string }).code).toBe('VERSION_LOCKED')
    const deleteSubmitted = await api('DELETE', '/api/apps/dev.omnilet.review/versions/0.1.0', operator)
    expect(deleteSubmitted.status).toBe(409)

    const opApprove = await api('POST', `/api/reviews/${reviewId}/approve`, operator)
    expect(opApprove.status).toBe(403)
    const adminApprove = await api('POST', `/api/reviews/${reviewId}/approve`, admin)
    expect(adminApprove.status).toBe(403)
    const noReason = await api('POST', `/api/reviews/${reviewId}/reject`, reviewer, { reason: ' ' })
    expect(noReason.status).toBe(400)
    expect((noReason.body.error as { code: string }).code).toBe('REASON_REQUIRED')
    const rejected = await api('POST', `/api/reviews/${reviewId}/reject`, reviewer, { reason: 'missing icon' })
    expect(rejected.status).toBe(200)
    const version = await api('GET', '/api/apps/dev.omnilet.review/versions/0.1.0', operator)
    expect((version.body.version as { state: string; rejectionReason: string }).state).toBe('rejected')
    expect((version.body.version as { rejectionReason: string }).rejectionReason).toBe('missing icon')
    const publishRejected = await api('POST', '/api/apps/dev.omnilet.review/versions/0.1.0/publish', operator, {
      channel: 'stable',
    })
    expect(publishRejected.status).toBe(409)
    expect((publishRejected.body.error as { code: string }).code).toBe('VERSION_NOT_APPROVED')

    const selfReviewId = await createSubmittedVersion('dev.omnilet.review', '0.1.1', '<p>self</p>')
    const reviewerRow = await ctx.pool.query("SELECT id FROM users WHERE username = 'reviewer'")
    await ctx.pool.query('UPDATE versions SET submitted_by = $1 WHERE app_id = $2 AND package_version = $3', [
      reviewerRow.rows[0].id,
      'dev.omnilet.review',
      '0.1.1',
    ])
    const selfApprove = await api('POST', `/api/reviews/${selfReviewId}/approve`, reviewer)
    expect(selfApprove.status).toBe(403)
    expect((selfApprove.body.error as { code: string }).code).toBe('SELF_APPROVAL')
  })

  it('signs only approved bytes, writes immutable package files, and audits transitions without secrets', async () => {
    await api('POST', '/api/apps', operator, { appId: 'dev.omnilet.sign', name: 'Sign' })
    const reviewId = await createSubmittedVersion('dev.omnilet.sign', '0.1.0', '<h1>hello</h1>')
    const notApproved = await api('POST', '/api/apps/dev.omnilet.sign/versions/0.1.0/publish', operator, {
      channel: 'stable',
    })
    expect(notApproved.status).toBe(409)
    expect((notApproved.body.error as { code: string }).code).toBe('VERSION_NOT_APPROVED')

    const approve = await api('POST', `/api/reviews/${reviewId}/approve`, reviewer)
    expect(approve.status).toBe(200)
    const published = await api('POST', '/api/apps/dev.omnilet.sign/versions/0.1.0/publish', operator, {
      channel: 'stable',
    })
    expect(published.status, JSON.stringify(published.body)).toBe(200)
    expect(published.body.packageBaseUrl).toBe('http://127.0.0.1:1/objects/dev.omnilet.sign/0.1.0')

    const pkgDir = join(ctx.objectDir, 'dev.omnilet.sign', '0.1.0')
    const manifestBytes = readFileSync(join(pkgDir, 'manifest.json'))
    const sig = JSON.parse(readFileSync(join(pkgDir, 'manifest.sig'), 'utf8')) as {
      algorithm: string
      keyId: string
      value: string
    }
    expect(sig.algorithm).toBe('ed25519')
    expect(sig.keyId).toBe('dev-1')
    const publicPem = fileURLToPath(new URL('../../../packages/keys/dev-1.public.pem', import.meta.url))
    const verified = verify(
      null,
      manifestBytes,
      { key: createPublicKey(readFileSync(publicPem)) },
      Buffer.from(sig.value, 'base64'),
    )
    expect(verified).toBe(true)
    const manifest = JSON.parse(manifestBytes.toString('utf8')) as {
      schemaVersion: number
      appId: string
      packageVersion: string
      files: Array<{ path: string; hash: string; size: number }>
    }
    expect(manifest.appId).toBe('dev.omnilet.sign')
    expect(manifest.packageVersion).toBe('0.1.0')
    expect(manifest.files.map((file) => file.path).sort()).toEqual(['index.html', 'omnilet.manifest.json'])
    expect(existsSync(join(pkgDir, 'index.html'))).toBe(true)
    expect(readFileSync(join(pkgDir, 'index.html'), 'utf8')).toBe('<h1>hello</h1>')

    const audit = await api('GET', '/api/audit?limit=200', admin)
    expect(audit.status).toBe(200)
    const serialized = JSON.stringify(audit.body)
    for (const action of [
      'app.create',
      'version.create',
      'version.submit',
      'review.approve',
      'version.sign',
      'version.publish',
    ]) {
      expect(serialized).toContain(action)
    }
    expect(serialized).not.toContain('operator-pass-123')
    expect(serialized).not.toContain('test-signer-token')
    expect(serialized).not.toContain(sig.value)

    const keySettings = await api('GET', '/api/settings/key', admin)
    expect(keySettings.status).toBe(200)
    expect((keySettings.body.key as { keyId: string }).keyId).toBe('dev-1')
    expect((await api('GET', '/api/settings/key', operator)).status).toBe(403)
    const badKey = await api('PUT', '/api/settings/key', admin, {
      keyId: 'dev-1',
      publicKeyB64: 'not-base64',
      signerUrl: 'http://127.0.0.1:1',
    })
    expect(badKey.status).toBe(400)
    const goodKey = await api('PUT', '/api/settings/key', admin, {
      keyId: 'dev-1',
      publicKeyB64: publicKeyB64(),
      signerUrl: ctx.signer?.url ?? 'http://127.0.0.1:1',
    })
    expect(goodKey.status).toBe(200)
  })

  it('fails closed when the signing service is unavailable', async () => {
    await api('POST', '/api/apps', operator, { appId: 'dev.omnilet.signerdown', name: 'Signer Down' })
    await createApprovedVersion('dev.omnilet.signerdown', '0.1.0', '<p>down</p>')
    await setSignerUrl(ctx.pool, 'http://127.0.0.1:1')
    try {
      const failed = await api('POST', '/api/apps/dev.omnilet.signerdown/versions/0.1.0/publish', operator, {
        channel: 'stable',
      })
      expect(failed.status).toBe(502)
      expect((failed.body.error as { code: string }).code).toBe('SIGNER_UNAVAILABLE')
      expect(existsSync(join(ctx.objectDir, 'dev.omnilet.signerdown', '0.1.0'))).toBe(false)
      const state = await api('GET', '/api/apps/dev.omnilet.signerdown/versions/0.1.0', operator)
      expect((state.body.version as { state: string }).state).toBe('approved')
    } finally {
      if (ctx.signer) await setSignerUrl(ctx.pool, ctx.signer.url)
    }
  })
})
