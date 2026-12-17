import type { Pool } from 'pg'
import type { ConsoleConfig } from './config'
import { AppError } from './errors'

export interface KeyConfig {
  keyId: string
  publicKeyB64: string
  signerUrl: string
  updatedBy: string
  updatedAt: string
}

function mapKeyRow(row: Record<string, unknown>): KeyConfig {
  return {
    keyId: String(row.key_id),
    publicKeyB64: String(row.public_key_b64),
    signerUrl: String(row.signer_url),
    updatedBy: String(row.updated_by),
    updatedAt: new Date(String(row.updated_at)).toISOString(),
  }
}

export function validateKeyFields(input: {
  keyId?: unknown
  publicKeyB64?: unknown
  signerUrl?: unknown
}): { keyId: string; publicKeyB64: string; signerUrl: string } {
  const keyId = typeof input.keyId === 'string' ? input.keyId.trim() : ''
  const publicKeyB64 = typeof input.publicKeyB64 === 'string' ? input.publicKeyB64.trim() : ''
  const signerUrl = typeof input.signerUrl === 'string' ? input.signerUrl.trim() : ''
  if (!keyId || keyId.length > 128) throw new AppError('INVALID_KEY_CONFIG', 400, 'keyId is required')
  if (!signerUrl || !/^https?:\/\//.test(signerUrl)) {
    throw new AppError('INVALID_KEY_CONFIG', 400, 'signerUrl must be http(s)')
  }
  const raw = Buffer.from(publicKeyB64, 'base64')
  if (raw.length !== 32) {
    throw new AppError('INVALID_KEY_CONFIG', 400, 'publicKeyB64 must decode to 32 bytes')
  }
  return { keyId, publicKeyB64, signerUrl }
}

export async function ensureKeyConfig(pool: Pool, config: ConsoleConfig): Promise<void> {
  if (!config.signerKeyId || !config.signerPublicKeyB64 || !config.signerUrl) return
  const fields = validateKeyFields({
    keyId: config.signerKeyId,
    publicKeyB64: config.signerPublicKeyB64,
    signerUrl: config.signerUrl,
  })
  await pool.query(
    `INSERT INTO key_config (id, key_id, public_key_b64, signer_url, updated_by)
     VALUES (1, $1, $2, $3, 'bootstrap')
     ON CONFLICT (id) DO NOTHING`,
    [fields.keyId, fields.publicKeyB64, fields.signerUrl],
  )
}

export async function getKeyConfig(pool: Pool): Promise<KeyConfig | null> {
  const result = await pool.query('SELECT * FROM key_config WHERE id = 1')
  if (!result.rowCount) return null
  return mapKeyRow(result.rows[0])
}

export async function updateKeyConfig(
  pool: Pool,
  fields: { keyId: string; publicKeyB64: string; signerUrl: string },
  updatedBy: string,
): Promise<KeyConfig> {
  const result = await pool.query(
    `INSERT INTO key_config (id, key_id, public_key_b64, signer_url, updated_by, updated_at)
     VALUES (1, $1, $2, $3, $4, now())
     ON CONFLICT (id) DO UPDATE SET
       key_id = EXCLUDED.key_id,
       public_key_b64 = EXCLUDED.public_key_b64,
       signer_url = EXCLUDED.signer_url,
       updated_by = EXCLUDED.updated_by,
       updated_at = now()
     RETURNING *`,
    [fields.keyId, fields.publicKeyB64, fields.signerUrl, updatedBy],
  )
  return mapKeyRow(result.rows[0])
}
