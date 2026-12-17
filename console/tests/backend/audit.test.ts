import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { createApp } from '../../src/backend/app'
import { createPool, runMigrations } from '../../src/backend/db'
import { createUser } from '../../src/backend/auth'
import { recordAudit } from '../../src/backend/audit'
import { startTempPostgres, type TempPg } from '../helpers/pg'
import { authHeaders, login } from '../helpers/http'
import type { Pool } from 'pg'

let pg: TempPg
let pool: Pool

beforeAll(async () => {
  pg = await startTempPostgres()
  pool = createPool(pg.url)
  await runMigrations(pool)
  await createUser(pool, 'admin', 'admin-pass-123', 'admin')
  await createUser(pool, 'operator', 'operator-pass-123', 'operator')
})

afterAll(async () => {
  await pool.end()
  await pg.stop()
})

describe('append-only audit', () => {
  it('sanitizes secret fields and records safe detail', async () => {
    await recordAudit(pool, {
      actorId: 'system',
      action: 'test.action',
      targetType: 'app',
      targetId: 'dev.app',
      outcome: 'ok',
      detail: {
        safe: 'visible',
        password: 'supersecret',
        nested: { token: 'abc', csrfToken: 'def', privateKey: 'nope', keep: 1 },
      },
    })
    const result = await pool.query("SELECT detail FROM audit_events WHERE action = 'test.action'")
    const detail = result.rows[0].detail as Record<string, unknown>
    expect(detail.safe).toBe('visible')
    expect(result.rows[0].detail).not.toHaveProperty('password')
    expect(detail).not.toHaveProperty('password')
    expect(JSON.stringify(result.rows[0].detail)).not.toContain('supersecret')
    expect(JSON.stringify(result.rows[0].detail)).not.toContain('abc')
    expect(JSON.stringify(result.rows[0].detail)).not.toContain('nope')
    expect(detail.nested).toEqual({ keep: 1 })
  })

  it('allows admin audit read only and never exposes secrets', async () => {
    const app = createApp({ pool })
    const unauth = await app.request('/api/audit')
    expect(unauth.status).toBe(401)
    const op = await login(app, 'operator', 'operator-pass-123')
    const denied = await app.request('/api/audit', { headers: authHeaders(op.cookie) })
    expect(denied.status).toBe(403)
    const admin = await login(app, 'admin', 'admin-pass-123')
    const res = await app.request('/api/audit?limit=50', { headers: authHeaders(admin.cookie) })
    expect(res.status).toBe(200)
    const body = (await res.json()) as { events: Array<{ action: string; detail: unknown }> }
    expect(body.events.some((event) => event.action === 'test.action')).toBe(true)
    const serialized = JSON.stringify(body.events)
    expect(serialized).not.toContain('supersecret')
    expect(serialized).not.toContain('admin-pass-123')
    expect(serialized).not.toContain('operator-pass-123')
  })

  it('rejects UPDATE and DELETE at the database trigger', async () => {
    await recordAudit(pool, {
      actorId: 'system',
      action: 'trigger.test',
      targetType: 'app',
      targetId: 'x',
      outcome: 'ok',
    })
    await expect(pool.query("UPDATE audit_events SET outcome = 'changed' WHERE action = 'trigger.test'")).rejects.toThrow(
      /append-only/,
    )
    await expect(pool.query("DELETE FROM audit_events WHERE action = 'trigger.test'")).rejects.toThrow(/append-only/)
  })
})
