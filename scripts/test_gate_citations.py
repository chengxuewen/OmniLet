"""Full-corpus citation gate: planted ghosts red, local/allowlisted/excluded green."""
import os
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
GATE = os.path.join(SCRIPTS, "gate-citations.py")


def make_fixture(files):
    tmp = tempfile.mkdtemp(prefix="gate-citations-test-")
    base = {
        ".agents/memorys/decisions.md": "## D34: local decision\n",
        ".agents/memorys/conventions.md": "## C10: local convention\n",
        ".agents/memorys/pitfalls.md": "## PIT-19: local pitfall\n",
        "scripts/rule-ref-allowlist.txt": "PIT-43  # source: fixture allowlist\n",
    }
    base.update(files)
    for rel, content in base.items():
        path = os.path.join(tmp, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(content)
    subprocess.run(["git", "init", "-q"], cwd=tmp, check=True)
    subprocess.run(["git", "add", "-A"], cwd=tmp, check=True)
    return tmp


def run_gate(root):
    return subprocess.run(
        [sys.executable, GATE, "--root", root],
        capture_output=True, text=True,
    )


class GateCitationsTest(unittest.TestCase):
    def test_planted_ghost_in_doc_is_red(self):
        ghost = "D" + "999"
        tmp = make_fixture({"docs/guide.md": "See %s for detail.\n" % ghost})
        try:
            proc = run_gate(tmp)
            self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
            self.assertIn("docs/guide.md:1", proc.stdout + proc.stderr)
            self.assertIn(ghost, proc.stdout + proc.stderr)
        finally:
            pass

    def test_planted_ghost_in_script_is_red(self):
        ghost = "PIT-" + "998"
        tmp = make_fixture({"scripts/probe.py": "# cites %s\nprint(1)\n" % ghost})
        proc = run_gate(tmp)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("scripts/probe.py:1", proc.stdout + proc.stderr)

    def test_local_and_allowlisted_ids_are_green(self):
        tmp = make_fixture({
            "docs/guide.md": "Local D34 and C10 and PIT-19; external PIT-43.\n",
            "scripts/probe.py": "# local D34, allowlisted PIT-43\n",
        })
        proc = run_gate(tmp)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_plan_record_is_excluded_but_living_index_is_scanned(self):
        ghost = "D" + "999"
        tmp = make_fixture({
            "docs/plans/demo/PLAN.md": "Historical record cites %s.\n" % ghost,
            "docs/plans/README.md": "Living index is clean.\n",
        })
        proc = run_gate(tmp)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        with open(os.path.join(tmp, "docs/plans/README.md"), "w", encoding="utf-8") as handle:
            handle.write("Living index cites %s.\n" % ghost)
        proc = run_gate(tmp)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("docs/plans/README.md:1", proc.stdout + proc.stderr)
        self.assertIn(ghost, proc.stdout + proc.stderr)

    def test_absent_ledger_is_guard_not_pass(self):
        tmp = tempfile.mkdtemp(prefix="gate-citations-empty-")
        os.makedirs(os.path.join(tmp, "docs"))
        with open(os.path.join(tmp, "docs/guide.md"), "w", encoding="utf-8") as handle:
            handle.write("plain text\n")
        subprocess.run(["git", "init", "-q"], cwd=tmp, check=True)
        subprocess.run(["git", "add", "-A"], cwd=tmp, check=True)
        proc = run_gate(tmp)
        self.assertEqual(proc.returncode, 2, proc.stdout + proc.stderr)

    def test_current_repo_is_green(self):
        proc = subprocess.run([sys.executable, GATE], cwd=ROOT, capture_output=True, text=True)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)


if __name__ == "__main__":
    unittest.main()
