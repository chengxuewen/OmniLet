import { spawnSync } from 'node:child_process'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { createPool, runMigrations } from '../../src/backend/db'
import { createUser } from '../../src/backend/auth'
import { recordAudit } from '../../src/backend/audit'
import { startTempPostgres, type TempPg } from '../helpers/pg'
import type { Pool } from 'pg'

const script = fileURLToPath(new URL('../../../scripts/console_backup.sh', import.meta.url))

let source: TempPg
let target: TempPg
let sourcePool: Pool
let targetPool: Pool
let tmp: string

beforeAll(async () => {
  source = await startTempPostgres()
  target = await startTempPostgres()
  sourcePool = createPool(source.url)
  targetPool = createPool(target.url)
  await runMigrations(sourcePool)
  await createUser(sourcePool, 'admin', 'admin-pass-123', 'admin')
  await recordAudit(sourcePool, {
    actorId: 'cli',
    action: 'user.create',
    targetType: 'user',
    targetId: 'admin',
    outcome: 'ok',
  })
  tmp = mkdtempSync(join(tmpdir(), 'omnilet-console-backup-'))
})

afterAll(async () => {
  await sourcePool.end()
  await targetPool.end()
  await source.stop()
  await target.stop()
  rmSync(tmp, { recursive: true, force: true })
})

describe('console backup/restore script', () => {
  it('round-trips users and audit rows into a fresh database', async () => {
    const dumpFile = join(tmp, 'backup.sql')
    const backup = spawnSync('bash', [script, 'backup', source.url, dumpFile], { encoding: 'utf8' })
    expect(backup.status, backup.stderr).toBe(0)
    const restore = spawnSync('bash', [script, 'restore', target.url, dumpFile], { encoding: 'utf8' })
    expect(restore.status, restore.stderr).toBe(0)
    const users = await targetPool.query('SELECT username, role FROM users')
    expect(users.rows).toEqual([{ username: 'admin', role: 'admin' }])
    const audit = await targetPool.query('SELECT action FROM audit_events ORDER BY id')
    expect(audit.rows.map((row) => row.action)).toEqual(['user.create'])
  })

  it('fails non-zero on missing arguments or missing backup file', () => {
    expect(spawnSync('bash', [script, 'backup'], { encoding: 'utf8' }).status).not.toBe(0)
    expect(spawnSync('bash', [script, 'restore', target.url, join(tmp, 'missing.sql')], { encoding: 'utf8' }).status).not.toBe(0)
  })
})
