#!/usr/bin/env bash
# Verify the checked-in C ABI v1 header matches cbindgen output and exports only v1 symbols.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
HEADER="${REPO_ROOT}/crates/omnilet-abi/include/omnilet.h"
TMP="$(mktemp -d)"
trap 'rm -rf "${TMP}"' EXIT

cp "${HEADER}" "${TMP}/header-before-check"
"${REPO_ROOT}/scripts/gen_abi_header.sh" >/dev/null
if ! cmp -s "${HEADER}" "${TMP}/header-before-check"; then
  echo "ABI_HEADER_STALE: regenerate with scripts/gen_abi_header.sh" >&2
  exit 1
fi

python3 - "${HEADER}" <<'PY'
import re
import sys
text = open(sys.argv[1], encoding="utf-8").read()
names = set(re.findall(r"\b(om_[a-z0-9_]+)\s*\(", text))
allowed = {
    "om_abi_version", "om_container_create", "om_container_destroy",
    "om_container_attach_view", "om_container_detach_view", "om_container_open",
    "om_container_foreground", "om_container_background",
    "om_container_set_event_callback", "om_container_post_event",
}
extra = sorted(names - allowed)
missing = sorted(allowed - names)
if extra or missing:
    print(f"ABI_HEADER_SYMBOLS_MISMATCH extra={extra} missing={missing}", file=sys.stderr)
    sys.exit(1)
PY

cat > "${TMP}/caller.c" <<'C'
#include "omnilet.h"
int main(void) {
    OmAbiConfig cfg = { sizeof(OmAbiConfig), 0 };
    OmContainer *c = 0;
    (void)om_abi_version();
    (void)om_container_create(&cfg, &c);
    (void)om_container_destroy(c);
    (void)om_container_attach_view(c, 0);
    (void)om_container_detach_view(c);
    (void)om_container_open(c, 0);
    (void)om_container_foreground(c);
    (void)om_container_background(c);
    (void)om_container_set_event_callback(c, 0, 0);
    (void)om_container_post_event(c, 0);
    return 0;
}
C
cc -std=c11 -fsyntax-only -I "${REPO_ROOT}/crates/omnilet-abi/include" "${TMP}/caller.c"
echo "ABI_HEADER_OK: $(wc -l < "${HEADER}") lines"
