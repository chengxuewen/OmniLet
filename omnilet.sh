#!/bin/bash
# omnilet.sh — single front door (D23 batch 4, F15): pure pass-through to pixi
# tasks. NO command table lives here; pixi.toml is the single source — a new
# task there is instantly `./omnilet.sh <task>` (verify with: pixi task list).
#
# Fallbacks carried here so a bare machine works:
#   - PATH: bootstrap ~/.pixi/bin if pixi is not on PATH
#   - TMPDIR: point at a writable in-repo dir when /tmp is read-only
#     (pixi env activation needs a writable temp — sandbox windows hit this)
#   - proxy vars: passed through untouched (routing rules live in the env)
set -u
cd "$(dirname "$0")"

command -v pixi >/dev/null 2>&1 || export PATH="$HOME/.pixi/bin:$PATH"
command -v pixi >/dev/null 2>&1 || { echo "omnilet.sh: pixi not found (install: https://pixi.sh)"; exit 127; }

if [ ! -w /tmp ]; then
    export TMPDIR="$PWD/build/tmp"
    mkdir -p "$TMPDIR" 2>/dev/null || true
fi

exec pixi run "$@"
