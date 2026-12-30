#!/bin/bash
# omnilet.sh — single front door (D23 batch 4, F15). `-h`/`--help` prints the
# front-door help (gallery demo CLI + common tasks); every other invocation is
# a pass-through to pixi tasks (pixi.toml is the single task source — full list:
# `pixi task list`). A new task there is instantly `./omnilet.sh <task>`.
#
# Fallbacks carried here so a bare machine works:
#   - PATH: bootstrap ~/.pixi/bin if pixi is not on PATH
#   - TMPDIR: point at a writable in-repo dir when /tmp is read-only
#     (pixi env activation needs a writable temp — sandbox windows hit this)
#   - proxy vars: passed through untouched (routing rules live in the env)
set -u
cd "$(dirname "$0")"

show_help() {
    printf '%s\n' 'OmniLet CLI front door

Usage:
  ./omnilet.sh <task> [args...]

Gallery demo:
  ./omnilet.sh gallery [options]
    --build-only        Build web and HMI packages and exit
    --no-build          Skip package build and use existing build/gallery packages
    --backend <id>      Select probed native backend (vulkan | gl | metal | auto)
    --web-engine <id>   Select the web engine (wkwebview | cef)
    --list-backends     Print the probed backend table and exit
    --check             Run headless native/web/backend check and exit
    --smoke             Run single-window smoke and exit
    -h, --help          Show gallery help

  Gallery task aliases:
    ./omnilet.sh gallery-build | gallery-check | gallery-smoke | gallery-backends

Common tasks (pixi.toml is the single source; full list: pixi task list):
  verify, test, test-unit, test-int, test-ui-web, lint, check-goldens,
  accept-mvp, release-gate, ci, ci-all, agent-sync, hooks-install,
  mcp-status, testlab, testlab-accept, test-e2e-container, gallery

All non-help arguments pass through to `pixi run` unchanged.'
}

case "${1:-}" in
    -h|--help)
        show_help
        exit 0
        ;;
esac

if [ "$(uname -s)" = "Darwin" ]; then
    case "${1:-}" in
        gallery)
            shift
            exec bash scripts/run_gallery.sh "$@"
            ;;
        gallery-build)
            shift
            exec bash scripts/run_gallery.sh --build-only "$@"
            ;;
        gallery-check)
            shift
            exec bash scripts/run_gallery.sh --check "$@"
            ;;
        gallery-smoke)
            shift
            exec bash scripts/run_gallery.sh --smoke "$@"
            ;;
        gallery-backends)
            shift
            exec bash scripts/run_gallery.sh --list-backends "$@"
            ;;
        mcp)
            shift
            exec python3 scripts/mcp-cli.py "$@"
            ;;
        mcp-setup)
            shift
            exec python3 scripts/mcp-cli.py setup "$@"
            ;;
        mcp-status)
            shift
            exec python3 scripts/mcp-cli.py status "$@"
            ;;
        agents)
            shift
            exec python3 scripts/agents-cli.py "$@"
            ;;
        agent-sync)
            shift
            exec python3 scripts/agents-cli.py sync "$@"
            ;;
    esac
fi

command -v pixi >/dev/null 2>&1 || export PATH="$HOME/.pixi/bin:$PATH"
command -v pixi >/dev/null 2>&1 || { echo "omnilet.sh: pixi not found (install: https://pixi.sh)"; exit 127; }

if [ ! -w /tmp ]; then
    export TMPDIR="$PWD/build/tmp"
    mkdir -p "$TMPDIR" 2>/dev/null || true
fi

exec pixi run "$@"
