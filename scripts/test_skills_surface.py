"""Skills surface: registry, boundary map, dormancy markers, lint lifecycle."""
import importlib.util
import os
import re
import shutil
import sys
import tempfile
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


    def test_observability_skill_exists_and_is_triggered(self):
        path = os.path.join(SKILLS, "observability-and-instrumentation", "SKILL.md")
        self.assertTrue(os.path.isfile(path))
        text = open(path, encoding="utf-8").read()
        self.assertIn("name: observability-and-instrumentation", text)
        self.assertIn("observability-and-instrumentation", open(
            os.path.join(SKILLS, "TRIGGERS.md"), encoding="utf-8").read())

    def test_inoperative_rows_in_triggers_carry_marker(self):
        triggers = open(os.path.join(SKILLS, "TRIGGERS.md"), encoding="utf-8").read()
        for name in ("design-library", "design-system", "ui-ux-review", "ui-conformance",
                     "book-to-skill"):
            rows = [line for line in triggers.splitlines() if "`%s`" % name in line]
            self.assertTrue(rows, name)
            self.assertTrue(any("INOPERATIVE" in row.upper() for row in rows), name)

    def test_skill_lint_lifecycle_rules(self):
        spec = importlib.util.spec_from_file_location(
            "skill_lint_t", os.path.join(ac.ROOT, "scripts", "skill-lint.py"))
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        tmp = tempfile.mkdtemp(prefix="skill-lint-test-")
        try:
            skills = os.path.join(tmp, "skills")
            for name, status in (("bad", "deprecated"), ("inop", "inoperative"), ("normal", None)):
                d = os.path.join(skills, name)
                os.makedirs(d)
                lines = ["---", "name: %s" % name]
                if status:
                    lines.append("status: %s" % status)
                desc = "INOPERATIVE: dormant" if name == "inop" else "normal skill"
                lines.append("description: %s" % desc)
                lines.extend(["---", "", "body"])
                with open(os.path.join(d, "SKILL.md"), "w", encoding="utf-8") as handle:
                    handle.write("\n".join(lines) + "\n")
            boundary = os.path.join(tmp, "TRIGGERS.md")
            registry = os.path.join(tmp, "SKILL.md")
            with open(registry, "w", encoding="utf-8") as handle:
                handle.write("`bad` `inop` `normal`\n")
            rows = ("| Intent | Owning skill | Hand-off |\n|---|---|---|\n"
                    "| bad intent | `bad` | none |\n"
                    "| inop intent | `inop` | dormant |\n"
                    "| normal intent | `normal` | none |\n")
            with open(boundary, "w", encoding="utf-8") as handle:
                handle.write(rows)
            findings, _count = mod.lint(skills, registry, boundary)
            messages = " ".join(m for _n, m in findings)
            self.assertIn("unknown status", messages)
            self.assertIn("INOPERATIVE", messages)
            with open(boundary, "w", encoding="utf-8") as handle:
                handle.write(rows.replace("dormant", "INOPERATIVE dormant"))
            findings, _count = mod.lint(skills, registry, boundary)
            messages = " ".join(m for _n, m in findings)
            self.assertIn("unknown status", messages)
            self.assertNotIn("INOPERATIVE marker", messages)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_skill_lint_strips_yaml_inline_comments_outside_quotes(self):
        spec = importlib.util.spec_from_file_location(
            "skill_lint_yaml", os.path.join(ac.ROOT, "scripts", "skill-lint.py"))
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        text = ("---\nname: demo\n"
                "description: \"Use C# #1\"  # <!-- c1:allow:trigger -->\n"
                "notes: C# expert # trailing comment\n---\n\nbody\n")
        front = mod.parse_frontmatter(text)
        self.assertEqual(front["description"], '"Use C# #1"')
        self.assertEqual(front["notes"], "C# expert")
        real = mod.parse_frontmatter(open(os.path.join(
            SKILLS, "adjudication-walkthrough", "SKILL.md"), encoding="utf-8").read())
        self.assertNotIn("c1:allow", real["description"])

if __name__ == "__main__":
    unittest.main()
