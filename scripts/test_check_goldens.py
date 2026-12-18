"""Phase 5 Task 5.2: R3 golden-output baseline/whitelist checker tests."""
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
sys.path.insert(0, SCRIPTS)
import check_goldens as CG  # noqa: E402

CHECK = os.path.join(SCRIPTS, "check_goldens.py")


def _sha(data):
    return hashlib.sha256(data).hexdigest()


def _write_tree(root, files):
    for rel, data in files.items():
        path = os.path.join(root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as handle:
            handle.write(data)


def _write_json(path, value):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(value, handle)


def _entry(path, data, **overrides):
    out = {
        "path": path,
        "sha256": _sha(data),
        "reason": "intentional fixture change",
        "approvedBy": "user: D46 card 1",
        "approvedAt": "2026-12-18",
    }
    out.update(overrides)
    return out


class CheckGoldensTest(unittest.TestCase):
    def _fixture(self, baseline_files, actual_files, entries=None, schema_version=1):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        baseline = os.path.join(tmp.name, "baseline")
        actual = os.path.join(tmp.name, "actual")
        whitelist = os.path.join(tmp.name, "golden-whitelist.json")
        _write_tree(baseline, baseline_files)
        _write_tree(actual, actual_files)
        _write_json(whitelist, {"schemaVersion": schema_version,
                                "entries": [] if entries is None else entries})
        return baseline, actual, whitelist, tmp.name

    def test_matching_baseline_passes(self):
        baseline, actual, whitelist, _ = self._fixture({"a.txt": b"one"}, {"a.txt": b"one"})
        payload, code = CG.evaluate(actual, baseline, whitelist)
        self.assertEqual(code, 0, payload)
        self.assertEqual(payload["status"], "pass")
        self.assertEqual(payload["diff"], [])
        self.assertEqual(payload["whitelisted"], [])

    def test_planted_bad_unwhitelisted_diff_reds_and_exact_whitelist_greens(self):
        baseline_files = {"a.txt": b"old"}
        actual_files = {"a.txt": b"new"}
        baseline, actual, whitelist, _ = self._fixture(baseline_files, actual_files)
        bad, bad_code = CG.evaluate(actual, baseline, whitelist)
        self.assertEqual(bad_code, 1)
        self.assertEqual(bad["status"], "fail")
        self.assertEqual(bad["diff"], [{"path": "a.txt", "sha256": _sha(b"new")}])
        self.assertTrue(any(e.startswith("UNWHITELISTED_DIFF") for e in bad["errors"]))

        entries = [_entry("a.txt", b"new")]
        baseline, actual, whitelist, _ = self._fixture(baseline_files, actual_files, entries)
        good, good_code = CG.evaluate(actual, baseline, whitelist)
        self.assertEqual(good_code, 0, good)
        self.assertEqual(good["status"], "pass")
        self.assertEqual(good["diff"], [{"path": "a.txt", "sha256": _sha(b"new")}])
        self.assertEqual(good["whitelisted"], [{"path": "a.txt", "sha256": _sha(b"new")}])

    def test_wrong_hash_wrong_path_and_empty_approval_fields_fail(self):
        files = {"a.txt": b"new"}
        baseline_files = {"a.txt": b"old"}
        bad_cases = {
            "wrong hash": [_entry("a.txt", b"other")],
            "wrong path": [_entry("b.txt", b"new")],
            "empty reason": [_entry("a.txt", b"new", reason=" ")],
            "empty approvedBy": [_entry("a.txt", b"new", approvedBy="")],
            "empty approvedAt": [_entry("a.txt", b"new", approvedAt="")],
        }
        for label, entries in bad_cases.items():
            with self.subTest(label=label):
                baseline, actual, whitelist, _ = self._fixture(
                    baseline_files, files, entries)
                payload, code = CG.evaluate(actual, baseline, whitelist)
                self.assertEqual(code, 1, label)
                self.assertEqual(payload["status"], "fail", label)

    def test_missing_and_extra_output_fail(self):
        baseline, actual, whitelist, _ = self._fixture(
            {"a.txt": b"a", "gone.txt": b"g"}, {"a.txt": b"a"})
        missing, code = CG.evaluate(actual, baseline, whitelist)
        self.assertEqual(code, 1)
        self.assertEqual(missing["diff"],
                         [{"path": "gone.txt", "sha256": _sha(b"g")}])

        baseline, actual, whitelist, _ = self._fixture(
            {"a.txt": b"a"}, {"a.txt": b"a", "extra.txt": b"e"})
        extra, code = CG.evaluate(actual, baseline, whitelist)
        self.assertEqual(code, 1)
        self.assertEqual(extra["diff"],
                         [{"path": "extra.txt", "sha256": _sha(b"e")}])

    def test_duplicate_stale_and_malformed_whitelists_fail(self):
        baseline, actual, whitelist, _ = self._fixture(
            {"a.txt": b"old"}, {"a.txt": b"new"},
            [_entry("a.txt", b"new"), _entry("a.txt", b"new")])
        payload, code = CG.evaluate(actual, baseline, whitelist)
        self.assertEqual(code, 1)
        self.assertTrue(any(e.startswith("DUPLICATE_WHITELIST_ENTRY")
                            for e in payload["errors"]))

        baseline, actual, whitelist, _ = self._fixture(
            {"a.txt": b"same"}, {"a.txt": b"same"},
            [_entry("a.txt", b"same")])
        payload, code = CG.evaluate(actual, baseline, whitelist)
        self.assertEqual(code, 1)
        self.assertTrue(any(e.startswith("STALE_WHITELIST_ENTRY")
                            for e in payload["errors"]))

        for label, bad in {
            "wrong schema": {"schemaVersion": 2, "entries": []},
            "missing entries": {"schemaVersion": 1},
            "bad sha": {"schemaVersion": 1, "entries": [
                _entry("a.txt", b"new", sha256="XYZ")]},
            "traversal path": {"schemaVersion": 1, "entries": [
                _entry("../a.txt", b"new")]},
        }.items():
            with self.subTest(label=label):
                tmp = tempfile.TemporaryDirectory()
                self.addCleanup(tmp.cleanup)
                baseline = os.path.join(tmp.name, "baseline")
                actual = os.path.join(tmp.name, "actual")
                _write_tree(baseline, {"a.txt": b"old"})
                _write_tree(actual, {"a.txt": b"new"})
                whitelist = os.path.join(tmp.name, "wl.json")
                _write_json(whitelist, bad)
                payload, code = CG.evaluate(actual, baseline, whitelist)
                self.assertEqual(code, 1)
                self.assertTrue(any(e.startswith("MALFORMED_WHITELIST")
                                    for e in payload["errors"]), payload)

    def test_missing_baseline_or_whitelist_file_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            actual = os.path.join(tmp, "actual")
            _write_tree(actual, {"a.txt": b"a"})
            whitelist = os.path.join(tmp, "wl.json")
            _write_json(whitelist, {"schemaVersion": 1, "entries": []})
            payload, code = CG.evaluate(actual, os.path.join(tmp, "absent"), whitelist)
            self.assertEqual(code, 1)
            self.assertTrue(any(e.startswith("MISSING_BASELINE")
                                for e in payload["errors"]))
            baseline = os.path.join(tmp, "baseline")
            _write_tree(baseline, {"a.txt": b"a"})
            payload, code = CG.evaluate(actual, baseline, os.path.join(tmp, "absent.json"))
            self.assertEqual(code, 1)
            self.assertTrue(any(e.startswith("MISSING_WHITELIST")
                                for e in payload["errors"]))

    def test_env_bypass_attempt_fails_and_never_changes_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = os.path.join(tmp, "root")
            baseline = os.path.join(
                root, "compiler", "tests", "golden-output", "counter-web-dev")
            actual = os.path.join(tmp, "actual")
            whitelist = os.path.join(root, "compiler", "tests", "golden-whitelist.json")
            out = os.path.join(tmp, "r3.json")
            _write_tree(baseline, {"a.txt": b"old"})
            _write_tree(actual, {"a.txt": b"new"})
            _write_json(whitelist, {"schemaVersion": 1, "entries": []})
            with open(os.path.join(baseline, "a.txt"), "rb") as handle:
                before_baseline = handle.read()
            with open(whitelist, "rb") as handle:
                before_whitelist = handle.read()
            env = dict(os.environ)
            env.update({
                "RECORD_GOLDEN": "1",
                "OMNILET_GOLDEN_BYPASS": "1",
                "OMNILET_GOLDEN_UPDATE_BASELINE": "1",
            })
            proc = subprocess.run(
                [sys.executable, CHECK, "--root", root, "--actual", actual, "--out", out],
                cwd=ROOT, env=env, capture_output=True, text=True, timeout=60,
            )
            self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
            payload = json.loads(proc.stdout)
            self.assertEqual(payload["status"], "fail")
            self.assertTrue(os.path.isfile(out))
            with open(os.path.join(baseline, "a.txt"), "rb") as handle:
                self.assertEqual(handle.read(), before_baseline)
            with open(whitelist, "rb") as handle:
                self.assertEqual(handle.read(), before_whitelist)


if __name__ == "__main__":
    unittest.main()
