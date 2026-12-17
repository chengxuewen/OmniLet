import { createHash } from 'node:crypto'
import type { Context } from 'hono'
import type { Pool, PoolClient } from 'pg'
import type { AppEnv } from './app'
import { recordAudit } from './audit'
import type { ConsoleConfig } from './config'
import { AppError } from './errors'
import { getKeyConfig } from './keyconfig'
import { safeRelPath, validVersion, type ReleaseStateView } from './release'
import { signManifestBytes } from './signer'
import type { AuthUser, Role } from './types'

export interface RouteDeps {
  pool: Pool
  config: ConsoleConfig
}

export interface ParsedFile {
  path: string
  content: Buffer
  hash: string
  size: number
}

export interface VersionRow {
  id: number
  app_id: string
  package_version: string
  min_engine_version: string
  state: string
  files_json: unknown
  manifest_bytes: Buffer | null
  submitted_by: number | null
  submitted_at: string | null
  approved_by: number | null
  approved_at: string | null
  rejected_by: number | null
  rejection_reason: string | null
  published_at: string | null
}

export function iso(value: unknown): string | null {
  return value ? new Date(String(value)).toISOString() : null
}

export function numOrNull(value: unknown): number | null {
  return value === null || value === undefined ? null : Number(value)
}

export function filesMeta(filesJson: unknown): Array<{ path: string; hash: string; size: number }> {
  if (Array.isArray(filesJson)) return filesJson as Array<{ path: string; hash: string; size: number }>
  if (typeof filesJson === 'string') {
    try {
      const parsed = JSON.parse(filesJson)
      return Array.isArray(parsed) ? parsed : []
    } catch {
      return []
    }
  }
  return []
}

export function versionJson(row: VersionRow) {
  return {
    id: Number(row.id),
    appId: row.app_id,
    packageVersion: row.package_version,
    minEngineVersion: row.min_engine_version,
    state: row.state,
    files: filesMeta(row.files_json),
    submittedBy: numOrNull(row.submitted_by),
    submittedAt: iso(row.submitted_at),
    approvedBy: numOrNull(row.approved_by),
    approvedAt: iso(row.approved_at),
    rejectedBy: numOrNull(row.rejected_by),
    rejectionReason: row.rejection_reason,
    publishedAt: iso(row.published_at),
  }
}

export async function readJson(c: Context): Promise<Record<string, unknown>> {
  try {
    const body = await c.req.json()
    if (!body || typeof body !== 'object' || Array.isArray(body)) {
      throw new AppError('INVALID_JSON', 400, 'request body must be a JSON object')
    }
    return body as Record<string, unknown>
  } catch (error) {
    if (error instanceof AppError) throw error
    throw new AppError('INVALID_JSON', 400, 'request body must be valid JSON')
  }
}

export function requireRole(c: Context<AppEnv>, ...roles: Role[]): AuthUser {
  const auth = c.get('auth')
  if (!roles.includes(auth.role)) {
    throw new AppError('FORBIDDEN', 403, `requires role: ${roles.join(' or ')}`)
  }
  return auth
}

export function parseFiles(raw: unknown): ParsedFile[] {
  if (!Array.isArray(raw) || raw.length === 0) {
    throw new AppError('INVALID_FILES', 400, 'files must be a non-empty array')
  }
  const seen = new Set<string>()
  const out: ParsedFile[] = []
  let total = 0
  for (const entry of raw) {
    if (!entry || typeof entry !== 'object') throw new AppError('INVALID_FILES', 400, 'invalid file entry')
    const item = entry as Record<string, unknown>
    const path = typeof item.path === 'string' ? item.path : ''
    if (!safeRelPath(path)) throw new AppError('INVALID_PATH', 400, `unsafe path: ${path}`)
    if (path === 'manifest.json' || path === 'manifest.sig') {
      throw new AppError('RESERVED_FILE_PATH', 400, `reserved path: ${path}`)
    }
    if (seen.has(path)) throw new AppError('DUPLICATE_FILE_PATH', 400, `duplicate path: ${path}`)
    seen.add(path)
    if (typeof item.contentBase64 !== 'string') {
      throw new AppError('INVALID_FILES', 400, `contentBase64 required for ${path}`)
    }
    const content = Buffer.from(item.contentBase64, 'base64')
    total += content.length
    if (total > 32 * 1024 * 1024) throw new AppError('PACKAGE_TOO_LARGE', 400, 'package exceeds size limit')
    const hash = createHash('sha256').update(content).digest('hex')
    out.push({ path, content, hash, size: content.length })
  }
  return out
}

export function parseManifestFields(packageVersion: unknown, minEngineVersion: unknown): {
  packageVersion: string
  minEngineVersion: string
} {
  const version = typeof packageVersion === 'string' ? packageVersion.trim() : ''
  if (!validVersion(version)) throw new AppError('INVALID_VERSION', 400, 'packageVersion must be x.y.z')
  const minEngine =
    minEngineVersion === undefined ? '0.1.0' : typeof minEngineVersion === 'string' ? minEngineVersion.trim() : ''
  if (!validVersion(minEngine)) throw new AppError('INVALID_VERSION', 400, 'minEngineVersion must be x.y.z')
  return { packageVersion: version, minEngineVersion: minEngine }
}

export async function getAppOrThrow(pool: Pool, appId: string): Promise<Record<string, unknown>> {
  const result = await pool.query('SELECT * FROM apps WHERE app_id = $1', [appId])
  if (!result.rowCount) throw new AppError('APP_NOT_FOUND', 404, 'app not found')
  return result.rows[0]
}

export async function getVersionOrThrow(pool: Pool, appId: string, version: string): Promise<VersionRow> {
  const result = await pool.query('SELECT * FROM versions WHERE app_id = $1 AND package_version = $2', [
    appId,
    version,
  ])
  if (!result.rowCount) throw new AppError('VERSION_NOT_FOUND', 404, 'version not found')
  return result.rows[0] as VersionRow
}

export async function getVersionFiles(pool: Pool | PoolClient, versionId: number) {
  const result = await pool.query(
    'SELECT path, content, sha256, size FROM version_files WHERE version_id = $1 ORDER BY path',
    [versionId],
  )
  return result.rows.map((row) => ({
    path: String(row.path),
    content: row.content as Buffer,
    sha256: String(row.sha256),
    size: Number(row.size),
  }))
}

export async function replaceVersionFiles(client: PoolClient, versionId: number, files: ParsedFile[]): Promise<void> {
  await client.query('DELETE FROM version_files WHERE version_id = $1', [versionId])
  for (const file of files) {
    await client.query(
      'INSERT INTO version_files (version_id, path, content, sha256, size) VALUES ($1, $2, $3, $4, $5)',
      [versionId, file.path, file.content, file.hash, file.size],
    )
  }
}

export function filesJsonValue(files: ParsedFile[]): string {
  return JSON.stringify(
    files.map((file) => ({ path: file.path, hash: `sha256:${file.hash}`, size: file.size })),
  )
}

export async function appSummary(pool: Pool, appId: string): Promise<Record<string, unknown>> {
  const result = await pool.query(
    `SELECT a.app_id, a.name, a.created_at, a.updated_at,
       (SELECT package_version FROM versions WHERE id = rs.stable_version_id) AS stable_version,
       (SELECT package_version FROM versions WHERE id = rs.previous_stable_version_id) AS previous_version,
       (SELECT package_version FROM versions WHERE id = rs.canary_version_id) AS canary_version,
       COALESCE(rs.canary_percent, 0) AS canary_percent,
       COALESCE(rs.canary_devices, '[]'::jsonb) AS canary_devices
     FROM apps a LEFT JOIN release_state rs ON rs.app_id = a.app_id
     WHERE a.app_id = $1`,
    [appId],
  )
  if (!result.rowCount) throw new AppError('APP_NOT_FOUND', 404, 'app not found')
  const row = result.rows[0]
  return {
    appId: String(row.app_id),
    name: String(row.name),
    createdAt: iso(row.created_at),
    updatedAt: iso(row.updated_at),
    stableVersion: row.stable_version ?? null,
    previousVersion: row.previous_version ?? null,
    canaryVersion: row.canary_version ?? null,
    canaryPercent: Number(row.canary_percent),
    canaryDevices: Array.isArray(row.canary_devices) ? row.canary_devices : [],
  }
}

export async function releaseStateView(pool: Pool, appId: string): Promise<{
  stateId: number
  view: ReleaseStateView
  stableId: number | null
  previousId: number | null
  canaryId: number | null
}> {
  const result = await pool.query(
    `SELECT rs.app_id, rs.stable_version_id, rs.previous_stable_version_id,
            rs.canary_version_id, rs.canary_percent, rs.canary_devices,
            s.package_version AS stable_version,
            p.package_version AS previous_version,
            c.package_version AS canary_version
     FROM release_state rs
     LEFT JOIN versions s ON s.id = rs.stable_version_id
     LEFT JOIN versions p ON p.id = rs.previous_stable_version_id
     LEFT JOIN versions c ON c.id = rs.canary_version_id
     WHERE rs.app_id = $1`,
    [appId],
  )
  if (!result.rowCount) throw new AppError('APP_NOT_FOUND', 404, 'app not found')
  const row = result.rows[0]
  const devices = Array.isArray(row.canary_devices) ? (row.canary_devices as string[]) : []
  return {
    stateId: Number(row.stable_version_id ?? 0),
    stableId: numOrNull(row.stable_version_id),
    previousId: numOrNull(row.previous_stable_version_id),
    canaryId: numOrNull(row.canary_version_id),
    view: {
      appId,
      stableVersion: row.stable_version ?? null,
      previousVersion: row.previous_version ?? null,
      canaryVersion: row.canary_version ?? null,
      canaryPercent: Number(row.canary_percent),
      canaryDevices: devices.map(String),
    },
  }
}

export async function signBytes(
  pool: Pool,
  deps: RouteDeps,
  auth: AuthUser,
  appId: string,
  version: string,
  bytes: Buffer,
  action: string,
): Promise<{ algorithm: 'ed25519'; keyId: string; value: string }> {
  const key = await getKeyConfig(pool)
  if (!key) throw new AppError('KEY_NOT_CONFIGURED', 409, 'key configuration is missing')
  try {
    const signature = await signManifestBytes({
      url: key.signerUrl,
      token: deps.config.signerToken,
      keyId: key.keyId,
      manifestBytes: bytes,
    })
    await recordAudit(pool, {
      actorId: String(auth.id),
      action,
      targetType: 'version',
      targetId: `${appId}@${version}`,
      outcome: 'ok',
      detail: { keyId: key.keyId },
    })
    return signature
  } catch (error) {
    await recordAudit(pool, {
      actorId: String(auth.id),
      action,
      targetType: 'version',
      targetId: `${appId}@${version}`,
      outcome: 'failed',
      detail: { keyId: key.keyId },
    })
    throw error
  }
}

