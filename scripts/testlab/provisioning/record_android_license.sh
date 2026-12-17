#!/usr/bin/env bash
# Record a human's Android SDK license acceptance after the human ran sdkmanager interactively.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
ROOT="${OMNILET_ROOT:-${REPO_ROOT}}"
VERSIONS_FILE="${REPO_ROOT}/scripts/testlab/provisioning/android_versions.env"
set -a
# shellcheck source=/dev/null
source "${VERSIONS_FILE}"
set +a

SDK_ROOT="${ANDROID_SDK_ROOT:-${ROOT}/.tools/android-sdk}"
RECORD="${ROOT}/docs/plans/mvp-roadmap/evidence/phase4/android-sdk-license.txt"
ACCEPTED_BY="${OMNILET_LICENSE_ACCEPTED_BY:-}"

if [[ -z "${ACCEPTED_BY//[[:space:]]/}" ]]; then
  echo "OMNILET_LICENSE_ACCEPTED_BY is required (non-empty human name)" >&2
  exit 1
fi

DIGEST="$(python3 - "${REPO_ROOT}" "${SDK_ROOT}" <<'PY'
import os
import sys
sys.path.insert(0, os.path.join(sys.argv[1], "scripts", "testlab"))
from providers.android_emulator import licenses_digest
print(licenses_digest(os.path.join(sys.argv[2], "licenses")))
PY
)"
if [[ -z "${DIGEST}" ]]; then
  echo "ANDROID_SDK_LICENSE_NOT_ACCEPTED: no accepted license files under ${SDK_ROOT}/licenses" >&2
  exit 1
fi

mkdir -p "$(dirname "${RECORD}")"
{
  echo "accepted_by=${ACCEPTED_BY}"
  echo "accepted_at=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "licenses_sha256=${DIGEST}"
  echo "packages=platform-tools,emulator,platforms;${ANDROID_PLATFORM},build-tools;${ANDROID_BUILD_TOOLS},${ANDROID_SYSTEM_IMAGE},ndk;${ANDROID_NDK_VERSION}"
} > "${RECORD}"
echo "license record written: ${RECORD}"
