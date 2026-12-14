"""Commit-lint: shape rules and the memory disposition, on fixture messages."""
import importlib.util
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac


def load():
    spec = importlib.util.spec_from_file_location(
        "commit_lint", os.path.join(ac.ROOT, "scripts", "commit-lint.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class ShapeTest(unittest.TestCase):
    def setUp(self):
        self.mod = load()
        self.types = self.mod.allowed_types()
        self.assertIsNotNone(self.types, "development-workflow.md must carry the Types line")

    def findings(self, *lines):
        found = []
        self.mod.check_shape(list(lines), self.types, found)
        return found

    def test_clean_subject_passes(self):
        self.assertEqual(self.findings("feat(gates): a short subject"), [])

    def test_unknown_type_is_rejected(self):
        self.assertTrue(self.findings("bogus(scope): nope"))

    def test_missing_colon_is_rejected(self):
        self.assertTrue(self.findings("just a sentence"))

    def test_long_subject_is_rejected(self):
        self.assertTrue(self.findings("fix(x): " + "a" * self.mod.HARD))

    def test_blank_line_required_before_body(self):
        self.assertTrue(self.findings("fix(x): subject", "body starts too early"))

    def test_bullets_and_trailers_pass(self):
        self.assertEqual(self.findings("chore(x): subject", "", "- a bullet", "", "Signed-off-by: A"), [])

    def test_prose_line_is_rejected(self):
        self.assertTrue(self.findings("chore(x): subject", "", "this is a paragraph"))

    def test_plumbing_subjects_skip(self):
        for subject in ("Merge branch main", "Revert \"x\"", "fixup! feat(x): y", "squash! feat(x): y"):
            self.assertEqual(self.findings(subject), [], subject)

    def test_vocabulary_comes_from_the_rule_file(self):
        self.assertIn("feat", self.types)
        self.assertIn("docs", self.types)

    def test_message_file_guard(self):
        rc = self.mod.main(["x", "--message-file", "/nonexistent/message"])
        self.assertEqual(rc, ac.EXIT_GUARD)


class MemoryDispositionTest(unittest.TestCase):
    def setUp(self):
        self.mod = load()
        self.tmp = tempfile.mkdtemp(prefix="commit-lint-")

    def tearDown(self):
        for name in os.listdir(self.tmp):
            os.unlink(os.path.join(self.tmp, name))
        os.rmdir(self.tmp)

    def message(self, text):
        path = os.path.join(self.tmp, "msg")
        with open(path, "w") as handle:
            handle.write(text)
        return path

    def test_durable_without_memory_reds(self):
        found = []
        saved = self.mod.staged
        self.mod.staged = lambda: ["scripts/gate-prose.py"]
        try:
            self.mod.check_memory(["chore(x): y"], found)
        finally:
            self.mod.staged = saved
        self.assertTrue(found)

    def test_trailer_satisfies_it(self):
        found = []
        saved = self.mod.staged
        self.mod.staged = lambda: ["scripts/gate-prose.py"]
        try:
            self.mod.check_memory(["chore(x): y", "", "- Memory: none (docs-only wording fix)"], found)
        finally:
            self.mod.staged = saved
        self.assertEqual(found, [])

    def test_empty_staged_set_is_a_skip_not_a_failure(self):
        found = []
        saved = self.mod.staged
        self.mod.staged = lambda: []
        try:
            state = self.mod.check_memory(["chore(x): y"], found)
        finally:
            self.mod.staged = saved
        self.assertEqual((found, state), ([], "skipped"))

    def test_memory_staged_satisfies_it(self):
        found = []
        saved = self.mod.staged
        self.mod.staged = lambda: [".agents/memorys/status.md", "scripts/gate-prose.py"]
        try:
            state = self.mod.check_memory(["chore(x): y"], found)
        finally:
            self.mod.staged = saved
        self.assertEqual((found, state), ([], "ok"))


if __name__ == "__main__":
    unittest.main()
