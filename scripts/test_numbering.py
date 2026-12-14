"""Numbering: continuity with registered voids, half-moved detection."""
import importlib.util
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac


def load():
    spec = importlib.util.spec_from_file_location(
        "check_numbering", os.path.join(ac.ROOT, "scripts", "check-numbering.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


PATTERN = None


class NumberingTest(unittest.TestCase):
    def setUp(self):
        self.mod = load()
        self.pattern = self.mod.REGISTRIES["D"][2]

    def test_scan_counts_entries_and_voids(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "decisions.md")
            open(path, "w").write("## D1: real\n## D2: intentional void - gap\n")
            ids, voids = self.mod.scan(path, self.pattern)
            self.assertEqual(ids, ["D1", "D2"])
            self.assertEqual(voids, {"D2"})

    def test_missing_file_scans_empty(self):
        ids, voids = self.mod.scan("/nonexistent/x.md", self.pattern)
        self.assertEqual((ids, voids), ([], set()))

    def test_real_tree_is_continuous(self):
        import io
        import contextlib
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            rc = self.mod.main()
        self.assertEqual(rc, ac.EXIT_OK, buf.getvalue())


if __name__ == "__main__":
    unittest.main()
