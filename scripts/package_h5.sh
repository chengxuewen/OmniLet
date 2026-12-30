#!/usr/bin/env bash
# H5 publish wrapper (D60 card 1 A): compile the web package and stage every
# bundled font under <out>/omnilet-fonts/ (outside manifest.json/signature).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ $# -lt 2 ]]; then
  echo "usage: package_h5.sh <project-dir> <out-dir> [compiler args...]" >&2
  exit 2
fi

abs_path() {
  case "$1" in
    /*) printf '%s' "$1" ;;
    *) printf '%s/%s' "$PWD" "$1" ;;
  esac
}

project="$(abs_path "$1")"
out="$(abs_path "$2")"
shift 2

font_dir="${REPO_ROOT}/crates/omnilet-hmi-render/assets/fonts"
if [[ -n "${OMNILET_FONT_ASSET:-}" ]]; then
  sources=("${OMNILET_FONT_ASSET}")
else
  shopt -s nullglob
  sources=("${font_dir}"/NotoSansCJKsc-*.otf)
  shopt -u nullglob
fi

if [[ ${#sources[@]} -eq 0 ]]; then
  echo "FONT_ASSET_MISSING: no bundled font under ${font_dir}" >&2
  exit 1
fi
for src in "${sources[@]}"; do
  if [[ ! -f "${src}" ]]; then
    echo "FONT_ASSET_MISSING: ${src}" >&2
    exit 1
  fi
done

cd "${REPO_ROOT}"
pnpm --dir compiler exec tsx src/cli.ts --dir "${project}" --out "${out}" --target web "$@"

mkdir -p "${out}/omnilet-fonts"
for src in "${sources[@]}"; do
  cp "${src}" "${out}/omnilet-fonts/$(basename "${src}")"
done
