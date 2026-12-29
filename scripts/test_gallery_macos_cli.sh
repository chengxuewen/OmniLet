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

bash scripts/build_macos_input.sh >/tmp/opencode/gallery-mac-cli-out.log 2>&1
helper_status="$(./build/gallery/macos_input status)" || fail "input helper status failed"
python3.10 - "$helper_status" <<'PY' || fail "input helper status JSON invalid"
import json, sys
data = json.loads(sys.argv[1])
assert data.get("axTrusted") is True, data
assert isinstance(data.get("inputSource"), str), data
assert "sources" in data and isinstance(data["sources"], list), data
assert "com.apple.inputmethod.SCIM.ITABC" in data["sources"], data["sources"]
PY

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

wk_probe_out="$(./omnilet.sh gallery --web-probe wkwebview --web-dir build/gallery/web --hmi-dir build/gallery/hmi 2>/tmp/opencode/gallery-mac-cli-err.log)"
wk_probe_line="$(printf '%s\n' "$wk_probe_out" | grep '^GALLERY_WEB_PROBE ' | tail -1 || true)"
case "$wk_probe_line" in
  "GALLERY_WEB_PROBE engine=wkwebview loaded=1 served="*" bridge=ok scale="*) ;;
  *) fail "wkwebview probe line unexpected: $wk_probe_line ($(tail -5 /tmp/opencode/gallery-mac-cli-err.log))" ;;
esac

probe_out="$(./omnilet.sh gallery --web-probe cef --web-dir build/gallery/web --hmi-dir build/gallery/hmi 2>/tmp/opencode/gallery-mac-cli-err.log)"
probe_line="$(printf '%s\n' "$probe_out" | grep '^GALLERY_WEB_PROBE ' | tail -1 || true)"
case "$probe_line" in
  "GALLERY_WEB_PROBE engine=cef loaded=1 served="*" bridge=ok scale="*) ;;
  *) fail "cef probe line unexpected: $probe_line ($(tail -5 /tmp/opencode/gallery-mac-cli-err.log))" ;;
esac

if OMNILET_TEST_CEF_BOOT_FAIL=1 ./omnilet.sh gallery --web-probe cef --web-dir build/gallery/web --hmi-dir build/gallery/hmi \
  >/tmp/opencode/gallery-mac-cli-out.log 2>/tmp/opencode/gallery-mac-cli-err.log; then
  fail "fault-injected cef probe must fail"
fi
grep -q "GALLERY_ERROR web_engine CEF_BOOT_FAILED" /tmp/opencode/gallery-mac-cli-err.log \
  || fail "fault-injected probe error token missing: $(tail -5 /tmp/opencode/gallery-mac-cli-err.log)"

if target/debug/omnilet-gallery --web-probe cef --web-dir build/gallery/web --hmi-dir build/gallery/hmi \
  >/tmp/opencode/gallery-mac-cli-out.log 2>/tmp/opencode/gallery-mac-cli-err.log; then
  fail "raw binary cef probe must fail"
fi
grep -q "GALLERY_ERROR web_engine CEF_BUNDLE_MISSING" /tmp/opencode/gallery-mac-cli-err.log \
  || fail "raw binary error token missing: $(tail -5 /tmp/opencode/gallery-mac-cli-err.log)"

backends_out="$(./omnilet.sh gallery-backends 2>/tmp/opencode/gallery-mac-cli-err.log)"
grep -q "BACKEND id=metal .*status=enabled" <<<"$backends_out" || fail "metal backend not enabled in app bundle"
grep -q "WEB_ENGINE id=wkwebview .*default=1" <<<"$backends_out" || fail "wkwebview engine line missing"
grep -q "WEB_ENGINE id=cef .*status=enabled" <<<"$backends_out" || fail "cef engine line missing"

fault_backends="$(OMNILET_TEST_CEF_BOOT_FAIL=1 ./omnilet.sh gallery-backends 2>/tmp/opencode/gallery-mac-cli-err.log)"
grep -q "WEB_ENGINE id=cef .*status=disabled.*reason=CEF_BOOT_FAILED" <<<"$fault_backends" \
  || fail "fault list-backends cef disabled line missing: $fault_backends"

echo "GALLERY_MACOS_CLI_CONTRACT ok"
