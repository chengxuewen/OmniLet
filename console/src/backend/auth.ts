import { createHash, randomBytes, scryptSync, timingSafeEqual } from 'node:crypto'
import type { Pool } from 'pg'
import type { AuthUser, Role } from './types'

const SCRYPT_N = 16384
const SCRYPT_R = 8
const SCRYPT_P = 1
const KEY_LEN = 64
const SESSION_TTL_SECONDS = Number(process.env.OMNILET_SESSION_TTL_SECONDS ?? 8 * 3600)

export function hashPassword(password: string): string {
  const salt = randomBytes(16)
  const derived = scryptSync(password, salt, KEY_LEN, {
    N: SCRYPT_N,
    r: SCRYPT_R,
    p: SCRYPT_P,
  })
  return `scrypt$${SCRYPT_N}$${SCRYPT_R}$${SCRYPT_P}$${salt.toString('hex')}$${derived.toString('hex')}`
}

export function verifyPassword(password: string, stored: string): boolean {
  const parts = stored.split('$')
  if (parts.length !== 6 || parts[0] !== 'scrypt') return false
  const n = Number(parts[1])
  const r = Number(parts[2])
  const p = Number(parts[3])
  const salt = Buffer.from(parts[4], 'hex')
  const expected = Buffer.from(parts[5], 'hex')
  if (!Number.isFinite(n) || !Number.isFinite(r) || !Number.isFinite(p)) return false
  const derived = scryptSync(password, salt, expected.length, { N: n, r, p })
  return derived.length === expected.length && timingSafeEqual(derived, expected)
}

export function hashToken(token: string): string {
  return createHash('sha256').update(token).digest('hex')
}

export interface SessionCredentials {
  token: string
  csrfToken: string
  expiresAt: Date
  ttlSeconds: number
}

export async function createSession(pool: Pool, userId: number): Promise<SessionCredentials> {
  const token = randomBytes(32).toString('base64url')
  const csrfToken = randomBytes(24).toString('base64url')
  const ttlSeconds = SESSION_TTL_SECONDS
  const expiresAt = new Date(Date.now() + ttlSeconds * 1000)
  await pool.query(
    'INSERT INTO sessions (token_hash, user_id, csrf_token, expires_at) VALUES ($1, $2, $3, $4)',
    [hashToken(token), userId, csrfToken, expiresAt],
  )
  return { token, csrfToken, expiresAt, ttlSeconds }
}

export function sessionCookie(token: string, ttlSeconds: number): string {
  const secure = process.env.OMNILET_COOKIE_SECURE === '1' ? '; Secure' : ''
  return `omnilet_session=${token}; HttpOnly; SameSite=Strict; Path=/; Max-Age=${ttlSeconds}${secure}`
}

export function clearSessionCookie(): string {
  return 'omnilet_session=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0'
}

export function parseSessionToken(cookieHeader: string | null): string | null {
  if (!cookieHeader) return null
  for (const part of cookieHeader.split(';')) {
    const trimmed = part.trim()
    const eq = trimmed.indexOf('=')
    if (eq <= 0) continue
    if (trimmed.slice(0, eq) === 'omnilet_session') {
      const value = trimmed.slice(eq + 1)
      return value.length > 0 ? value : null
    }
  }
  return null
}

export async function getAuth(request: Request, pool: Pool): Promise<AuthUser | null> {
  const token = parseSessionToken(request.headers.get('cookie'))
  if (!token) return null
  const result = await pool.query(
    `SELECT u.id, u.username, u.role, s.csrf_token
     FROM sessions s JOIN users u ON u.id = s.user_id
     WHERE s.token_hash = $1 AND s.expires_at > now()`,
    [hashToken(token)],
  )
  if (!result.rowCount) return null
  const row = result.rows[0]
  return {
    id: Number(row.id),
    username: String(row.username),
    role: String(row.role) as Role,
    csrfToken: String(row.csrf_token),
  }
}

export async function deleteSession(pool: Pool, token: string): Promise<void> {
  await pool.query('DELETE FROM sessions WHERE token_hash = $1', [hashToken(token)])
}

export interface StoredUser {
  id: number
  username: string
  role: Role
  passwordHash: string
}

export async function findUserByUsername(pool: Pool, username: string): Promise<StoredUser | null> {
  const result = await pool.query(
    'SELECT id, username, role, password_hash FROM users WHERE username = $1',
    [username],
  )
  if (!result.rowCount) return null
  const row = result.rows[0]
  return {
    id: Number(row.id),
    username: String(row.username),
    role: String(row.role) as Role,
    passwordHash: String(row.password_hash),
  }
}

export async function createUser(
  pool: Pool,
  username: string,
  password: string,
  role: Role,
): Promise<{ id: number; username: string; role: Role }> {
  if (!/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/.test(username)) {
    throw new Error('invalid username')
  }
  if (password.length < 8) throw new Error('password must be at least 8 characters')
  const passwordHash = hashPassword(password)
  const result = await pool.query(
    'INSERT INTO users (username, password_hash, role) VALUES ($1, $2, $3) RETURNING id, username, role',
    [username, passwordHash, role],
  )
  const row = result.rows[0]
  return { id: Number(row.id), username: String(row.username), role: String(row.role) as Role }
}

export class LoginLimiter {
  private readonly attempts = new Map<string, { count: number; resetAt: number }>()

  constructor(
    private readonly maxAttempts = 5,
    private readonly windowMs = 60_000,
  ) {}

  allowed(key: string): boolean {
    const entry = this.attempts.get(key)
    if (!entry) return true
    if (Date.now() >= entry.resetAt) {
      this.attempts.delete(key)
      return true
    }
    return entry.count < this.maxAttempts
  }

  recordFailure(key: string): void {
    const now = Date.now()
    const entry = this.attempts.get(key)
    if (!entry || now >= entry.resetAt) {
      this.attempts.set(key, { count: 1, resetAt: now + this.windowMs })
    } else {
      entry.count += 1
    }
  }

  recordSuccess(key: string): void {
    this.attempts.delete(key)
  }
}
