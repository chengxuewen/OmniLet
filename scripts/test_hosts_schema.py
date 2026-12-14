"""The v2 host declarations have the shape the generators rely on."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac


class SchemaTest(unittest.TestCase):
    def setUp(self):
        self.cfg, self.hosts = ac.load_hosts(ac.ROOT)

    def test_version_and_expected_hosts(self):
        self.assertEqual(self.cfg.get("version"), 2)
        self.assertEqual(sorted(h["label"] for h in self.hosts),
                         sorted(self.cfg["expected_hosts"]))

    def test_every_host_declares_kind_file_surfaces(self):
        for host in self.hosts:
            for key in ("kind", "file", "surfaces", "accepts_types", "filter_disabled"):
                self.assertIn(key, host, "%s missing %s" % (host["label"], key))

    def test_enabled_hosts_are_the_two_real_faces(self):
        enabled = sorted(h["label"] for h in self.hosts if h.get("enabled"))
        self.assertEqual(enabled, ["opencode", "qoder"])

    def test_policy_keys_survive_the_migration(self):
        qoder = [h for h in self.hosts if h["label"] == "qoder"][0]
        self.assertIn("always_on_rules", qoder)
        self.assertTrue(qoder["always_on_rules"])
        self.assertIn("skills_forbidden_dirs", self.cfg)


if __name__ == "__main__":
    unittest.main()
