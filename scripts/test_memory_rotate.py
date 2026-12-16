"""Memory rotation keeps active under limit including the pointer line."""
import importlib.util
import os
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)


def load_rotate():
    spec = importlib.util.spec_from_file_location(
        "memory_rotate", os.path.join(ROOT, "scripts", "memory-rotate.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def ledger_entries(count=8, body_len=140):
    out = ["# decisions\n\nIntro preamble.\n\n"]
    for i in range(1, count + 1):
        body = ("word " * ((body_len // 5) + 1))[:body_len]
        out.append("## D%d: entry %d\n\n%s\n\n" % (i, i, body))
    return out


class MemoryRotateTest(unittest.TestCase):
    def setUp(self):
        self.mod = load_rotate()
        self.tmp = tempfile.mkdtemp(prefix="memory-rotate-test-")
        self.mem = os.path.join(self.tmp, ".agents", "memorys")
        os.makedirs(self.mem)

    def write(self, name, text):
        with open(os.path.join(self.mem, name), "w", encoding="utf-8") as handle:
            handle.write(text)

    def read(self, name):
        with open(os.path.join(self.mem, name), encoding="utf-8") as handle:
            return handle.read()

    def test_rotation_respects_limit_with_pointer_line(self):
        parts = ledger_entries()
        original = "".join(parts)
        self.write("decisions.md", original)
        limit = 800
        self.assertGreater(len(original), limit)
        rc = self.mod.rotate("decisions", True, mem_dir=self.mem, limit=limit)
        self.assertEqual(rc, 0)
        active = self.read("decisions.md")
        archive = self.read("decisions-archived.md")
        self.assertLessEqual(len(active), limit)
        self.assertIn("decisions-archived.md", active)
        original_ids = [line[3:].split(":", 1)[0] for line in original.splitlines()
                        if line.startswith("## ")]
        active_ids = [line[3:].split(":", 1)[0] for line in active.splitlines()
                      if line.startswith("## ")]
        archive_ids = [line[3:].split(":", 1)[0] for line in archive.splitlines()
                       if line.startswith("## ")]
        self.assertEqual(set(active_ids) & set(archive_ids), set())
        self.assertEqual(set(active_ids) | set(archive_ids), set(original_ids))
        self.assertEqual(len(active_ids) + len(archive_ids), len(original_ids))

    def test_dry_run_leaves_files_untouched(self):
        original = "".join(ledger_entries())
        self.write("decisions.md", original)
        rc = self.mod.rotate("decisions", False, mem_dir=self.mem, limit=800)
        self.assertEqual(rc, 1)
        self.assertEqual(self.read("decisions.md"), original)
        self.assertFalse(os.path.exists(os.path.join(self.mem, "decisions-archived.md")))

    def test_half_moved_archive_is_blocked(self):
        self.write("decisions.md", "".join(ledger_entries()))
        self.write("decisions-archived.md", "# decisions — archive\n\n## D1: already there\n\nold\n")
        before = self.read("decisions.md")
        rc = self.mod.rotate("decisions", True, mem_dir=self.mem, limit=800)
        self.assertEqual(rc, 1)
        self.assertEqual(self.read("decisions.md"), before)


if __name__ == "__main__":
    unittest.main()
