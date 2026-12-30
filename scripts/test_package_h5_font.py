#!/usr/bin/env python3
"""Verify scripts/package_h5.sh stages the shared font outside the package manifest."""
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SCRIPT = os.path.join(ROOT, "scripts", "package_h5.sh")
FONT = os.path.join(ROOT, "crates", "omnilet-hmi-render", "assets", "fonts",
                    "NotoSansCJKsc-Regular.otf")
FIXTURE = os.path.join(ROOT, "compiler", "tests", "fixtures", "counter")


def sha(path):
    with open(path, "rb") as handle:
        return hashlib.sha256(handle.read()).hexdigest()


def main():
    if not os.path.exists(SCRIPT):
        print("FAIL: missing scripts/package_h5.sh")
        return 1
    tmp = tempfile.mkdtemp(prefix="omnilet-h5-pkg-")
    try:
        out = os.path.join(tmp, "out")
        proc = subprocess.run(
            ["bash", SCRIPT, FIXTURE, out, "--app-id", "dev.omnilet.counter"],
            cwd=ROOT, capture_output=True, text=True,
        )
        if proc.returncode != 0:
            print("FAIL: package_h5 exited", proc.returncode, proc.stderr[-400:])
            return 1
        staged = os.path.join(out, "omnilet-fonts", "NotoSansCJKsc-Regular.otf")
        if not os.path.isfile(staged):
            print("FAIL: staged font missing:", staged)
            return 1
        if sha(staged) != sha(FONT):
            print("FAIL: staged font bytes differ")
            return 1
        manifest = json.load(open(os.path.join(out, "manifest.json")))
        paths = [entry["path"] for entry in manifest.get("files", [])]
        if any(path.startswith("omnilet-fonts/") for path in paths):
            print("FAIL: manifest must not list the shared font directory")
            return 1

        out_missing = os.path.join(tmp, "out-missing")
        env = os.environ.copy()
        env["OMNILET_FONT_ASSET"] = os.path.join(tmp, "does-not-exist.otf")
        proc = subprocess.run(
            ["bash", SCRIPT, FIXTURE, out_missing, "--app-id", "dev.omnilet.counter"],
            cwd=ROOT, capture_output=True, text=True, env=env,
        )
        if proc.returncode == 0 or "FONT_ASSET_MISSING" not in proc.stderr:
            print("FAIL: missing font must exit 1 with FONT_ASSET_MISSING",
                  proc.returncode, proc.stderr[-200:])
            return 1
        print("PASS: package_h5 stages omnilet-fonts outside manifest and fails closed")
        return 0
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
