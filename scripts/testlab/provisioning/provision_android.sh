#!/usr/bin/env bash
# Provision pinned Android SDK/NDK/Gradle for the TL-1 android-emulator provider.
# This script never accepts Android SDK licenses; a human must accept them interactively.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
ROOT="${OMNILET_ROOT:-${REPO_ROOT}}"
VERSIONS_FILE="${REPO_ROOT}/scripts/testlab/provisioning/android_versions.env"
set -a
# shellcheck source=/dev/null
source "${VERSIONS_FILE}"
set +a

export ANDROID_SDK_ROOT="${ANDROID_SDK_ROOT:-${ROOT}/.tools/android-sdk}"
SDK_ROOT="${ANDROID_SDK_ROOT}"
CHECK_ONLY=0
for arg in "$@"; do
  case "${arg}" in
    --check-only) CHECK_ONLY=1 ;;
    *) echo "unknown argument: ${arg}" >&2; exit 2 ;;
  esac
done

check_license() {
  python3 - "${REPO_ROOT}" "${SDK_ROOT}" "${ROOT}" <<'PY'
import os
import sys
sys.path.insert(0, os.path.join(sys.argv[1], "scripts", "testlab"))
from providers.android_emulator import check_license
ok, reason, detail = check_license(root=sys.argv[3], sdk_root_path=sys.argv[2])
if not ok:
    print(f"{reason}: {detail}", file=sys.stderr)
    sys.exit(1)
PY
}

require_license() {
  if ! check_license; then
    cat >&2 <<'EOF'
ANDROID_SDK_LICENSE_NOT_ACCEPTED
A human must accept the Android SDK licenses interactively with the SDK's sdkmanager,
then run record_android_license.sh with OMNILET_LICENSE_ACCEPTED_BY set (see README.md).
This script never accepts licenses automatically.
EOF
    exit 1
  fi
}

if [[ "${CHECK_ONLY}" == "1" ]]; then
  require_license
  echo "android-provision check-only: license record valid; SDK=${SDK_ROOT}"
  exit 0
fi

SDKMANAGER="${SDK_ROOT}/cmdline-tools/latest/bin/sdkmanager"
if [[ ! -x "${SDKMANAGER}" ]]; then
  TOOLS_URL="https://dl.google.com/android/repository/commandlinetools-linux-${ANDROID_CMDLINE_TOOLS_VERSION}_latest.zip"
  REPO_XML="https://dl.google.com/android/repository/repository2-3.xml"
  TMP="$(mktemp -d)"
  trap 'rm -rf "${TMP}"' EXIT
  curl -fsSL "${REPO_XML}" -o "${TMP}/repository2-3.xml"
  curl -fsSL "${TOOLS_URL}" -o "${TMP}/commandlinetools.zip"
  EXPECTED="$(python3 - "${TMP}/repository2-3.xml" "${ANDROID_CMDLINE_TOOLS_VERSION}" <<'PY'
import sys
import xml.etree.ElementTree as ET
root = ET.parse(sys.argv[1]).getroot()
version = sys.argv[2]
for archive in root.iter("archive"):
    url = archive.findtext(".//url") or ""
    checksum = (archive.findtext(".//checksum") or "").strip()
    if f"commandlinetools-linux-{version}_latest.zip" in url and checksum:
        print(checksum.split()[0])
        sys.exit(0)
sys.exit(1)
PY
)"
  ACTUAL="$(sha256sum "${TMP}/commandlinetools.zip" | awk '{print $1}')"
  if [[ -z "${EXPECTED}" || "${ACTUAL}" != "${EXPECTED}" ]]; then
    echo "ANDROID_CMDLINE_TOOLS_CHECKSUM_MISMATCH" >&2
    exit 1
  fi
  mkdir -p "${SDK_ROOT}/cmdline-tools/latest"
  unzip -q "${TMP}/commandlinetools.zip" -d "${TMP}/unzip"
  cp -a "${TMP}/unzip/cmdline-tools/." "${SDK_ROOT}/cmdline-tools/latest/"
fi

require_license

"${SDKMANAGER}" \
  "platform-tools" \
  "emulator" \
  "platforms;${ANDROID_PLATFORM}" \
  "build-tools;${ANDROID_BUILD_TOOLS}" \
  "${ANDROID_SYSTEM_IMAGE}" \
  "ndk;${ANDROID_NDK_VERSION}"

AVDMANAGER="${SDK_ROOT}/cmdline-tools/latest/bin/avdmanager"
if [[ ! -d "${ANDROID_AVD_HOME:-${HOME}/.android/avd}/${ANDROID_AVD_NAME}.avd" ]]; then
  "${AVDMANAGER}" create avd -n "${ANDROID_AVD_NAME}" -k "${ANDROID_SYSTEM_IMAGE}" -d pixel --force
fi

if [[ ! -x "${ROOT}/.tools/gradle-${GRADLE_VERSION}/bin/gradle" ]]; then
  GRADLE_TMP="$(mktemp -d)"
  trap 'rm -rf "${GRADLE_TMP}" "${TMP:-/nonexistent}"' EXIT
  curl -fsSL "https://services.gradle.org/distributions/gradle-${GRADLE_VERSION}-bin.zip" -o "${GRADLE_TMP}/gradle.zip"
  curl -fsSL "https://services.gradle.org/distributions/gradle-${GRADLE_VERSION}-bin.zip.sha256" -o "${GRADLE_TMP}/gradle.sha256"
  ACTUAL_GRADLE="$(sha256sum "${GRADLE_TMP}/gradle.zip" | awk '{print $1}')"
  EXPECTED_GRADLE="$(tr -d '[:space:]' < "${GRADLE_TMP}/gradle.sha256")"
  if [[ "${ACTUAL_GRADLE}" != "${EXPECTED_GRADLE}" ]]; then
    echo "GRADLE_CHECKSUM_MISMATCH" >&2
    exit 1
  fi
  mkdir -p "${ROOT}/.tools"
  unzip -q "${GRADLE_TMP}/gradle.zip" -d "${ROOT}/.tools"
fi

echo "android-provision: installed pinned Android SDK/NDK/Gradle under ${SDK_ROOT} and ${ROOT}/.tools/gradle-${GRADLE_VERSION}"
