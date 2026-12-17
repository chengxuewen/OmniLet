import { Pool, type PoolClient } from 'pg'
import { MIGRATIONS } from './migrations'

export function createPool(connectionString: string): Pool {
  return new Pool({ connectionString, max: 10 })
}

export async function runMigrations(pool: Pool): Promise<void> {
  await pool.query(`CREATE TABLE IF NOT EXISTS schema_migrations (
    name TEXT PRIMARY KEY,
    applied_at TIMESTAMPTZ NOT NULL DEFAULT now()
  )`)
  for (const migration of MIGRATIONS) {
    const existing = await pool.query('SELECT 1 FROM schema_migrations WHERE name = $1', [migration.name])
    if (existing.rowCount && existing.rowCount > 0) continue
    const client = await pool.connect()
    try {
      await client.query('BEGIN')
      const again = await client.query('SELECT 1 FROM schema_migrations WHERE name = $1', [migration.name])
      if (!again.rowCount) {
        await client.query(migration.sql)
        await client.query('INSERT INTO schema_migrations (name) VALUES ($1)', [migration.name])
      }
      await client.query('COMMIT')
    } catch (error) {
      await client.query('ROLLBACK')
      throw error
    } finally {
      client.release()
    }
  }
}

export async function withTransaction<T>(
  pool: Pool,
  fn: (client: PoolClient) => Promise<T>,
): Promise<T> {
  const client = await pool.connect()
  try {
    await client.query('BEGIN')
    const result = await fn(client)
    await client.query('COMMIT')
    return result
  } catch (error) {
    await client.query('ROLLBACK')
    throw error
  } finally {
    client.release()
  }
}
