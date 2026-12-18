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
TOOLCHAIN="${NDK}/toolchains/llvm/prebuilt/linux-x86_64/bin"
if [[ ! -x "${TOOLCHAIN}/x86_64-linux-android26-clang" ]]; then
  echo "ANDROID_NDK_MISSING: ${TOOLCHAIN}" >&2
  exit 1
fi

TARGET="x86_64-linux-android"
SYSROOT="$(rustc --print sysroot)"
if [[ ! -d "${SYSROOT}/lib/rustlib/${TARGET}/lib" ]]; then
  VERSION="$(rustc -vV | awk '/^release:/ {print $2}')"
  CHANNEL_URL="https://static.rust-lang.org/dist/channel-rust-${VERSION}.toml"
  DATE="$(curl -fsSL "${CHANNEL_URL}" | awk -F'"' '/^date =/ {print $2; exit}')"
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

export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="${TOOLCHAIN}/x86_64-linux-android26-clang"
export CC_x86_64_linux_android="${TOOLCHAIN}/x86_64-linux-android26-clang"
export CXX_x86_64_linux_android="${TOOLCHAIN}/x86_64-linux-android26-clang++"
export AR_x86_64_linux_android="${TOOLCHAIN}/llvm-ar"
export RANLIB_x86_64_linux_android="${TOOLCHAIN}/llvm-ranlib"

cd "${REPO_ROOT}"
cargo build --target "${TARGET}" -p omnilet-android-jni
JNI_DIR="${REPO_ROOT}/mobile/android/app/src/main/jniLibs/x86_64"
mkdir -p "${JNI_DIR}"
cp "${REPO_ROOT}/target/${TARGET}/debug/libomnilet_android.so" "${JNI_DIR}/libomnilet_android.so"
echo "android-jni-built: ${JNI_DIR}/libomnilet_android.so"
