import { createPublicKey, verify } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { startSignerService, type RunningSigner } from '../../src/backend/signer-service'
import { signManifestBytes } from '../../src/backend/signer'

const KEY_PATH = fileURLToPath(new URL('../../../packages/keys/dev-1.private.pem', import.meta.url))
const PUBLIC_PEM = fileURLToPath(new URL('../../../packages/keys/dev-1.public.pem', import.meta.url))
const TOKEN = 'signer-test-token'

let signer: RunningSigner

beforeAll(async () => {
  signer = await startSignerService({ keyPath: KEY_PATH, keyId: 'dev-1', token: TOKEN, port: 0 })
})

afterAll(async () => {
  await signer.close()
})

describe('sign-only service', () => {
  it('signs exact bytes and rejects bad tokens or key ids', async () => {
    const bytes = Buffer.from('{"exact":true}\n')
    const response = await fetch(`${signer.url}/sign`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', authorization: `Bearer ${TOKEN}` },
      body: JSON.stringify({ keyId: 'dev-1', manifestBase64: bytes.toString('base64') }),
    })
    expect(response.status).toBe(200)
    const body = (await response.json()) as { algorithm: string; keyId: string; value: string }
    expect(body.algorithm).toBe('ed25519')
    expect(body.keyId).toBe('dev-1')
    expect(JSON.stringify(body)).not.toContain('PRIVATE KEY')
    const ok = verify(
      null,
      bytes,
      { key: createPublicKey(readFileSync(PUBLIC_PEM)) },
      Buffer.from(body.value, 'base64'),
    )
    expect(ok).toBe(true)

    const badToken = await fetch(`${signer.url}/sign`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', authorization: 'Bearer wrong' },
      body: JSON.stringify({ keyId: 'dev-1', manifestBase64: bytes.toString('base64') }),
    })
    expect(badToken.status).toBe(401)
    const badKey = await fetch(`${signer.url}/sign`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', authorization: `Bearer ${TOKEN}` },
      body: JSON.stringify({ keyId: 'other', manifestBase64: bytes.toString('base64') }),
    })
    expect(badKey.status).toBe(400)

    const viaClient = await signManifestBytes({ url: signer.url, token: TOKEN, keyId: 'dev-1', manifestBytes: bytes })
    expect(viaClient.keyId).toBe('dev-1')
    let rejectedCode = ''
    try {
      await signManifestBytes({ url: signer.url, token: 'wrong', keyId: 'dev-1', manifestBytes: bytes })
    } catch (error) {
      rejectedCode = (error as { code?: string }).code ?? ''
    }
    expect(rejectedCode).toBe('SIGNER_REJECTED')
  })

  it('exposes health without key material', async () => {
    const res = await fetch(`${signer.url}/healthz`)
    expect(res.status).toBe(200)
    expect(await res.json()).toEqual({ status: 'ok' })
  })
})
