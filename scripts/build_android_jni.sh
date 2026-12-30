#!/usr/bin/env bash
# Build the Android JNI cdylib (debug profile, dev key) and place it in the demo app.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSIONS_FILE="${REPO_ROOT}/scripts/testlab/provisioning/android_versions.env"
set -a
# shellcheck source=/dev/null
source "${VERSIONS_FILE}"
set +a

if ! command -v cargo >/dev/null 2>&1 && [[ -x "${REPO_ROOT}/.pixi/envs/default/bin/cargo" ]]; then
  export PATH="${REPO_ROOT}/.pixi/envs/default/bin:${PATH}"
  export JAVA_HOME="${REPO_ROOT}/.pixi/envs/default"
fi
if [[ -z "${JAVA_HOME:-}" && -x "${REPO_ROOT}/.pixi/envs/default/bin/java" ]]; then
  export JAVA_HOME="${REPO_ROOT}/.pixi/envs/default"
fi
export ANDROID_SDK_ROOT="${ANDROID_SDK_ROOT:-${REPO_ROOT}/.tools/android-sdk}"
NDK="${ANDROID_SDK_ROOT}/ndk/${ANDROID_NDK_VERSION}"
case "$(uname -s)" in
  Darwin) HOST_TAG="darwin-x86_64" ;;
  *) HOST_TAG="linux-x86_64" ;;
esac
TOOLCHAIN="${NDK}/toolchains/llvm/prebuilt/${HOST_TAG}/bin"

FLAVOR="standard"
WITH_HMI=0
ABI="x86_64"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --flavor)
      if [[ $# -lt 2 ]]; then
        echo "USAGE: build_android_jni.sh [--flavor standard|lite] [--with-hmi] [--abi x86_64|arm64-v8a]" >&2
        exit 2
      fi
      FLAVOR="$2"
      shift 2
      ;;
    --with-hmi)
      WITH_HMI=1
      shift
      ;;
    --abi)
      if [[ $# -lt 2 ]]; then
        echo "USAGE: build_android_jni.sh [--flavor standard|lite] [--with-hmi] [--abi x86_64|arm64-v8a]" >&2
        exit 2
      fi
      ABI="$2"
      shift 2
      ;;
    *)
      echo "UNKNOWN_ARG: $1" >&2
      exit 2
      ;;
  esac
done
if [[ "${FLAVOR}" != "standard" && "${FLAVOR}" != "lite" ]]; then
  echo "UNKNOWN_FLAVOR: ${FLAVOR}" >&2
  exit 2
fi
case "${ABI}" in
  x86_64) TARGET="x86_64-linux-android"; CLANG_TRIPLE="x86_64-linux-android26" ;;
  arm64-v8a) TARGET="aarch64-linux-android"; CLANG_TRIPLE="aarch64-linux-android26" ;;
  *) echo "UNKNOWN_ABI: ${ABI}" >&2; exit 2 ;;
esac
TARGET_ENV="$(printf '%s' "${TARGET}" | tr '[:lower:]-' '[:upper:]_')"
if [[ ! -x "${TOOLCHAIN}/${CLANG_TRIPLE}-clang" ]]; then
  echo "ANDROID_NDK_MISSING: ${TOOLCHAIN}/${CLANG_TRIPLE}-clang" >&2
  exit 1
fi
SYSROOT="$(rustc --print sysroot)"
if [[ ! -d "${SYSROOT}/lib/rustlib/${TARGET}/lib" ]]; then
  VERSION="$(rustc -vV | awk '/^release:/ {print $2}')"
  CHANNEL_URL="https://static.rust-lang.org/dist/channel-rust-${VERSION}.toml"
  DATE="$(curl -fsSL "${CHANNEL_URL}" | awk -F'"' '/^date =/ {date=$2} END {print date}')"
  if [[ -z "${DATE}" ]]; then
    echo "RUST_STD_DATE_UNKNOWN for ${VERSION}" >&2
    exit 1
  fi
  TMP="$(mktemp -d)"
  trap 'rm -rf "${TMP}"' EXIT
  curl -fsSL "https://static.rust-lang.org/dist/${DATE}/rust-std-${VERSION}-${TARGET}.tar.xz" \
    -o "${TMP}/rust-std.tar.xz"
  tar -xf "${TMP}/rust-std.tar.xz" -C "${TMP}"
  mkdir -p "${SYSROOT}/lib/rustlib"
  cp -a "${TMP}/rust-std-${VERSION}-${TARGET}/rust-std-${TARGET}/lib/rustlib/${TARGET}" \
    "${SYSROOT}/lib/rustlib/${TARGET}"
fi

FEATURES="${FLAVOR}"
if [[ "${WITH_HMI}" -eq 1 ]]; then
  FEATURES="${FEATURES},hmi"
fi

export "CARGO_TARGET_${TARGET_ENV}_LINKER=${TOOLCHAIN}/${CLANG_TRIPLE}-clang"
# rquickjs-sys ships no x86_64-linux-android bindings; bindgen needs a host libclang.
# Prefer an explicit LIBCLANG_PATH, then local installs, then another side-by-side NDK.
BINDGEN_NDK="${NDK}"
if [[ -z "${LIBCLANG_PATH:-}" ]]; then
  for candidate in "${REPO_ROOT}/.tools/libclang/lib" /usr/lib/llvm-*/lib /usr/lib/x86_64-linux-gnu; do
    if [[ -e "${candidate}/libclang.so" || -e "${candidate}/libclang-18.so.18" ]]; then
      export LIBCLANG_PATH="${candidate}"
      break
    fi
  done
fi
if [[ -z "${LIBCLANG_PATH:-}" && "${HOST_TAG}" == "darwin-x86_64" ]]; then
  for meta in "${ANDROID_SDK_ROOT}"/ndk/*; do
    for libdir in "${meta}/toolchains/llvm/prebuilt/${HOST_TAG}/lib64" "${meta}/toolchains/llvm/prebuilt/${HOST_TAG}/lib"; do
      if [[ -e "${libdir}/libclang.dylib" ]]; then
        export LIBCLANG_PATH="${libdir}"
        BINDGEN_NDK="${meta}"
        break 2
      fi
    done
  done
fi
if [[ -z "${LIBCLANG_PATH:-}" ]]; then
  echo "RQUICKJS_ANDROID_BUILD_FAILED: LIBCLANG_PATH missing for rquickjs bindgen" >&2
  exit 1
fi
BINDGEN_TOOLCHAIN="${BINDGEN_NDK}/toolchains/llvm/prebuilt/${HOST_TAG}/bin"
export PATH="${BINDGEN_TOOLCHAIN}:${PATH}"
export "CC_${TARGET_ENV}=${BINDGEN_TOOLCHAIN}/${CLANG_TRIPLE}-clang"
export "CXX_${TARGET_ENV}=${BINDGEN_TOOLCHAIN}/${CLANG_TRIPLE}-clang++"
export "AR_${TARGET_ENV}=${BINDGEN_TOOLCHAIN}/llvm-ar"
export "RANLIB_${TARGET_ENV}=${BINDGEN_TOOLCHAIN}/llvm-ranlib"
if [[ -d "${REPO_ROOT}/.tools/libclang/lib" ]]; then
  export LD_LIBRARY_PATH="${REPO_ROOT}/.tools/libclang/lib${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}"
fi
BINDGEN_SYSROOT="${BINDGEN_NDK}/toolchains/llvm/prebuilt/${HOST_TAG}/sysroot"
CLANG_RESOURCE_INCLUDE="$(find "${BINDGEN_NDK}/toolchains/llvm/prebuilt/${HOST_TAG}" -maxdepth 5 -path '*lib*/clang/*/include/stdint.h' -print -quit 2>/dev/null | xargs -r dirname)"
if [[ "${FLAVOR}" == "lite" ]]; then
  export BINDGEN_EXTRA_CLANG_ARGS="--sysroot=${BINDGEN_SYSROOT} --target=${CLANG_TRIPLE}${CLANG_RESOURCE_INCLUDE:+ -I${CLANG_RESOURCE_INCLUDE}}"
else
  # V8 bindgen already puts libc++ first; a plain -I for NDK clang resource
  # headers would shadow libc++'s stddef.h. -isystem keeps libc++ first while
  # still resolving Android sysroot headers via --sysroot.
  export BINDGEN_EXTRA_CLANG_ARGS="--sysroot=${BINDGEN_SYSROOT} --target=${CLANG_TRIPLE}${CLANG_RESOURCE_INCLUDE:+ -isystem ${CLANG_RESOURCE_INCLUDE}}"
fi

cd "${REPO_ROOT}"
LOG="$(mktemp)"
trap 'rm -f "${LOG}"' EXIT
if ! cargo build --target "${TARGET}" -p omnilet-android-jni \
    --no-default-features --features "${FEATURES}" >"${LOG}" 2>&1; then
  cat "${LOG}" >&2
  if [[ "${FLAVOR}" == "standard" ]]; then
    if grep -qiE "Failed to fetch the V8 prebuilt artifact|no usable v8 prebuilt archive" "${LOG}"; then
      echo "V8_PREBUILT_UNAVAILABLE: no usable v8 prebuilt archive for ${TARGET} (pinned v8 158.1.0)" >&2
    else
      echo "ANDROID_JNI_BUILD_FAILED: standard flavor build failed for ${TARGET}" >&2
    fi
  else
    echo "RQUICKJS_ANDROID_BUILD_FAILED: lite flavor build failed for ${TARGET}" >&2
  fi
  exit 1
fi
JNI_DIR="${REPO_ROOT}/mobile/android/app/src/main/jniLibs/${ABI}"
mkdir -p "${JNI_DIR}"
cp "${REPO_ROOT}/target/${TARGET}/debug/libomnilet_android.so" "${JNI_DIR}/libomnilet_android.so"
echo "android-jni-built: ${JNI_DIR}/libomnilet_android.so (${FEATURES})"
