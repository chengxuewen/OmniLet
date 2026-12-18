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


class EnvCommandTest(unittest.TestCase):
    def _fixture(self, tmp, provision=None):
        os.makedirs(os.path.join(tmp, "scripts", "testlab", "provisioning"), exist_ok=True)
        entry = {
            "id": "fake-env",
            "provider": "linux-host",
            "kind": "host",
            "actions": ["run"],
        }
        if provision is not None:
            entry["provision"] = provision
        with open(os.path.join(tmp, "scripts", "testlab", "environments.json"),
                  "w", encoding="utf-8") as handle:
            json.dump({"schema_version": 1, "environments": [entry]}, handle)
        script = os.path.join(tmp, "scripts", "testlab", "provisioning", "fake.sh")
        with open(script, "w", encoding="utf-8") as handle:
            handle.write("#!/usr/bin/env bash\necho fake\n")
        return entry

    def test_provision_check_only_forwards_flag_and_never_accepts_license(self):
        import env_cmd

        with tempfile.TemporaryDirectory() as tmp:
            self._fixture(tmp, {"kind": "script",
                                "script": "scripts/testlab/provisioning/fake.sh"})
            calls = []

            def runner(cmd, **kwargs):
                calls.append((cmd, kwargs))
                return subprocess.CompletedProcess(cmd, 0, stdout="ok", stderr="")

            code, payload = env_cmd.run(
                "provision", ["fake-env", "--check-only"], root=tmp, env={}, runner=runner)
            self.assertEqual(code, 0)
            self.assertEqual(payload["schema_version"], 1)
            self.assertEqual(payload["status"], "ok")
            self.assertTrue(payload["check_only"])
            self.assertEqual(payload["scope"], "license-record-only")
            self.assertEqual(len(calls), 1)
            cmd, kwargs = calls[0]
            self.assertEqual(cmd[0], "bash")
            self.assertEqual(cmd[1], "scripts/testlab/provisioning/fake.sh")
            self.assertIn("--check-only", cmd)
            self.assertNotIn("--licenses", cmd)
            self.assertIs(kwargs["stdin"], subprocess.DEVNULL)
            self.assertNotIn("input", kwargs)

    def test_provision_full_scope_when_not_check_only(self):
        import env_cmd

        with tempfile.TemporaryDirectory() as tmp:
            self._fixture(tmp, {"kind": "script",
                                "script": "scripts/testlab/provisioning/fake.sh"})

            def runner(cmd, **kwargs):
                return subprocess.CompletedProcess(cmd, 0, stdout="ok", stderr="")

            code, payload = env_cmd.run(
                "provision", ["fake-env"], root=tmp, env={}, runner=runner)
            self.assertEqual(code, 0)
            self.assertEqual(payload["scope"], "full")
            self.assertFalse(payload["check_only"])

    def test_provision_license_not_accepted_maps_to_blocked_exit_3(self):
        import env_cmd

        with tempfile.TemporaryDirectory() as tmp:
            self._fixture(tmp, {"kind": "script",
                                "script": "scripts/testlab/provisioning/fake.sh"})

            def runner(cmd, **kwargs):
                return subprocess.CompletedProcess(
                    cmd, 1, stdout="", stderr="ANDROID_SDK_LICENSE_NOT_ACCEPTED\ndetail\n")

            code, payload = env_cmd.run(
                "provision", ["fake-env"], root=tmp, env={}, runner=runner)
            self.assertEqual(code, 3)
            self.assertEqual(payload["status"], "blocked")
            self.assertEqual(payload["reason"], "ANDROID_SDK_LICENSE_NOT_ACCEPTED")

    def test_provision_other_failure_maps_to_exit_1(self):
        import env_cmd

        with tempfile.TemporaryDirectory() as tmp:
            self._fixture(tmp, {"kind": "script",
                                "script": "scripts/testlab/provisioning/fake.sh"})

            def runner(cmd, **kwargs):
                return subprocess.CompletedProcess(cmd, 2, stdout="", stderr="boom")

            code, payload = env_cmd.run(
                "provision", ["fake-env"], root=tmp, env={}, runner=runner)
            self.assertEqual(code, 1)
            self.assertEqual(payload["status"], "failed")
            self.assertEqual(payload["reason"], "PROVISION_FAILED")

    def test_provision_without_script_is_unsupported(self):
        import env_cmd

        with tempfile.TemporaryDirectory() as tmp:
            self._fixture(tmp, None)
            code, payload = env_cmd.run(
                "provision", ["fake-env"], root=tmp, env={})
            self.assertEqual(code, 3)
            self.assertEqual(payload["status"], "blocked")
            self.assertEqual(payload["reason"], "PROVISION_UNSUPPORTED")

    def test_unknown_env_show_and_config_exit_2(self):
        for leaf in ("show", "config"):
            proc = _cli(["env", leaf, "missing-env"])
            self.assertEqual(proc.returncode, 2, f"{leaf}: {proc.stderr}")
            payload = json.loads(proc.stdout)
            self.assertEqual(payload["status"], "error")
            self.assertIn("UNKNOWN_ENVIRONMENT", payload["reason"])

    def test_env_list_real_registry_reports_status_without_false_pass(self):
        proc = _cli(["env", "list"])
        self.assertEqual(proc.returncode, 0, proc.stderr)
        payload = json.loads(proc.stdout)
        self.assertEqual(payload["schema_version"], 1)
        ids = {e["id"] for e in payload["environments"]}
        self.assertIn("android-emulator", ids)
        self.assertIn("linux-host", ids)
        for entry in payload["environments"]:
            self.assertIn(entry["status"], ("available", "blocked"))
            self.assertNotEqual(entry["status"], "passed")

    def test_env_config_reports_effective_values_and_sources(self):
        proc = _cli(["env", "config", "android-emulator"])
        self.assertEqual(proc.returncode, 0, proc.stderr)
        payload = json.loads(proc.stdout)
        self.assertEqual(payload["schema_version"], 1)
        self.assertEqual(payload["environment"], "android-emulator")
        for key in ("sdk_root", "avd_home", "license_record"):
            self.assertIn(key, payload["effective"])
            self.assertIn(key, payload["sources"])
        self.assertEqual(payload["sources"]["license_record"],
                         "registry:android-emulator.license.record")

    def test_env_show_linux_host_has_null_license(self):
        proc = _cli(["env", "show", "linux-host"])
        self.assertEqual(proc.returncode, 0, proc.stderr)
        payload = json.loads(proc.stdout)
        env = payload["environment"]
        self.assertIsNone(env["license"])
        self.assertIn(env["status"], ("available", "blocked"))
        for key in ("sdk_root", "avd_home", "pixi_bin"):
            self.assertIn(key, env["paths"])

    def test_env_show_android_emulator_has_license_state(self):
        proc = _cli(["env", "show", "android-emulator"])
        self.assertEqual(proc.returncode, 0, proc.stderr)
        payload = json.loads(proc.stdout)
        lic = payload["environment"]["license"]
        self.assertEqual(lic["required"], True)
        self.assertIsInstance(lic["accepted"], bool)
        self.assertIn("record", lic)


if __name__ == "__main__":
    unittest.main()
