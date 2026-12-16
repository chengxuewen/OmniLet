"""Memory ledger size and large-index gates."""
import os
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
LEDGER_GATE = os.path.join(SCRIPTS, "gate-memory-ledger.py")
INDEX_GATE = os.path.join(SCRIPTS, "gate-memory-index.py")


def make_root(files):
    tmp = tempfile.mkdtemp(prefix="memory-gate-test-")
    mem = os.path.join(tmp, ".agents", "memorys")
    os.makedirs(mem, exist_ok=True)
    for name, text in files.items():
        with open(os.path.join(mem, name), "w", encoding="utf-8") as handle:
            handle.write(text)
    return tmp


def run(gate, root):
    return subprocess.run([sys.executable, gate, "--root", root], capture_output=True, text=True)


class MemoryLedgerGateTest(unittest.TestCase):
    def test_over_limit_active_ledger_is_red(self):
        root = make_root({"decisions.md": "x" * 60001, "pitfalls.md": "y" * 40000})
        proc = run(LEDGER_GATE, root)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn(".agents/memorys/decisions.md", proc.stdout + proc.stderr)
        self.assertIn("60001", proc.stdout + proc.stderr)

    def test_archived_ledger_is_exempt(self):
        root = make_root({
            "decisions.md": "x" * 60000,
            "pitfalls.md": "y" * 40000,
            "decisions-archived.md": "z" * 90000,
        })
        proc = run(LEDGER_GATE, root)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)


class MemoryIndexGateTest(unittest.TestCase):
    def big_ledger(self, block=""):
        body = "## D1: one\n\nbody\n\n## D2: two\n\nbody\n\n"
        return body + block + ("x" * 102500)

    def test_over_100k_without_index_is_red(self):
        root = make_root({"decisions.md": self.big_ledger(), "pitfalls.md": "## PIT-1: p\n"})
        proc = run(INDEX_GATE, root)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn(".agents/memorys/decisions.md", proc.stdout + proc.stderr)

    def test_row_count_mismatch_is_red(self):
        block = ("<!-- BEGIN:memory-index -->\n"
                 "| ID | Title |\n|---|---|\n"
                 "| D1 | one |\n"
                 "<!-- END:memory-index -->\n")
        root = make_root({"decisions.md": self.big_ledger(block), "pitfalls.md": "## PIT-1: p\n"})
        proc = run(INDEX_GATE, root)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("row", (proc.stdout + proc.stderr).lower())

    def test_matching_index_block_is_green(self):
        block = ("<!-- BEGIN:memory-index -->\n"
                 "| ID | Title |\n|---|---|\n"
                 "| D1 | one |\n| D2 | two |\n"
                 "<!-- END:memory-index -->\n")
        root = make_root({"decisions.md": self.big_ledger(block), "pitfalls.md": "## PIT-1: p\n"})
        proc = run(INDEX_GATE, root)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_archived_file_is_exempt(self):
        root = make_root({
            "decisions.md": "## D1: one\n\nsmall\n",
            "pitfalls.md": "## PIT-1: p\n\nsmall\n",
            "decisions-archived.md": self.big_ledger(),
        })
        proc = run(INDEX_GATE, root)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)


if __name__ == "__main__":
    unittest.main()
