#!/usr/bin/env python3
"""P1 distribution smoke (Task 2.3): build tree/tar/deb, clean install/open/uninstall,
deb metadata/deps/contents, planted-red missing-dependency preflight."""
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def run(cmd, env=None, cwd=ROOT, timeout=600):
    return subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True, timeout=timeout)


def compile_fixture(out):
    cmd = [
        "pixi", "run", "pnpm", "--dir", "compiler", "exec", "tsx", "src/cli.ts",
        "--dir", os.path.join(ROOT, "compiler", "tests", "fixtures", "counter"),
        "--out", out, "--target", "web", "--mode", "dev",
        "--app-id", "dev.omnilet.dist", "--package-version", "0.1.0",
    ]
    proc = run(cmd)
    return proc.returncode == 0, proc


def main():
    temp = tempfile.mkdtemp(prefix="omnilet-dist-test-")
    out_dir = os.path.join(temp, "out")
    checks = []
    ok = True
    try:
        os.makedirs(out_dir)
        # 1. build distribution tree + tar + deb
        build = run(["bash", "scripts/dist.sh", out_dir], timeout=900)
        checks.append(("dist-build", build.returncode == 0))
        if build.returncode != 0:
            print(build.stdout)
            print(build.stderr, file=sys.stderr)
            return 1
        tree = os.path.join(out_dir, "omnilet-0.1.0-linux-x86_64")
        tar_path = os.path.join(out_dir, "omnilet-0.1.0-linux-x86_64.tar.gz")
        deb_path = os.path.join(out_dir, "omnilet_0.1.0_amd64.deb")
        checks.append(("artifacts-exist", os.path.isfile(tar_path) and os.path.isfile(deb_path)))

        # 2. install manifest fields
        manifest = json.load(open(os.path.join(tree, "install-manifest.json"), encoding="utf-8"))
        schema = json.load(open(os.path.join(ROOT, "scripts", "dist", "install-manifest.schema.json"), encoding="utf-8"))
        missing = [k for k in schema["required"] if k not in manifest]
        checks.append(("manifest-required", not missing))
        checks.append(("manifest-deps", len(manifest.get("runtimeDeps", [])) > 0 and len(manifest.get("debDepends", [])) > 0))
        floor = manifest.get("environmentFloor", {})
        checks.append(("manifest-floor", floor.get("cpuCoresMin") == 1 and floor.get("memoryMiBMin", 0) > 0
                       and "Ubuntu 20.04" in floor.get("distro", "") and floor.get("measured")))
        checks.append(("manifest-files", any(f["path"] == "bin/omnilet-container.bin" for f in manifest["files"])
                       and any(f["path"] == "lib/libcef.so" for f in manifest["files"])))

        # 3. clean-prefix extract + open signed fixture without LD_LIBRARY_PATH
        prefix = os.path.join(temp, "prefix")
        os.makedirs(prefix)
        with tarfile.open(tar_path, "r:gz") as tf:
            tf.extractall(prefix, filter="data")
        installed = os.path.join(prefix, "omnilet-0.1.0-linux-x86_64")
        fixture = os.path.join(temp, "fixture")
        f_ok, f_proc = compile_fixture(fixture)
        checks.append(("fixture-compile", f_ok))
        clean_env = {
            "PATH": "/usr/bin:/bin",
            "HOME": os.path.join(temp, "home"),
            "OMNILET_STATE_DIR": os.path.join(temp, "state"),
        }
        run_ok = run([os.path.join(installed, "bin", "omnilet-container"), "--dir", fixture], env=clean_env)
        checks.append(("clean-run-open", run_ok.returncode == 0 and "LOADED" in run_ok.stdout and "probe=OK" in run_ok.stdout))
        if run_ok.returncode != 0:
            print(run_ok.stderr[-2000:], file=sys.stderr)
        # 4. deb metadata + dependency fields + contents (no root install)
        deb_info = run(["dpkg-deb", "-I", deb_path])
        deb_list = run(["dpkg-deb", "-c", deb_path])
        info_text = deb_info.stdout
        checks.append(("deb-metadata", deb_info.returncode == 0 and "Package: omnilet-container" in info_text
                       and "Depends:" in info_text and "Architecture: amd64" in info_text))
        checks.append(("deb-contents", deb_list.returncode == 0 and "omnilet-container.bin" in deb_list.stdout
                       and "libcef.so" in deb_list.stdout and "install-manifest.json" in deb_list.stdout))

        # 5. planted-red: missing dependency preflight names ENGINE_MISSING_DEP and exits non-zero
        broken = os.path.join(temp, "broken")
        shutil.copytree(installed, broken)
        os.remove(os.path.join(broken, "lib", "libcef.so"))
        red = run([os.path.join(broken, "bin", "omnilet-container"), "--help"], env=clean_env)
        checks.append(("missing-dep-preflight-red", red.returncode != 0 and "ENGINE_MISSING_DEP" in red.stderr
                       and "libcef.so" in red.stderr))

        # uninstall/cleanup: remove tree and confirm gone
        shutil.rmtree(installed)
        checks.append(("uninstall-cleanup", not os.path.exists(installed)))

        for name, passed in checks:
            print(f"CHECK {name}: {'ok' if passed else 'FAIL'}")
            ok = ok and passed
        print(json.dumps({"status": "passed" if ok else "failed", "checks": checks}, indent=2))
        return 0 if ok else 1
    finally:
        shutil.rmtree(temp, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
