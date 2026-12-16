"""Gate bite proofs: each formerly untested gate proves planted red and clean green."""
import os
import subprocess
import sys
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
GATES = (
    "check-no-parent.py",
    "check-generated-tracked.py",
    "rules-lint.py",
    "scripts-lint.py",
)


class GateBiteTest(unittest.TestCase):
    def test_each_gate_self_test_bites(self):
        for name in GATES:
            with self.subTest(gate=name):
                path = os.path.join(SCRIPTS, name)
                proc = subprocess.run(
                    [sys.executable, path, "--self-test"],
                    cwd=ROOT, capture_output=True, text=True,
                )
                output = proc.stdout + proc.stderr
                self.assertEqual(proc.returncode, 0, output)
                self.assertIn("self-test", output)
                self.assertIn("planted", output)


if __name__ == "__main__":
    unittest.main()
