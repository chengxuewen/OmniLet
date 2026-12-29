#!/usr/bin/env bash
# Assemble build/gallery/OmniLet Gallery.app with the CEF framework and 5 Helper apps.
set -euo pipefail

fail() {
  echo "GALLERY_ERROR bundle MACOS_BUNDLE_BUILD_FAILED" >&2
  exit 1
}
trap 'fail' ERR

if [ "$(uname -s)" != "Darwin" ]; then
  fail
fi

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

ninja_bin="${NINJA:-ninja}"
if ! command -v "$ninja_bin" >/dev/null 2>&1 || ! "$ninja_bin" --version >/dev/null 2>&1; then
  echo "GALLERY_ERROR preflight MACOS_NINJA_UNAVAILABLE" >&2
  exit 1
fi
ninja_path="$(command -v "$ninja_bin")"
ninja_dir="$(cd "$(dirname "$ninja_path")" && pwd)"
case ":$PATH:" in
  *":$ninja_dir:"*) ;;
  *) PATH="$ninja_dir:$PATH"; export PATH ;;
esac

app_name="OmniLet Gallery"
app_dir="$repo_root/build/gallery/$app_name.app"
helper_bin="$repo_root/target/debug/omnilet-gallery-helper"
main_bin="$repo_root/target/debug/omnilet-gallery"
framework_name="Chromium Embedded Framework.framework"

mkdir -p "$repo_root/target"

# Build both the main executable and the CEF helper executable.
cargo build -p omnilet-gallery --bin omnilet-gallery --bin omnilet-gallery-helper

[ -x "$main_bin" ] || fail
[ -x "$helper_bin" ] || fail

framework_src=""
if [ -n "${OMNILET_CEF_DIR:-}" ]; then
  candidate="$OMNILET_CEF_DIR/$framework_name"
  [ -f "$candidate/Chromium Embedded Framework" ] && framework_src="$candidate"
fi
if [ -z "$framework_src" ]; then
  for candidate_dir in $(ls -dt "$repo_root"/target/debug/build/cef-dll-sys-*/out/cef_macos_x86_64 2>/dev/null); do
    if [ -f "$candidate_dir/$framework_name/Chromium Embedded Framework" ]; then
      framework_src="$candidate_dir/$framework_name"
      break
    fi
  done
fi
[ -n "$framework_src" ] || fail

rm -rf "$app_dir"
mkdir -p "$app_dir/Contents/MacOS" "$app_dir/Contents/Frameworks" "$app_dir/Contents/Resources"

if command -v ditto >/dev/null 2>&1; then
  ditto "$framework_src" "$app_dir/Contents/Frameworks/$framework_name"
else
  cp -R "$framework_src" "$app_dir/Contents/Frameworks/$framework_name"
fi

cp "$main_bin" "$app_dir/Contents/MacOS/$app_name"
chmod +x "$app_dir/Contents/MacOS/$app_name"

cat > "$app_dir/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>OmniLet Gallery</string>
  <key>CFBundleDisplayName</key>
  <string>OmniLet Gallery</string>
  <key>CFBundleIdentifier</key>
  <string>dev.omnilet.gallery</string>
  <key>CFBundleExecutable</key>
  <string>OmniLet Gallery</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleSignature</key>
  <string>????</string>
  <key>CFBundleVersion</key>
  <string>0.1.0</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>LSEnvironment</key>
  <dict>
    <key>MallocNanoZone</key>
    <string>0</string>
  </dict>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key>
  <true/>
</dict>
</plist>
EOF

write_helper() {
  helper_name="$1"
  bundle_id="$2"
  helper_app="$app_dir/Contents/Frameworks/$helper_name.app"
  mkdir -p "$helper_app/Contents/MacOS"
  cp "$helper_bin" "$helper_app/Contents/MacOS/$helper_name"
  chmod +x "$helper_app/Contents/MacOS/$helper_name"
  cat > "$helper_app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>$helper_name</string>
  <key>CFBundleDisplayName</key>
  <string>$helper_name</string>
  <key>CFBundleIdentifier</key>
  <string>$bundle_id</string>
  <key>CFBundleExecutable</key>
  <string>$helper_name</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleSignature</key>
  <string>????</string>
  <key>CFBundleVersion</key>
  <string>0.1.0</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>LSEnvironment</key>
  <dict>
    <key>MallocNanoZone</key>
    <string>0</string>
  </dict>
  <key>LSUIElement</key>
  <true/>
</dict>
</plist>
EOF
}

write_helper "OmniLet Gallery Helper" "dev.omnilet.gallery.helper"
write_helper "OmniLet Gallery Helper (GPU)" "dev.omnilet.gallery.helper.gpu"
write_helper "OmniLet Gallery Helper (Renderer)" "dev.omnilet.gallery.helper.renderer"
write_helper "OmniLet Gallery Helper (Plugin)" "dev.omnilet.gallery.helper.plugin"
write_helper "OmniLet Gallery Helper (Alerts)" "dev.omnilet.gallery.helper.alerts"

if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "$app_dir" >/dev/null 2>&1 || fail
fi

echo "GALLERY_BUNDLE ok path=$app_dir"
