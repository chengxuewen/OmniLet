"""Role rendering: banner, fidelity, and the role set the linter counts."""
import importlib.util
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"),
                                                  os.path.join(ac.ROOT, "scripts", name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class RenderTest(unittest.TestCase):
    def setUp(self):
        self.mod = load("agents-links")

    def test_banner_precedes_the_source(self):
        rendered = self.mod.render("rust-engine.md", "---\nname: rust-engine\n---\n")
        self.assertTrue(rendered.startswith("<!-- generated from .agents/agents/rust-engine.md"))
        self.assertIn("name: rust-engine", rendered)

    def test_nine_roles_and_no_readme(self):
        _src, names = self.mod.roles(ac.ROOT)
        self.assertEqual(len(names), 9)
        self.assertNotIn("README.md", names)

    def test_rendered_faces_match_sources(self):
        rc = self.mod.run("check", [], {}, False)
        self.assertEqual(rc, ac.EXIT_OK)


if __name__ == "__main__":
    unittest.main()
