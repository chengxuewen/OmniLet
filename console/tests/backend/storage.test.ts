import { spawn } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { createServer } from 'node:net'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterAll, describe, expect, it } from 'vitest'
import { writeDisableList, writePublishedPackage } from '../../src/backend/storage'

const CDN_SCRIPT = fileURLToPath(new URL('../../../scripts/cdn-server.mjs', import.meta.url))
const dirs: string[] = []

afterAll(() => {
  for (const dir of dirs) rmSync(dir, { recursive: true, force: true })
})

function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const server = createServer()
    server.on('error', reject)
    server.listen(0, '127.0.0.1', () => {
      const address = server.address()
      if (!address || typeof address === 'string') {
        server.close(() => reject(new Error('no port')))
        return
      }
      const port = address.port
      server.close(() => resolve(port))
    })
  })
}

describe('local object store and CDN test double', () => {
  it('writes immutable package objects and refuses overwrite or unsafe paths', async () => {
    const root = mkdtempSync(join(tmpdir(), 'omnilet-object-store-'))
    dirs.push(root)
    const input = {
      rootDir: root,
      appId: 'dev.omnilet.store',
      version: '1.0.0',
      manifestBytes: Buffer.from('{"schemaVersion":1}\n'),
      manifestSigBytes: Buffer.from('{"algorithm":"ed25519"}\n'),
      files: [{ path: 'index.html', content: Buffer.from('<p>store</p>') }],
    }
    const urls = await writePublishedPackage(input, 'http://127.0.0.1:9000/objects')
    expect(urls.packageBaseUrl).toBe('http://127.0.0.1:9000/objects/dev.omnilet.store/1.0.0')
    await expect(writePublishedPackage(input, 'http://127.0.0.1:9000/objects')).rejects.toMatchObject({
      code: 'OBJECT_EXISTS',
    })
    await expect(
      writePublishedPackage({ ...input, version: '1.0.1', files: [{ path: '../escape', content: Buffer.from('x') }] }, 'http://x'),
    ).rejects.toMatchObject({ code: 'INVALID_PATH' })
    const disabled = await writeDisableList(
      root,
      'http://127.0.0.1:9000/objects',
      'dev.omnilet.store',
      Buffer.from('list'),
      Buffer.from('sig'),
    )
    expect(disabled).toEqual({
      disableListUrl: 'http://127.0.0.1:9000/objects/dev.omnilet.store/disable-list.json',
      disableListSigUrl: 'http://127.0.0.1:9000/objects/dev.omnilet.store/disable-list.json.sig',
    })
    expect(readFileSync(join(root, 'dev.omnilet.store', 'disable-list.json'), 'utf8')).toBe('list')
  })

  it('serves the object store over read-only HTTP and blocks traversal', async () => {
    const root = mkdtempSync(join(tmpdir(), 'omnilet-cdn-'))
    dirs.push(root)
    await writePublishedPackage(
      {
        rootDir: root,
        appId: 'dev.omnilet.cdn',
        version: '1.0.0',
        manifestBytes: Buffer.from('{"schemaVersion":1}\n'),
        manifestSigBytes: Buffer.from('{"algorithm":"ed25519"}\n'),
        files: [{ path: 'index.html', content: Buffer.from('<p>cdn</p>') }],
      },
      'http://127.0.0.1:1/objects',
    )
    const port = await freePort()
    const child = spawn(process.execPath, [CDN_SCRIPT, '--root', root, '--port', String(port)], {
      stdio: ['ignore', 'pipe', 'pipe'],
    })
    try {
      await new Promise<void>((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error('cdn did not start')), 5000)
        child.stdout.on('data', (chunk: Buffer) => {
          if (chunk.toString().includes('LISTENING')) {
            clearTimeout(timer)
            resolve()
          }
        })
        child.once('exit', (code) => reject(new Error(`cdn exited ${code}`)))
      })
      const base = `http://127.0.0.1:${port}`
      const ok = await fetch(`${base}/dev.omnilet.cdn/1.0.0/index.html`)
      expect(ok.status).toBe(200)
      expect(await ok.text()).toBe('<p>cdn</p>')
      const missing = await fetch(`${base}/dev.omnilet.cdn/1.0.0/missing.txt`)
      expect(missing.status).toBe(404)
      const traversal = await fetch(`${base}/%2e%2e/%2e%2e/etc/passwd`)
      expect([400, 403, 404]).toContain(traversal.status)
      const post = await fetch(`${base}/dev.omnilet.cdn/1.0.0/index.html`, { method: 'POST' })
      expect(post.status).toBe(405)
    } finally {
      child.kill('SIGTERM')
    }
  })
})
