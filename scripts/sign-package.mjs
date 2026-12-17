#!/usr/bin/env node
// sign-package.mjs — recompute an offline package's envelope and sign it (D30 F1).
//
// The compiler signs its own output; this tool is for hand-written packages such as
// examples/demo-app. It writes manifest.json (content hashes, no signature field) and
// then signs those EXACT bytes into manifest.sig — no canonicalization on either side.
//
// Usage: node scripts/sign-package.mjs <package-dir>
// Key:   OMNILET_SIGNING_KEY (PEM path) or the repo's TEST-ONLY packages/keys/dev-1.private.pem.
//        OMNILET_SIGNING_KEY_ID overrides the keyId written into the sig.

import { createHash, createPrivateKey, sign } from 'node:crypto'
import { readFileSync, writeFileSync, readdirSync, statSync } from 'node:fs'
import { join, relative, dirname, sep } from 'node:path'
import { fileURLToPath } from 'node:url'

const repo = join(dirname(fileURLToPath(import.meta.url)), '..')
const dir = process.argv[2]
if (!dir) {
  console.error('usage: node scripts/sign-package.mjs <package-dir>')
  process.exit(2)
}

const ENVELOPE = 'manifest.json'
const SIG = 'manifest.sig'

function walk(root, base = root) {
  const out = []
  for (const name of readdirSync(base).sort()) {
    const abs = join(base, name)
    if (statSync(abs).isDirectory()) out.push(...walk(root, abs))
    else out.push(relative(root, abs).split(sep).join('/'))
  }
  return out
}

const files = walk(dir)
  .filter((p) => p !== ENVELOPE && p !== SIG)
  .map((path) => {
    const bytes = readFileSync(join(dir, path))
    return { path, hash: `sha256:${createHash('sha256').update(bytes).digest('hex')}`, size: bytes.length }
  })

const previous = JSON.parse(readFileSync(join(dir, ENVELOPE), 'utf8'))
if (!previous.appId) {
  console.error('manifest.json has no appId (D37 card 1 requires a signed appId)')
  process.exit(2)
}
const manifest = `${JSON.stringify(
  {
    schemaVersion: previous.schemaVersion ?? 1,
    appId: previous.appId,
    minEngineVersion: previous.minEngineVersion,
    packageVersion: previous.packageVersion,
    files,
  },
  null,
  2,
)}\n`
writeFileSync(join(dir, ENVELOPE), manifest)

const keyPath = process.env.OMNILET_SIGNING_KEY ?? join(repo, 'packages', 'keys', 'dev-1.private.pem')
const keyId = process.env.OMNILET_SIGNING_KEY_ID ?? 'dev-1'
const value = sign(null, Buffer.from(manifest, 'utf8'), createPrivateKey(readFileSync(keyPath))).toString('base64')
writeFileSync(join(dir, SIG), `${JSON.stringify({ algorithm: 'ed25519', keyId, value }, null, 2)}\n`)

console.log(`signed ${dir}: ${files.length} file(s), keyId=${keyId}`)
