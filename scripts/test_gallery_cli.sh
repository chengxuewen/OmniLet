#!/usr/bin/env bash
# Contract tests for scripts/run_gallery.sh (no window/CEF boot required).
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

bash -n scripts/run_gallery.sh scripts/run_fixed_x11_gallery.sh

rm -rf build/gallery
help_out="$(bash scripts/run_gallery.sh --help)"
case "$help_out" in
  *"Usage: omnilet.sh gallery"*) ;;
  *) fail "--help missing usage" ;;
esac
case "$help_out" in
  *"--web-engine"*) ;;
  *) fail "--help missing --web-engine" ;;
esac
[ ! -e build/gallery ] || fail "--help must not build packages"

if bash scripts/run_gallery.sh --bogus >/tmp/opencode/gallery-cli-out.log 2>/tmp/opencode/gallery-cli-err.log; then
  fail "unknown argument must fail"
fi
grep -q "unknown argument" /tmp/opencode/gallery-cli-err.log || fail "unknown argument message missing"

if bash scripts/run_gallery.sh --backend >/tmp/opencode/gallery-cli-out.log 2>/tmp/opencode/gallery-cli-err.log; then
  fail "missing --backend value must fail"
fi
grep -q "missing value for --backend" /tmp/opencode/gallery-cli-err.log || fail "missing value message missing"

if bash scripts/run_gallery.sh --web-engine >/tmp/opencode/gallery-cli-out.log 2>/tmp/opencode/gallery-cli-err.log; then
  fail "missing --web-engine value must fail"
fi
grep -q "missing value for --web-engine" /tmp/opencode/gallery-cli-err.log || fail "missing --web-engine message missing"

if env PATH=/usr/bin:/bin bash scripts/run_gallery.sh --build-only \
  >/tmp/opencode/gallery-cli-out.log 2>/tmp/opencode/gallery-cli-err.log; then
  fail "missing tools must fail closed"
fi
grep -Eq "required command missing: (pnpm|cargo)" /tmp/opencode/gallery-cli-err.log \
  || fail "missing tools message unclear: $(cat /tmp/opencode/gallery-cli-err.log)"

bash scripts/run_gallery.sh --build-only >/tmp/opencode/gallery-cli-out.log 2>&1
[ -f build/gallery/web/index.html ] || fail "web package missing index.html"
[ -f build/gallery/web/pages/index/index.js ] || fail "web package missing page js"
[ -f build/gallery/hmi/pages/index/index.hmi.js ] || fail "hmi package missing hmi.js"
[ ! -f build/gallery/hmi/pages/index/index.hmi.bin ] || fail "hmi package must not emit hmi.bin"

backends_out="$(bash scripts/run_gallery.sh --list-backends)"
case "$backends_out" in
  *"BACKEND id=vulkan"*) ;;
  *) fail "--list-backends missing vulkan probe line" ;;
esac
case "$backends_out" in
  *"status=disabled"*) ;;
  *) fail "--list-backends missing disabled entries" ;;
esac

echo "GALLERY_CLI_CONTRACT ok"
