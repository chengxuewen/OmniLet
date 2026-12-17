import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { createApp } from '../../src/backend/app'
import { createPool, runMigrations } from '../../src/backend/db'
import { createUser, hashToken, hashPassword } from '../../src/backend/auth'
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

describe('console auth foundation', () => {
  it('health reports database ok', async () => {
    const app = createApp({ pool })
    const res = await app.request('/healthz')
    expect(res.status).toBe(200)
    expect(await res.json()).toEqual({ status: 'ok', db: 'ok' })
  })

  it('requires authentication for /api/auth/me', async () => {
    const app = createApp({ pool })
    const res = await app.request('/api/auth/me')
    expect(res.status).toBe(401)
    const body = (await res.json()) as { error: { code: string } }
    expect(body.error.code).toBe('UNAUTHENTICATED')
  })

  it('rejects wrong password and accepts correct password with secure session cookie', async () => {
    const app = createApp({ pool })
    const wrong = await login(app, 'operator', 'wrong-password')
    expect(wrong.res.status).toBe(401)
    const ok = await login(app, 'operator', 'operator-pass-123')
    expect(ok.res.status).toBe(200)
    expect(ok.body.user).toMatchObject({ username: 'operator', role: 'operator' })
    const setCookie = ok.res.headers.get('set-cookie') ?? ''
    expect(setCookie).toContain('HttpOnly')
    expect(setCookie).toContain('SameSite=Strict')

    const me = await app.request('/api/auth/me', { headers: authHeaders(ok.cookie) })
    expect(me.status).toBe(200)
    const meBody = (await me.json()) as { user: { username: string }; csrfToken: string }
    expect(meBody.user.username).toBe('operator')
    expect(meBody.csrfToken).toBe(ok.csrfToken)
  })

  it('stores no plaintext passwords or session tokens', async () => {
    const app = createApp({ pool })
    const ok = await login(app, 'admin', 'admin-pass-123')
    const token = ok.cookie.split('=')[1]
    const users = await pool.query('SELECT password_hash FROM users')
    for (const row of users.rows) {
      expect(String(row.password_hash)).not.toContain('pass-123')
      expect(String(row.password_hash)).toMatch(/^scrypt\$/)
    }
    const sessions = await pool.query('SELECT token_hash FROM sessions')
    const hashes = sessions.rows.map((row) => String(row.token_hash))
    expect(hashes).toContain(hashToken(token))
    expect(hashes).not.toContain(token)
    expect(hashPassword('x')).not.toBe(hashPassword('x'))
  })

  it('requires CSRF token on mutating requests and invalidates session on logout', async () => {
    const app = createApp({ pool })
    const ok = await login(app, 'operator', 'operator-pass-123')
    const noCsrf = await app.request('/api/auth/logout', {
      method: 'POST',
      headers: authHeaders(ok.cookie),
    })
    expect(noCsrf.status).toBe(403)
    expect(((await noCsrf.json()) as { error: { code: string } }).error.code).toBe('CSRF_INVALID')

    const out = await app.request('/api/auth/logout', {
      method: 'POST',
      headers: authHeaders(ok.cookie, ok.csrfToken),
    })
    expect(out.status).toBe(200)
    const me = await app.request('/api/auth/me', { headers: authHeaders(ok.cookie) })
    expect(me.status).toBe(401)
  })

  it('rate limits repeated failed logins', async () => {
    const app = createApp({ pool })
    const username = 'ratelimit-user'
    for (let i = 0; i < 5; i += 1) {
      const res = await app.request('/api/auth/login', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ username, password: 'wrong-password' }),
      })
      expect(res.status).toBe(401)
    }
    const blocked = await app.request('/api/auth/login', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ username, password: 'wrong-password' }),
    })
    expect(blocked.status).toBe(429)
    expect(((await blocked.json()) as { error: { code: string } }).error.code).toBe('RATE_LIMITED')
  })
})
