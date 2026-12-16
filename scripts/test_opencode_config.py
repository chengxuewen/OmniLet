"""Host config uses the current OpenCode v2 schema and hardened policies."""
import json
import os
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CONFIG = os.path.join(ROOT, ".opencode", "opencode.json")


def policy(action, resource, effect):
    return {"action": action, "resource": resource, "effect": effect}


class OpenCodeConfigTest(unittest.TestCase):
    def setUp(self):
        with open(CONFIG, encoding="utf-8") as handle:
            self.cfg = json.load(handle)

    def test_required_top_level_keys(self):
        for key in ("policies", "permissions", "compaction", "plugins", "watcher",
                    "references", "skills", "default_agent", "commands",
                    "instructions", "mcp", "lsp"):
            self.assertIn(key, self.cfg, "missing top-level key %s" % key)

    def test_deprecated_top_level_keys_absent(self):
        self.assertNotIn("plugin", self.cfg)
        self.assertNotIn("enabled_providers", self.cfg)

    def test_compaction_uses_current_keys(self):
        compaction = self.cfg["compaction"]
        self.assertIs(compaction.get("auto"), True)
        self.assertEqual(compaction.get("keep", {}).get("tokens"), 15000)
        self.assertEqual(compaction.get("buffer"), "15%")
        self.assertNotIn("tail_turns", compaction)

    def test_provider_and_capability_policies(self):
        policies = self.cfg["policies"]
        self.assertIn(policy("provider.use", "*", "deny"), policies)
        self.assertIn(policy("provider.use", "new-api", "allow"), policies)
        for action in ("skill.use", "mcp.use", "plugin.use"):
            self.assertIn(policy(action, "*", "allow"), policies)

    def test_permission_rules(self):
        permissions = self.cfg["permissions"]
        self.assertIn(policy("external_directory", "*", "ask"), permissions)
        self.assertIn(policy("subagent", "*", "allow"), permissions)

    def test_watcher_ignores(self):
        ignored = self.cfg["watcher"]["ignore"]
        for pattern in ("**/__pycache__/**", "**/node_modules/**", "**/target/**",
                        "**/.pixi/**", "**/.git/**"):
            self.assertIn(pattern, ignored)

    def test_references_skills_and_default_agent(self):
        self.assertIn("memorys", self.cfg["references"])
        self.assertIn("rules", self.cfg["references"])
        self.assertIn(".agents/skills", self.cfg["skills"])
        self.assertEqual(self.cfg["default_agent"], "build")

    def test_commands_point_at_existing_roles(self):
        commands = self.cfg["commands"]
        self.assertEqual(sorted(commands), ["audit", "docs", "lesson", "review", "secure"])
        for name, command in commands.items():
            self.assertIs(command.get("subagent"), True, "%s not subagent" % name)
            agent = command.get("agent")
            self.assertTrue(agent, "%s missing agent" % name)
            self.assertTrue(os.path.isfile(os.path.join(ROOT, ".agents", "agents", agent + ".md")),
                            "%s points at missing role %s" % (name, agent))


if __name__ == "__main__":
    unittest.main()
