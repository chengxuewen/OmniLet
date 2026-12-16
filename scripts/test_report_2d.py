"""Mechanical 2D governance report: nine asset rows and PASS/FAIL results."""
import contextlib
import importlib.util
import io
import os
import sys
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
REPORT = os.path.join(SCRIPTS, "report-2d.py")
LABELS = ["roles", "teams", "skills", "rules", "constraints", "config", "scripts", "MCP", "memory"]


def load_report():
    spec = importlib.util.spec_from_file_location("report_2d", REPORT)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class Report2DTest(unittest.TestCase):
    def setUp(self):
        self.mod = load_report()

    def test_real_rows_have_nine_assets_and_existing_commands(self):
        rows = self.mod.build_rows()
        self.assertEqual([row[0] for row in rows], LABELS)
        for _asset, _display, commands in rows:
            for argv in commands:
                script = argv[1]
                self.assertTrue(os.path.isfile(os.path.join(ROOT, script)), script)

    def test_report_prints_labels_and_pass_column(self):
        rows = [(asset, display, [[sys.executable, "-c", "pass"]])
                for asset, display, _commands in self.mod.build_rows()]
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            rc = self.mod.report(rows)
        out = buf.getvalue()
        self.assertEqual(rc, 0, out)
        for label in LABELS:
            self.assertIn(label, out)
        self.assertIn("Result", out)
        self.assertIn("PASS", out)
        self.assertIn("judgment", out.lower())

    def test_fake_failing_command_exits_one(self):
        rows = [(asset, display, [[sys.executable, "-c", "import sys; sys.exit(1)"]])
                for asset, display, _commands in self.mod.build_rows()]
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            rc = self.mod.report(rows)
        self.assertEqual(rc, 1, buf.getvalue())
        self.assertIn("FAIL", buf.getvalue())


if __name__ == "__main__":
    unittest.main()
