"""Phase 5 Task 5.3: release-gate fixed suite list and exit semantics tests."""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
GATE = os.path.join(SCRIPTS, "release_gate.py")
EXPECTED_NAMES = [
    "test-unit",
    "test-int",
    "test-ui-web",
    "test-e2e-container",
    "test-e2e-console",
    "test-e2e-mobile --platform android",
    "test-e2e-mobile --platform ios",
    "engine-consistency",
    "check-signature",
    "check-goldens",
    "accept-mvp",
]
BASE_TASKS = {
    "test-unit": "sh ok.sh",
    "test-int": "sh ok.sh",
    "test-ui-web": "sh ok.sh",
    "test-e2e-container": "sh ok.sh",
    "test-e2e-console": "sh ok.sh",
    "test-e2e-mobile": "sh mobile.sh",
    "engine-consistency": "sh ok.sh",
    "check-signature": "sh ok.sh",
    "check-goldens": "sh ok.sh",
    "accept-mvp": "sh ok.sh",
}

OK_SH = "#!/bin/sh\nexit 0\n"
FAIL_SH = "#!/bin/sh\necho '{\"reason\":\"PLANTED_FAILURE\"}'\nexit 1\n"
MOBILE_SH = """#!/bin/sh
case " $* " in
  *" --platform ios "*) echo '{"status":"blocked","reason":"APPLE_PROVIDER_UNAVAILABLE"}'; exit 3;;
esac
exit 0
"""
BLOCKED_ENGINE_SH = """#!/bin/sh
echo '{"status":"blocked","r1":"open","reasons":["JSC_REQUIRES_MACOS"]}'
exit 3
"""


class ReleaseGateTest(unittest.TestCase):
    def _root(self, overrides=None, omit=(), mobile_script=MOBILE_SH):
        tmp = tempfile.mkdtemp(prefix="omnilet-release-gate-")
        self.addCleanup(shutil.rmtree, tmp, ignore_errors=True)
        with open(os.path.join(tmp, "ok.sh"), "w", encoding="utf-8") as handle:
            handle.write(OK_SH)
        with open(os.path.join(tmp, "fail.sh"), "w", encoding="utf-8") as handle:
            handle.write(FAIL_SH)
        with open(os.path.join(tmp, "mobile.sh"), "w", encoding="utf-8") as handle:
            handle.write(mobile_script)
        with open(os.path.join(tmp, "blocked-engine.sh"), "w",
                  encoding="utf-8") as handle:
            handle.write(BLOCKED_ENGINE_SH)
        tasks = dict(BASE_TASKS)
        if overrides:
            tasks.update(overrides)
        for name in omit:
            tasks.pop(name, None)
        lines = ["[tasks]"]
        for index, (name, command) in enumerate(tasks.items()):
            if index == 0:
                lines.append('%s = "%s"' % (name, command))
            else:
                lines.append('%s = { cmd = "%s" }' % (name, command))
        with open(os.path.join(tmp, "pixi.toml"), "w", encoding="utf-8") as handle:
            handle.write("\n".join(lines) + "\n")
        return tmp

    def _run(self, root):
        proc = subprocess.run(
            [sys.executable, GATE, "--root", root],
            cwd=ROOT, capture_output=True, text=True, timeout=60,
        )
        return proc, json.loads(proc.stdout)

    def test_all_pass_fixture_reports_fixed_list_and_exits_zero(self):
        proc, payload = self._run(self._root(overrides={
            "test-e2e-mobile": "sh ok.sh",
        }))
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertEqual(payload["status"], "pass")
        self.assertEqual(payload["exit_code"], 0)
        results = payload["results"]
        self.assertEqual([item["name"] for item in results], EXPECTED_NAMES)
        for item in results:
            self.assertEqual(set(item),
                             {"name", "command", "exit_code", "status", "reason"})
            self.assertEqual(item["status"], "pass")
            self.assertEqual(item["exit_code"], 0)
        by_name = {item["name"]: item for item in results}
        self.assertIn("--platform android", by_name[
            "test-e2e-mobile --platform android"]["command"])
        self.assertIn("--platform ios", by_name[
            "test-e2e-mobile --platform ios"]["command"])

    def test_failed_suite_exits_one(self):
        root = self._root(overrides={"check-signature": "sh fail.sh"})
        proc, payload = self._run(root)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertEqual(payload["status"], "fail")
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["check-signature"]["status"], "fail")
        self.assertEqual(by_name["check-signature"]["exit_code"], 1)
        self.assertIn("PLANTED_FAILURE", by_name["check-signature"]["reason"])

    def test_blocked_suite_exits_three_and_keeps_named_reason(self):
        root = self._root()
        proc, payload = self._run(root)
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        self.assertEqual(payload["status"], "blocked")
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["test-e2e-mobile --platform android"]["status"], "pass")
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["status"], "blocked")
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["reason"],
                         "APPLE_PROVIDER_UNAVAILABLE")
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["exit_code"], 3)

        root = self._root(overrides={
            "engine-consistency": "sh blocked-engine.sh",
            "test-e2e-mobile": "sh ok.sh",
        })
        proc, payload = self._run(root)
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["engine-consistency"]["status"], "blocked")
        self.assertEqual(by_name["engine-consistency"]["reason"],
                         "JSC_REQUIRES_MACOS")

    def test_missing_suite_and_missing_command_are_blocked_never_pass(self):
        proc, payload = self._run(self._root(omit=("check-goldens",)))
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(len(payload["results"]), 11)
        self.assertEqual(by_name["check-goldens"]["status"], "blocked")
        self.assertIn("MISSING_SUITE", by_name["check-goldens"]["reason"])

        proc, payload = self._run(self._root(overrides={
            "check-signature": "definitely-not-a-real-command-omnilet",
        }))
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["check-signature"]["status"], "blocked")
        self.assertIn("MISSING_COMMAND", by_name["check-signature"]["reason"])
        self.assertNotEqual(by_name["check-signature"]["status"], "pass")

    def test_accept_mvp_failure_blocks_all_pass_exit(self):
        root = self._root(overrides={
            "test-e2e-mobile": "sh ok.sh",
            "accept-mvp": "sh fail.sh",
        })
        proc, payload = self._run(root)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["accept-mvp"]["status"], "fail")


if __name__ == "__main__":
    unittest.main()
