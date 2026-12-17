export type Role = 'admin' | 'operator' | 'reviewer'

export const ROLES: readonly Role[] = ['admin', 'operator', 'reviewer']

export interface AuthUser {
  id: number
  username: string
  role: Role
  csrfToken: string
}

export interface AuditInput {
  actorId: string
  action: string
  targetType: string
  targetId: string
  outcome: string
  detail?: Record<string, unknown>
}

export function isRole(value: string): value is Role {
  return (ROLES as readonly string[]).includes(value)
}
