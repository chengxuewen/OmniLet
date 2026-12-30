#!/usr/bin/env python3
import os
import subprocess
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


class LayoutTokensTest(unittest.TestCase):
    def test_generated_projections_and_css_match_source(self):
        proc = subprocess.run(
            [sys.executable, os.path.join(ROOT, "scripts", "gen_layout_tokens.py"), "--check"],
            cwd=ROOT, capture_output=True, text=True)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("layout-tokens: ok", proc.stdout)


if __name__ == "__main__":
    unittest.main()
