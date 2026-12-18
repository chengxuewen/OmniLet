#!/usr/bin/env bash
# Wrapper: run the pinned Android sdkmanager with Java 17 from the pixi environment.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
SDK_ROOT="${ANDROID_SDK_ROOT:-${REPO_ROOT}/.tools/android-sdk}"
SDKMANAGER="${SDK_ROOT}/cmdline-tools/latest/bin/sdkmanager"
if [[ ! -x "${SDKMANAGER}" ]]; then
  echo "sdkmanager missing at ${SDKMANAGER}; run provision_android.sh first" >&2
  exit 1
fi
if [[ -z "${JAVA_HOME:-}" ]]; then
  if [[ -x "${REPO_ROOT}/.pixi/envs/default/bin/java" ]]; then
    export JAVA_HOME="${REPO_ROOT}/.pixi/envs/default"
    export PATH="${JAVA_HOME}/bin:${PATH}"
  fi
fi
if ! command -v java >/dev/null 2>&1 && [[ ! -x "${JAVA_HOME:-}/bin/java" ]]; then
  echo "JAVA_NOT_FOUND: run inside the pixi environment (openjdk=17) or set JAVA_HOME" >&2
  exit 1
fi
exec "${SDKMANAGER}" "$@"
