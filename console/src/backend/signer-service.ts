import { createPrivateKey, sign } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { createServer, type Server } from 'node:http'
import { pathToFileURL } from 'node:url'

export interface SignerServiceOptions {
  keyPath: string
  keyId: string
  token: string
  port: number
}

export interface RunningSigner {
  url: string
  close: () => Promise<void>
}

function readBody(request: import('node:http').IncomingMessage, maxBytes: number): Promise<Buffer> {
  return new Promise((resolve, reject) => {
    const chunks: Buffer[] = []
    let total = 0
    request.on('data', (chunk: Buffer) => {
      total += chunk.length
      if (total > maxBytes) {
        reject(new Error('body too large'))
        request.destroy()
        return
      }
      chunks.push(chunk)
    })
    request.on('end', () => resolve(Buffer.concat(chunks)))
    request.on('error', reject)
  })
}

export function startSignerService(options: SignerServiceOptions): Promise<RunningSigner> {
  if (!options.keyPath || !options.keyId || !options.token) {
    return Promise.reject(new Error('keyPath, keyId, and token are required'))
  }
  const privateKey = createPrivateKey(readFileSync(options.keyPath))
  const server: Server = createServer(async (request, response) => {
    const send = (status: number, body: unknown) => {
      const payload = Buffer.from(JSON.stringify(body))
      response.writeHead(status, {
        'content-type': 'application/json',
        'content-length': payload.length,
        'cache-control': 'no-store',
      })
      response.end(payload)
    }
    try {
      if (request.method === 'GET' && request.url === '/healthz') {
        send(200, { status: 'ok' })
        return
      }
      if (request.method !== 'POST' || request.url !== '/sign') {
        send(404, { error: { code: 'NOT_FOUND', message: 'not found' } })
        return
      }
      if (request.headers.authorization !== `Bearer ${options.token}`) {
        send(401, { error: { code: 'UNAUTHORIZED', message: 'invalid signer token' } })
        return
      }
      const raw = await readBody(request, 4 * 1024 * 1024)
      let body: Record<string, unknown>
      try {
        body = JSON.parse(raw.toString('utf8')) as Record<string, unknown>
      } catch {
        send(400, { error: { code: 'INVALID_JSON', message: 'body must be JSON' } })
        return
      }
      if (body.keyId !== options.keyId) {
        send(400, { error: { code: 'UNKNOWN_KEY_ID', message: 'unknown keyId' } })
        return
      }
      if (typeof body.manifestBase64 !== 'string') {
        send(400, { error: { code: 'INVALID_BODY', message: 'manifestBase64 required' } })
        return
      }
      const bytes = Buffer.from(body.manifestBase64, 'base64')
      if (bytes.length === 0) {
        send(400, { error: { code: 'INVALID_BODY', message: 'manifest bytes empty' } })
        return
      }
      const signature = sign(null, bytes, privateKey).toString('base64')
      send(200, { algorithm: 'ed25519', keyId: options.keyId, value: signature })
    } catch (error) {
      const message = error instanceof Error && error.message === 'body too large' ? 'body too large' : 'internal error'
      send(400, { error: { code: 'BAD_REQUEST', message } })
    }
  })
  return new Promise((resolve, reject) => {
    server.once('error', reject)
    server.listen(options.port, '127.0.0.1', () => {
      const address = server.address()
      if (!address || typeof address === 'string') {
        server.close()
        reject(new Error('no port assigned'))
        return
      }
      resolve({
        url: `http://127.0.0.1:${address.port}`,
        close: () => new Promise<void>((done) => server.close(() => done())),
      })
    })
  })
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const token = process.env.OMNILET_SIGNER_TOKEN ?? ''
  const packagePort = Number(process.env.OMNILET_SIGNER_PORT ?? 8790)
  startSignerService({
    keyPath: process.env.OMNILET_SIGNER_KEY_PATH ?? '',
    keyId: process.env.OMNILET_SIGNER_KEY_ID ?? '',
    token,
    port: packagePort,
  })
    .then((running) => {
      console.log(`LISTENING ${running.url}`)
      const stop = async () => {
        await running.close()
        process.exit(0)
      }
      process.on('SIGTERM', stop)
      process.on('SIGINT', stop)
    })
    .catch((error) => {
      console.error(error instanceof Error ? error.message : String(error))
      process.exit(2)
    })
}
