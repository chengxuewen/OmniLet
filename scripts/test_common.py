"""Unit tests for agent_common: guards, hub budget, host path derivation."""
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac


class GuardReasonsTest(unittest.TestCase):
    def test_absent_target_is_safe(self):
        with tempfile.TemporaryDirectory() as tmp:
            canonical = os.path.join(tmp, "canonical")
            os.makedirs(canonical)
            target = os.path.join(tmp, "out")
            self.assertEqual(ac.guard_reasons(target, os.path.realpath(canonical)), [])

    def test_canonical_subtree_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            canonical = os.path.join(tmp, "canonical")
            inner = os.path.join(canonical, "inner")
            os.makedirs(inner)
            reasons = ac.guard_reasons(inner, os.path.realpath(canonical))
            self.assertTrue(any("inside the canonical tree" in r for r in reasons))


class HostPathsTest(unittest.TestCase):
    def test_surface_gates_the_path(self):
        host = {"surfaces": ["rules"], "rules_dir": ".qoder/rules", "mcp_file": ".mcp.json"}
        self.assertEqual(ac.host_paths(host), {"rules_dir": ".qoder/rules"})

    def test_agents_surface_needs_the_surface_entry(self):
        host = {"surfaces": [], "agents_target": ".opencode/agents"}
        self.assertEqual(ac.host_paths(host), {})


class HubBudgetTest(unittest.TestCase):
    def test_limit_is_enforced(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "hub.md")
            with open(path, "w") as handle:
                handle.write("x" * (ac.HUB_LIMIT + 10))
            self.assertFalse(ac.hub_budget(path))

    def test_current_hub_fits(self):
        self.assertTrue(ac.hub_budget(os.path.join(ac.ROOT, "AGENTS.md")))


if __name__ == "__main__":
    unittest.main()
