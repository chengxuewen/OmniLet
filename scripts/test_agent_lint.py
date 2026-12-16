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


    def test_roles_declare_allowed_models(self):
        roles_dir = os.path.join(ac.ROOT, ".agents", "agents")
        models = {}
        for filename in sorted(os.listdir(roles_dir)):
            if not filename.endswith(".md") or filename[:-3] in self.mod.SKIP:
                continue
            data, _body = self.mod.parse(os.path.join(roles_dir, filename))
            self.assertIn(data.get("model"), {"new-api/max", "new-api/flash"}, filename)
            models[filename[:-3]] = data.get("model")
        expected_max = {"docs-governance", "rust-engine", "cef-container", "compiler-ts", "console-ts"}
        expected_flash = {"build-ci", "code-reviewer", "evidence-critic", "release-captain"}
        for role, model in models.items():
            self.assertEqual(model, "new-api/max" if role in expected_max else "new-api/flash", role)
        self.assertEqual(set(models), expected_max | expected_flash)

if __name__ == "__main__":
    unittest.main()
