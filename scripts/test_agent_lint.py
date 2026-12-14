"""Agent lint: schema parsing, read-only rule, quota."""
import importlib.util
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac


def load():
    spec = importlib.util.spec_from_file_location(
        "agent_lint", os.path.join(ac.ROOT, "scripts", "agent-lint.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class AgentLintTest(unittest.TestCase):
    def setUp(self):
        self.mod = load()

    def test_parse_reads_frontmatter(self):
        path = os.path.join(ac.ROOT, ".agents", "agents", "code-reviewer.md")
        data, body = self.mod.parse(path)
        self.assertEqual(data["name"], "code-reviewer")
        self.assertEqual(data["read_only"], "true")
        self.assertTrue(body.strip())

    def test_read_only_roles_forbid_write_verbs(self):
        self.assertEqual(self.mod.READ_ONLY_FORBIDDEN, {"write", "edit", "shell", "task"})

    def test_quota_matches_the_role_count(self):
        roles = [f for f in os.listdir(os.path.join(ac.ROOT, ".agents", "agents"))
                 if f.endswith(".md") and f[:-3] not in self.mod.SKIP]
        self.assertEqual(len(roles), self.mod.QUOTA)

    def test_gate_is_green_on_the_real_tree(self):
        self.assertEqual(self.mod.main(), ac.EXIT_OK)


if __name__ == "__main__":
    unittest.main()
