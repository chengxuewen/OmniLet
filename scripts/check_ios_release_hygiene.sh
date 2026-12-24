#!/usr/bin/env bash
# Verify release iOS host binary contains no debug E2E hooks (D53 card 3).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DEVICE_UDID=""
PACKAGE_DIR=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --device-udid) DEVICE_UDID="${2:-}"; shift 2 ;;
    --package-dir) PACKAGE_DIR="${2:-}"; shift 2 ;;
    *)
      echo "UNKNOWN_ARG: $1" >&2
      exit 2
      ;;
  esac
done
if [[ -z "${DEVICE_UDID}" || -z "${PACKAGE_DIR}" ]]; then
  echo "USAGE: check_ios_release_hygiene.sh --device-udid <UDID> --package-dir <dir>" >&2
  exit 2
fi

if ! bash "${REPO_ROOT}/scripts/build_ios_host.sh" --configuration release \
  --device-udid "${DEVICE_UDID}" --package-dir "${PACKAGE_DIR}"; then
  echo "IOS_RELEASE_HYGIENE_FAILED: release build failed" >&2
  exit 1
fi

BINARY="${REPO_ROOT}/mobile/ios/build/Release-iphonesimulator/OmniLetDemo.app/OmniLetDemo"
if [[ ! -f "${BINARY}" ]]; then
  echo "IOS_RELEASE_HYGIENE_FAILED: missing release binary ${BINARY}" >&2
  exit 1
fi
if strings "${BINARY}" | grep -Eq "OMNILET_E2E|omnilet-e2e-(probe|storage-write|storage-read|destroy)"; then
  echo "IOS_RELEASE_HYGIENE_FAILED: debug E2E marker found in release binary" >&2
  exit 1
fi
echo "IOS_RELEASE_HYGIENE_OK"
