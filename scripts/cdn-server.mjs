#!/usr/bin/env node
// Lightweight read-only HTTP CDN test double (D38 card 6).
// Usage: node scripts/cdn-server.mjs --root <dir> --port <p>
import { createServer } from 'node:http'
import { readFile, stat } from 'node:fs/promises'
import { resolve, sep } from 'node:path'
import { pathToFileURL } from 'node:url'

function arg(name) {
  const index = process.argv.indexOf(name)
  return index >= 0 ? process.argv[index + 1] : undefined
}

export function startCdnServer(rootDir, port) {
  const root = resolve(rootDir)
  const server = createServer(async (request, response) => {
    const send = (status, body) => {
      response.writeHead(status, { 'content-type': 'application/json', 'cache-control': 'no-store' })
      response.end(JSON.stringify(body))
    }
    try {
      if (request.method !== 'GET' && request.method !== 'HEAD') {
        send(405, { error: 'method not allowed' })
        return
      }
      const rawPath = new URL(request.url ?? '/', 'http://127.0.0.1').pathname
      let decoded
      try {
        decoded = decodeURIComponent(rawPath)
      } catch {
        send(400, { error: 'bad path' })
        return
      }
      if (decoded.includes('\0') || decoded.includes('\\')) {
        send(400, { error: 'bad path' })
        return
      }
      const target = resolve(root, `.${decoded}`)
      if (target !== root && !target.startsWith(`${root}${sep}`)) {
        send(403, { error: 'forbidden' })
        return
      }
      const info = await stat(target)
      if (!info.isFile()) {
        send(404, { error: 'not found' })
        return
      }
      const bytes = await readFile(target)
      const type = target.endsWith('.json')
        ? 'application/json'
        : target.endsWith('.html')
          ? 'text/html; charset=utf-8'
          : target.endsWith('.sig')
            ? 'application/json'
            : 'application/octet-stream'
      response.writeHead(200, {
        'content-type': type,
        'content-length': bytes.length,
        'cache-control': 'public, max-age=31536000, immutable',
      })
      if (request.method === 'HEAD') response.end()
      else response.end(bytes)
    } catch {
      send(404, { error: 'not found' })
    }
  })
  return new Promise((resolveListen, reject) => {
    server.once('error', reject)
    server.listen(port, '127.0.0.1', () => {
      const address = server.address()
      if (!address || typeof address === 'string') {
        server.close()
        reject(new Error('no port assigned'))
        return
      }
      resolveListen({
        url: `http://127.0.0.1:${address.port}`,
        close: () => new Promise((done) => server.close(() => done())),
      })
    })
  })
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const root = arg('--root')
  const port = Number(arg('--port') ?? 0)
  if (!root) {
    console.error('usage: node scripts/cdn-server.mjs --root <dir> --port <p>')
    process.exit(2)
  }
  startCdnServer(root, port)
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
