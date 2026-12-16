"""Quota: the role cap is enforced, not decorative."""
import importlib.util
import io
import contextlib
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac


def load():
    spec = importlib.util.spec_from_file_location(
        "agent_lint_q", os.path.join(ac.ROOT, "scripts", "agent-lint.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def load_quotas():
    spec = importlib.util.spec_from_file_location(
        "check_quotas_agree", os.path.join(ac.ROOT, "scripts", "check-quotas.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class QuotaTest(unittest.TestCase):
    def test_quota_value_is_nine(self):
        self.assertEqual(load().QUOTA, 9)

    def test_agent_lint_and_check_quotas_agree_on_cap(self):
        self.assertEqual(load().QUOTA, load_quotas().load_role_cap(ac.ROOT))

    def test_a_tenth_role_turns_the_gate_red(self):
        mod = load()
        mod.QUOTA = 8  # simulate one role too many without touching the tree
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            rc = mod.main()
        self.assertEqual(rc, ac.EXIT_FINDINGS)
        self.assertIn("quota exceeded", buf.getvalue())


if __name__ == "__main__":
    unittest.main()
