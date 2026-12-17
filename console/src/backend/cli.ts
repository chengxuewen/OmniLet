import { createUser } from './auth'
import { recordAudit } from './audit'
import { createPool, runMigrations } from './db'
import { isRole } from './types'

const [command, username, roleArg] = process.argv.slice(2)

async function main(): Promise<void> {
  if (command !== 'create-user' || !username || !roleArg || !isRole(roleArg)) {
    console.error('usage: cli.ts create-user <username> <admin|operator|reviewer>')
    console.error('password is read from OMNILET_USER_PASSWORD; DATABASE_URL is required')
    process.exit(2)
  }
  const password = process.env.OMNILET_USER_PASSWORD ?? ''
  const databaseUrl = process.env.DATABASE_URL
  if (!databaseUrl) {
    console.error('DATABASE_URL is required')
    process.exit(2)
  }
  if (!password) {
    console.error('OMNILET_USER_PASSWORD is required')
    process.exit(2)
  }
  const pool = createPool(databaseUrl)
  try {
    await runMigrations(pool)
    const user = await createUser(pool, username, password, roleArg)
    await recordAudit(pool, {
      actorId: 'cli',
      action: 'user.create',
      targetType: 'user',
      targetId: user.username,
      outcome: 'ok',
      detail: { role: user.role },
    })
    console.log(`created user ${user.username} (${user.role})`)
  } finally {
    await pool.end()
  }
}

main().catch((error) => {
  console.error(error instanceof Error ? error.message : String(error))
  process.exit(1)
})
