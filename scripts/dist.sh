#!/usr/bin/env bash
# P1 Linux distribution slice (D37 cards 6-7): relocatable tar.gz install tree,
# machine-readable install manifest, optional deb from the same tree.
# Usage: scripts/dist.sh <out-dir>
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:?usage: scripts/dist.sh <out-dir>}"
VERSION="${OMNILET_APP_VERSION:-0.1.0}"
ARCH="x86_64"
BIN="${OMNILET_DIST_BIN:-$ROOT/target/debug/omnilet-container}"
CEF_DIR="${OMNILET_CEF_DIR:-$ROOT/target/debug}"
TREE="$OUT/omnilet-${VERSION}-linux-${ARCH}"

if [ -z "${OMNILET_DIST_BIN:-}" ]; then
  (cd "$ROOT" && pixi run cargo build -p omnilet-container >/dev/null)
fi
if [ ! -x "$BIN" ]; then
  echo "error: container binary missing: $BIN" >&2
  exit 1
fi
if [ ! -f "$CEF_DIR/libcef.so" ]; then
  echo "error: CEF runtime missing: $CEF_DIR/libcef.so" >&2
  exit 1
fi

rm -rf "$TREE"
mkdir -p "$TREE/bin" "$TREE/lib/locales"
cp "$BIN" "$TREE/bin/omnilet-container.bin"
cp "$CEF_DIR/libcef.so" "$TREE/lib/libcef.so"
strip --strip-unneeded "$TREE/lib/libcef.so" 2>/dev/null || true
for f in libvk_swiftshader.so libvulkan.so.1 chrome-sandbox; do
  [ -f "$CEF_DIR/$f" ] && cp "$CEF_DIR/$f" "$TREE/lib/$f"
done
chmod +x "$TREE/lib/chrome-sandbox" 2>/dev/null || true
for f in resources.pak chrome_100_percent.pak chrome_200_percent.pak icudtl.dat v8_context_snapshot.bin vk_swiftshader_icd.json CREDITS.html; do
  [ -f "$CEF_DIR/$f" ] && cp "$CEF_DIR/$f" "$TREE/lib/$f"
done
cp -a "$CEF_DIR/locales/." "$TREE/lib/locales/"

cat > "$TREE/bin/omnilet-container" <<'EOF'
#!/bin/sh
# Relocatable launcher: checks the ldd closure and names missing libraries.
set -u
BIN_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
BIN="$BIN_DIR/omnilet-container.bin"
if ! command -v ldd >/dev/null 2>&1; then
  exec "$BIN" "$@"
fi
missing=$(ldd "$BIN" 2>/dev/null | awk '/not found/ {print $1}' | tr '\n' ' ')
if [ -n "$missing" ]; then
  echo "error: ENGINE_MISSING_DEP: missing libraries: $missing" >&2
  exit 1
fi
exec "$BIN" "$@"
EOF
chmod +x "$TREE/bin/omnilet-container"

# Strip dev-only RUNPATH entries (keep $ORIGIN ones) without needing patchelf.
python3 - "$TREE/bin/omnilet-container.bin" <<'PY'
import sys
p = sys.argv[1]
data = bytearray(open(p, "rb").read())
needle = b"$ORIGIN/../lib:"
i = data.find(needle)
if i >= 0:
    end = data.find(b"\0", i)
    old = data[i:end].decode("utf-8", "ignore")
    keep = [part for part in old.split(":") if part.startswith("$ORIGIN")]
    new = ":".join(keep).encode()
    data[i:i + len(new)] = new
    data[i + len(new):end] = b"\0" * (end - i - len(new))
    open(p, "wb").write(data)
    print(f"RUNPATH patched -> {':'.join(keep)}")
PY

# ldd closure of the packaged binary (tree lib first, clean system path).
LDD_OUT=$(env -i PATH=/usr/bin:/bin LD_LIBRARY_PATH="$TREE/lib" ldd "$TREE/bin/omnilet-container.bin")
if printf '%s\n' "$LDD_OUT" | grep -q "not found"; then
  echo "error: ENGINE_MISSING_DEP: packaged binary has unresolved libraries" >&2
  printf '%s\n' "$LDD_OUT" | grep "not found" >&2
  exit 1
fi

python3 - "$TREE" "$ROOT" "$VERSION" "$ARCH" <<'PY'
import hashlib, json, os, subprocess, sys
tree, root, version, arch = sys.argv[1:5]
ldd_out = subprocess.run(
    ["env", "-i", "PATH=/usr/bin:/bin", "LD_LIBRARY_PATH=" + os.path.join(tree, "lib"),
     "ldd", os.path.join(tree, "bin", "omnilet-container.bin")],
    capture_output=True, text=True, check=True).stdout
deps = []
seen = set()
for line in ldd_out.splitlines():
    parts = line.split()
    if "=>" in line and len(parts) >= 3:
        soname, path = parts[0], parts[2]
        if soname in seen or path == "not":
            continue
        seen.add(soname)
        package = None
        try:
            real = os.path.realpath(path)
            out = subprocess.run(["dpkg-query", "-S", real], capture_output=True, text=True).stdout.strip()
            if out:
                package = out.split(":")[0]
        except Exception:
            pass
        deps.append({"soname": soname, "package": package})
deps.sort(key=lambda d: d["soname"])
deb_depends = sorted({d["package"] for d in deps if d["package"]})

files = []
for base, dirs, names in os.walk(tree):
    dirs.sort()
    for name in sorted(names):
        abs_path = os.path.join(base, name)
        rel = os.path.relpath(abs_path, tree)
        if rel == "install-manifest.json":
            continue
        h = hashlib.sha256()
        with open(abs_path, "rb") as handle:
            for chunk in iter(lambda: handle.read(1024 * 1024), b""):
                h.update(chunk)
        files.append({"path": rel, "sha256": h.hexdigest(), "size": os.path.getsize(abs_path)})

manifest = {
    "schemaVersion": 1,
    "appVersion": version,
    "arch": arch,
    "files": files,
    "runtimeDeps": deps,
    "debDepends": deb_depends,
    "environmentFloor": {
        "distro": "Ubuntu 20.04 x86_64 (measured single baseline; other distros unmeasured)",
        "arch": arch,
        "cpuCoresMin": 1,
        "memoryMiBMin": 512,
        "gpu": "not required for standard mode (software rendering verified headless); HMI GPU floor unmeasured",
        "measured": {
            "date": "2026-12-17",
            "headlessPeakRssMiB": 182,
            "headlessElapsedSeconds": 0.47,
            "windowedPeakRssMiB": 201,
            "singleCpuTaskset": True,
            "method": "Ubuntu 20.04 x86_64, taskset -c 0, /usr/bin/time -v on compiled counter fixture",
        },
        "unmeasured": ["other distros", "other architectures", "Wayland", "HMI GPU floor"],
    },
}
with open(os.path.join(tree, "install-manifest.json"), "w", encoding="utf-8") as handle:
    json.dump(manifest, handle, indent=2, sort_keys=True)
    handle.write("\n")
print(f"manifest: {len(files)} files, {len(deps)} runtime deps, {len(deb_depends)} deb depends")
PY

tar -czf "$OUT/omnilet-${VERSION}-linux-${ARCH}.tar.gz" -C "$OUT" "omnilet-${VERSION}-linux-${ARCH}"

# Optional deb from the same tree (same files + dependency fields).
DEB_ROOT="$OUT/deb/omnilet_${VERSION}_amd64"
rm -rf "$OUT/deb"
mkdir -p "$DEB_ROOT/DEBIAN" "$DEB_ROOT/opt"
cp -a "$TREE" "$DEB_ROOT/opt/omnilet"
DEPENDS=$(python3 - "$TREE/install-manifest.json" <<'PY'
import json, sys
m = json.load(open(sys.argv[1]))
deps = m.get("debDepends") or ["libc6"]
print(", ".join(deps))
PY
)
cat > "$DEB_ROOT/DEBIAN/control" <<EOF
Package: omnilet-container
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: amd64
Depends: ${DEPENDS}
Maintainer: OmniLet <dev@omnilet.invalid>
Description: OmniLet standard-mode Linux container runtime (CEF runtime tree)
EOF
if dpkg-deb --help 2>&1 | grep -q -- "--root-owner-group"; then
  dpkg-deb --root-owner-group --build "$DEB_ROOT" "$OUT/omnilet_${VERSION}_amd64.deb" >/dev/null
else
  fakeroot dpkg-deb --build "$DEB_ROOT" "$OUT/omnilet_${VERSION}_amd64.deb" >/dev/null
fi
echo "built $TREE"
echo "built $OUT/omnilet-${VERSION}-linux-${ARCH}.tar.gz"
echo "built $OUT/omnilet_${VERSION}_amd64.deb"
