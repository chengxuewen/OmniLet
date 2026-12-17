import { existsSync, readFileSync, statSync } from 'node:fs'
import { extname, join, resolve, sep } from 'node:path'
import { Hono, type Context } from 'hono'
import type { ContentfulStatusCode } from 'hono/utils/http-status'
import type { Pool } from 'pg'
import {
  LoginLimiter,
  clearSessionCookie,
  createSession,
  deleteSession,
  findUserByUsername,
  getAuth,
  parseSessionToken,
  sessionCookie,
  verifyPassword,
} from './auth'
import { listAuditEvents, recordAudit } from './audit'
import { loadConfigFromEnv, type ConsoleConfig } from './config'
import { isAppError } from './errors'
import { registerDomainRoutes } from './routes'
import type { AuthUser } from './types'

export interface AppOptions {
  pool: Pool
  config?: ConsoleConfig
}

export interface AppEnv {
  Variables: {
    auth: AuthUser
  }
}

function fail(c: Context, status: ContentfulStatusCode, code: string, message: string) {
  return c.json({ error: { code, message } }, status)
}

async function readJson(c: Context): Promise<Record<string, unknown> | null> {
  try {
    const body = await c.req.json()
    if (!body || typeof body !== 'object' || Array.isArray(body)) return null
    return body as Record<string, unknown>
  } catch {
    return null
  }
}

export function createApp(options: AppOptions): Hono<AppEnv> {
  const { pool } = options
  const config = options.config ?? loadConfigFromEnv()
  const limiter = new LoginLimiter()
  const app = new Hono<AppEnv>()

  app.onError((error, c) => {
    if (isAppError(error)) {
      return fail(c, error.status as ContentfulStatusCode, error.code, error.message)
    }
    console.error('request failed:', error instanceof Error ? error.message : 'unknown error')
    return fail(c, 500, 'INTERNAL_ERROR', 'internal server error')
  })

  app.get('/healthz', async (c) => {
    try {
      await pool.query('SELECT 1')
      return c.json({ status: 'ok', db: 'ok' })
    } catch {
      return fail(c, 503, 'DB_UNAVAILABLE', 'database unavailable')
    }
  })

  app.use('/api/*', async (c, next) => {
    if (c.req.path === '/api/auth/login') {
      await next()
      return
    }
    const auth = await getAuth(c.req.raw, pool)
    if (!auth) return fail(c, 401, 'UNAUTHENTICATED', 'authentication required')
    const method = c.req.method.toUpperCase()
    if (!['GET', 'HEAD', 'OPTIONS'].includes(method)) {
      const token = c.req.header('x-csrf-token') ?? ''
      if (token !== auth.csrfToken) return fail(c, 403, 'CSRF_INVALID', 'missing or invalid CSRF token')
    }
    c.set('auth', auth)
    await next()
  })

  app.post('/api/auth/login', async (c) => {
    const body = await readJson(c)
    const username = typeof body?.username === 'string' ? body.username.trim() : ''
    const password = typeof body?.password === 'string' ? body.password : ''
    if (!username || !password) return fail(c, 400, 'INVALID_BODY', 'username and password are required')
    if (!limiter.allowed(username)) {
      await recordAudit(pool, {
        actorId: 'anonymous',
        action: 'auth.login',
        targetType: 'user',
        targetId: username,
        outcome: 'denied',
        detail: { reason: 'rate_limited' },
      })
      return fail(c, 429, 'RATE_LIMITED', 'too many failed login attempts')
    }
    const user = await findUserByUsername(pool, username)
    const valid = user ? verifyPassword(password, user.passwordHash) : false
    if (!user || !valid) {
      limiter.recordFailure(username)
      await recordAudit(pool, {
        actorId: 'anonymous',
        action: 'auth.login',
        targetType: 'user',
        targetId: username,
        outcome: 'failed',
      })
      return fail(c, 401, 'INVALID_CREDENTIALS', 'invalid username or password')
    }
    limiter.recordSuccess(username)
    const session = await createSession(pool, user.id)
    await recordAudit(pool, {
      actorId: String(user.id),
      action: 'auth.login',
      targetType: 'user',
      targetId: user.username,
      outcome: 'ok',
    })
    c.header('Set-Cookie', sessionCookie(session.token, session.ttlSeconds))
    return c.json({
      user: { id: user.id, username: user.username, role: user.role },
      csrfToken: session.csrfToken,
    })
  })

  app.get('/api/auth/me', (c) => {
    const auth = c.get('auth')
    return c.json({
      user: { id: auth.id, username: auth.username, role: auth.role },
      csrfToken: auth.csrfToken,
    })
  })

  app.post('/api/auth/logout', async (c) => {
    const auth = c.get('auth')
    const token = parseSessionToken(c.req.header('cookie') ?? null)
    if (token) await deleteSession(pool, token)
    await recordAudit(pool, {
      actorId: String(auth.id),
      action: 'auth.logout',
      targetType: 'user',
      targetId: auth.username,
      outcome: 'ok',
    })
    c.header('Set-Cookie', clearSessionCookie())
    return c.json({ ok: true })
  })

  app.get('/api/audit', async (c) => {
    const auth = c.get('auth')
    if (auth.role !== 'admin') return fail(c, 403, 'FORBIDDEN', 'admin role required')
    const rawLimit = c.req.query('limit')
    const parsed = rawLimit ? Number(rawLimit) : 100
    const limit = Number.isFinite(parsed) ? Math.min(200, Math.max(1, Math.trunc(parsed))) : 100
    const events = await listAuditEvents(pool, limit)
    return c.json({ events })
  })

  registerDomainRoutes(app, { pool, config })

  if (config.staticDir) {
    const staticRoot = resolve(config.staticDir)
    const types: Record<string, string> = {
      '.html': 'text/html; charset=utf-8',
      '.js': 'text/javascript; charset=utf-8',
      '.css': 'text/css; charset=utf-8',
      '.json': 'application/json',
      '.svg': 'image/svg+xml',
      '.png': 'image/png',
      '.ico': 'image/x-icon',
    }
    app.get('*', (c) => {
      const urlPath = new URL(c.req.url).pathname
      if (urlPath.startsWith('/api/')) return fail(c, 404, 'NOT_FOUND', 'not found')
      let relative: string
      try {
        relative = urlPath === '/' ? 'index.html' : decodeURIComponent(urlPath.slice(1))
      } catch {
        return fail(c, 400, 'BAD_PATH', 'invalid path')
      }
      const target = resolve(staticRoot, relative)
      if (target !== staticRoot && !target.startsWith(`${staticRoot}${sep}`)) {
        return fail(c, 400, 'BAD_PATH', 'invalid path')
      }
      if (existsSync(target) && statSync(target).isFile()) {
        c.header('content-type', types[extname(target)] ?? 'application/octet-stream')
        return c.body(readFileSync(target))
      }
      if (!relative.includes('.')) {
        const indexPath = join(staticRoot, 'index.html')
        if (existsSync(indexPath)) return c.html(readFileSync(indexPath, 'utf8'))
      }
      return fail(c, 404, 'NOT_FOUND', 'not found')
    })
  } else {
    app.get('/api/*', (c) => fail(c, 404, 'NOT_FOUND', 'not found'))
  }
  return app
}
