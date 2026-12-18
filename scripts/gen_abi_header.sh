#!/usr/bin/env bash
# Regenerate crates/omnilet-abi/include/omnilet.h with pinned cbindgen 0.29.4 (Rust 2024 attr support).
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CBINDGEN="${REPO_ROOT}/.tools/cbindgen/bin/cbindgen"
if [[ ! -x "${CBINDGEN}" ]]; then
  echo "CBINDGEN_MISSING: install with cargo install --locked cbindgen --version 0.29.4 --root .tools/cbindgen" >&2
  exit 1
fi
"${CBINDGEN}" --config "${REPO_ROOT}/crates/omnilet-abi/cbindgen.toml" \
  --crate omnilet-abi --output "${REPO_ROOT}/crates/omnilet-abi/include/omnilet.h" \
  "${REPO_ROOT}/crates/omnilet-abi"
