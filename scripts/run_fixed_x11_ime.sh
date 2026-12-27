#!/usr/bin/env bash
# Run an hmi-host example through the fixed-X11 ibus/libpinyin environment.
set -euo pipefail

log() {
  printf '[run_fixed_x11_ime] %s\n' "$*" >&2
}

die() {
  log "error: $*"
  exit 1
}

if [ "$#" -lt 1 ]; then
  echo "usage: $0 <example-name> [extra-args...]" >&2
  exit 2
fi
if [ -z "${DISPLAY:-}" ]; then
  die "DISPLAY is required from the caller"
fi
if [ -z "${XAUTHORITY:-}" ]; then
  die "XAUTHORITY is required from the caller"
fi

export XMODIFIERS=@im=ibus
export IBUS_ENABLE_SYNC_MODE=1

for tool in ibus gnome-screenshot python3 pixi; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    die "required command missing: $tool"
  fi
done
python_bin="$(command -v python3)"
if ! "$python_bin" -c "import PIL" >/dev/null 2>&1; then
  die "Python Pillow is required"
fi
export OMNILET_IME_PYTHON="$python_bin"
if ! list_engines="$(ibus list-engine 2>/dev/null)"; then
  die "ibus list-engine failed"
fi
if ! grep -q 'libpinyin' <<<"$list_engines"; then
  die "ibus engine libpinyin is not available"
fi
if ! old_engine="$(ibus engine 2>/dev/null)" || [ -z "$old_engine" ]; then
  die "unable to capture current ibus engine"
fi
log "old_engine=$old_engine XMODIFIERS=$XMODIFIERS IBUS_ENABLE_SYNC_MODE=$IBUS_ENABLE_SYNC_MODE"

restored=0
restore_engine() {
  local current
  if ! current="$(ibus engine 2>/dev/null)" || [ -z "$current" ]; then
    log "restore failed: unable to query current engine"
    return 1
  fi
  if [ "$current" = "$old_engine" ]; then
    log "restored engine=$current"
    return 0
  fi
  if ! ibus engine "$old_engine" >/dev/null 2>&1; then
    log "restore failed: ibus engine $old_engine rejected"
    return 1
  fi
  if ! current="$(ibus engine 2>/dev/null)" || [ "$current" != "$old_engine" ]; then
    log "restore failed: expected=$old_engine got=${current:-<empty>}"
    return 1
  fi
  log "restored engine=$current"
  return 0
}

cleanup() {
  local status=$?
  trap - EXIT INT TERM
  if [ "$restored" -eq 0 ]; then
    restored=1
    if ! restore_engine; then
      status=1
    fi
  fi
  exit "$status"
}
child_pid=""
on_signal() {
  local code=$1
  if [ -n "$child_pid" ] && kill -0 "$child_pid" 2>/dev/null; then
    kill "$child_pid" 2>/dev/null || true
    wait "$child_pid" 2>/dev/null || true
  fi
  exit "$code"
}
trap cleanup EXIT
trap 'on_signal 130' INT
trap 'on_signal 143' TERM

switch_rc=0
ibus engine libpinyin >/dev/null 2>&1 || switch_rc=$?
current_engine=""
for _ in 1 2 3 4 5 6 7 8 9 10; do
  if current_engine="$(ibus engine 2>/dev/null)" && [ "$current_engine" = "libpinyin" ]; then
    break
  fi
  sleep 0.1
done
if [ "$current_engine" != "libpinyin" ]; then
  die "engine switch verification failed: expected=libpinyin got=${current_engine:-<empty>} switch_rc=$switch_rc"
fi
if [ "$switch_rc" -ne 0 ]; then
  log "engine switch returned rc=$switch_rc but active engine is libpinyin"
fi
log "active_engine=$current_engine"

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"
example="$1"
shift

set +e
pixi run cargo run -p omnilet-hmi-host --example "$example" -- "$@" &
child_pid=$!
wait "$child_pid"
rc=$?
set -e
child_pid=""
exit "$rc"
