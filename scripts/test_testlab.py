"""Track T TL-0 doctor tests (Phase 0 Task 0.6)."""
import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac

SPEC = importlib.util.spec_from_file_location(
    "testlab_mod", os.path.join(ac.ROOT, "scripts", "testlab", "testlab.py"))
MOD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)


class TestlabDoctorTest(unittest.TestCase):
    def test_missing_tools_reports_blockers_not_ready(self):
        report = MOD.collect_report(which=lambda _name: None, kvm_ok=False, system="Linux")
        self.assertNotEqual(report["status"], "ready")
        self.assertNotEqual(report["status"], "pass")
        self.assertTrue(report["blockers"])
        self.assertEqual(report["providers"]["qemu-linux"]["status"], "blocked")
        self.assertEqual(report["providers"]["android-emulator"]["status"], "blocked")

    def test_present_tools_becomes_ready(self):
        report = MOD.collect_report(which=lambda name: f"/fake/{name}", kvm_ok=True, system="Linux")
        self.assertEqual(report["status"], "ready")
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


if __name__ == "__main__":
    unittest.main()
