#!/usr/bin/env bash
# Run the gallery CLI under a caller-supplied fixed X11 display and XAUTHORITY.
set -euo pipefail

log() {
  printf '[run_fixed_x11_gallery] %s\n' "$*" >&2
}

if [ -z "${DISPLAY:-}" ]; then
  log "error: DISPLAY is required from the caller"
  exit 1
fi
if [ -z "${XAUTHORITY:-}" ]; then
  log "error: XAUTHORITY is required from the caller"
  exit 1
fi

unset XMODIFIERS || true

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"
exec bash scripts/run_gallery.sh "$@"
