"""Language gate line markers, skill fixtures and self-test."""
import importlib.util
import os
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
GATE = os.path.join(SCRIPTS, "language-gate.py")
UNMARKED = "\u4e2d\u6587\u89e6\u53d1\u8bcd"
MARKED = "\u4e2d\u6587\u89e6\u53d1\u8bcd <!-- c1:allow:trigger -->"


def load_gate():
    spec = importlib.util.spec_from_file_location(
        "language_gate", os.path.join(SCRIPTS, "language-gate.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class LanguageGateTest(unittest.TestCase):
    def setUp(self):
        self.mod = load_gate()
        self.tmp = tempfile.mkdtemp(prefix="language-gate-test-")

    def test_self_test_flag_passes(self):
        proc = subprocess.run([sys.executable, GATE, "--self-test"],
                              capture_output=True, text=True)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("self-test", (proc.stdout + proc.stderr).lower())

    def test_skill_fixture_unmarked_red_marked_green(self):
        bad = os.path.join(self.tmp, "SKILL.md")
        with open(bad, "w", encoding="utf-8") as handle:
            handle.write("# skill\n%s\n%s\n" % (UNMARKED, MARKED))
        with open(bad, encoding="utf-8") as handle:
            hits = list(self.mod._hits(bad, handle))
        self.assertEqual([lineno for lineno, _snippet in hits], [2])
        good = os.path.join(self.tmp, "MARKED.md")
        with open(good, "w", encoding="utf-8") as handle:
            handle.write("%s\n" % MARKED)
        with open(good, encoding="utf-8") as handle:
            self.assertEqual(list(self.mod._hits(good, handle)), [])

    def test_skill_files_are_not_file_level_exempt(self):
        self.assertFalse(self.mod._in_patterns(
            ".agents/skills/demo/SKILL.md", self.mod.FUNCTIONAL))

    def test_memory_ledger_exemption_still_passes(self):
        self.assertTrue(self.mod._in_patterns(
            ".agents/memorys/decisions.md", self.mod.FUNCTIONAL))

    def test_agents_code_comments_are_scanned_with_markers(self):
        self.assertTrue(self.mod._is_code(
            ".agents/skills/book-to-skill/book_to_skill/utils.py"))
        py = os.path.join(self.tmp, "helper.py")
        with open(py, "w", encoding="utf-8") as handle:
            handle.write("# %s\n# %s\nprint(1)\n" % (UNMARKED, MARKED))
        with open(py, encoding="utf-8") as handle:
            hits = list(self.mod._hits(py, handle))
        self.assertEqual([lineno for lineno, _snippet in hits], [1])


if __name__ == "__main__":
    unittest.main()
