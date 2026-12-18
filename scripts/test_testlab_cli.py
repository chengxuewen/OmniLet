"""Unified testlab CLI contract tests (registry, command tree, help)."""
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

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


class CacheCommandTest(unittest.TestCase):
    @staticmethod
    def _sha(text):
        return hashlib.sha256(text.encode("utf-8")).hexdigest()

    def _fixture(self, tmp, entries, cache_refs=None):
        os.makedirs(os.path.join(tmp, "scripts", "testlab"), exist_ok=True)
        with open(os.path.join(tmp, "scripts", "testlab", "cache_manifest.json"),
                  "w", encoding="utf-8") as handle:
            json.dump({"schema_version": 1, "entries": entries}, handle)
        environments = []
        if cache_refs:
            environments.append({
                "id": "env-a", "provider": "linux-host", "kind": "host",
                "cache_refs": cache_refs,
            })
        with open(os.path.join(tmp, "scripts", "testlab", "environments.json"),
                  "w", encoding="utf-8") as handle:
            json.dump({"schema_version": 1, "environments": environments}, handle)

    def _write_file(self, root, rel, content):
        path = os.path.join(root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(content)
        return path

    def test_manifest_validation_rejects_malformed_inputs(self):
        import cache_cmd

        bad_cases = [
            {"schema_version": 2, "entries": []},
            {"schema_version": 1, "entries": [
                {"id": "a", "path": ".tools/a", "markers": []},
                {"id": "a", "path": ".tools/b", "markers": []},
            ]},
            {"schema_version": 1, "entries": [
                {"id": "a", "path": "/abs/path", "markers": []},
            ]},
            {"schema_version": 1, "entries": [
                {"id": "a", "path": "../outside", "markers": []},
            ]},
            {"schema_version": 1, "entries": [
                {"id": "a", "path": ".tools/a",
                 "markers": [{"path": "f", "sha256": "not-hex"}]},
            ]},
        ]
        for payload in bad_cases:
            with tempfile.TemporaryDirectory() as tmp:
                os.makedirs(os.path.join(tmp, "scripts", "testlab"), exist_ok=True)
                with open(os.path.join(tmp, "scripts", "testlab", "cache_manifest.json"),
                          "w", encoding="utf-8") as handle:
                    json.dump(payload, handle)
                with self.assertRaises(cache_cmd.ManifestError):
                    cache_cmd.load_manifest(root=tmp)
                code, out = cache_cmd.run("list", [], root=tmp, env={})
                self.assertEqual(code, 1)
                self.assertEqual(out["reason"], "CACHE_MANIFEST_INVALID")

    def test_list_and_verify_report_markers_and_bite_on_corruption(self):
        import cache_cmd

        with tempfile.TemporaryDirectory() as tmp:
            content = "hello-cache"
            path = self._write_file(tmp, ".tools/cached/file.txt", content)
            entries = [{
                "id": "cached", "path": ".tools/cached", "disposable": False,
                "markers": [{"path": "file.txt", "sha256": self._sha(content)}],
            }]
            self._fixture(tmp, entries, cache_refs=["cached"])
            code, payload = cache_cmd.run("list", [], root=tmp, env={})
            self.assertEqual(code, 0)
            row = payload["entries"][0]
            self.assertTrue(row["exists"])
            self.assertGreaterEqual(row["size_bytes"], len(content))
            self.assertEqual(row["referenced_by"], ["env-a"])

            code, payload = cache_cmd.run("verify", [], root=tmp, env={})
            self.assertEqual(code, 0)
            self.assertEqual(payload["status"], "ok")
            self.assertEqual(payload["scope"], "markers")
            self.assertEqual(payload["entries"][0]["markers"][0]["status"], "ok")

            with open(path, "w", encoding="utf-8") as handle:
                handle.write("tampered")
            code, payload = cache_cmd.run("verify", [], root=tmp, env={})
            self.assertEqual(code, 1)
            self.assertEqual(payload["reason"], "CACHE_CHECKSUM_MISMATCH")

            os.remove(path)
            code, payload = cache_cmd.run("verify", [], root=tmp, env={})
            self.assertEqual(code, 1)
            self.assertEqual(payload["reason"], "CACHE_ENTRY_MISSING")

            code, payload = cache_cmd.run("verify", ["--id", "missing"], root=tmp, env={})
            self.assertEqual(code, 2)
            self.assertIn("UNKNOWN_CACHE_ENTRY", payload["reason"])

    def test_gc_requires_mode_and_only_removes_unreferenced_cache_entries(self):
        import cache_cmd

        with tempfile.TemporaryDirectory() as tmp:
            content = "gc"
            gc_path = self._write_file(tmp, ".tools/cache/gc-me/marker.txt", content)
            keep_path = self._write_file(tmp, ".tools/cache/keep/marker.txt", content)
            entries = [
                {"id": "gc-me", "path": ".tools/cache/gc-me", "disposable": True,
                 "markers": [{"path": "marker.txt", "sha256": self._sha(content)}]},
                {"id": "keep", "path": ".tools/cache/keep", "disposable": False,
                 "markers": [{"path": "marker.txt", "sha256": self._sha(content)}]},
            ]
            self._fixture(tmp, entries, cache_refs=["keep"])
            code, payload = cache_cmd.run("gc", [], root=tmp, env={})
            self.assertEqual(code, 2)
            code, payload = cache_cmd.run("gc", ["--dry-run", "--yes"], root=tmp, env={})
            self.assertEqual(code, 2)

            code, payload = cache_cmd.run("gc", ["--dry-run"], root=tmp, env={})
            self.assertEqual(code, 0)
            self.assertEqual(payload["mode"], "dry-run")
            self.assertEqual(payload["would_remove"], ["gc-me"])
            self.assertEqual(payload["removed"], [])
            self.assertTrue(os.path.exists(gc_path))

            code, payload = cache_cmd.run("gc", ["--yes"], root=tmp, env={})
            self.assertEqual(code, 0)
            self.assertEqual(payload["mode"], "apply")
            self.assertEqual(payload["removed"], ["gc-me"])
            self.assertFalse(os.path.exists(gc_path))
            self.assertTrue(os.path.exists(keep_path))

    def test_gc_rejects_symlink_escape(self):
        import cache_cmd

        with tempfile.TemporaryDirectory() as tmp:
            content = "outside"
            outside = self._write_file(tmp, "outside/marker.txt", content)
            os.makedirs(os.path.join(tmp, ".tools", "cache"), exist_ok=True)
            link = os.path.join(tmp, ".tools", "cache", "sneaky")
            os.symlink(os.path.join(tmp, "outside"), link)
            entries = [{
                "id": "sneaky", "path": ".tools/cache/sneaky", "disposable": True,
                "markers": [{"path": "marker.txt", "sha256": self._sha(content)}],
            }]
            self._fixture(tmp, entries)
            code, payload = cache_cmd.run("gc", ["--yes"], root=tmp, env={})
            self.assertEqual(code, 1)
            self.assertEqual(payload["reason"], "CACHE_GC_PATH_REJECTED")
            self.assertTrue(os.path.exists(outside))

    def test_gc_manifest_escape_is_manifest_invalid_not_path_rejected(self):
        import cache_cmd

        with tempfile.TemporaryDirectory() as tmp:
            entries = [{
                "id": "escape", "path": "../outside", "disposable": True,
                "markers": [],
            }]
            self._fixture(tmp, entries)
            code, payload = cache_cmd.run("gc", ["--yes"], root=tmp, env={})
            self.assertEqual(code, 1)
            self.assertEqual(payload["reason"], "CACHE_MANIFEST_INVALID")


    def test_gc_rejects_cache_root_symlink_escape(self):
        import cache_cmd

        with tempfile.TemporaryDirectory() as tmp:
            content = "victim"
            victim = self._write_file(tmp, "outside/victim/marker.txt", content)
            os.makedirs(os.path.join(tmp, ".tools"), exist_ok=True)
            os.symlink(os.path.join(tmp, "outside"),
                       os.path.join(tmp, ".tools", "cache"))
            entries = [{
                "id": "victim", "path": ".tools/cache/victim", "disposable": True,
                "markers": [{"path": "marker.txt", "sha256": self._sha(content)}],
            }]
            self._fixture(tmp, entries)
            code, payload = cache_cmd.run("gc", ["--yes"], root=tmp, env={})
            self.assertEqual(code, 1)
            self.assertEqual(payload["reason"], "CACHE_GC_PATH_REJECTED")
            self.assertTrue(os.path.exists(victim))

    def test_gc_fails_closed_when_registry_is_invalid(self):
        import cache_cmd

        with tempfile.TemporaryDirectory() as tmp:
            content = "gc"
            path = self._write_file(tmp, ".tools/cache/gc-me/marker.txt", content)
            entries = [{
                "id": "gc-me", "path": ".tools/cache/gc-me", "disposable": True,
                "markers": [{"path": "marker.txt", "sha256": self._sha(content)}],
            }]
            self._fixture(tmp, entries)
            with open(os.path.join(tmp, "scripts", "testlab", "environments.json"),
                      "w", encoding="utf-8") as handle:
                handle.write("{not valid json")
            code, payload = cache_cmd.run("gc", ["--yes"], root=tmp, env={})
            self.assertEqual(code, 2)
            self.assertEqual(payload["status"], "error")
            self.assertIn("registry", payload["reason"].lower())
            self.assertTrue(os.path.exists(path))

    def test_gc_removal_oserror_returns_json_failure(self):
        import cache_cmd

        with tempfile.TemporaryDirectory() as tmp:
            content = "gc"
            self._write_file(tmp, ".tools/cache/gc-me/marker.txt", content)
            entries = [{
                "id": "gc-me", "path": ".tools/cache/gc-me", "disposable": True,
                "markers": [{"path": "marker.txt", "sha256": self._sha(content)}],
            }]
            self._fixture(tmp, entries)
            with mock.patch("cache_cmd.shutil.rmtree", side_effect=OSError("denied")):
                code, payload = cache_cmd.run("gc", ["--yes"], root=tmp, env={})
            self.assertEqual(code, 1)
            self.assertEqual(payload["status"], "failed")
            self.assertEqual(payload["reason"], "CACHE_GC_FAILED")


class ProviderCommandTest(unittest.TestCase):
    def test_registry_accepts_declared_only_and_rejects_unknown(self):
        reg = registry.load_registry(root=ac.ROOT)
        ids = registry.list_environment_ids(reg)
        self.assertIn("qemu-kvm", ids)
        self.assertIn("ova", ids)
        with tempfile.TemporaryDirectory() as tmp:
            os.makedirs(os.path.join(tmp, "scripts", "testlab"), exist_ok=True)
            with open(os.path.join(tmp, "scripts", "testlab", "environments.json"),
                      "w", encoding="utf-8") as handle:
                json.dump({"schema_version": 1, "environments": [
                    {"id": "x", "provider": "still-unknown"}]}, handle)
            with self.assertRaises(registry.RegistryError):
                registry.load_registry(root=tmp)

    def test_provider_list_includes_future_providers_with_image_policy(self):
        proc = _cli(["provider", "list"])
        self.assertEqual(proc.returncode, 0, proc.stderr)
        payload = json.loads(proc.stdout)
        by_name = {p["name"]: p for p in payload["providers"]}
        for name in ("qemu-kvm", "ova"):
            self.assertIn(name, by_name)
            self.assertEqual(by_name[name]["image_policy"], "user-provided-only")
            for action in ("up", "down", "status"):
                self.assertIn(action, by_name[name]["actions"])
        self.assertIn("android-emulator", by_name)

    def test_env_list_includes_future_providers_blocked(self):
        proc = _cli(["env", "list"])
        self.assertEqual(proc.returncode, 0, proc.stderr)
        payload = json.loads(proc.stdout)
        by_id = {e["id"]: e for e in payload["environments"]}
        for name in ("qemu-kvm", "ova"):
            self.assertIn(name, by_id)
            self.assertEqual(by_id[name]["status"], "blocked")

    def test_env_provision_qemu_is_unsupported(self):
        proc = _cli(["env", "provision", "qemu-kvm"])
        self.assertEqual(proc.returncode, 3)
        payload = json.loads(proc.stdout)
        self.assertEqual(payload["reason"], "PROVISION_UNSUPPORTED")

    def test_provider_up_future_providers_block_with_image_reasons(self):
        for env_id, var, missing_reason in (
            ("qemu-kvm", "OMNILET_VM_IMAGE", "QEMU_IMAGE_NOT_PROVIDED"),
            ("ova", "OMNILET_OVA_PATH", "OVA_IMAGE_NOT_PROVIDED"),
        ):
            proc = _cli(["provider", "up", env_id])
            self.assertEqual(proc.returncode, 3, f"{env_id}: {proc.stderr}")
            payload = json.loads(proc.stdout)
            self.assertEqual(payload["status"], "blocked")
            self.assertEqual(payload["reason"], missing_reason)
            with tempfile.TemporaryDirectory() as tmp:
                image = os.path.join(tmp, "image.bin")
                with open(image, "wb") as handle:
                    handle.write(b"user-provided")
                proc = _cli(["provider", "up", env_id], extra_env={var: image})
                self.assertEqual(proc.returncode, 3)
                payload = json.loads(proc.stdout)
                self.assertEqual(payload["reason"], "PROVIDER_NOT_IMPLEMENTED")

    def test_provider_lifecycle_and_status_contracts(self):
        proc = _cli(["provider", "up", "android-emulator"])
        self.assertEqual(proc.returncode, 3)
        self.assertEqual(json.loads(proc.stdout)["reason"], "LIFECYCLE_NOT_APPLICABLE")
        proc = _cli(["provider", "status", "android-emulator"])
        self.assertEqual(proc.returncode, 0, proc.stderr)
        payload = json.loads(proc.stdout)
        self.assertEqual(payload["schema_version"], 1)
        self.assertIn(payload["status"], ("available", "blocked"))
        for leaf in ("status", "up", "down"):
            proc = _cli(["provider", leaf, "missing-env"])
            self.assertEqual(proc.returncode, 2)
            self.assertIn("UNKNOWN_ENVIRONMENT", json.loads(proc.stdout)["reason"])

    def test_run_declared_only_provider_returns_provider_not_implemented(self):
        for env_id in ("qemu-kvm", "ova"):
            proc = _cli(["run", "--provider", env_id, "--scenario", "android-smoke"])
            self.assertEqual(proc.returncode, 3, f"{env_id}: {proc.stderr}")
            payload = json.loads(proc.stdout)
            self.assertEqual(payload["status"], "blocked")
            self.assertEqual(payload["reason"], "PROVIDER_NOT_IMPLEMENTED")

    def test_no_network_tokens_in_testlab_core_modules(self):
        tokens = ("urllib.request", "requests", "curl ", "wget ")
        for name in ("env_cmd.py", "cache_cmd.py", "provider_cmd.py",
                     "registry.py", "testlab.py"):
            path = os.path.join(TESTLAB_DIR, name)
            self.assertTrue(os.path.isfile(path), path)
            with open(path, encoding="utf-8") as handle:
                text = handle.read()
            for token in tokens:
                self.assertNotIn(token, text, f"{name} contains {token!r}")


if __name__ == "__main__":
    unittest.main()
