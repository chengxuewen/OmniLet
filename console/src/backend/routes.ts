import type { Hono } from 'hono'
import type { AppEnv } from './app'
import { recordAudit } from './audit'
import { AppError } from './errors'
import { getKeyConfig, updateKeyConfig, validateKeyFields } from './keyconfig'
import { buildManifestBytes, selectRelease, validAppId } from './release'
import {
  appSummary,
  filesJsonValue,
  getAppOrThrow,
  getVersionFiles,
  getVersionOrThrow,
  iso,
  numOrNull,
  parseFiles,
  parseManifestFields,
  readJson,
  releaseStateView,
  replaceVersionFiles,
  requireRole,
  signBytes,
  versionJson,
  type ParsedFile,
  type RouteDeps,
  type VersionRow,
} from './routeHelpers'
import { packageBaseUrl, writeDisableList, writePublishedPackage } from './storage'

export function registerDomainRoutes(app: Hono<AppEnv>, deps: RouteDeps): void {
  const { pool, config } = deps

  app.get('/api/apps', async (c) => {
    const result = await pool.query(
      `SELECT a.app_id FROM apps a ORDER BY a.created_at, a.app_id`,
    )
    const apps = await Promise.all(result.rows.map((row) => appSummary(pool, String(row.app_id))))
    return c.json({ apps })
  })

  app.post('/api/apps', async (c) => {
    const auth = requireRole(c, 'operator')
    const body = await readJson(c)
    const appId = typeof body.appId === 'string' ? body.appId.trim() : ''
    const name = typeof body.name === 'string' ? body.name.trim() : ''
    if (!validAppId(appId)) throw new AppError('INVALID_APP_ID', 400, 'invalid appId')
    if (!name || name.length > 200) throw new AppError('INVALID_BODY', 400, 'name is required')
    try {
      const client = await pool.connect()
      try {
        await client.query('BEGIN')
        await client.query('INSERT INTO apps (app_id, name, created_by) VALUES ($1, $2, $3)', [
          appId,
          name,
          auth.id,
        ])
        await client.query('INSERT INTO release_state (app_id) VALUES ($1)', [appId])
        await client.query('COMMIT')
      } catch (error) {
        await client.query('ROLLBACK')
        throw error
      } finally {
        client.release()
      }
    } catch (error) {
      if ((error as { code?: string }).code === '23505') {
        throw new AppError('APP_EXISTS', 409, 'app already exists')
      }
      throw error
    }
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'app.create',
      targetType: 'app',
      targetId: appId,
      outcome: 'ok',
      detail: { name },
    })
    return c.json({ app: await appSummary(pool, appId) }, 201)
  })

  app.get('/api/apps/:appId', async (c) => {
    return c.json({ app: await appSummary(pool, c.req.param('appId')) })
  })

  app.patch('/api/apps/:appId', async (c) => {
    const auth = requireRole(c, 'operator')
    const appId = c.req.param('appId')
    await getAppOrThrow(pool, appId)
    const body = await readJson(c)
    const name = typeof body.name === 'string' ? body.name.trim() : ''
    if (!name || name.length > 200) throw new AppError('INVALID_BODY', 400, 'name is required')
    await pool.query('UPDATE apps SET name = $1, updated_at = now() WHERE app_id = $2', [name, appId])
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'app.update',
      targetType: 'app',
      targetId: appId,
      outcome: 'ok',
      detail: { name },
    })
    return c.json({ app: await appSummary(pool, appId) })
  })

  app.delete('/api/apps/:appId', async (c) => {
    const auth = requireRole(c, 'operator')
    const appId = c.req.param('appId')
    await getAppOrThrow(pool, appId)
    const count = await pool.query('SELECT 1 FROM versions WHERE app_id = $1 LIMIT 1', [appId])
    if (count.rowCount) throw new AppError('APP_HAS_VERSIONS', 409, 'delete versions first')
    await pool.query('DELETE FROM apps WHERE app_id = $1', [appId])
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'app.delete',
      targetType: 'app',
      targetId: appId,
      outcome: 'ok',
    })
    return c.json({ ok: true })
  })

  app.get('/api/apps/:appId/versions', async (c) => {
    const appId = c.req.param('appId')
    await getAppOrThrow(pool, appId)
    const result = await pool.query(
      'SELECT * FROM versions WHERE app_id = $1 ORDER BY id',
      [appId],
    )
    return c.json({ versions: result.rows.map((row) => versionJson(row as VersionRow)) })
  })

  app.post('/api/apps/:appId/versions', async (c) => {
    const auth = requireRole(c, 'operator')
    const appId = c.req.param('appId')
    await getAppOrThrow(pool, appId)
    const body = await readJson(c)
    const fields = parseManifestFields(body.packageVersion, body.minEngineVersion)
    const files = parseFiles(body.files)
    let versionId: number
    try {
      const client = await pool.connect()
      try {
        await client.query('BEGIN')
        const inserted = await client.query(
          `INSERT INTO versions (app_id, package_version, min_engine_version, files_json)
           VALUES ($1, $2, $3, $4::jsonb) RETURNING id`,
          [appId, fields.packageVersion, fields.minEngineVersion, filesJsonValue(files)],
        )
        versionId = Number(inserted.rows[0].id)
        await replaceVersionFiles(client, versionId, files)
        await client.query('COMMIT')
      } catch (error) {
        await client.query('ROLLBACK')
        throw error
      } finally {
        client.release()
      }
    } catch (error) {
      if ((error as { code?: string }).code === '23505') {
        throw new AppError('VERSION_EXISTS', 409, 'version already exists')
      }
      throw error
    }
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'version.create',
      targetType: 'version',
      targetId: `${appId}@${fields.packageVersion}`,
      outcome: 'ok',
    })
    return c.json({ version: versionJson(await getVersionOrThrow(pool, appId, fields.packageVersion)) }, 201)
  })

  app.get('/api/apps/:appId/versions/:version', async (c) => {
    const appId = c.req.param('appId')
    await getAppOrThrow(pool, appId)
    const row = await getVersionOrThrow(pool, appId, c.req.param('version'))
    return c.json({ version: versionJson(row) })
  })

  app.patch('/api/apps/:appId/versions/:version', async (c) => {
    const auth = requireRole(c, 'operator')
    const appId = c.req.param('appId')
    const packageVersion = c.req.param('version')
    const row = await getVersionOrThrow(pool, appId, packageVersion)
    if (row.state !== 'draft') throw new AppError('VERSION_LOCKED', 409, 'only drafts can be edited')
    const body = await readJson(c)
    const nextVersion =
      body.packageVersion === undefined ? row.package_version : parseManifestFields(body.packageVersion, row.min_engine_version).packageVersion
    const nextMin =
      body.minEngineVersion === undefined ? row.min_engine_version : parseManifestFields(row.package_version, body.minEngineVersion).minEngineVersion
    const files = body.files === undefined ? null : parseFiles(body.files)
    const client = await pool.connect()
    try {
      await client.query('BEGIN')
      await client.query(
        'UPDATE versions SET package_version = $1, min_engine_version = $2 WHERE id = $3',
        [nextVersion, nextMin, row.id],
      )
      if (files) {
        await client.query('UPDATE versions SET files_json = $1::jsonb WHERE id = $2', [filesJsonValue(files), row.id])
        await replaceVersionFiles(client, row.id, files)
      }
      await client.query('COMMIT')
    } catch (error) {
      await client.query('ROLLBACK')
      if ((error as { code?: string }).code === '23505') {
        throw new AppError('VERSION_EXISTS', 409, 'version already exists')
      }
      throw error
    } finally {
      client.release()
    }
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'version.update',
      targetType: 'version',
      targetId: `${appId}@${nextVersion}`,
      outcome: 'ok',
    })
    return c.json({ version: versionJson(await getVersionOrThrow(pool, appId, nextVersion)) })
  })

  app.delete('/api/apps/:appId/versions/:version', async (c) => {
    const auth = requireRole(c, 'operator')
    const appId = c.req.param('appId')
    const packageVersion = c.req.param('version')
    const row = await getVersionOrThrow(pool, appId, packageVersion)
    if (row.state !== 'draft') throw new AppError('VERSION_LOCKED', 409, 'only drafts can be deleted')
    await pool.query('DELETE FROM versions WHERE id = $1', [row.id])
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'version.delete',
      targetType: 'version',
      targetId: `${appId}@${packageVersion}`,
      outcome: 'ok',
    })
    return c.json({ ok: true })
  })

  app.post('/api/apps/:appId/versions/:version/submit', async (c) => {
    const auth = requireRole(c, 'operator')
    const appId = c.req.param('appId')
    const packageVersion = c.req.param('version')
    const row = await getVersionOrThrow(pool, appId, packageVersion)
    if (row.state !== 'draft') throw new AppError('INVALID_STATE', 409, 'only drafts can be submitted')
    const files = await getVersionFiles(pool, row.id)
    if (!files.length) throw new AppError('EMPTY_PACKAGE', 400, 'version has no files')
    const manifest = buildManifestBytes(
      appId,
      row.package_version,
      row.min_engine_version,
      files.map((file) => ({ path: file.path, hash: `sha256:${file.sha256}`, size: file.size })),
    )
    const client = await pool.connect()
    let reviewId: number
    try {
      await client.query('BEGIN')
      const updated = await client.query(
        `UPDATE versions SET state = 'submitted', manifest_bytes = $1,
           submitted_by = $2, submitted_at = now()
         WHERE id = $3 AND state = 'draft' RETURNING id`,
        [manifest, auth.id, row.id],
      )
      if (!updated.rowCount) throw new AppError('INVALID_STATE', 409, 'version is no longer a draft')
      const review = await client.query(
        "INSERT INTO review_requests (version_id, state) VALUES ($1, 'pending') RETURNING id",
        [row.id],
      )
      reviewId = Number(review.rows[0].id)
      await client.query('COMMIT')
    } catch (error) {
      await client.query('ROLLBACK')
      throw error
    } finally {
      client.release()
    }
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'version.submit',
      targetType: 'version',
      targetId: `${appId}@${packageVersion}`,
      outcome: 'ok',
      detail: { reviewId },
    })
    return c.json({ version: versionJson(await getVersionOrThrow(pool, appId, packageVersion)), reviewId })
  })

  app.get('/api/reviews', async (c) => {
    const result = await pool.query(
      `SELECT r.id, r.state, r.reason, r.created_at, r.decided_at,
              v.app_id, v.package_version, v.submitted_by, v.submitted_at,
              u.username AS submitted_by_username
       FROM review_requests r
       JOIN versions v ON v.id = r.version_id
       LEFT JOIN users u ON u.id = v.submitted_by
       ORDER BY r.id DESC`,
    )
    return c.json({
      reviews: result.rows.map((row) => ({
        id: Number(row.id),
        appId: String(row.app_id),
        packageVersion: String(row.package_version),
        state: String(row.state),
        reason: row.reason ?? null,
        submittedBy: numOrNull(row.submitted_by),
        submittedByUsername: row.submitted_by_username ?? null,
        submittedAt: iso(row.submitted_at),
        createdAt: iso(row.created_at),
        decidedAt: iso(row.decided_at),
      })),
    })
  })

  app.post('/api/reviews/:id/approve', async (c) => {
    const auth = requireRole(c, 'reviewer')
    const reviewId = Number(c.req.param('id'))
    if (!Number.isInteger(reviewId)) throw new AppError('INVALID_ID', 400, 'invalid review id')
    let appId = ''
    let packageVersion = ''
    const client = await pool.connect()
    try {
      await client.query('BEGIN')
      const review = await client.query(
        `SELECT r.*, v.submitted_by, v.app_id, v.package_version, v.state AS version_state
         FROM review_requests r JOIN versions v ON v.id = r.version_id
         WHERE r.id = $1 FOR UPDATE`,
        [reviewId],
      )
      if (!review.rowCount) throw new AppError('REVIEW_NOT_FOUND', 404, 'review not found')
      const row = review.rows[0]
      if (row.state !== 'pending' || row.version_state !== 'submitted') {
        throw new AppError('REVIEW_NOT_PENDING', 409, 'review is not pending')
      }
      if (numOrNull(row.submitted_by) === auth.id) {
        throw new AppError('SELF_APPROVAL', 403, 'submitter cannot approve own version')
      }
      appId = String(row.app_id)
      packageVersion = String(row.package_version)
      await client.query(
        "UPDATE review_requests SET state = 'approved', reviewer_id = $1, decided_at = now() WHERE id = $2",
        [auth.id, reviewId],
      )
      await client.query(
        "UPDATE versions SET state = 'approved', approved_by = $1, approved_at = now() WHERE id = $2",
        [auth.id, row.version_id],
      )
      await client.query('COMMIT')
    } catch (error) {
      await client.query('ROLLBACK')
      throw error
    } finally {
      client.release()
    }
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'review.approve',
      targetType: 'version',
      targetId: `${appId}@${packageVersion}`,
      outcome: 'ok',
      detail: { reviewId },
    })
    return c.json({ ok: true, reviewId })
  })

  app.post('/api/reviews/:id/reject', async (c) => {
    const auth = requireRole(c, 'reviewer')
    const reviewId = Number(c.req.param('id'))
    if (!Number.isInteger(reviewId)) throw new AppError('INVALID_ID', 400, 'invalid review id')
    const body = await readJson(c)
    const reason = typeof body.reason === 'string' ? body.reason.trim() : ''
    if (!reason) throw new AppError('REASON_REQUIRED', 400, 'rejection reason is required')
    let appId = ''
    let packageVersion = ''
    const client = await pool.connect()
    try {
      await client.query('BEGIN')
      const review = await client.query(
        `SELECT r.*, v.submitted_by, v.app_id, v.package_version, v.state AS version_state
         FROM review_requests r JOIN versions v ON v.id = r.version_id
         WHERE r.id = $1 FOR UPDATE`,
        [reviewId],
      )
      if (!review.rowCount) throw new AppError('REVIEW_NOT_FOUND', 404, 'review not found')
      const row = review.rows[0]
      if (row.state !== 'pending' || row.version_state !== 'submitted') {
        throw new AppError('REVIEW_NOT_PENDING', 409, 'review is not pending')
      }
      if (numOrNull(row.submitted_by) === auth.id) {
        throw new AppError('SELF_APPROVAL', 403, 'submitter cannot reject own version')
      }
      appId = String(row.app_id)
      packageVersion = String(row.package_version)
      await client.query(
        "UPDATE review_requests SET state = 'rejected', reviewer_id = $1, reason = $2, decided_at = now() WHERE id = $3",
        [auth.id, reason, reviewId],
      )
      await client.query(
        "UPDATE versions SET state = 'rejected', rejected_by = $1, rejection_reason = $2 WHERE id = $3",
        [auth.id, reason, row.version_id],
      )
      await client.query('COMMIT')
    } catch (error) {
      await client.query('ROLLBACK')
      throw error
    } finally {
      client.release()
    }
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'review.reject',
      targetType: 'version',
      targetId: `${appId}@${packageVersion}`,
      outcome: 'ok',
      detail: { reviewId, reason },
    })
    return c.json({ ok: true, reviewId })
  })

  app.post('/api/apps/:appId/versions/:version/publish', async (c) => {
    const auth = requireRole(c, 'operator')
    const appId = c.req.param('appId')
    const packageVersion = c.req.param('version')
    const body = await readJson(c)
    const channel = body.channel === 'canary' ? 'canary' : body.channel === 'stable' ? 'stable' : null
    if (!channel) throw new AppError('INVALID_CHANNEL', 400, 'channel must be stable or canary')
    const canaryPercent =
      body.canaryPercent === undefined ? 0 : Number(body.canaryPercent)
    if (channel === 'canary' && (!Number.isInteger(canaryPercent) || canaryPercent < 0 || canaryPercent > 100)) {
      throw new AppError('INVALID_CANARY', 400, 'canaryPercent must be an integer 0..100')
    }
    const canaryDevices = Array.isArray(body.canaryDevices)
      ? [...new Set(body.canaryDevices.filter((item): item is string => typeof item === 'string' && item.length > 0))]
      : []
    if (canaryDevices.length > 500) throw new AppError('INVALID_CANARY', 400, 'too many canary devices')
    const row = await getVersionOrThrow(pool, appId, packageVersion)
    if (row.state !== 'approved' || !row.manifest_bytes) {
      throw new AppError('VERSION_NOT_APPROVED', 409, 'only approved versions can be published')
    }
    if (!config.objectStoreDir || !config.cdnBaseUrl) {
      throw new AppError('OBJECT_STORE_NOT_CONFIGURED', 500, 'object store is not configured')
    }
    if (channel === 'canary') {
      const state = await releaseStateView(pool, appId)
      if (!state.stableId) throw new AppError('NO_STABLE_RELEASE', 409, 'publish a stable version first')
    }
    const signature = await signBytes(pool, deps, auth, appId, packageVersion, row.manifest_bytes, 'version.sign')
    const sigBytes = Buffer.from(
      `${JSON.stringify({ algorithm: signature.algorithm, keyId: signature.keyId, value: signature.value }, null, 2)}\n`,
    )
    const files = await getVersionFiles(pool, row.id)
    const urls = await writePublishedPackage(
      {
        rootDir: config.objectStoreDir,
        appId,
        version: packageVersion,
        manifestBytes: row.manifest_bytes,
        manifestSigBytes: sigBytes,
        files: files.map((file) => ({ path: file.path, content: file.content })),
      },
      config.cdnBaseUrl,
    )
    const client = await pool.connect()
    try {
      await client.query('BEGIN')
      await client.query("UPDATE versions SET state = 'published', published_at = now() WHERE id = $1", [row.id])
      const current = await client.query('SELECT * FROM release_state WHERE app_id = $1 FOR UPDATE', [appId])
      const state = current.rows[0]
      if (channel === 'stable') {
        const previous = state.stable_version_id && Number(state.stable_version_id) !== row.id ? state.stable_version_id : state.previous_stable_version_id
        await client.query(
          `UPDATE release_state SET stable_version_id = $1, previous_stable_version_id = $2,
             canary_version_id = NULL, canary_percent = 0, canary_devices = '[]'::jsonb, updated_at = now()
           WHERE app_id = $3`,
          [row.id, previous, appId],
        )
      } else {
        await client.query(
          `UPDATE release_state SET canary_version_id = $1, canary_percent = $2,
             canary_devices = $3::jsonb, updated_at = now() WHERE app_id = $4`,
          [row.id, canaryPercent, JSON.stringify(canaryDevices), appId],
        )
      }
      await client.query('COMMIT')
    } catch (error) {
      await client.query('ROLLBACK')
      throw error
    } finally {
      client.release()
    }
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'version.publish',
      targetType: 'version',
      targetId: `${appId}@${packageVersion}`,
      outcome: 'ok',
      detail: { channel, canaryPercent: channel === 'canary' ? canaryPercent : undefined },
    })
    return c.json({
      appId,
      version: packageVersion,
      channel,
      packageBaseUrl: urls.packageBaseUrl,
    })
  })

  app.post('/api/apps/:appId/canary/promote', async (c) => {
    const auth = requireRole(c, 'operator')
    const appId = c.req.param('appId')
    await getAppOrThrow(pool, appId)
    let promoted = ''
    const client = await pool.connect()
    try {
      await client.query('BEGIN')
      const stateResult = await client.query('SELECT * FROM release_state WHERE app_id = $1 FOR UPDATE', [appId])
      const state = stateResult.rows[0]
      if (!state.canary_version_id) throw new AppError('NO_CANARY', 409, 'no canary release to promote')
      const canary = await client.query('SELECT package_version, state FROM versions WHERE id = $1', [
        state.canary_version_id,
      ])
      if (!canary.rowCount || canary.rows[0].state !== 'published') {
        throw new AppError('VERSION_NOT_PUBLISHED', 409, 'canary version is not published')
      }
      promoted = String(canary.rows[0].package_version)
      await client.query(
        `UPDATE release_state SET stable_version_id = $1, previous_stable_version_id = $2,
           canary_version_id = NULL, canary_percent = 0, canary_devices = '[]'::jsonb, updated_at = now()
         WHERE app_id = $3`,
        [state.canary_version_id, state.stable_version_id, appId],
      )
      await client.query('COMMIT')
    } catch (error) {
      await client.query('ROLLBACK')
      throw error
    } finally {
      client.release()
    }
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'release.promote',
      targetType: 'app',
      targetId: appId,
      outcome: 'ok',
      detail: { version: promoted },
    })
    return c.json({ app: await appSummary(pool, appId) })
  })

  app.post('/api/apps/:appId/rollback', async (c) => {
    const auth = requireRole(c, 'operator')
    const appId = c.req.param('appId')
    await getAppOrThrow(pool, appId)
    let rolledBack = ''
    const client = await pool.connect()
    try {
      await client.query('BEGIN')
      const stateResult = await client.query('SELECT * FROM release_state WHERE app_id = $1 FOR UPDATE', [appId])
      const state = stateResult.rows[0]
      if (!state.previous_stable_version_id) {
        throw new AppError('NO_PREVIOUS_VERSION', 409, 'no previous stable version to roll back to')
      }
      const previous = await client.query('SELECT package_version, state FROM versions WHERE id = $1', [
        state.previous_stable_version_id,
      ])
      if (!previous.rowCount || previous.rows[0].state !== 'published') {
        throw new AppError('VERSION_NOT_PUBLISHED', 409, 'previous version is not published')
      }
      rolledBack = String(previous.rows[0].package_version)
      await client.query(
        `UPDATE release_state SET stable_version_id = $1, previous_stable_version_id = NULL,
           canary_version_id = NULL, canary_percent = 0, canary_devices = '[]'::jsonb, updated_at = now()
         WHERE app_id = $2`,
        [state.previous_stable_version_id, appId],
      )
      await client.query('COMMIT')
    } catch (error) {
      await client.query('ROLLBACK')
      throw error
    } finally {
      client.release()
    }
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'release.rollback',
      targetType: 'app',
      targetId: appId,
      outcome: 'ok',
      detail: { version: rolledBack },
    })
    return c.json({ app: await appSummary(pool, appId), version: rolledBack })
  })

  app.post('/api/apps/:appId/versions/:version/disable', async (c) => {
    const auth = requireRole(c, 'operator')
    const appId = c.req.param('appId')
    const packageVersion = c.req.param('version')
    await getVersionOrThrow(pool, appId, packageVersion)
    if (!config.objectStoreDir || !config.cdnBaseUrl) {
      throw new AppError('OBJECT_STORE_NOT_CONFIGURED', 500, 'object store is not configured')
    }
    await pool.query(
      `INSERT INTO disabled_versions (app_id, version, disabled_by)
       VALUES ($1, $2, $3)
       ON CONFLICT (app_id, version) DO UPDATE SET disabled_by = EXCLUDED.disabled_by, disabled_at = now()`,
      [appId, packageVersion, auth.id],
    )
    const disabled = await pool.query(
      'SELECT version FROM disabled_versions WHERE app_id = $1 ORDER BY version',
      [appId],
    )
    const listBytes = Buffer.from(
      `${JSON.stringify(
        { schemaVersion: 1, disabled: disabled.rows.map((row) => ({ appId, version: String(row.version) })) },
        null,
        2,
      )}\n`,
    )
    const signature = await signBytes(pool, deps, auth, appId, packageVersion, listBytes, 'version.disable.sign')
    const sigBytes = Buffer.from(
      `${JSON.stringify({ algorithm: signature.algorithm, keyId: signature.keyId, value: signature.value }, null, 2)}\n`,
    )
    const urls = await writeDisableList(config.objectStoreDir, config.cdnBaseUrl, appId, listBytes, sigBytes)
    await pool.query(
      'UPDATE disabled_versions SET disable_list_url = $1, disable_list_sig_url = $2 WHERE app_id = $3 AND version = $4',
      [urls.disableListUrl, urls.disableListSigUrl, appId, packageVersion],
    )
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'version.disable',
      targetType: 'version',
      targetId: `${appId}@${packageVersion}`,
      outcome: 'ok',
    })
    return c.json({
      appId,
      version: packageVersion,
      disabled: disabled.rows.map((row) => String(row.version)),
      ...urls,
    })
  })

  app.get('/api/apps/:appId/release', async (c) => {
    const appId = c.req.param('appId')
    await getAppOrThrow(pool, appId)
    const { view } = await releaseStateView(pool, appId)
    const selected = selectRelease(view, c.req.query('deviceId'))
    if (!selected) throw new AppError('NO_RELEASE', 404, 'no published release for this app')
    return c.json({
      appId,
      version: selected.version,
      channel: selected.channel,
      packageBaseUrl: packageBaseUrl(config.cdnBaseUrl, appId, selected.version),
    })
  })

  app.get('/api/settings/key', async (c) => {
    requireRole(c, 'admin')
    const key = await getKeyConfig(pool)
    return c.json({ key })
  })

  app.put('/api/settings/key', async (c) => {
    const auth = requireRole(c, 'admin')
    const body = await readJson(c)
    const fields = validateKeyFields(body)
    const key = await updateKeyConfig(pool, fields, String(auth.id))
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'key.update',
      targetType: 'key',
      targetId: fields.keyId,
      outcome: 'ok',
      detail: { signerUrl: fields.signerUrl },
    })
    return c.json({ key })
  })

  // Exported helpers for tests that verify deterministic bucketing.
}
