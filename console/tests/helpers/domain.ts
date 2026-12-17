import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import type { Pool } from 'pg'
import { createApp, type AppEnv } from '../../src/backend/app'
import { createPool, runMigrations } from '../../src/backend/db'
import { createUser } from '../../src/backend/auth'
import { ensureKeyConfig, updateKeyConfig } from '../../src/backend/keyconfig'
import { startSignerService, type RunningSigner } from '../../src/backend/signer-service'
import { startTempPostgres, type TempPg } from './pg'
import { login } from './http'
import type { Hono } from 'hono'

const KEY_PATH = fileURLToPath(new URL('../../../packages/keys/dev-1.private.pem', import.meta.url))
const PUBLIC_KEY_B64 = readFileSync(
  fileURLToPath(new URL('../../../packages/keys/dev-1.public.b64', import.meta.url)),
  'utf8',
).trim()
const SIGNER_TOKEN = 'test-signer-token'

export interface TestConsole {
  pg: TempPg
  pool: Pool
  app: Hono<AppEnv>
  signer: RunningSigner | null
  objectDir: string
  cleanup: () => Promise<void>
}

export async function createTestConsole(options: {
  startSigner?: boolean
  signerToken?: string
} = {}): Promise<TestConsole> {
  const pg = await startTempPostgres()
  const pool = createPool(pg.url)
  await runMigrations(pool)
  await createUser(pool, 'admin', 'admin-pass-123', 'admin')
  await createUser(pool, 'operator', 'operator-pass-123', 'operator')
  await createUser(pool, 'reviewer', 'reviewer-pass-123', 'reviewer')
  const objectDir = mkdtempSync(join(tmpdir(), 'omnilet-console-objects-'))
  let signer: RunningSigner | null = null
  let signerUrl = 'http://127.0.0.1:1'
  if (options.startSigner !== false) {
    signer = await startSignerService({
      keyPath: KEY_PATH,
      keyId: 'dev-1',
      token: SIGNER_TOKEN,
      port: 0,
    })
    signerUrl = signer.url
  }
  const config = {
    signerUrl,
    signerToken: options.signerToken ?? SIGNER_TOKEN,
    signerKeyId: 'dev-1',
    signerPublicKeyB64: PUBLIC_KEY_B64,
    objectStoreDir: objectDir,
    cdnBaseUrl: 'http://127.0.0.1:1/objects',
  }
  await ensureKeyConfig(pool, config)
  const app = createApp({ pool, config })
  return {
    pg,
    pool,
    app,
    signer,
    objectDir,
    cleanup: async () => {
      if (signer) await signer.close()
      await pool.end()
      await pg.stop()
      rmSync(objectDir, { recursive: true, force: true })
    },
  }
}

export function packageFiles(versionHtml: string): Array<{ path: string; contentBase64: string }> {
  return [
    { path: 'index.html', contentBase64: Buffer.from(versionHtml).toString('base64') },
    {
      path: 'omnilet.manifest.json',
      contentBase64: Buffer.from(JSON.stringify({ omniletManifestVersion: 1, capabilities: ['storage'] })).toString(
        'base64',
      ),
    },
  ]
}

export async function loginAs(
  app: Hono<AppEnv>,
  username: 'admin' | 'operator' | 'reviewer',
): Promise<{ cookie: string; csrfToken: string }> {
  const password = `${username}-pass-123`
  const result = await login(app, username, password)
  if (result.res.status !== 200) throw new Error(`login failed for ${username}: ${result.res.status}`)
  return { cookie: result.cookie, csrfToken: result.csrfToken }
}

export function publicKeyB64(): string {
  return PUBLIC_KEY_B64
}

export async function setSignerUrl(pool: Pool, url: string): Promise<void> {
  await updateKeyConfig(
    pool,
    { keyId: 'dev-1', publicKeyB64: PUBLIC_KEY_B64, signerUrl: url },
    'test',
  )
}
