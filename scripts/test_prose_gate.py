"""Prose gate: the three predicates' building blocks."""
import importlib.util
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac


def load():
    spec = importlib.util.spec_from_file_location(
        "gate_prose", os.path.join(ac.ROOT, "scripts", "gate-prose.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class ProseGateTest(unittest.TestCase):
    def setUp(self):
        self.mod = load()

    def test_link_and_count_patterns(self):
        self.assertEqual(self.mod.LINK.findall("[x](docs/a.md)"), ["docs/a.md"])
        self.assertEqual(self.mod.COUNT.findall("the chain has 9 members"),
                         [("9", "members")])
        self.assertEqual(self.mod.ARROW.findall("5 -> 17 members"), [("17", "members")])

    def test_backticked_paths_only_for_repo_roots(self):
        self.assertTrue(self.mod.PATHISH.match("scripts/gate-prose.py"))
        self.assertFalse(self.mod.PATHISH.match("some/other/thing"))
        self.assertFalse(self.mod.PATHISH.match("scripts/*.py"))

    def test_facts_come_from_the_manifest(self):
        known = self.mod.facts()
        self.assertIsNotNone(known)
        self.assertGreaterEqual(known["members"], 5)
        self.assertGreaterEqual(known["skills"], 30)

    def test_fences_are_skipped(self):
        lines = list(self.mod.strip_fences("a\n```\nb\n```\nc"))
        texts = [t for _n, t in lines]
        self.assertIn("a", texts)
        self.assertNotIn("b", texts)
        self.assertIn("c", texts)


if __name__ == "__main__":
    unittest.main()
