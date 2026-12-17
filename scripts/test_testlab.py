"""Track T TL-0 doctor + Task 1.2 linux-host provider/scenario tests."""
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac

TESTLAB_DIR = os.path.join(ac.ROOT, "scripts", "testlab")
sys.path.insert(0, TESTLAB_DIR)

SPEC = importlib.util.spec_from_file_location(
    "testlab_mod", os.path.join(TESTLAB_DIR, "testlab.py"))
MOD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)

import providers.android_emulator as AE  # noqa: E402
import providers.linux_host as LH  # noqa: E402


def _container_bin():
    path = os.environ.get("OMNILET_CONTAINER_BIN") or os.path.join(
        ac.ROOT, "target", "debug", "omnilet-container")
    return path if os.path.isfile(path) and os.access(path, os.X_OK) else None


def _run_binary(args, extra_env=None):
    env = dict(os.environ)
    env["LD_LIBRARY_PATH"] = os.path.join(ac.ROOT, "target", "debug") + ":" + env.get("LD_LIBRARY_PATH", "")
    env.pop("DISPLAY", None)
    env.pop("WAYLAND_DISPLAY", None)
    if extra_env:
        env.update(extra_env)
    return subprocess.run([_container_bin(), *args], cwd=ac.ROOT, env=env,
                          capture_output=True, text=True, timeout=30)


def _cli(args, extra_env=None):
    env = {"PATH": os.environ.get("PATH", ""), "HOME": os.environ.get("HOME", "")}
    if extra_env:
        env.update(extra_env)
    return subprocess.run([sys.executable, os.path.join(TESTLAB_DIR, "testlab.py"), *args],
                          cwd=ac.ROOT, env=env, capture_output=True, text=True, timeout=30)


class TestlabDoctorTest(unittest.TestCase):
    def test_missing_tools_reports_blockers_not_ready(self):
        report = MOD.collect_report(which=lambda _name: None, kvm_ok=False, system="Linux")
        self.assertNotEqual(report["status"], "ready")
        self.assertNotEqual(report["status"], "pass")
        self.assertTrue(report["blockers"])
        self.assertEqual(report["providers"]["qemu-linux"]["status"], "blocked")
        self.assertEqual(report["providers"]["android-emulator"]["status"], "blocked")

    def test_present_tools_becomes_ready(self):
        with tempfile.TemporaryDirectory() as tmp:
            licenses = os.path.join(tmp, ".tools", "android-sdk", "licenses")
            os.makedirs(licenses)
            with open(os.path.join(licenses, "android-sdk-license"), "w", encoding="utf-8") as handle:
                handle.write("test license text\n")
            avd_home = os.path.join(tmp, "avd")
            os.makedirs(os.path.join(avd_home, "omnilet_api35.avd"))
            env = {"PATH": os.environ.get("PATH", ""), "HOME": tmp, "ANDROID_AVD_HOME": avd_home}
            record = os.path.join(
                tmp, "docs", "plans", "mvp-roadmap", "evidence", "phase4", "android-sdk-license.txt")
            os.makedirs(os.path.dirname(record))
            with open(record, "w", encoding="utf-8") as handle:
                handle.write(
                    "accepted_by=Test Human\naccepted_at=2026-12-17T00:00:00Z\n"
                    "licenses_sha256=" + AE.licenses_digest(licenses) + "\n")
            report = MOD.collect_report(
                which=lambda name: f"/fake/{name}", kvm_ok=True, system="Linux", root=tmp, env=env)
            self.assertEqual(report["status"], "ready", report["blockers"])
            self.assertEqual(report["blockers"], [])

    def test_cli_no_tools_env_outputs_json_and_require_ready_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            env = {"PATH": tmp, "HOME": tmp}
            proc = subprocess.run(
                [sys.executable, os.path.join(ac.ROOT, "scripts", "testlab", "testlab.py"), "doctor"],
                env=env, capture_output=True, text=True)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            report = json.loads(proc.stdout)
            self.assertNotEqual(report["status"], "ready")
            self.assertTrue(report["blockers"])
            strict = subprocess.run(
                [sys.executable, os.path.join(ac.ROOT, "scripts", "testlab", "testlab.py"),
                 "doctor", "--require-ready"],
                env=env, capture_output=True, text=True)
            self.assertEqual(strict.returncode, 1, strict.stderr)


class LinuxHostProviderTest(unittest.TestCase):
    def test_provider_capability_matrix_declared(self):
        caps = LH.capabilities()
        self.assertEqual(caps["platform"], "linux")
        for action in ("readiness", "evaluate-state", "click", "screenshot", "teardown"):
            self.assertIn(action, caps["actions"])
        self.assertTrue(caps["cdp"])
        self.assertTrue(caps["headless_fallback"])
        self.assertIn("windowed", caps["modes"])
        self.assertTrue(caps["debug_port_loopback"])

    def test_missing_binary_returns_blocked_json_nonzero(self):
        with tempfile.TemporaryDirectory() as tmp:
            proc = _cli(
                ["run", "--provider", "linux-host", "--scenario", "container-smoke", "--out-dir", tmp],
                {"OMNILET_CONTAINER_BIN": os.path.join(tmp, "no-such-binary")},
            )
            self.assertNotEqual(proc.returncode, 0, proc.stderr)
            report = json.loads(proc.stdout)
            self.assertEqual(report["status"], "blocked")
            self.assertEqual(report["provider"], "linux-host")
            self.assertIn("binary missing", report["reason"])

    def test_missing_provider_returns_blocked_json_nonzero(self):
        with tempfile.TemporaryDirectory() as tmp:
            proc = _cli(["run", "--provider", "no-such-provider", "--scenario", "container-smoke", "--out-dir", tmp])
            self.assertNotEqual(proc.returncode, 0, proc.stderr)
            report = json.loads(proc.stdout)
            self.assertEqual(report["status"], "blocked")
            self.assertIn("no-such-provider", report["reason"])

    def _copy_signed_fixture(self, tmp):
        src = os.path.join(ac.ROOT, "examples", "demo-app")
        dst = os.path.join(tmp, "pkg")
        shutil.copytree(src, dst)
        return dst

    def test_tampered_package_returns_named_error(self):
        if not _container_bin():
            self.skipTest("target/debug/omnilet-container not built; covered by test-e2e-container")
        with tempfile.TemporaryDirectory() as tmp:
            pkg = self._copy_signed_fixture(tmp)
            with open(os.path.join(pkg, "index.html"), "ab") as handle:
                handle.write(b"<!-- tampered -->")
            proc = _run_binary(["--dir", pkg])
            self.assertNotEqual(proc.returncode, 0)
            self.assertIn("PACKAGE_TAMPERED", proc.stderr + proc.stdout)

    def test_missing_manifest_returns_named_error(self):
        if not _container_bin():
            self.skipTest("target/debug/omnilet-container not built; covered by test-e2e-container")
        with tempfile.TemporaryDirectory() as tmp:
            pkg = self._copy_signed_fixture(tmp)
            os.remove(os.path.join(pkg, "manifest.json"))
            proc = _run_binary(["--dir", pkg])
            self.assertNotEqual(proc.returncode, 0)
            self.assertIn("PACKAGE_MISSING_MANIFEST", proc.stderr + proc.stdout)

    def test_missing_signature_and_bad_signature_named_errors(self):
        if not _container_bin():
            self.skipTest("target/debug/omnilet-container not built; covered by test-e2e-container")
        with tempfile.TemporaryDirectory() as tmp:
            pkg = self._copy_signed_fixture(tmp)
            os.remove(os.path.join(pkg, "manifest.sig"))
            proc = _run_binary(["--dir", pkg])
            self.assertNotEqual(proc.returncode, 0)
            self.assertIn("PACKAGE_MISSING_SIGNATURE", proc.stderr + proc.stdout)
        with tempfile.TemporaryDirectory() as tmp:
            pkg = self._copy_signed_fixture(tmp)
            sig_path = os.path.join(pkg, "manifest.sig")
            with open(sig_path, encoding="utf-8") as handle:
                sig = json.load(handle)
            sig["value"] = "A" * 86 + "=="
            with open(sig_path, "w", encoding="utf-8") as handle:
                json.dump(sig, handle)
            proc = _run_binary(["--dir", pkg])
            self.assertNotEqual(proc.returncode, 0)
            self.assertIn("PACKAGE_BAD_SIGNATURE", proc.stderr + proc.stdout)

    def test_engine_boot_failure_named_error(self):
        if not _container_bin():
            self.skipTest("target/debug/omnilet-container not built; covered by test-e2e-container")
        proc = _run_binary(["--window", "--dir", os.path.join(ac.ROOT, "examples", "demo-app"), "--debug-port", "0"],
                           {"OMNILET_TEST_ENGINE_BOOT_FAIL": "1"})
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("ENGINE_BOOT_FAILED", proc.stderr + proc.stdout)


if __name__ == "__main__":
    unittest.main()
