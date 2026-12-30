#!/usr/bin/env bash
# iOS gallery zoom/gesture acceptance: unit configuration checks + full gallery XCUITests.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
UDID="${OMNILET_IOS_UDID:-}"
if [[ -z "${UDID}" ]]; then
  UDID="$(xcrun simctl list devices booted | sed -n 's/.*(\([0-9A-F-]\{36\}\)) (Booted).*/\1/p' | head -1)"
fi
if [[ -z "${UDID}" ]]; then
  echo "IOS_GALLERY_ZOOM_FAILED: no booted iOS simulator (set OMNILET_IOS_UDID)" >&2
  exit 1
fi

cd "${REPO_ROOT}"
xcodebuild test \
  -project mobile/ios/OmniLetDemo.xcodeproj \
  -scheme OmniLetDemo \
  -configuration Debug \
  -destination "platform=iOS Simulator,id=${UDID}" \
  -derivedDataPath mobile/ios/build \
  -only-testing:OmniLetDemoTests \
  -only-testing:OmniLetDemoUITests/OmniLetGalleryUITests
echo "IOS_GALLERY_ZOOM_OK simulator=${UDID}"
