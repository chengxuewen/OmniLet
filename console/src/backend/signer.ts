import { AppError } from './errors'

export interface SignerCall {
  url: string
  token: string
  keyId: string
  manifestBytes: Buffer
}

export interface SignatureResult {
  algorithm: 'ed25519'
  keyId: string
  value: string
}

export async function signManifestBytes(call: SignerCall): Promise<SignatureResult> {
  if (!call.url) throw new AppError('SIGNER_UNAVAILABLE', 502, 'signer is not configured')
  let response: Response
  try {
    response = await fetch(`${call.url.replace(/\/+$/, '')}/sign`, {
      method: 'POST',
      headers: {
        'content-type': 'application/json',
        authorization: `Bearer ${call.token}`,
      },
      body: JSON.stringify({
        keyId: call.keyId,
        manifestBase64: call.manifestBytes.toString('base64'),
      }),
    })
  } catch {
    throw new AppError('SIGNER_UNAVAILABLE', 502, 'signing service is unavailable')
  }
  if (response.status === 401 || response.status === 403 || response.status === 400) {
    throw new AppError('SIGNER_REJECTED', 502, 'signing service rejected the request')
  }
  if (!response.ok) throw new AppError('SIGNER_UNAVAILABLE', 502, 'signing service returned an error')
  let body: unknown
  try {
    body = await response.json()
  } catch {
    throw new AppError('SIGNER_BAD_RESPONSE', 502, 'signing service returned invalid JSON')
  }
  if (!body || typeof body !== 'object') {
    throw new AppError('SIGNER_BAD_RESPONSE', 502, 'signing service returned an invalid response')
  }
  const data = body as Record<string, unknown>
  if (
    data.algorithm !== 'ed25519' ||
    data.keyId !== call.keyId ||
    typeof data.value !== 'string' ||
    data.value.length === 0
  ) {
    throw new AppError('SIGNER_BAD_RESPONSE', 502, 'signing service returned an invalid signature')
  }
  return { algorithm: 'ed25519', keyId: call.keyId, value: data.value }
}
