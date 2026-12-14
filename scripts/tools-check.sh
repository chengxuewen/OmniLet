#!/usr/bin/env bash
# tools-check.sh — the agent toolchain's own watchdog (T7.4).
#
# A gate with a syntax error or a broken helper is the silent-green family: it runs,
# prints nothing useful, and exits 0. This task is what catches that, plus the unit
# suite that pins the gates' classification logic.
#
# Run through `pixi run gate-agent-tests` so ruff and python resolve from the env.
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

echo "--- ruff (correctness rules only) ---"
pixi run ruff check --config scripts/ruff.toml scripts/
ruff_rc=$?

echo "--- unit suite (scripts/test_*.py) ---"
( cd scripts && pixi run python3 -m unittest discover -s . -p 'test_*.py' -q )
tests_rc=$?

if [ "$ruff_rc" -ne 0 ] || [ "$tests_rc" -ne 0 ]; then
    echo "TOOLS-CHECK ✗ ruff=$ruff_rc tests=$tests_rc"
    exit 1
fi
echo "TOOLS-CHECK ✓ ruff clean, unit suite green"
