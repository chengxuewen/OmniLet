"""Ruling-evidence gate: claims in recent decisions need named evidence."""
import os
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
GATE = os.path.join(SCRIPTS, "gate-ruling-evidence.py")


def make_root(decisions_text):
    tmp = tempfile.mkdtemp(prefix="gate-ruling-test-")
    path = os.path.join(tmp, ".agents/memorys/decisions.md")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if decisions_text is not None:
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(decisions_text)
    return tmp


def run_gate(*args):
    return subprocess.run([sys.executable, GATE, *args], capture_output=True, text=True)


class GateRulingEvidenceTest(unittest.TestCase):
    def test_unnamed_claim_is_red(self):
        root = make_root("## D34: test entry\n- The feature is covered by the tests.\n")
        proc = run_gate("--root", root)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("D34", proc.stdout + proc.stderr)
        self.assertIn("covered by", (proc.stdout + proc.stderr).lower())

    def test_named_claim_is_green(self):
        root = make_root(
            "## D34: test entry\n- Covered by `scripts/test_x.py` and `pixi run gate-x`.\n")
        proc = run_gate("--root", root)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_old_entries_before_floor_are_not_scanned(self):
        root = make_root("## D33: older\n- This is covered by the tests.\n")
        proc = run_gate("--root", root)
        self.assertEqual(proc.returncode, 2, proc.stdout + proc.stderr)

    def test_absent_or_empty_ledger_is_guard(self):
        root = make_root(None)
        proc = run_gate("--root", root)
        self.assertEqual(proc.returncode, 2, proc.stdout + proc.stderr)

    def test_self_test_proves_both_directions(self):
        proc = run_gate("--self-test")
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("planted", proc.stdout + proc.stderr)

    def test_current_repo_is_green(self):
        proc = subprocess.run([sys.executable, GATE], cwd=ROOT, capture_output=True, text=True)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)


if __name__ == "__main__":
    unittest.main()
