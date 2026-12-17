import type { Pool } from 'pg'
import type { AuditInput } from './types'

const SECRET_KEY = /(password|token|secret|private|authorization|cookie)/i

export function sanitizeDetail(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(sanitizeDetail)
  if (value && typeof value === 'object') {
    const out: Record<string, unknown> = {}
    for (const [key, inner] of Object.entries(value as Record<string, unknown>)) {
      if (SECRET_KEY.test(key)) continue
      out[key] = sanitizeDetail(inner)
    }
    return out
  }
  return value
}

export async function recordAudit(
  pool: Pool | { query: Pool['query'] },
  input: AuditInput,
): Promise<void> {
  const detail = input.detail ? sanitizeDetail(input.detail) : {}
  await pool.query(
    `INSERT INTO audit_events (actor_id, action, target_type, target_id, outcome, detail)
     VALUES ($1, $2, $3, $4, $5, $6::jsonb)`,
    [
      input.actorId,
      input.action,
      input.targetType,
      input.targetId,
      input.outcome,
      JSON.stringify(detail),
    ],
  )
}

export interface AuditEventRow {
  id: number
  ts: string
  actorId: string
  action: string
  targetType: string
  targetId: string
  outcome: string
  detail: unknown
}

export async function listAuditEvents(pool: Pool, limit: number): Promise<AuditEventRow[]> {
  const result = await pool.query(
    `SELECT id, ts, actor_id, action, target_type, target_id, outcome, detail
     FROM audit_events ORDER BY id DESC LIMIT $1`,
    [limit],
  )
  return result.rows.map((row) => ({
    id: Number(row.id),
    ts: new Date(row.ts).toISOString(),
    actorId: String(row.actor_id),
    action: String(row.action),
    targetType: String(row.target_type),
    targetId: String(row.target_id),
    outcome: String(row.outcome),
    detail: row.detail,
  }))
}
