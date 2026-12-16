"""Summary-promise gate: no dangling paths or delivered/planned overclaims."""
import os
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
GATE = os.path.join(SCRIPTS, "gate-promises.py")


def make_docs(readme, architecture="clean text.\n"):
    tmp = tempfile.mkdtemp(prefix="gate-promises-test-")
    os.makedirs(os.path.join(tmp, "docs"), exist_ok=True)
    with open(os.path.join(tmp, "docs/README.md"), "w", encoding="utf-8") as handle:
        handle.write(readme)
    with open(os.path.join(tmp, "docs/architecture.md"), "w", encoding="utf-8") as handle:
        handle.write(architecture)
    return tmp


def run_gate(*args):
    return subprocess.run([sys.executable, GATE, *args], capture_output=True, text=True)


class GatePromisesTest(unittest.TestCase):
    def test_overclaim_sentence_is_red(self):
        root = make_docs("Feature is delivered, but planned next quarter.\n")
        proc = run_gate("--root", root)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("delivered", (proc.stdout + proc.stderr).lower())

    def test_dangling_cited_path_is_red(self):
        root = make_docs("See docs/not-there.md for details.\n")
        proc = run_gate("--root", root)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("docs/not-there.md", proc.stdout + proc.stderr)

    def test_valid_text_is_green(self):
        root = tempfile.mkdtemp(prefix="gate-promises-ok-")
        os.makedirs(os.path.join(root, "docs"), exist_ok=True)
        with open(os.path.join(root, "docs/guide.md"), "w", encoding="utf-8") as handle:
            handle.write("guide\n")
        with open(os.path.join(root, "docs/README.md"), "w", encoding="utf-8") as handle:
            handle.write("See `guide.md`; the guide is delivered.\n")
        with open(os.path.join(root, "docs/architecture.md"), "w", encoding="utf-8") as handle:
            handle.write("Design baseline; nothing here is implemented yet.\n")
        proc = run_gate("--root", root)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_self_test_flag_proves_both_directions(self):
        proc = run_gate("--self-test")
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("self-test", (proc.stdout + proc.stderr).lower())

    def test_current_repo_is_green(self):
        proc = subprocess.run([sys.executable, GATE], cwd=ROOT, capture_output=True, text=True)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)


if __name__ == "__main__":
    unittest.main()
