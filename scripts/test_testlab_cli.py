"""Unified testlab CLI contract tests (registry, command tree, help)."""
import json
import os
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac

TESTLAB_DIR = os.path.join(ac.ROOT, "scripts", "testlab")
sys.path.insert(0, TESTLAB_DIR)

import help_text  # noqa: E402
import registry  # noqa: E402


def _cli(args, extra_env=None, cwd=None):
    env = {"PATH": os.environ.get("PATH", ""), "HOME": os.environ.get("HOME", "")}
    if extra_env:
        env.update(extra_env)
    return subprocess.run(
        [sys.executable, os.path.join(TESTLAB_DIR, "testlab.py"), *args],
        cwd=cwd or ac.ROOT, env=env, capture_output=True, text=True, timeout=30)


class RegistryTest(unittest.TestCase):
    def _write(self, tmp, payload):
        os.makedirs(os.path.join(tmp, "scripts", "testlab"), exist_ok=True)
        with open(os.path.join(tmp, "scripts", "testlab", "environments.json"),
                  "w", encoding="utf-8") as handle:
            json.dump(payload, handle)

    def test_load_registry_real_repo_has_expected_envs(self):
        reg = registry.load_registry(root=ac.ROOT)
        self.assertEqual(reg["schema_version"], 1)
        self.assertIn("android-emulator", registry.list_environment_ids(reg))
        self.assertIn("linux-host", registry.list_environment_ids(reg))
        entry = registry.get_environment(reg, "android-emulator")
        self.assertEqual(entry["provider"], "android-emulator")

    def test_duplicate_id_raises(self):
        with tempfile.TemporaryDirectory() as tmp:
            self._write(tmp, {"schema_version": 1, "environments": [
                {"id": "a", "provider": "linux-host"},
                {"id": "a", "provider": "linux-host"},
            ]})
            with self.assertRaises(registry.RegistryError):
                registry.load_registry(root=tmp)

    def test_wrong_schema_and_unknown_provider_raise(self):
        with tempfile.TemporaryDirectory() as tmp:
            self._write(tmp, {"schema_version": 2, "environments": []})
            with self.assertRaises(registry.RegistryError):
                registry.load_registry(root=tmp)
        with tempfile.TemporaryDirectory() as tmp:
            self._write(tmp, {"schema_version": 1, "environments": [
                {"id": "x", "provider": "not-a-provider"},
            ]})
            with self.assertRaises(registry.RegistryError):
                registry.load_registry(root=tmp)

    def test_unknown_environment_raises_named_error(self):
        reg = {"schema_version": 1, "environments": []}
        with self.assertRaises(registry.RegistryError) as ctx:
            registry.get_environment(reg, "missing")
        self.assertIn("UNKNOWN_ENVIRONMENT", str(ctx.exception))


class HelpContractTest(unittest.TestCase):
    def test_top_level_help_lists_all_groups(self):
        for flag in ("-h", "--help"):
            proc = _cli([flag])
            self.assertEqual(proc.returncode, 0, proc.stderr)
            self.assertEqual(proc.stderr, "")
            for word in ("doctor", "run", "env", "cache", "provider"):
                self.assertIn(word, proc.stdout)

    def test_every_command_path_has_help(self):
        self.assertTrue(help_text.COMMAND_HELP)
        for path in help_text.COMMAND_HELP:
            for flag in ("-h", "--help"):
                proc = _cli(path.split() + [flag])
                self.assertEqual(proc.returncode, 0, f"{path} {flag}: {proc.stderr}")
                self.assertIn("Usage:", proc.stdout)
                self.assertEqual(proc.stderr, "")
            proc = _cli(path.split() + ["--help"])
            self.assertEqual(proc.returncode, 0, path)

    def test_help_for_every_entry_mentions_exit_codes(self):
        for path, text in help_text.COMMAND_HELP.items():
            self.assertIn("Usage:", text, path)
            self.assertIn("Exit codes", text, path)

    def test_run_help_does_not_require_provider_args(self):
        proc = _cli(["run", "-h"])
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertIn("Usage:", proc.stdout)

    def test_unknown_command_exits_2_with_hint(self):
        proc = _cli(["nope"])
        self.assertEqual(proc.returncode, 2)
        self.assertIn("-h", proc.stderr)

    def test_unknown_subcommand_with_help_still_exits_2(self):
        proc = _cli(["env", "nope", "-h"])
        self.assertEqual(proc.returncode, 2)
        self.assertIn("-h", proc.stderr)


class ProviderListTest(unittest.TestCase):
    def test_provider_list_reports_registered_providers(self):
        proc = _cli(["provider", "list"])
        self.assertEqual(proc.returncode, 0, proc.stderr)
        payload = json.loads(proc.stdout)
        self.assertEqual(payload["schema_version"], 1)
        names = {p["name"] for p in payload["providers"]}
        self.assertIn("android-emulator", names)
        self.assertIn("linux-host", names)

    def test_run_unknown_provider_stays_blocked(self):
        with tempfile.TemporaryDirectory() as tmp:
            proc = _cli(["run", "--provider", "no-such-provider",
                         "--scenario", "container-smoke", "--out-dir", tmp])
            self.assertEqual(proc.returncode, 3)
            payload = json.loads(proc.stdout)
            self.assertEqual(payload["status"], "blocked")
            self.assertIn("no-such-provider", payload["reason"])


if __name__ == "__main__":
    unittest.main()
