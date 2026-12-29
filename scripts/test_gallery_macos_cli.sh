#!/usr/bin/env bash
# macOS launcher and CLI contract tests for the gallery demo.
set -euo pipefail

if [ "$(uname -s)" != "Darwin" ]; then
  echo "GALLERY_MACOS_CLI_CONTRACT skip (not Darwin)"
  exit 0
fi

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

bash -n omnilet.sh scripts/run_gallery.sh scripts/test_gallery_macos_cli.sh

help_out="$(./omnilet.sh gallery --help)"
case "$help_out" in
  *"--web-engine"*) ;;
  *) fail "omnilet.sh gallery --help missing --web-engine" ;;
esac

run_help="$(bash scripts/run_gallery.sh --help)"
case "$run_help" in
  *"--web-engine"*) ;;
  *) fail "run_gallery.sh --help missing --web-engine" ;;
esac

if bash scripts/run_gallery.sh --web-engine >/tmp/opencode/gallery-mac-cli-out.log 2>/tmp/opencode/gallery-mac-cli-err.log; then
  fail "missing --web-engine value must fail"
fi
grep -q "missing value for --web-engine" /tmp/opencode/gallery-mac-cli-err.log \
  || fail "missing value for --web-engine message missing"

bash scripts/run_gallery.sh --web-engine bogus --help >/tmp/opencode/gallery-mac-cli-out.log 2>&1 \
  || fail "--web-engine bogus --help must short-circuit to help"

if bash scripts/run_gallery.sh --bogus >/tmp/opencode/gallery-mac-cli-out.log 2>/tmp/opencode/gallery-mac-cli-err.log; then
  fail "unknown argument must fail"
fi
grep -q "unknown argument" /tmp/opencode/gallery-mac-cli-err.log || fail "unknown argument message missing"

rm -rf build/gallery
./omnilet.sh gallery-build >/tmp/opencode/gallery-mac-cli-out.log 2>&1
[ -f build/gallery/web/index.html ] || fail "web package missing index.html"
[ -f build/gallery/hmi/pages/index/index.hmi.js ] || fail "hmi package missing hmi.js"

fake_shim_dir="$(mktemp -d)"
trap 'rm -rf "$fake_shim_dir"' EXIT
cat > "$fake_shim_dir/ninja" <<'SH'
#!/bin/sh
echo "fake ninja failure" >&2
exit 1
SH
chmod +x "$fake_shim_dir/ninja"
if PATH="$fake_shim_dir:$PATH" NINJA= bash scripts/run_gallery.sh --list-backends \
  >/tmp/opencode/gallery-mac-cli-out.log 2>/tmp/opencode/gallery-mac-cli-err.log; then
  fail "broken ninja must fail preflight"
fi
grep -q "GALLERY_ERROR preflight MACOS_NINJA_UNAVAILABLE" /tmp/opencode/gallery-mac-cli-err.log \
  || fail "broken ninja error token missing: $(cat /tmp/opencode/gallery-mac-cli-err.log)"
rm -rf "$fake_shim_dir"

bash scripts/build_gallery_macos_app.sh >/tmp/opencode/gallery-mac-cli-out.log 2>&1
app_dir="build/gallery/OmniLet Gallery.app"
[ -x "$app_dir/Contents/MacOS/OmniLet Gallery" ] || fail "bundle missing main executable"
[ -f "$app_dir/Contents/Frameworks/Chromium Embedded Framework.framework/Chromium Embedded Framework" ] \
  || fail "bundle missing CEF framework"
for helper in "OmniLet Gallery Helper" "OmniLet Gallery Helper (GPU)" "OmniLet Gallery Helper (Renderer)" "OmniLet Gallery Helper (Plugin)" "OmniLet Gallery Helper (Alerts)"; do
  [ -x "$app_dir/Contents/Frameworks/$helper.app/Contents/MacOS/$helper" ] \
    || fail "bundle missing helper executable: $helper"
  [ -f "$app_dir/Contents/Frameworks/$helper.app/Contents/Info.plist" ] \
    || fail "bundle missing helper Info.plist: $helper"
done

echo "GALLERY_MACOS_CLI_CONTRACT ok"
