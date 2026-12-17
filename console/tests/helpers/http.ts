import type { Hono } from 'hono'
import type { AppEnv } from '../../src/backend/app'

export async function login(
  app: Hono<AppEnv>,
  username: string,
  password: string,
): Promise<{ res: Response; cookie: string; csrfToken: string; body: Record<string, unknown> }> {
  const res = await app.request('/api/auth/login', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ username, password }),
  })
  const setCookie = res.headers.get('set-cookie') ?? ''
  const cookie = setCookie.split(';')[0] ?? ''
  const body = (await res.json()) as Record<string, unknown>
  return { res, cookie, csrfToken: String(body.csrfToken ?? ''), body }
}

export function authHeaders(cookie: string, csrfToken?: string): Record<string, string> {
  const headers: Record<string, string> = { cookie }
  if (csrfToken) headers['x-csrf-token'] = csrfToken
  return headers
}
