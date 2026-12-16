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


def _node_args(command, args):
    tokens = [command] + list(args or [])
    if "node" in tokens:
        return tokens[tokens.index("node") + 1:]
    return tokens


class LauncherParityTest(unittest.TestCase):
    def setUp(self):
        self.mod = load()

    def load_cli(self):
        spec = importlib.util.spec_from_file_location(
            "mcp_cli", os.path.join(ac.ROOT, "scripts", "mcp-cli.py"))
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        return mod

    def test_npm_host_entries_use_shared_serve_launcher(self):
        host = open(os.path.join(ac.ROOT, ".agents", "mcp.json"), encoding="utf-8").read()
        self.assertNotIn("init-mcp-codegraph.mjs", host)
        self.assertNotIn("init-mcp-playwright.mjs", host)
        servers = __import__("json").loads(host)["mcpServers"]
        reg = self.mod.registry()
        for name, entry in servers.items():
            if reg[name].get("kind") != "npm":
                continue
            parsed = _node_args(entry.get("command"), entry.get("args"))
            self.assertEqual(
                parsed[:5],
                ["scripts/mcp-serve.mjs", "--from", "scripts/mcp-servers.json", "--name", name],
                name)
            probe_cmd = self.mod.launch_command(name, reg[name])
            parsed_probe = _node_args(probe_cmd[0], probe_cmd[1:])
            self.assertEqual(parsed_probe, parsed, name)

    def test_playwright_registry_uses_isolated(self):
        reg = self.mod.registry()
        self.assertEqual(reg["local-playwright"].get("args"), ["--isolated"])

    def test_root_manifest_has_no_mcp_package(self):
        pkg = __import__("json").load(open(os.path.join(ac.ROOT, "package.json"), encoding="utf-8"))
        self.assertNotIn("@colbymchenry/codegraph", pkg.get("devDependencies", {}))

    def test_cli_setup_uses_shared_installer_and_isolated_prefix(self):
        source = open(os.path.join(ac.ROOT, "scripts", "mcp-cli.py"), encoding="utf-8").read()
        self.assertIn("mcp-install.mjs", source)
        self.assertNotIn("install\", \"-D\"", source)
        self.assertNotIn("--save-exact", source)
        cli = self.load_cli()
        prefix = cli._prefix("local-codegraph")
        self.assertTrue(prefix.endswith(os.path.join(".cache", "mcp", "local-codegraph")), prefix)

if __name__ == "__main__":
    unittest.main()
