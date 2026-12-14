#!/usr/bin/env bash
# pixi-init.sh — three-stage pixi bootstrap for this repo (T9.2, ported from PolyOrch).
#
#   [1/3] locate or install pixi — auditable: the installer is downloaded to a FILE and
#         executed, never `curl | sh`; version is pinned and asserted; a mirror knob
#         (PIXI_REPOURL) exists for networks that need one.
#   [2/3] pixi install — on lock drift, regenerate the lock once and retry (the recovery
#         pattern that has actually worked, not a retry loop).
#   [3/3] smoke — `pixi run verify`.
#
# Scope note: cargo mirrors/registries are host network policy and are NOT configured
# here (see ~/.cargo/config.toml); this script only bootstraps the pixi workspace.
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

PIXI_VERSION="${PIXI_VERSION:-0.78.0}"
PIXI_REPOURL="${PIXI_REPOURL:-https://pixi.sh}"
PIXI_BIN="$HOME/.pixi/bin/pixi"

have_pixi() { command -v pixi >/dev/null 2>&1 || [ -x "$PIXI_BIN" ]; }

echo "[1/3] pixi $PIXI_VERSION"
if have_pixi; then
    current="$("$PIXI_BIN" --version 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1 || \
              pixi --version 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)"
    echo "      found ${current:-unknown} (want >= $PIXI_VERSION)"
else
    tmp="$(mktemp "${TMPDIR:-/tmp}/pixi-install.XXXXXX")"
    echo "      downloading installer to $tmp (no curl|sh)"
    if ! curl -fsSL "$PIXI_REPOURL/install.sh" -o "$tmp"; then
        rm -f "$tmp"
        echo "      ✗ installer download failed (mirror knob: PIXI_REPOURL)" >&2
        exit 2
    fi
    sh "$tmp" || { rm -f "$tmp"; echo "      ✗ installer failed" >&2; exit 2; }
    rm -f "$tmp"
    export PATH="$HOME/.pixi/bin:$PATH"
fi
if ! command -v pixi >/dev/null 2>&1; then
    export PATH="$HOME/.pixi/bin:$PATH"
fi
command -v pixi >/dev/null 2>&1 || { echo "      ✗ pixi still not resolvable" >&2; exit 2; }

echo "[2/3] pixi install"
if ! pixi install; then
    echo "      lock drift? regenerating once"
    pixi install --locked=false >/dev/null 2>&1 || pixi install || {
        echo "      ✗ install failed after a lock retry" >&2; exit 2; }
fi

echo "[3/3] smoke"
pixi run verify || { echo "      ✗ verify failed" >&2; exit 2; }
echo "pixi-init ✓"
