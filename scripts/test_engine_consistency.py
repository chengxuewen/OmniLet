"""Phase 4 Task 4.7: engine consistency runner script and F2 evidence mapping tests."""
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
CONSISTENCY = os.path.join(SCRIPTS, "engine_consistency.py")
F2_MAPPING = os.path.join(SCRIPTS, "f2_mapping.py")

FAKE_RUNNER = """#!/usr/bin/env python3
import json
import os
import sys

args = sys.argv[1:]
engine = args[args.index("--engine") + 1]
script = args[args.index("--script") + 1]
name = os.path.basename(script)
expected = {
    "business_api.js": {"counter": 2, "echo": "ok", "storage": "v"},
    "worker_l1.js": {"sum": 3},
}[name]
mode = os.environ.get("FAKE_RUNNER_MODE", "all_ok")
if mode == "jsc_blocked" and engine == "jsc":
    print(json.dumps({"status": "blocked", "engine": engine, "reason": "JSC_REQUIRES_MACOS"}))
    sys.exit(3)
if mode == "engine_missing" and engine == "v8":
    print(json.dumps({"status": "blocked", "engine": engine, "reason": "ENGINE_UNAVAILABLE"}))
    sys.exit(3)
if mode == "divergent_v8" and engine == "v8":
    expected = dict(expected)
    expected["planted"] = True
print(json.dumps(expected, sort_keys=True, separators=(",", ":")))
"""


def _fake_runner(tmp):
    path = os.path.join(tmp, "fake-engine-runner")
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(FAKE_RUNNER)
    os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    return path


def _run(args, env=None):
    child = dict(os.environ)
    if env:
        child.update(env)
    return subprocess.run(
        [sys.executable, CONSISTENCY, *args],
        cwd=ROOT, env=child, capture_output=True, text=True, timeout=60,
    )


class EngineConsistencyScriptTest(unittest.TestCase):
    def test_three_engine_diff_empty_on_fixtures(self):
        with tempfile.TemporaryDirectory() as tmp:
            runner = _fake_runner(tmp)
            out = os.path.join(tmp, "r1.json")
            proc = _run(["--runner", runner, "--out", out], {"FAKE_RUNNER_MODE": "all_ok"})
            self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
            payload = json.loads(proc.stdout)
            self.assertEqual(payload["status"], "pass")
            self.assertEqual(payload["r1"], "pass")
            self.assertEqual(payload["engines"], ["rquickjs", "v8", "jsc"])
            for fixture in ("business_api.js", "worker_l1.js"):
                entry = payload["fixtures"][fixture]
                self.assertEqual(entry["diff"], [])
                self.assertTrue(entry["equal"])
                self.assertTrue(entry["results"]["rquickjs"]["matches_expected"])
                self.assertTrue(entry["results"]["v8"]["matches_expected"])
                self.assertTrue(entry["results"]["jsc"]["matches_expected"])
            with open(out, encoding="utf-8") as handle:
                self.assertEqual(json.load(handle), payload)

    def test_planted_bad_probe_exits_nonzero_with_diff(self):
        with tempfile.TemporaryDirectory() as tmp:
            runner = _fake_runner(tmp)
            proc = _run(
                ["--runner", runner, "--planted-bad"],
                {"FAKE_RUNNER_MODE": "all_ok"},
            )
            self.assertNotEqual(proc.returncode, 0, proc.stdout + proc.stderr)
            payload = json.loads(proc.stdout)
            self.assertEqual(payload["status"], "fail")
            self.assertEqual(payload["r1"], "open")
            self.assertTrue(payload["planted_bad"])
            diffs = [
                entry["diff"] for entry in payload["fixtures"].values() if entry["diff"]
            ]
            self.assertTrue(diffs, "planted-bad must surface a non-empty diff")

    def test_missing_engine_returns_blocked_and_keeps_r1_open(self):
        with tempfile.TemporaryDirectory() as tmp:
            runner = _fake_runner(tmp)
            proc = _run(["--runner", runner], {"FAKE_RUNNER_MODE": "jsc_blocked"})
            self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
            payload = json.loads(proc.stdout)
            self.assertEqual(payload["status"], "blocked")
            self.assertEqual(payload["r1"], "open")
            for entry in payload["fixtures"].values():
                self.assertEqual(entry["results"]["jsc"]["status"], "blocked")
                self.assertEqual(entry["results"]["jsc"]["reason"], "JSC_REQUIRES_MACOS")
            proc = _run(["--runner", runner], {"FAKE_RUNNER_MODE": "engine_missing"})
            self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
            payload = json.loads(proc.stdout)
            self.assertEqual(payload["status"], "blocked")
            self.assertEqual(payload["fixtures"]["business_api.js"]["results"]["v8"]["reason"],
                             "ENGINE_UNAVAILABLE")


class F2MappingTest(unittest.TestCase):
    def setUp(self):
        sys.path.insert(0, SCRIPTS)
        import f2_mapping
        self.f2 = f2_mapping

    def _write(self, root, rel, text):
        path = os.path.join(root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(text)

    def test_f2_fails_when_worker_or_r1_evidence_files_are_absent(self):
        with tempfile.TemporaryDirectory() as tmp:
            result = self.f2.evaluate(tmp)
            self.assertEqual(result["f2"], "open")
            self.assertEqual(result["checks"]["worker"]["status"], "missing")
            self.assertEqual(result["checks"]["r1"]["status"], "missing")

    def test_f2_passes_only_when_permissions_worker_and_r1_are_green(self):
        with tempfile.TemporaryDirectory() as tmp:
            self._write(tmp, self.f2.EVIDENCE["permissions_unit"],
                        "test result: ok. 6 passed; 0 failed\n")
            self._write(tmp, self.f2.EVIDENCE["permissions_scenario"],
                        json.dumps({"status": "passed", "failed_cases": [],
                                    "permission_cases": [{"ok": True}]}))
            self._write(tmp, self.f2.EVIDENCE["worker"],
                        "test result: ok. 7 passed; 0 failed\n")
            self._write(tmp, self.f2.EVIDENCE["r1"],
                        json.dumps({"status": "pass", "r1": "pass"}))
            self.assertEqual(self.f2.evaluate(tmp)["f2"], "pass")
            self._write(tmp, self.f2.EVIDENCE["r1"],
                        json.dumps({"status": "blocked", "r1": "open"}))
            self.assertEqual(self.f2.evaluate(tmp)["f2"], "open")

    def test_repo_f2_mapping_is_open_while_r1_jsc_is_blocked(self):
        result = self.f2.evaluate(ROOT)
        self.assertEqual(result["checks"]["permissions_unit"]["status"], "pass")
        self.assertEqual(result["checks"]["permissions_scenario"]["status"], "pass")
        self.assertEqual(result["checks"]["worker"]["status"], "pass")
        self.assertEqual(result["checks"]["r1"]["status"], "blocked")
        self.assertEqual(result["checks"]["r1"]["reason"], "JSC_REQUIRES_MACOS")
        self.assertEqual(result["f2"], "open")


if __name__ == "__main__":
    unittest.main()
