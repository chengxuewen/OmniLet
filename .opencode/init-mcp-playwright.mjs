#!/usr/bin/env node
// init-mcp-playwright.mjs — Playwright MCP startup wrapper (pinned, no side effects)
//
// Contract (GOV-PARITY F4-A / T6.2):
//   * the version comes from scripts/mcp-servers.json — never from a floating install;
//   * no unpinned `npm install` / `pnpm add` at startup (that fetched whatever the
//     registry served that day and mutated the tracked package.json);
//   * no `pkill -f` (a pattern that also matches the process running it — the
//     self-kill family this repo forbids).
// If the pinned binary is missing, say so and exit 2: the caller treats that as
// environment-blocked, which is not a pass.
import { spawn } from 'node:child_process'
import { existsSync, readFileSync } from 'node:fs'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'

const __dirname = dirname(fileURLToPath(import.meta.url))
const projectRoot = join(__dirname, '..')
const isWin = process.platform === 'win32'

const registry = JSON.parse(readFileSync(join(projectRoot, 'scripts', 'mcp-servers.json'), 'utf8'))
const pin = registry['local-playwright'] || {}
const binName = isWin ? 'playwright-mcp.cmd' : 'playwright-mcp'
const mcpBin = join(projectRoot, 'node_modules', '.bin', binName)

if (!existsSync(mcpBin)) {
  console.error(`[playwright-mcp] pinned binary missing (want @playwright/mcp@${pin.version || '?'}).`)
  console.error('[playwright-mcp] fix: pixi run mcp-setup   (installs the pinned version; the seat stays off until a green run)')
  process.exit(2)
}

// --isolated: the browser starts per tool call. Origin restrictions are the
// caller's business (see .agents/rules/common/tool-routing.md); the seat is off
// until the console slice needs it.
const child = spawn(mcpBin, ['--isolated'], { stdio: 'inherit' })
child.on('error', (err) => { console.error(err); process.exit(1) })
child.on('exit', (code) => process.exit(code ?? 1))
