#!/usr/bin/env bash
# Compile scripts/macos_input.swift into build/gallery/macos_input.
set -euo pipefail

fail() {
  echo "GALLERY_ERROR preflight MACOS_INPUT_HELPER_BUILD_FAILED" >&2
  exit 1
}
trap 'fail' ERR

if [ "$(uname -s)" != "Darwin" ]; then
  fail
fi

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

command -v swiftc >/dev/null 2>&1 || fail
mkdir -p "$repo_root/build/gallery"
swiftc -O \
  -framework AppKit \
  -framework Foundation \
  -framework ApplicationServices \
  -framework Carbon \
  "$repo_root/scripts/macos_input.swift" \
  -o "$repo_root/build/gallery/macos_input"
chmod +x "$repo_root/build/gallery/macos_input"
echo "GALLERY_MACOS_INPUT ok path=$repo_root/build/gallery/macos_input"
