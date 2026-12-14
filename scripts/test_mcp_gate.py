"""MCP probe classification: blocked vs fail vs pass shape."""
import importlib.util
import os
import stat
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac


def load():
    spec = importlib.util.spec_from_file_location(
        "mcp_probe", os.path.join(ac.ROOT, "scripts", "mcp-probe.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class ProbeClassifyTest(unittest.TestCase):
    def setUp(self):
        self.mod = load()
        self.tmp = tempfile.mkdtemp(prefix="mcp-test-")

    def tearDown(self):
        for name in os.listdir(self.tmp):
            os.unlink(os.path.join(self.tmp, name))
        os.rmdir(self.tmp)

    def test_unknown_registry_entry_fails(self):
        outcome, detail = self.mod.probe("no-such-server", {})
        self.assertEqual(outcome, self.mod.FAIL)
        self.assertIn("registry", detail)

    def test_absent_launcher_is_blocked_not_failed(self):
        outcome, _detail = self.mod.probe("stub", {"launcher": os.path.join(self.tmp, "gone")})
        self.assertEqual(outcome, self.mod.BLOCKED)

    def test_launcher_that_exits_fails(self):
        path = os.path.join(self.tmp, "dies.sh")
        open(path, "w").write("#!/bin/sh\nexit 3\n")
        os.chmod(path, os.stat(path).st_mode | stat.S_IEXEC)
        outcome, _detail = self.mod.probe("stub", {"launcher": path}, allow_call=False)
        self.assertEqual(outcome, self.mod.FAIL)

    def test_every_npm_pin_has_a_version(self):
        reg = self.mod.registry()
        for name, spec in reg.items():
            if spec.get("kind") == "npm":
                self.assertTrue(spec.get("version"), name)

    def test_registry_kinds_are_one_of_two(self):
        # Guards PIT-14: `kind` is read by mcp-cli, gate-mcp and mcp-probe. A third
        # spelling ("pypi") read as valid by only one of them sent a pypi package down
        # the npm install path -- green everywhere it was not exercised.
        reg = self.mod.registry()
        for name, spec in reg.items():
            kind = spec.get("kind")
            self.assertIn(kind, ("npm", "pixi"), name)
            if kind == "pixi":
                self.assertTrue(spec.get("pixi_env") and spec.get("probe"), name)
            if kind == "npm":
                self.assertTrue(spec.get("pkg"), name)


if __name__ == "__main__":
    unittest.main()
