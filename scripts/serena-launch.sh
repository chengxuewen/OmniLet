#!/usr/bin/env bash
# serena-launch.sh — start the LSP-backed MCP seat from its isolated pixi env.
#
# The binary is addressed by absolute path: an MCP host inherits a GUI PATH where
# `.pixi/envs/serena/bin` is absent, so relying on `serena` resolving would fail
# only in the host (the failure mode that looks like "server started and died").
set -u
ROOT="${OMNILET_AGENT_ROOT:-${PIXI_PROJECT_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)}}"
BIN="$ROOT/.pixi/envs/serena/bin/serena"
if [ ! -x "$BIN" ]; then
    echo "serena-launch: env not installed ($BIN) -- run: pixi install -e serena" >&2
    exit 2
fi
exec "$BIN" start-mcp-server --transport stdio --context claude-code --language-backend LSP --project "$ROOT"
