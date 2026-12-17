import { spawnSync } from 'node:child_process'
import { mkdtempSync, mkdirSync, readFileSync, rmSync } from 'node:fs'
import { createServer } from 'node:net'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { Client } from 'pg'

export interface TempPg {
  url: string
  port: number
  dir: string
  stop: () => Promise<void>
}

function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const server = createServer()
    server.on('error', reject)
    server.listen(0, '127.0.0.1', () => {
      const address = server.address()
      if (!address || typeof address === 'string') {
        server.close(() => reject(new Error('no port assigned')))
        return
      }
      const port = address.port
      server.close(() => resolve(port))
    })
  })
}

function run(command: string, args: string[], env: NodeJS.ProcessEnv): void {
  const result = spawnSync(command, args, { encoding: 'utf8', env })
  if (result.status !== 0) {
    throw new Error(`${command} ${args.join(' ')} failed: ${result.stderr || result.stdout}`)
  }
}

export async function startTempPostgres(): Promise<TempPg> {
  const dir = mkdtempSync(join(tmpdir(), 'omnilet-console-pg-'))
  const dataDir = join(dir, 'data')
  const sockDir = join(dir, 'sock')
  mkdirSync(sockDir)
  const port = await freePort()
  const env = { ...process.env, LC_ALL: 'C', LANG: 'C' }
  run('initdb', ['-D', dataDir, '-A', 'trust', '-U', 'postgres', '--no-locale', '--encoding=UTF8'], env)
  const logFile = join(dir, 'pg.log')
  try {
    run(
      'pg_ctl',
      ['-D', dataDir, '-l', logFile, '-o', `-p ${port} -h 127.0.0.1 -k ${sockDir}`, '-w', 'start'],
      env,
    )
  } catch (error) {
    const log = (() => {
      try {
        return readFileSync(logFile, 'utf8')
      } catch {
        return ''
      }
    })()
    throw new Error(`${String(error)}\n${log}`)
  }
  const client = new Client({ connectionString: `postgres://postgres@127.0.0.1:${port}/postgres` })
  await client.connect()
  await client.query('CREATE DATABASE console_test')
  await client.end()
  return {
    url: `postgres://postgres@127.0.0.1:${port}/console_test`,
    port,
    dir,
    stop: async () => {
      spawnSync('pg_ctl', ['-D', dataDir, 'stop', '-m', 'immediate', '-w'], { encoding: 'utf8', env })
      rmSync(dir, { recursive: true, force: true })
    },
  }
}
