"""Phase 5 Task 5.2: R2 fail-closed signature check contract tests."""
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
sys.path.insert(0, SCRIPTS)
import check_signature_fail_closed as CS  # noqa: E402

CHECK = os.path.join(SCRIPTS, "check_signature_fail_closed.py")


def _fake_cargo(bin_dir, names, list_rc=0, test_rc=0):
    os.makedirs(bin_dir, exist_ok=True)
    path = os.path.join(bin_dir, "cargo")
    list_lines = "\n".join(
        "verify::tests::%s: test" % name for name in names)
    if list_rc:
        list_body = "echo 'cargo list failed' >&2\nexit %d\n" % list_rc
    elif names:
        list_body = "cat <<'EOF'\n%s\nEOF\nexit 0\n" % list_lines
    else:
        list_body = "echo '0 tests, 0 benchmarks'\nexit 0\n"
    body = """#!/bin/sh
case " $* " in
  *" --list "*)
%s
    ;;
esac
if [ "%d" -ne 0 ]; then
  echo 'cargo test failed' >&2
  exit %d
fi
exit 0
""" % (list_body, test_rc, test_rc)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(body)
    os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    return path


class CheckSignatureTest(unittest.TestCase):
    def _run(self, names, list_rc=0, test_rc=0, cargo_missing=False):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        bin_dir = os.path.join(tmp.name, "bin")
        if not cargo_missing:
            _fake_cargo(bin_dir, names, list_rc=list_rc, test_rc=test_rc)
        out = os.path.join(tmp.name, "r2.json")
        env = dict(os.environ)
        env["PATH"] = bin_dir if cargo_missing else (
            bin_dir + os.pathsep + env.get("PATH", ""))
        proc = subprocess.run(
            [sys.executable, CHECK, "--out", out],
            cwd=ROOT, env=env, capture_output=True, text=True, timeout=60,
        )
        payload = None
        if os.path.isfile(out):
            with open(out, encoding="utf-8") as handle:
                payload = json.load(handle)
        return proc, payload

    def test_required_cases_cover_positive_and_negative(self):
        self.assertEqual(CS.POSITIVE_CASES, ["a_well_signed_package_verifies"])
        self.assertEqual(sorted(CS.NEGATIVE_CASES), sorted([
            "a_tampered_file_is_refused",
            "a_tampered_manifest_is_refused",
            "the_wrong_key_is_refused",
            "a_missing_signature_is_refused",
            "an_unknown_key_id_is_refused_not_downgraded_to_the_dev_key",
        ]))
        self.assertEqual(set(CS.REQUIRED_CASES),
                         set(CS.POSITIVE_CASES + CS.NEGATIVE_CASES))
        self.assertEqual(len(CS.REQUIRED_CASES), 6)

    def test_parse_list_reads_only_test_entries(self):
        text = (
            "verify::tests::a_well_signed_package_verifies: test\n"
            "verify::tests::the_wrong_key_is_refused: test\n"
            "10 tests, 0 benchmarks\n"
        )
        self.assertEqual(CS.parse_test_list(text), [
            "a_well_signed_package_verifies", "the_wrong_key_is_refused"])

    def test_good_run_passes_and_writes_r2_contract(self):
        names = list(CS.REQUIRED_CASES) + ["named_error_classes_map_expected_reasons"]
        proc, payload = self._run(names)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertEqual(payload["schema_version"], 1)
        self.assertEqual(payload["status"], "pass")
        self.assertIn("cargo test -p omnilet-container verify::tests",
                      payload["command"])
        self.assertEqual(set(payload["required_cases"]), set(CS.REQUIRED_CASES))
        self.assertEqual(set(payload["observed_cases"]), set(names))
        self.assertEqual(payload["exit_code"], 0)
        self.assertNotIn("reason", payload)

    def test_missing_or_renamed_case_fails(self):
        missing = [name for name in CS.REQUIRED_CASES
                   if name != "the_wrong_key_is_refused"]
        proc, payload = self._run(missing)
        self.assertNotEqual(proc.returncode, 0)
        self.assertEqual(payload["status"], "fail")
        self.assertIn("MISSING_REQUIRED_CASES", payload["reason"])

        renamed = [name if name != "the_wrong_key_is_refused"
                   else "renamed_wrong_key_case" for name in CS.REQUIRED_CASES]
        proc, payload = self._run(renamed)
        self.assertNotEqual(proc.returncode, 0)
        self.assertEqual(payload["status"], "fail")
        self.assertIn("MISSING_REQUIRED_CASES", payload["reason"])

    def test_zero_hit_list_fails(self):
        proc, payload = self._run([])
        self.assertNotEqual(proc.returncode, 0)
        self.assertEqual(payload["status"], "fail")
        self.assertIn("ZERO_OBSERVED_CASES", payload["reason"])

    def test_list_failure_and_test_failure_fail(self):
        proc, payload = self._run(list(CS.REQUIRED_CASES), list_rc=2)
        self.assertNotEqual(proc.returncode, 0)
        self.assertEqual(payload["status"], "fail")
        self.assertIn("LIST_COMMAND_FAILED", payload["reason"])

        proc, payload = self._run(list(CS.REQUIRED_CASES), test_rc=1)
        self.assertNotEqual(proc.returncode, 0)
        self.assertEqual(payload["status"], "fail")
        self.assertIn("TESTS_FAILED", payload["reason"])
        self.assertEqual(payload["exit_code"], 1)

    def test_missing_cargo_fails(self):
        proc, payload = self._run([], cargo_missing=True)
        self.assertNotEqual(proc.returncode, 0)
        self.assertEqual(payload["status"], "fail")
        self.assertIn("CARGO_UNAVAILABLE", payload["reason"])


if __name__ == "__main__":
    unittest.main()
