#!/usr/bin/env bash
# Build the iOS demo host: Rust glue static library, runtime JS,
# staged signed package, and the Xcode app target (simulator or physical device).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIGURATION=""
DEVICE_UDID=""
PACKAGE_DIR=""
HMI_PACKAGE_DIR=""
TARGET_DEVICE=0
TEAM_ID="${DEVELOPMENT_TEAM:-}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --configuration) CONFIGURATION="${2:-}"; shift 2 ;;
    --device-udid) DEVICE_UDID="${2:-}"; shift 2 ;;
    --package-dir) PACKAGE_DIR="${2:-}"; shift 2 ;;
    --hmi-package-dir) HMI_PACKAGE_DIR="${2:-}"; shift 2 ;;
    --device) TARGET_DEVICE=1; shift ;;
    --team-id) TEAM_ID="${2:-}"; shift 2 ;;
    *)
      echo "UNKNOWN_ARG: $1" >&2
      exit 2
      ;;
  esac
done

if [[ "${CONFIGURATION}" != "debug" && "${CONFIGURATION}" != "release" ]]; then
  echo "USAGE: build_ios_host.sh --configuration debug|release --device-udid <UDID> --package-dir <dir> [--device] [--team-id <id>]" >&2
  exit 2
fi
if [[ -z "${DEVICE_UDID}" || -z "${PACKAGE_DIR}" ]]; then
  echo "USAGE: build_ios_host.sh --configuration debug|release --device-udid <UDID> --package-dir <dir> [--device] [--team-id <id>]" >&2
  exit 2
fi
if [[ "${TARGET_DEVICE}" -eq 1 && -z "${TEAM_ID}" ]]; then
  echo "IOS_TEAM_ID_MISSING: pass --team-id or set DEVELOPMENT_TEAM" >&2
  exit 1
fi
if [[ ! -d "${PACKAGE_DIR}" || ! -f "${PACKAGE_DIR}/manifest.json" ]]; then
  echo "IOS_PACKAGE_MISSING: ${PACKAGE_DIR}" >&2
  exit 1
fi

cd "${REPO_ROOT}"
if ! pnpm --dir runtime build > /tmp/omnilet-ios-runtime-build.log 2>&1; then
  echo "RUNTIME_BUILD_FAILED" >&2
  tail -20 /tmp/omnilet-ios-runtime-build.log >&2
  exit 1
fi
RESOURCES="${REPO_ROOT}/mobile/ios/OmniLetDemo/Resources"
mkdir -p "${RESOURCES}"
cp "${REPO_ROOT}/runtime/dist/omnilet-runtime.js" "${RESOURCES}/omnilet-runtime.js"
rm -rf "${RESOURCES}/package"
cp -R "${PACKAGE_DIR}" "${RESOURCES}/package"
rm -rf "${RESOURCES}/hmi"
mkdir -p "${RESOURCES}/hmi"
if [[ -n "${HMI_PACKAGE_DIR}" ]]; then
  if [[ ! -d "${HMI_PACKAGE_DIR}" || ! -f "${HMI_PACKAGE_DIR}/pages/index/index.hmi.js" ]]; then
    echo "IOS_HMI_PACKAGE_MISSING: ${HMI_PACKAGE_DIR}" >&2
    exit 1
  fi
  cp -R "${HMI_PACKAGE_DIR}/." "${RESOURCES}/hmi/"
fi
rm -rf "${RESOURCES}/omnilet-fonts"
mkdir -p "${RESOURCES}/omnilet-fonts"
cp "${REPO_ROOT}/crates/omnilet-hmi-render/assets/fonts"/NotoSansCJKsc-*.otf \
  "${RESOURCES}/omnilet-fonts/"

RUST_TARGET="x86_64-apple-ios"
if [[ "${TARGET_DEVICE}" -eq 1 ]]; then
  RUST_TARGET="aarch64-apple-ios"
fi
if [[ "${CONFIGURATION}" == "release" ]]; then
  if [[ -z "${OMNILET_RELEASE_KEY_ID:-}" || -z "${OMNILET_RELEASE_PUBLIC_KEY_FILE:-}" ]]; then
    echo "IOS_RELEASE_KEY_ENV_MISSING" >&2
    exit 1
  fi
  if ! cargo build -p omnilet-ios-glue --no-default-features --features jsc,hmi --target "${RUST_TARGET}" --release > /tmp/omnilet-ios-glue-build.log 2>&1; then
    echo "IOS_GLUE_BUILD_FAILED" >&2
    tail -20 /tmp/omnilet-ios-glue-build.log >&2
    exit 1
  fi
else
  if ! cargo build -p omnilet-ios-glue --no-default-features --features jsc,hmi --target "${RUST_TARGET}" > /tmp/omnilet-ios-glue-build.log 2>&1; then
    echo "IOS_GLUE_BUILD_FAILED" >&2
    tail -20 /tmp/omnilet-ios-glue-build.log >&2
    exit 1
  fi
fi

XCODE_CONFIG="Debug"
if [[ "${CONFIGURATION}" == "release" ]]; then
  XCODE_CONFIG="Release"
fi
XCODE_ARGS=(
  -project "${REPO_ROOT}/mobile/ios/OmniLetDemo.xcodeproj"
  -target OmniLetDemo
  -configuration "${XCODE_CONFIG}"
)
if [[ "${TARGET_DEVICE}" -eq 1 ]]; then
  XCODE_ARGS+=(
    -sdk iphoneos
    -arch arm64
    -allowProvisioningUpdates
    "DEVELOPMENT_TEAM=${TEAM_ID}"
    CODE_SIGN_STYLE=Automatic
  )
else
  XCODE_ARGS+=(-sdk iphonesimulator -arch x86_64)
fi
if ! xcodebuild "${XCODE_ARGS[@]}" build > /tmp/omnilet-ios-xcodebuild.log 2>&1; then
  echo "XCODEBUILD_FAILED" >&2
  tail -40 /tmp/omnilet-ios-xcodebuild.log >&2
  exit 1
fi
echo "IOS_HOST_BUILD_OK configuration=${CONFIGURATION} device=${DEVICE_UDID}"
