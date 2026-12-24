"""Phase 5 Task 5.3: accept-mvp manifest and checklist-sync output tests."""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
sys.path.insert(0, SCRIPTS)
import accept_mvp  # noqa: E402
ACCEPT = os.path.join(SCRIPTS, "accept_mvp.py")
IDS = [
    "A1", "A2", "A3", "A4",
    "B0", "B1", "B2", "B3", "B4",
    "C1", "C2", "C3",
    "D1", "D2",
    "E1", "E2",
    "F1", "F2", "F3",
    "G1", "G2",
]


def _checklist(ids=IDS):
    return "".join("- [x] %s fixture item\n" % item for item in ids)


def _all_pass_entries():
    return {
        item: {"status": "pass", "evidence": ["evidence/ok.txt"]}
        for item in IDS
    }


class AcceptMvpTest(unittest.TestCase):
    def _root(self, entries=None, checklist=None, raw_manifest=None,
              create_evidence=True):
        tmp = tempfile.mkdtemp(prefix="omnilet-accept-")
        self.addCleanup(shutil.rmtree, tmp, ignore_errors=True)
        os.makedirs(os.path.join(tmp, "docs", "acceptance"))
        os.makedirs(os.path.join(tmp, "evidence"))
        if create_evidence:
            with open(os.path.join(tmp, "evidence", "ok.txt"), "w",
                      encoding="utf-8") as handle:
                handle.write("evidence\n")
        with open(os.path.join(tmp, "docs", "acceptance", "mvp-checklist.md"),
                  "w", encoding="utf-8") as handle:
            handle.write(_checklist() if checklist is None else checklist)
        manifest_path = os.path.join(
            tmp, "docs", "acceptance", "mvp-evidence.json")
        with open(manifest_path, "w", encoding="utf-8") as handle:
            if raw_manifest is not None:
                handle.write(raw_manifest)
            else:
                json.dump({
                    "schemaVersion": 1,
                    "entries": _all_pass_entries() if entries is None else entries,
                }, handle)
        return tmp

    def _run(self, root, extra=None):
        args = [sys.executable, ACCEPT, "--root", root]
        if extra:
            args.extend(extra)
        return subprocess.run(args, cwd=ROOT, capture_output=True, text=True,
                              timeout=60)

    def test_all_21_pass_fixture_exits_zero_and_prints_pass(self):
        root = self._root()
        out = os.path.join(root, "accept.json")
        proc = self._run(root, ["--out", out])
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        lines = [line for line in proc.stdout.splitlines() if line.strip()]
        self.assertEqual(lines[-1].strip(), "pass")
        for item in IDS:
            self.assertTrue(any(line.startswith(item + "\t")
                                for line in lines), item)
        with open(out, encoding="utf-8") as handle:
            payload = json.load(handle)
        self.assertEqual(payload["status"], "pass")
        self.assertEqual(set(payload["entries"]), set(IDS))
        self.assertEqual(payload["exit_code"], 0)

    def test_blocked_or_unverified_entry_exits_nonzero_without_pass(self):
        for status in ("blocked", "unverified"):
            with self.subTest(status=status):
                entries = _all_pass_entries()
                entries["B1"] = {
                    "status": status,
                    "evidence": ["evidence/ok.txt"],
                    "note": "iOS provider unavailable",
                }
                proc = self._run(self._root(entries))
                self.assertNotEqual(proc.returncode, 0)
                self.assertNotIn("pass", proc.stdout)
                self.assertNotEqual(proc.stdout.strip().splitlines()[-1], "pass")
                self.assertIn("B1", proc.stdout)
                self.assertIn("iOS provider unavailable", proc.stdout)

    def test_missing_or_escaping_evidence_and_empty_note_fail(self):
        cases = {
            "missing evidence file": {
                "A3": {"status": "pass", "evidence": ["evidence/missing.txt"]},
            },
            "no evidence": {
                "A3": {"status": "pass", "evidence": []},
            },
            "escaping evidence": {
                "A3": {"status": "pass", "evidence": ["../outside.txt"]},
            },
            "absolute evidence": {
                "A3": {"status": "pass", "evidence": ["/etc/hosts"]},
            },
            "empty blocked note": {
                "B1": {"status": "blocked", "evidence": [], "note": " "},
            },
            "unverified without note": {
                "G1": {"status": "unverified", "evidence": []},
            },
            "wrong status": {
                "A3": {"status": "maybe", "evidence": ["evidence/ok.txt"]},
            },
        }
        for label, changes in cases.items():
            with self.subTest(label=label):
                entries = _all_pass_entries()
                entries.update(changes)
                proc = self._run(self._root(entries))
                self.assertNotEqual(proc.returncode, 0, label)
                self.assertNotIn("pass", proc.stdout, label)

    def test_unknown_missing_duplicate_manifest_ids_and_duplicate_json_fail(self):
        entries = _all_pass_entries()
        del entries["G2"]
        proc = self._run(self._root(entries))
        self.assertNotEqual(proc.returncode, 0)

        entries = _all_pass_entries()
        entries["X1"] = {"status": "pass", "evidence": ["evidence/ok.txt"]}
        proc = self._run(self._root(entries))
        self.assertNotEqual(proc.returncode, 0)

        entries = _all_pass_entries()
        entries_json = json.dumps(entries, sort_keys=True)
        raw = ('{"schemaVersion":1,"entries":' + entries_json[:-1]
               + ', "A1": ' + json.dumps(entries["A1"]) + '}}')
        proc = self._run(self._root(raw_manifest=raw))
        self.assertNotEqual(proc.returncode, 0)

        proc = self._run(self._root(raw_manifest='{"schemaVersion":2,"entries":{}}'))
        self.assertNotEqual(proc.returncode, 0)

    def test_checklist_mismatch_missing_duplicate_extra_or_malformed_fails(self):
        entries = _all_pass_entries()
        cases = {
            "missing id": _checklist([item for item in IDS if item != "G2"]),
            "duplicate id": _checklist() + "- [ ] A1 duplicate\n",
            "extra id": _checklist() + "- [ ] X1 extra\n",
            "malformed leading token": _checklist().replace(
                "- [x] A1 fixture item\n", "- [ ] A1\n"),
        }
        for label, checklist in cases.items():
            with self.subTest(label=label):
                proc = self._run(self._root(entries, checklist=checklist))
                self.assertNotEqual(proc.returncode, 0, label)
                self.assertNotIn("pass", proc.stdout, label)

    def test_repo_manifest_passes_after_ios_evidence(self):
        proc = self._run(ROOT)
        self.assertEqual(proc.returncode, 0, proc.stdout)
        lines = [line for line in proc.stdout.splitlines() if line.strip()]
        self.assertTrue(lines)
        self.assertEqual(lines[-1].strip().lower(), "pass")
        payload, code = accept_mvp.evaluate(ROOT)
        self.assertEqual(code, 0)
        self.assertEqual(payload["status"], "pass")
        self.assertEqual(payload["open_entries"], [])
        for item in ("B1", "B2", "B4"):
            self.assertEqual(payload["entries"][item]["status"], "pass")
            self.assertTrue(payload["entries"][item]["evidence"])


if __name__ == "__main__":
    unittest.main()
