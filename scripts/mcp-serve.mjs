#!/usr/bin/env node
// mcp-serve.mjs — pinned npm-MCP launcher (one path for hosts and probes).
//
// Why: review #16 forbids `npx -y <pkg>` (floating version, unreproducible).
// Installs the pinned package ONCE into .cache/mcp/<name> (gitignored) via the
// shared scripts/mcp-install.mjs, then spawns its bin with registry args.
//
// Usage:
//   node scripts/mcp-serve.mjs --from scripts/mcp-servers.json --name <server> [-- <extra-args...>]
import { spawn } from 'node:child_process'
import { existsSync } from 'node:fs'
import { binPath, ensureInstalled, loadServer } from './mcp-install.mjs'

const argv = process.argv.slice(2)
const sep = argv.indexOf('--')
const pre = sep === -1 ? argv : argv.slice(0, sep)
const extraArgs = sep === -1 ? [] : argv.slice(sep + 1)
let from
let name
for (let i = 0; i < pre.length; i++) {
  if (pre[i] === '--from') from = pre[++i]
  else if (pre[i] === '--name') name = pre[++i]
  else {
    console.error(`[mcp-serve] unknown arg: ${pre[i]}`)
    process.exit(2)
  }
}
if (!from || !name) {
  console.error('[mcp-serve] usage: --from scripts/mcp-servers.json --name <server>')
  process.exit(2)
}
let spec
try {
  spec = loadServer(from, name)
} catch (err) {
  console.error(`[mcp-serve] ${err.message}`)
  process.exit(2)
}
if (spec.kind !== 'npm') {
  console.error(`[mcp-serve] ${name} is not an npm server`)
  process.exit(2)
}
let prefix
try {
  prefix = ensureInstalled(name, spec)
} catch (err) {
  if (err.code === 'PIN_DRIFT' || err.code === 'MISSING_BIN') {
    console.error(`[mcp-serve] ${err.message}`)
    console.error('[mcp-serve] run: pixi run mcp setup')
  } else {
    console.error(`[mcp-serve] install failed: ${err.message}`)
  }
  process.exit(1)
}
const binary = binPath(prefix, spec.bin)
if (!existsSync(binary)) {
  console.error(`[mcp-serve] pinned binary missing: ${binary} (run: pixi run mcp setup)`)
  process.exit(1)
}
const serverArgs = [...extraArgs, ...(Array.isArray(spec.args) ? spec.args : [])]
const child = spawn(binary, serverArgs, { stdio: 'inherit' })
child.on('error', (err) => {
  console.error(`[mcp-serve] failed to start ${spec.bin}:`, err.message)
  process.exit(1)
})
child.on('exit', (code) => process.exit(code ?? 1))
