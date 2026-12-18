"""Unit tests for the testlab acceptance suite checkers."""
import json
import os
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac  # noqa: E402

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, SCRIPT_DIR)

import testlab_acceptance as TA  # noqa: E402

HELP_PATHS = [
    "doctor", "run", "env", "env list", "env show", "env config", "env provision",
    "cache", "cache list", "cache verify", "cache gc",
    "provider", "provider list", "provider status", "provider up", "provider down",
]

FAKE_CLI = """import json, os, sys
with open(os.environ["OMNILET_FAKE_CLI_MAP"], encoding="utf-8") as handle:
    mapping = json.load(handle)
key = " ".join(sys.argv[1:])
resp = mapping.get(key, {"rc": 2, "stdout": "", "stderr": "unexpected args: " + key})
sys.stdout.write(resp.get("stdout", ""))
sys.stderr.write(resp.get("stderr", ""))
sys.exit(int(resp.get("rc", 0)))
"""


def valid_map():
    mapping = {}
    for flag in ("-h", "--help"):
        mapping[flag] = {"rc": 0, "stdout": "Usage: testlab\n", "stderr": ""}
    for path in HELP_PATHS:
        for flag in ("-h", "--help"):
            mapping[f"{path} {flag}"] = {
                "rc": 0, "stdout": f"Usage: testlab {path}\n", "stderr": ""}
    mapping.update({
        "nope": {"rc": 2, "stdout": "", "stderr": "unknown command: nope\nuse -h for help\n"},
        "env nope -h": {"rc": 2, "stdout": "", "stderr": "unknown subcommand: nope\nuse -h for help\n"},
        "doctor": {"rc": 0, "stdout": json.dumps({
            "schema_version": 1, "status": "ready", "checks": {},
            "providers": {}, "blockers": []}), "stderr": ""},
        "env list": {"rc": 0, "stdout": json.dumps({
            "schema_version": 1, "environments": [
                {"id": "android-emulator", "status": "blocked"},
                {"id": "linux-host", "status": "available"},
            ]}), "stderr": ""},
        "env show android-emulator": {"rc": 0, "stdout": json.dumps({
            "schema_version": 1, "environment": {
                "id": "android-emulator", "status": "blocked",
                "license": None, "paths": {}}}), "stderr": ""},
        "env config android-emulator": {"rc": 0, "stdout": json.dumps({
            "schema_version": 1, "environment": "android-emulator",
            "effective": {}, "sources": {}}), "stderr": ""},
        "cache list": {"rc": 0, "stdout": json.dumps({
            "schema_version": 1, "entries": []}), "stderr": ""},
        "provider list": {"rc": 0, "stdout": json.dumps({
            "schema_version": 1, "providers": []}), "stderr": ""},
        "provider status android-emulator": {"rc": 0, "stdout": json.dumps({
            "schema_version": 1, "environment": "android-emulator",
            "status": "blocked", "reason": None, "blockers": []}), "stderr": ""},
        "env show missing": {"rc": 2, "stdout": json.dumps({
            "schema_version": 1, "status": "error",
            "reason": "UNKNOWN_ENVIRONMENT: missing"}), "stderr": ""},
        "env config missing": {"rc": 2, "stdout": json.dumps({
            "schema_version": 1, "status": "error",
            "reason": "UNKNOWN_ENVIRONMENT: missing"}), "stderr": ""},
        "cache verify --id missing": {"rc": 2, "stdout": json.dumps({
            "schema_version": 1, "status": "error",
            "reason": "UNKNOWN_CACHE_ENTRY:missing"}), "stderr": ""},
        "cache gc": {"rc": 2, "stdout": json.dumps({
            "schema_version": 1, "status": "error",
            "reason": "USAGE: testlab cache gc [--dry-run] [--yes]"}), "stderr": ""},
        "run --provider no-such-provider --scenario container-smoke": {"rc": 3, "stdout": json.dumps({
            "schema_version": 1, "status": "blocked",
            "reason": "unknown provider: no-such-provider (declared: linux-host)"}), "stderr": ""},
        "run --provider qemu-kvm --scenario android-smoke": {"rc": 3, "stdout": json.dumps({
            "schema_version": 1, "status": "blocked",
            "reason": "PROVIDER_NOT_IMPLEMENTED"}), "stderr": ""},
        "run --provider ova --scenario android-smoke": {"rc": 3, "stdout": json.dumps({
            "schema_version": 1, "status": "blocked",
            "reason": "PROVIDER_NOT_IMPLEMENTED"}), "stderr": ""},
        "env provision qemu-kvm": {"rc": 3, "stdout": json.dumps({
            "schema_version": 1, "status": "blocked",
            "reason": "PROVISION_UNSUPPORTED"}), "stderr": ""},
        "provider up qemu-kvm": {"rc": 3, "stdout": json.dumps({
            "schema_version": 1, "status": "blocked",
            "reason": "QEMU_IMAGE_NOT_PROVIDED"}), "stderr": ""},
        "provider up ova": {"rc": 3, "stdout": json.dumps({
            "schema_version": 1, "status": "blocked",
            "reason": "OVA_IMAGE_NOT_PROVIDED"}), "stderr": ""},
        "env provision android-emulator --check-only": {"rc": 0, "stdout": json.dumps({
            "schema_version": 1, "status": "ok",
            "scope": "license-record-only"}), "stderr": ""},
    })
    return mapping


def passing_test():
    return ("import unittest\n\nclass T(unittest.TestCase):\n"
            "    def test_ok(self):\n        self.assertTrue(True)\n")


def failing_test():
    return ("import unittest\n\nclass T(unittest.TestCase):\n"
            "    def test_bad(self):\n        self.assertTrue(False)\n")


class AcceptanceCheckerTest(unittest.TestCase):
    def _fixture(self, tmp, mapping=None, failing_unit=False):
        scripts = os.path.join(tmp, "scripts")
        os.makedirs(os.path.join(scripts, "testlab"), exist_ok=True)
        help_path = os.path.join(scripts, "testlab", "help_text.py")
        with open(help_path, "w", encoding="utf-8") as handle:
            handle.write("COMMAND_HELP = {\n")
            for path in HELP_PATHS:
                handle.write(f"    {path!r}: 'Usage: testlab {path}\\nExit codes: ...',\n")
            handle.write("}\n")
        fake_cli = os.path.join(tmp, "fake_cli.py")
        with open(fake_cli, "w", encoding="utf-8") as handle:
            handle.write(FAKE_CLI)
        map_path = os.path.join(tmp, "map.json")
        with open(map_path, "w", encoding="utf-8") as handle:
            json.dump(mapping or valid_map(), handle)
        for name in ("test_testlab.py", "test_testlab_android.py", "test_testlab_cli.py"):
            body = failing_test() if failing_unit and name == "test_testlab_cli.py" else passing_test()
            with open(os.path.join(scripts, name), "w", encoding="utf-8") as handle:
                handle.write(body)
        env = {
            "PATH": os.environ.get("PATH", ""),
            "HOME": os.environ.get("HOME", ""),
            "OMNILET_FAKE_CLI_MAP": map_path,
        }
        return tmp, env, [sys.executable, fake_cli]

    def test_help_all_paths_passes_and_bites(self):
        with tempfile.TemporaryDirectory() as tmp:
            root, env, argv = self._fixture(tmp)
            ok, _detail = TA.check_help_all_paths(root, env, cli_argv=argv)
            self.assertTrue(ok)
            bad = valid_map()
            bad["env list -h"] = {"rc": 2, "stdout": "", "stderr": "boom"}
            root2 = os.path.join(tmp, "bad")
            os.makedirs(root2)
            root2, env2, argv2 = self._fixture(root2, bad)
            ok, detail = TA.check_help_all_paths(root2, env2, cli_argv=argv2)
            self.assertFalse(ok, detail)

    def test_help_unknown_passes_and_bites(self):
        with tempfile.TemporaryDirectory() as tmp:
            root, env, argv = self._fixture(tmp)
            ok, _detail = TA.check_help_unknown(root, env, cli_argv=argv)
            self.assertTrue(ok)
            bad = valid_map()
            bad["nope"] = {"rc": 0, "stdout": "", "stderr": ""}
            root2 = os.path.join(tmp, "bad")
            os.makedirs(root2)
            root2, env2, argv2 = self._fixture(root2, bad)
            ok, detail = TA.check_help_unknown(root2, env2, cli_argv=argv2)
            self.assertFalse(ok, detail)

    def test_json_contracts_passes_and_bites(self):
        with tempfile.TemporaryDirectory() as tmp:
            root, env, argv = self._fixture(tmp)
            ok, detail = TA.check_json_contracts(root, env, cli_argv=argv)
            self.assertTrue(ok, detail)
            bad = valid_map()
            bad["cache list"] = {"rc": 0, "stdout": "not-json", "stderr": ""}
            root2 = os.path.join(tmp, "bad")
            os.makedirs(root2)
            root2, env2, argv2 = self._fixture(root2, bad)
            ok, detail = TA.check_json_contracts(root2, env2, cli_argv=argv2)
            self.assertFalse(ok, detail)

    def test_error_contracts_passes_and_bites(self):
        with tempfile.TemporaryDirectory() as tmp:
            root, env, argv = self._fixture(tmp)
            ok, detail = TA.check_error_contracts(root, env, cli_argv=argv)
            self.assertTrue(ok, detail)
            bad = valid_map()
            bad["env show missing"] = {"rc": 0, "stdout": json.dumps({
                "schema_version": 1, "status": "ok"}), "stderr": ""}
            root2 = os.path.join(tmp, "bad")
            os.makedirs(root2)
            root2, env2, argv2 = self._fixture(root2, bad)
            ok, detail = TA.check_error_contracts(root2, env2, cli_argv=argv2)
            self.assertFalse(ok, detail)

    def test_error_contracts_rejects_unknown_id_reason_format_drift(self):
        with tempfile.TemporaryDirectory() as tmp:
            bad = valid_map()
            bad["env show missing"] = {"rc": 2, "stdout": json.dumps({
                "schema_version": 1, "status": "error",
                "reason": "UNKNOWN_ENVIRONMENT:missing"}), "stderr": ""}
            root, env, argv = self._fixture(tmp, bad)
            ok, detail = TA.check_error_contracts(root, env, cli_argv=argv)
            self.assertFalse(ok, detail)

    def test_unit_suites_passes_and_bites(self):
        with tempfile.TemporaryDirectory() as tmp:
            root, env, _argv = self._fixture(tmp)
            ok, detail = TA.check_unit_suites(root, env)
            self.assertTrue(ok, detail)
            root2 = os.path.join(tmp, "bad")
            os.makedirs(root2)
            root2, env2, _argv2 = self._fixture(root2, failing_unit=True)
            ok, detail = TA.check_unit_suites(root2, env2)
            self.assertFalse(ok, detail)

    def test_run_acceptance_marks_raising_check_failed(self):
        def boom(root, env):
            raise RuntimeError("boom")

        with mock.patch.dict(TA.CHECKS, {"boom": boom}, clear=True):
            result = TA.run_acceptance(root=ac.ROOT, env={})
        self.assertEqual(result["status"], "failed")
        self.assertEqual(result["passed"], 0)
        self.assertEqual(result["total"], 1)
        self.assertIn("boom", result["checks"][0]["detail"])

    def test_acceptance_self_test_passes(self):
        ok, detail = TA.self_test()
        self.assertTrue(ok, detail)

    def _manual_fixture(self, tmp, content):
        os.makedirs(os.path.join(tmp, "scripts", "testlab"), exist_ok=True)
        os.makedirs(os.path.join(tmp, "docs", "modules"), exist_ok=True)
        help_paths = ["doctor", "env", "env list"]
        with open(os.path.join(tmp, "scripts", "testlab", "help_text.py"),
                  "w", encoding="utf-8") as handle:
            handle.write("COMMAND_HELP = {\n")
            for path in help_paths:
                handle.write(f"    {path!r}: 'Usage: testlab {path}\\nExit codes: ...',\n")
            handle.write("}\n")
        with open(os.path.join(tmp, "docs", "modules", "other.md"), "w", encoding="utf-8") as handle:
            handle.write("# other\n")
        with open(os.path.join(tmp, "docs", "modules", "testlab.md"), "w", encoding="utf-8") as handle:
            handle.write(content)

    def _valid_manual(self):
        headings = [
            "## Overview", "## Architecture", "## Command reference", "## Examples",
            "## JSON contracts", "## Exit codes and reasons", "## Environment lifecycle",
            "## License gate", "## Local cache", "## Adding a provider",
            "## Future providers (blocked)", "## Troubleshooting", "## Non-goals",
        ]
        lines = ["# testlab manual", ""]
        for heading in headings:
            lines.append(heading)
            lines.append("")
        lines.append("`testlab doctor -h`")
        lines.append("`testlab env -h`")
        lines.append("`testlab env list`")
        lines.append("[other](other.md)")
        return "\n".join(lines) + "\n"

    def test_manual_consistency_accepts_valid_fixture(self):
        with tempfile.TemporaryDirectory() as tmp:
            self._manual_fixture(tmp, self._valid_manual())
            ok, detail = TA.check_manual_consistency(tmp, {})
            self.assertTrue(ok, detail)

    def test_manual_consistency_rejects_missing_heading(self):
        with tempfile.TemporaryDirectory() as tmp:
            content = self._valid_manual().replace("## Architecture\n\n", "")
            self._manual_fixture(tmp, content)
            ok, detail = TA.check_manual_consistency(tmp, {})
            self.assertFalse(ok)
            self.assertIn("Architecture", detail)

    def test_manual_consistency_parent_group_not_satisfied_by_subcommand(self):
        with tempfile.TemporaryDirectory() as tmp:
            content = self._valid_manual().replace("`testlab env -h`\n", "")
            self._manual_fixture(tmp, content)
            ok, detail = TA.check_manual_consistency(tmp, {})
            self.assertFalse(ok)
            self.assertIn("env", detail)

    def test_manual_consistency_rejects_broken_relative_link(self):
        with tempfile.TemporaryDirectory() as tmp:
            content = self._valid_manual() + "\n[broken](missing.md)\n"
            self._manual_fixture(tmp, content)
            ok, detail = TA.check_manual_consistency(tmp, {})
            self.assertFalse(ok)
            self.assertIn("link", detail)


if __name__ == "__main__":
    unittest.main()
