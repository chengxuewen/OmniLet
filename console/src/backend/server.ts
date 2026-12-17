import { serve } from '@hono/node-server'
import { createApp } from './app'
import { createPool, runMigrations } from './db'

const databaseUrl = process.env.DATABASE_URL
if (!databaseUrl) {
  console.error('DATABASE_URL is required')
  process.exit(2)
}
const port = Number(process.env.CONSOLE_PORT ?? 8787)
const pool = createPool(databaseUrl)
await runMigrations(pool)
const app = createApp({ pool })
const server = serve(
  { fetch: app.fetch, hostname: '127.0.0.1', port },
  (info) => {
    console.log(`LISTENING http://127.0.0.1:${info.port}`)
  },
)
const shutdown = async () => {
  server.close()
  await pool.end()
  process.exit(0)
}
process.on('SIGTERM', shutdown)
process.on('SIGINT', shutdown)
