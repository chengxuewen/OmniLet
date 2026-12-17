#!/usr/bin/env bash
# Reproducible clean-environment Linux gate (Phase 0 Task 0.5).
# With a container runtime: build/run scripts/clean-linux.Containerfile.
# Without one: sanitized-host mode (fresh HOME + clean PATH) against the frozen project env,
# and say so explicitly in the tracked evidence log.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

EVIDENCE="docs/plans/mvp-roadmap/evidence/phase0/clean-linux.log"
python3 scripts/evidence_paths.py "$EVIDENCE" >/dev/null
mkdir -p "$(dirname "$EVIDENCE")"

RUNTIME=""
if command -v podman >/dev/null 2>&1; then RUNTIME="podman"; fi
if [ -z "$RUNTIME" ] && command -v docker >/dev/null 2>&1; then RUNTIME="docker"; fi

if [ -n "$RUNTIME" ]; then
  echo "mode=container runtime=$RUNTIME" | tee "$EVIDENCE"
  "$RUNTIME" build -f scripts/clean-linux.Containerfile -t omnilet-clean-linux . 2>&1 | tee -a "$EVIDENCE"
  "$RUNTIME" run --rm -v "$PWD:/src" -w /src omnilet-clean-linux \
    bash -lc 'pixi run ci-all && pixi run test && pixi run pnpm --dir compiler exec playwright test' \
    2>&1 | tee -a "$EVIDENCE"
else
  PW_CACHE="${PLAYWRIGHT_BROWSERS_PATH:-$HOME/.cache/ms-playwright}"
  echo "mode=sanitized-host note=container-runtime-absent; container image build path NOT verified here; browser-cache=${PW_CACHE}" | tee "$EVIDENCE"
  TEMP_HOME="$(mktemp -d)"
  trap 'rm -rf "$TEMP_HOME"' EXIT
  env -i HOME="$TEMP_HOME" PATH="/home/ubuntu/.pixi/bin:/usr/local/bin:/usr/bin:/bin" \
    TMPDIR="${TMPDIR:-/tmp}" PLAYWRIGHT_BROWSERS_PATH="$PW_CACHE" bash -lc \
    'set -e; pixi run ci-all; pixi run test; pixi run pnpm --dir compiler exec playwright test' \
    2>&1 | tee -a "$EVIDENCE"
fi
echo "TEST-LINUX-CLEAN ✓ evidence=$EVIDENCE"
