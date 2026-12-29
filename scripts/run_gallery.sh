#!/usr/bin/env bash
# Build both gallery packages from examples/hmi-gallery and run the single-window demo.
set -euo pipefail

log() {
  printf '[run_gallery] %s\n' "$*" >&2
}
die() {
  log "error: $*"
  exit 1
}

darwin_preflight_ninja() {
  local ninja_bin="${NINJA:-ninja}"
  if ! command -v "$ninja_bin" >/dev/null 2>&1 || ! "$ninja_bin" --version >/dev/null 2>&1; then
    echo "GALLERY_ERROR preflight MACOS_NINJA_UNAVAILABLE" >&2
    exit 1
  fi
  local ninja_path ninja_dir
  ninja_path="$(command -v "$ninja_bin")"
  ninja_dir="$(cd "$(dirname "$ninja_path")" && pwd)"
  case ":$PATH:" in
    *":$ninja_dir:"*) ;;
    *) PATH="$ninja_dir:$PATH"; export PATH ;;
  esac
}

usage() {
  cat <<'EOF'
Usage: omnilet.sh gallery [options]

Builds the same-source gallery source for the web and HMI targets into
build/gallery/web and build/gallery/hmi, then launches the single-window demo.

Options:
  --build-only          Build both packages and exit
  --no-build            Skip compilation and use existing build/gallery packages
  --backend <id>        Select a probed native backend (vulkan | gl | metal | auto)
  --web-engine <id>     Select the web engine (wkwebview | cef)
  --list-backends       Print the backend probe table and exit (no package build, no CEF boot)
  --check               Run the headless native/web/backend check and exit
  --smoke               Run the single-window smoke and exit
  -h, --help            Print this help and exit (no build)
EOF
}

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"
pixi_lib="${CONDA_PREFIX:+${CONDA_PREFIX}/lib}"
is_darwin=0
if [ "$(uname -s)" = "Darwin" ]; then
  is_darwin=1
fi

# Direct invocation outside the pixi shell: reuse the locked dev environment when
# pixi is available; otherwise the preflight checks below fail closed.
if [ "$is_darwin" -eq 0 ] \
  && { ! command -v cargo >/dev/null 2>&1 || ! command -v pnpm >/dev/null 2>&1; } \
  && command -v pixi >/dev/null 2>&1; then
  exec pixi run bash scripts/run_gallery.sh "$@"
fi

build_only=0
no_build=0
list_backends=0
pass=()
while [ "$#" -gt 0 ]; do
  case "$1" in
    -h|--help)
      usage
      exit 0
      ;;
    --build-only)
      build_only=1
      shift
      ;;
    --no-build)
      no_build=1
      shift
      ;;
    --list-backends)
      list_backends=1
      shift
      ;;
    --backend)
      [ "$#" -ge 2 ] || die "missing value for --backend"
      pass+=("$1" "$2")
      shift 2
      ;;
    --web-engine|--web-probe|--web-dir|--hmi-dir)
      [ "$#" -ge 2 ] || die "missing value for $1"
      pass+=("$1" "$2")
      shift 2
      ;;
    --check|--smoke)
      pass+=("$1")
      shift
      ;;
    *)
      die "unknown argument: $1 (see --help)"
      ;;
  esac
done

if [ "$list_backends" -eq 1 ]; then
  if [ "${#pass[@]}" -gt 0 ]; then
    die "--list-backends cannot combine with other run flags"
  fi
  command -v cargo >/dev/null 2>&1 || die "required command missing: cargo"
  if [ "$is_darwin" -eq 1 ]; then
    darwin_preflight_ninja
    bash "$repo_root/scripts/build_gallery_macos_app.sh" >&2
    exec "$repo_root/build/gallery/OmniLet Gallery.app/Contents/MacOS/OmniLet Gallery" --list-backends
  fi
  exec env "LD_LIBRARY_PATH=$repo_root/target/debug${pixi_lib:+:$pixi_lib}${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
    cargo run --quiet -p omnilet-gallery --bin omnilet-gallery -- --list-backends
fi

if [ "$build_only" -eq 1 ] && [ "${#pass[@]}" -gt 0 ]; then
  die "--build-only cannot combine with run flags"
fi

command -v pnpm >/dev/null 2>&1 || die "required command missing: pnpm"
command -v cargo >/dev/null 2>&1 || die "required command missing: cargo"
if [ "$is_darwin" -eq 1 ]; then
  command -v python3.10 >/dev/null 2>&1 || die "required command missing: python3.10"
fi

if [ "$no_build" -eq 0 ]; then
  rm -rf build/gallery/web build/gallery/hmi
  mkdir -p build/gallery/web build/gallery/hmi
  pnpm --dir compiler exec tsx src/cli.ts \
    --dir "$repo_root/examples/hmi-gallery" \
    --out "$repo_root/build/gallery/web" \
    --target web --app-id dev.omnilet.gallery
  pnpm --dir compiler exec tsx src/cli.ts \
    --dir "$repo_root/examples/hmi-gallery" \
    --out "$repo_root/build/gallery/hmi" \
    --target hmi --app-id dev.omnilet.gallery
fi

if [ "$build_only" -eq 1 ]; then
  exit 0
fi

if [ "$is_darwin" -eq 1 ]; then
  darwin_preflight_ninja
  bash "$repo_root/scripts/build_gallery_macos_app.sh" >&2
  smoke_requested=0
  for arg in ${pass[@]+"${pass[@]}"}; do
    if [ "$arg" = "--smoke" ]; then
      smoke_requested=1
    fi
  done
  if [ "$smoke_requested" -eq 1 ]; then
    bash "$repo_root/scripts/build_macos_input.sh" >&2
    if [ -z "${OMNILET_MACOS_INPUT_HELPER:-}" ]; then
      export OMNILET_MACOS_INPUT_HELPER="$repo_root/build/gallery/macos_input"
    fi
  fi
  exec "$repo_root/build/gallery/OmniLet Gallery.app/Contents/MacOS/OmniLet Gallery" \
    --web-dir "$repo_root/build/gallery/web" \
    --hmi-dir "$repo_root/build/gallery/hmi" \
    ${pass[@]+"${pass[@]}"}
fi

[ -f "$repo_root/target/debug/libcef.so" ] || die "CEF runtime missing: $repo_root/target/debug/libcef.so (run cargo build -p omnilet-cef first)"

# Keep CEF off the desktop session bus: Chromium's D-Bus probes trigger a GNOME
# shell pointer grab that blocks synthetic XTEST clicks in the fixed-X11 smoke.
exec env -u DBUS_SESSION_BUS_ADDRESS \
  "LD_LIBRARY_PATH=$repo_root/target/debug${pixi_lib:+:$pixi_lib}${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
  cargo run --quiet -p omnilet-gallery --bin omnilet-gallery -- \
  --web-dir "$repo_root/build/gallery/web" \
  --hmi-dir "$repo_root/build/gallery/hmi" \
  ${pass[@]+"${pass[@]}"}
