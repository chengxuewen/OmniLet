export class ApiError extends Error {
  constructor(
    public readonly status: number,
    public readonly code: string,
    message: string,
  ) {
    super(message)
    this.name = 'ApiError'
  }
}

let csrfToken = ''

export function setCsrfToken(token: string): void {
  csrfToken = token
}

export interface User {
  id: number
  username: string
  role: 'admin' | 'operator' | 'reviewer'
}

export interface AppSummary {
  appId: string
  name: string
  stableVersion: string | null
  previousVersion: string | null
  canaryVersion: string | null
  canaryPercent: number
  canaryDevices: string[]
}

export interface VersionSummary {
  id: number
  appId: string
  packageVersion: string
  minEngineVersion: string
  state: string
  files: Array<{ path: string; hash: string; size: number }>
  rejectionReason: string | null
  submittedBy: number | null
  submittedAt: string | null
}

export interface ReviewItem {
  id: number
  appId: string
  packageVersion: string
  state: string
  reason: string | null
  submittedByUsername: string | null
  submittedAt: string | null
  createdAt: string | null
  decidedAt: string | null
}

export interface KeyConfig {
  keyId: string
  publicKeyB64: string
  signerUrl: string
  updatedBy: string
  updatedAt: string
}

export interface AuditEvent {
  id: number
  ts: string
  actorId: string
  action: string
  targetType: string
  targetId: string
  outcome: string
  detail: unknown
}

async function request<T>(
  path: string,
  options: { method?: string; body?: unknown } = {},
): Promise<T> {
  const method = options.method ?? 'GET'
  const headers: Record<string, string> = {}
  if (options.body !== undefined) headers['content-type'] = 'application/json'
  if (!['GET', 'HEAD'].includes(method) && csrfToken) headers['x-csrf-token'] = csrfToken
  const response = await fetch(path, {
    method,
    headers,
    credentials: 'include',
    body: options.body === undefined ? undefined : JSON.stringify(options.body),
  })
  let data: unknown = null
  try {
    data = await response.json()
  } catch {
    data = null
  }
  if (!response.ok) {
    const err = (data as { error?: { code?: string; message?: string } } | null)?.error
    throw new ApiError(response.status, err?.code ?? 'REQUEST_FAILED', err?.message ?? response.statusText)
  }
  return data as T
}

export async function me(): Promise<{ user: User; csrfToken: string }> {
  return request('/api/auth/me')
}

export async function login(
  username: string,
  password: string,
): Promise<{ user: User; csrfToken: string }> {
  return request('/api/auth/login', { method: 'POST', body: { username, password } })
}

export async function logout(): Promise<void> {
  await request('/api/auth/logout', { method: 'POST' })
}

export async function listApps(): Promise<AppSummary[]> {
  return (await request<{ apps: AppSummary[] }>('/api/apps')).apps
}

export async function createApp(appId: string, name: string): Promise<AppSummary> {
  return (await request<{ app: AppSummary }>('/api/apps', { method: 'POST', body: { appId, name } })).app
}

export async function getApp(appId: string): Promise<AppSummary> {
  return (await request<{ app: AppSummary }>(`/api/apps/${encodeURIComponent(appId)}`)).app
}

export async function updateApp(appId: string, name: string): Promise<AppSummary> {
  return (
    await request<{ app: AppSummary }>(`/api/apps/${encodeURIComponent(appId)}`, {
      method: 'PATCH',
      body: { name },
    })
  ).app
}

export async function deleteApp(appId: string): Promise<void> {
  await request(`/api/apps/${encodeURIComponent(appId)}`, { method: 'DELETE' })
}

export async function listVersions(appId: string): Promise<VersionSummary[]> {
  return (await request<{ versions: VersionSummary[] }>(`/api/apps/${encodeURIComponent(appId)}/versions`))
    .versions
}

export async function createVersion(
  appId: string,
  packageVersion: string,
  files: Array<{ path: string; contentBase64: string }>,
): Promise<VersionSummary> {
  return (
    await request<{ version: VersionSummary }>(`/api/apps/${encodeURIComponent(appId)}/versions`, {
      method: 'POST',
      body: { packageVersion, files },
    })
  ).version
}

export async function submitVersion(appId: string, version: string): Promise<void> {
  await request(`/api/apps/${encodeURIComponent(appId)}/versions/${encodeURIComponent(version)}/submit`, {
    method: 'POST',
  })
}

export async function listReviews(): Promise<ReviewItem[]> {
  return (await request<{ reviews: ReviewItem[] }>('/api/reviews')).reviews
}

export async function approveReview(id: number): Promise<void> {
  await request(`/api/reviews/${id}/approve`, { method: 'POST' })
}

export async function rejectReview(id: number, reason: string): Promise<void> {
  await request(`/api/reviews/${id}/reject`, { method: 'POST', body: { reason } })
}

export async function publishVersion(
  appId: string,
  version: string,
  channel: 'stable' | 'canary',
  canaryPercent?: number,
  canaryDevices?: string[],
): Promise<void> {
  await request(`/api/apps/${encodeURIComponent(appId)}/versions/${encodeURIComponent(version)}/publish`, {
    method: 'POST',
    body: { channel, canaryPercent, canaryDevices },
  })
}

export async function promoteCanary(appId: string): Promise<void> {
  await request(`/api/apps/${encodeURIComponent(appId)}/canary/promote`, { method: 'POST' })
}

export async function rollbackApp(appId: string): Promise<void> {
  await request(`/api/apps/${encodeURIComponent(appId)}/rollback`, { method: 'POST' })
}

export async function disableVersion(appId: string, version: string): Promise<void> {
  await request(`/api/apps/${encodeURIComponent(appId)}/versions/${encodeURIComponent(version)}/disable`, {
    method: 'POST',
  })
}

export async function getKeyConfig(): Promise<KeyConfig | null> {
  return (await request<{ key: KeyConfig | null }>('/api/settings/key')).key
}

export async function saveKeyConfig(key: {
  keyId: string
  publicKeyB64: string
  signerUrl: string
}): Promise<KeyConfig> {
  return (await request<{ key: KeyConfig }>('/api/settings/key', { method: 'PUT', body: key })).key
}

export async function listAudit(): Promise<AuditEvent[]> {
  return (await request<{ events: AuditEvent[] }>('/api/audit?limit=100')).events
}
