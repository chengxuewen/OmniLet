"""Skills surface: registry, boundary map, dormancy markers."""
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac

SKILLS = os.path.join(ac.ROOT, ".agents", "skills")


class SkillsSurfaceTest(unittest.TestCase):
    def test_every_skill_dir_has_a_skill_md(self):
        for name in sorted(os.listdir(SKILLS)):
            path = os.path.join(SKILLS, name)
            if os.path.isdir(path):
                self.assertTrue(os.path.isfile(os.path.join(path, "SKILL.md")), name)

    def test_registry_names_every_skill(self):
        registry = open(os.path.join(ac.ROOT, "SKILL.md"), encoding="utf-8").read()
        for name in sorted(os.listdir(SKILLS)):
            if os.path.isdir(os.path.join(SKILLS, name)):
                self.assertIn(name, registry)

    def test_boundary_map_covers_every_skill(self):
        triggers = open(os.path.join(SKILLS, "TRIGGERS.md"), encoding="utf-8").read()
        for name in sorted(os.listdir(SKILLS)):
            if os.path.isdir(os.path.join(SKILLS, name)):
                self.assertIn(name, triggers, name)

    def test_inoperative_skills_say_so_in_the_description(self):
        for name in ("design-library", "design-system", "ui-ux-review", "ui-conformance"):
            text = open(os.path.join(SKILLS, name, "SKILL.md"), encoding="utf-8").read()
            self.assertIn("status: inoperative", text)
            self.assertRegex(text, r"INOPERATIVE:")
        # and the marker is not accidental prose elsewhere
        self.assertNotRegex(re.sub(r"(?m)^status: inoperative$", "", open(
            os.path.join(SKILLS, "test-driven-development", "SKILL.md"), encoding="utf-8").read()),
            r"status: inoperative")


if __name__ == "__main__":
    unittest.main()
