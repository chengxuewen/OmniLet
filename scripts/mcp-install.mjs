#!/usr/bin/env node
// Shared pinned npm-MCP installer/verifier. Used by scripts/mcp-serve.mjs and
// scripts/mcp-cli.py so host launches and setup share one isolated prefix:
// .cache/mcp/<name>. Never installs into the tracked root manifest.
import { spawnSync } from 'node:child_process'
import { existsSync, readFileSync, rmSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
export const repoRoot = join(here, '..')

export function loadRegistry(from = 'scripts/mcp-servers.json', root = repoRoot) {
  return JSON.parse(readFileSync(resolve(root, from), 'utf8'))
}

export function loadServer(from, name, root = repoRoot) {
  const spec = loadRegistry(from, root)[name]
  if (!spec) throw new Error(`no server "${name}" in ${from}`)
  return spec
}

export function cachePrefix(name, root = repoRoot) {
  return join(root, '.cache', 'mcp', name)
}

export function packageDir(prefix, pkg) {
  const parts = pkg.startsWith('@') ? pkg.split('/') : [pkg]
  return join(prefix, 'node_modules', ...parts)
}

export function installedVersion(prefix, pkg) {
  const manifest = join(packageDir(prefix, pkg), 'package.json')
  if (!existsSync(manifest)) return null
  try {
    return JSON.parse(readFileSync(manifest, 'utf8')).version || null
  } catch {
    return null
  }
}

export function binPath(prefix, bin) {
  const name = process.platform === 'win32' ? `${bin}.cmd` : bin
  return join(prefix, 'node_modules', '.bin', name)
}

export function ensureInstalled(name, spec, { root = repoRoot, repair = false } = {}) {
  const prefix = cachePrefix(name, root)
  const have = installedVersion(prefix, spec.pkg)
  const binOk = existsSync(binPath(prefix, spec.bin))
  if (have === spec.version && binOk) return prefix
  if (!repair && have && have !== spec.version) {
    const err = new Error(
      `pin drift: ${spec.pkg} installed @${have} in ${prefix}, pin wants @${spec.version}`)
    err.code = 'PIN_DRIFT'
    throw err
  }
  if (!repair && have === spec.version && !binOk) {
    const err = new Error(
      `${spec.pkg}@${have} binary missing in ${prefix} (run: pixi run mcp setup)`)
    err.code = 'MISSING_BIN'
    throw err
  }
  if (repair) rmSync(prefix, { recursive: true, force: true })
  const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm'
  process.stderr.write(`[mcp-install] installing ${spec.pkg}@${spec.version} into ${prefix} ...\n`)
  const res = spawnSync(
    npm,
    ['install', '--prefix', prefix, '--no-package-lock', '--save-exact', `${spec.pkg}@${spec.version}`],
    { cwd: root, stdio: ['ignore', 'pipe', 'inherit'] },
  )
  if (res.stdout && res.stdout.length) process.stderr.write(res.stdout)
  if (res.error) throw new Error(`install failed: ${res.error.message}`)
  if (res.status !== 0) {
    const err = new Error(`npm install exited ${res.status ?? 1}`)
    err.code = 'INSTALL_FAILED'
    throw err
  }
  const after = installedVersion(prefix, spec.pkg)
  if (after !== spec.version) {
    throw new Error(`install did not reach pin: ${spec.pkg} installed @${after || 'missing'}, pin wants @${spec.version}`)
  }
  if (!existsSync(binPath(prefix, spec.bin))) {
    throw new Error(`install did not produce binary: ${binPath(prefix, spec.bin)}`)
  }
  return prefix
}

function main(argv) {
  let from = 'scripts/mcp-servers.json'
  let name
  let repair = false
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--from') from = argv[++i]
    else if (argv[i] === '--name') name = argv[++i]
    else if (argv[i] === '--repair') repair = true
    else {
      process.stderr.write(`[mcp-install] unknown arg: ${argv[i]}\n`)
      return 2
    }
  }
  if (!name || !from) {
    process.stderr.write('usage: node scripts/mcp-install.mjs --from scripts/mcp-servers.json --name <server> [--repair]\n')
    return 2
  }
  try {
    const spec = loadServer(from, name)
    if (spec.kind !== 'npm') {
      process.stderr.write(`[mcp-install] ${name} is not an npm server\n`)
      return 2
    }
    ensureInstalled(name, spec, { repair })
    return 0
  } catch (err) {
    process.stderr.write(`[mcp-install] ${err.message}\n`)
    if (err.code === 'PIN_DRIFT' || err.code === 'MISSING_BIN') {
      process.stderr.write('[mcp-install] run: pixi run mcp setup\n')
    }
    return 1
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exit(main(process.argv.slice(2)))
}
