"""Resident budget: the counted set and the cap arithmetic."""
import importlib.util
import io
import contextlib
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac


def load():
    spec = importlib.util.spec_from_file_location(
        "check_budget", os.path.join(ac.ROOT, "scripts", "check-memory-budget.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class BudgetTest(unittest.TestCase):
    def setUp(self):
        self.mod = load()

    def test_estimate_is_chars_over_four(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "x.md")
            open(path, "w").write("a" * 400)
            self.assertEqual(self.mod.token_estimate(path), 100.0)

    def test_cap_is_the_ruled_value(self):
        self.assertEqual(self.mod.RESIDENT_HARD, 18000)
        self.assertLess(self.mod.RESIDENT_WARN, self.mod.RESIDENT_HARD)

    def test_gate_is_green_and_prints_the_cap(self):
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            rc = self.mod.main()
        out = buf.getvalue()
        self.assertEqual(rc, ac.EXIT_OK, out)
        self.assertIn("18000", out)
        self.assertIn("info only", out)  # hub printed, not counted


if __name__ == "__main__":
    unittest.main()
