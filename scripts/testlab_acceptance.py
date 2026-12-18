#!/usr/bin/env python3
"""Automated acceptance checks for the unified testlab CLI."""
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHECK_TIMEOUT = 60


def _child_env(env):
    child = dict(os.environ if env is None else env)
    child.pop("OMNILET_VM_IMAGE", None)
    child.pop("OMNILET_OVA_PATH", None)
    return child


def _run_cli(args, root, env, cli_argv=None, timeout=CHECK_TIMEOUT, extra_env=None):
    child = _child_env(env)
    if extra_env:
        child.update(extra_env)
    if cli_argv:
        argv = list(cli_argv)
    else:
        argv = [sys.executable, os.path.join(root, "scripts", "testlab", "testlab.py")]
    return subprocess.run(
        [*argv, *args], cwd=root, env=child, capture_output=True,
        text=True, timeout=timeout)


def _load_help_commands(root):
    path = os.path.join(root, "scripts", "testlab", "help_text.py")
    spec = importlib.util.spec_from_file_location(
        "_testlab_acceptance_help_%d" % abs(hash(path)), path)
    if spec is None or spec.loader is None:
        raise FileNotFoundError(path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return list(module.COMMAND_HELP.keys())


def check_help_all_paths(root=ROOT, env=None, cli_argv=None):
    try:
        paths = _load_help_commands(root)
    except Exception as exc:
        return False, f"help_text load failed: {exc}"
    for flag in ("-h", "--help"):
        proc = _run_cli([flag], root, env, cli_argv)
        if proc.returncode != 0 or "Usage:" not in proc.stdout or proc.stderr.strip():
            return False, f"top-level {flag} rc={proc.returncode} stderr={proc.stderr[:120]!r}"
    for path in paths:
        for flag in ("-h", "--help"):
            proc = _run_cli(path.split() + [flag], root, env, cli_argv)
            if proc.returncode != 0 or "Usage:" not in proc.stdout or proc.stderr.strip():
                return False, f"{path} {flag} rc={proc.returncode} stderr={proc.stderr[:120]!r}"
    return True, f"{len(paths)} command paths answered -h and --help"


def check_help_unknown(root=ROOT, env=None, cli_argv=None):
    for args in (["nope"], ["env", "nope", "-h"]):
        proc = _run_cli(args, root, env, cli_argv)
        if proc.returncode != 2 or "-h" not in proc.stderr:
            return False, f"{' '.join(args)} rc={proc.returncode} stderr={proc.stderr[:120]!r}"
    return True, "unknown command/subcommand exit 2 with -h hint"


def check_json_contracts(root=ROOT, env=None, cli_argv=None):
    cases = [
        (["doctor"], ("schema_version", "status", "checks", "providers", "blockers")),
        (["env", "list"], ("schema_version", "environments")),
        (["env", "show", "android-emulator"], ("schema_version", "environment")),
        (["env", "config", "android-emulator"],
         ("schema_version", "environment", "effective", "sources")),
        (["cache", "list"], ("schema_version", "entries")),
        (["provider", "list"], ("schema_version", "providers")),
        (["provider", "status", "android-emulator"],
         ("schema_version", "environment", "status")),
    ]
    for args, keys in cases:
        proc = _run_cli(args, root, env, cli_argv)
        if proc.returncode != 0:
            return False, f"{' '.join(args)} rc={proc.returncode}"
        try:
            payload = json.loads(proc.stdout)
        except (ValueError, TypeError) as exc:
            return False, f"{' '.join(args)} invalid json: {exc}"
        if payload.get("schema_version") != 1:
            return False, f"{' '.join(args)} schema_version != 1"
        for key in keys:
            if key not in payload:
                return False, f"{' '.join(args)} missing key: {key}"
        if args[:2] == ["env", "list"]:
            for entry in payload.get("environments", []):
                if entry.get("status") not in ("available", "blocked"):
                    return False, f"env list bad status: {entry.get('status')!r}"
        if args[:2] == ["env", "show"]:
            entry = payload.get("environment") or {}
            if entry.get("status") not in ("available", "blocked"):
                return False, f"env show bad status: {entry.get('status')!r}"
        if args[:2] == ["provider", "status"]:
            if payload.get("status") not in ("available", "blocked"):
                return False, f"provider status bad status: {payload.get('status')!r}"
    return True, f"{len(cases)} CLI commands returned valid JSON contracts"


def _check_error_case(args, want_rc, reason=None, contains=False, root=ROOT,
                      env=None, cli_argv=None, allow_any_reason=False):
    proc = _run_cli(args, root, env, cli_argv)
    if proc.returncode != want_rc:
        return False, f"{' '.join(args)} rc={proc.returncode} expected {want_rc}"
    try:
        payload = json.loads(proc.stdout)
    except (ValueError, TypeError) as exc:
        return False, f"{' '.join(args)} invalid json: {exc}"
    actual = str(payload.get("reason", ""))
    if allow_any_reason:
        if not actual:
            return False, f"{' '.join(args)} missing reason"
    elif contains:
        if reason not in actual:
            return False, f"{' '.join(args)} reason={actual!r} missing {reason!r}"
    elif actual != reason:
        return False, f"{' '.join(args)} reason={actual!r} expected {reason!r}"
    return True, ""


def check_error_contracts(root=ROOT, env=None, cli_argv=None):
    cases = [
        (["env", "show", "missing"], 2, "UNKNOWN_ENVIRONMENT: missing", False),
        (["env", "config", "missing"], 2, "UNKNOWN_ENVIRONMENT: missing", False),
        (["cache", "verify", "--id", "missing"], 2, "UNKNOWN_CACHE_ENTRY:missing", False),
        (["run", "--provider", "no-such-provider", "--scenario", "container-smoke"],
         3, "no-such-provider", True),
        (["run", "--provider", "qemu-kvm", "--scenario", "android-smoke"],
         3, "PROVIDER_NOT_IMPLEMENTED", False),
        (["run", "--provider", "ova", "--scenario", "android-smoke"],
         3, "PROVIDER_NOT_IMPLEMENTED", False),
        (["env", "provision", "qemu-kvm"], 3, "PROVISION_UNSUPPORTED", False),
        (["provider", "up", "qemu-kvm"], 3, "QEMU_IMAGE_NOT_PROVIDED", False),
        (["provider", "up", "ova"], 3, "OVA_IMAGE_NOT_PROVIDED", False),
    ]
    for args, rc, reason, contains in cases:
        ok, detail = _check_error_case(args, rc, reason, contains, root, env, cli_argv)
        if not ok:
            return False, detail
    ok, detail = _check_error_case(
        ["cache", "gc"], 2, root=root, env=env, cli_argv=cli_argv, allow_any_reason=True)
    if not ok:
        return False, detail
    offline = {
        "http_proxy": "http://127.0.0.1:9",
        "https_proxy": "http://127.0.0.1:9",
        "HTTP_PROXY": "http://127.0.0.1:9",
        "HTTPS_PROXY": "http://127.0.0.1:9",
    }
    proc = _run_cli(["env", "provision", "android-emulator", "--check-only"],
                    root, env, cli_argv, timeout=60, extra_env=offline)
    if proc.returncode not in (0, 3):
        return False, f"check-only rc={proc.returncode} expected 0 or 3"
    if proc.returncode == 3:
        try:
            payload = json.loads(proc.stdout)
        except (ValueError, TypeError) as exc:
            return False, f"check-only invalid json: {exc}"
        if payload.get("reason") != "ANDROID_SDK_LICENSE_NOT_ACCEPTED":
            return False, f"check-only reason={payload.get('reason')!r}"
    return True, f"{len(cases) + 2} error/blocked contracts matched"


def check_unit_suites(root=ROOT, env=None, cli_argv=None):
    scripts = os.path.join(root, "scripts")
    cmd = [sys.executable, "-m", "unittest",
           "test_testlab", "test_testlab_android", "test_testlab_cli"]
    proc = subprocess.run(
        cmd, cwd=scripts, env=_child_env(env), capture_output=True, text=True, timeout=120)
    if proc.returncode != 0:
        tail = (proc.stderr or proc.stdout)[-400:]
        return False, f"unit suites failed: {tail}"
    return True, "unittest test_testlab/test_testlab_android/test_testlab_cli passed"


REQUIRED_MANUAL_HEADINGS = (
    "## Overview",
    "## Architecture",
    "## Command reference",
    "## Examples",
    "## JSON contracts",
    "## Exit codes and reasons",
    "## Environment lifecycle",
    "## License gate",
    "## Local cache",
    "## Adding a provider",
    "## Future providers (blocked)",
    "## Troubleshooting",
    "## Non-goals",
)

LINK_RE = re.compile(r"\[[^\]]*\]\(([^)]+)\)")


def _command_pattern(path):
    tokens = path.split()
    body = r"\s+".join(re.escape(token) for token in tokens)
    if " " not in path:
        suffix = r"(?=$|\s+-|[.,;:)\]\x60])"
    else:
        suffix = r"(?![A-Za-z0-9_-])(?=$|\s|[.,;:)\]\x60])"
    return re.compile(r"(?<![A-Za-z0-9_-])testlab\s+" + body + suffix, re.MULTILINE)


def check_manual_consistency(root=ROOT, env=None, cli_argv=None):
    doc_path = os.path.join(root, "docs", "modules", "testlab.md")
    try:
        with open(doc_path, encoding="utf-8") as handle:
            text = handle.read()
    except OSError as exc:
        return False, f"manual missing: {exc}"
    try:
        paths = _load_help_commands(root)
    except Exception as exc:
        return False, f"help_text load failed: {exc}"
    lines = {line.strip() for line in text.splitlines()}
    for heading in REQUIRED_MANUAL_HEADINGS:
        if heading not in lines:
            return False, f"missing required heading: {heading}"
    for path in paths:
        if not _command_pattern(path).search(text):
            return False, f"missing command path: testlab {path}"
    doc_dir = os.path.dirname(doc_path)
    links = LINK_RE.findall(text)
    for target in links:
        target = target.strip()
        if not target or target.startswith(("http://", "https://", "mailto:", "#")):
            continue
        clean = target.split("#", 1)[0].split("?", 1)[0].strip()
        if not clean:
            continue
        if clean.startswith("<") and clean.endswith(">"):
            clean = clean[1:-1]
        resolved = os.path.normpath(os.path.join(doc_dir, clean))
        if not os.path.exists(resolved):
            return False, f"broken relative link: {target}"
    return True, f"{len(paths)} command paths, {len(REQUIRED_MANUAL_HEADINGS)} headings, {len(links)} links checked"


CHECKS = {
    "help_all_paths": check_help_all_paths,
    "help_unknown": check_help_unknown,
    "json_contracts": check_json_contracts,
    "error_contracts": check_error_contracts,
    "unit_suites": check_unit_suites,
    "manual_consistency": check_manual_consistency,
}


def run_acceptance(root=ROOT, env=None):
    checks = []
    for check_id, fn in CHECKS.items():
        try:
            ok, detail = fn(root, env)
        except Exception as exc:
            ok, detail = False, f"exception: {exc!r}"
        checks.append({"id": check_id, "ok": bool(ok), "detail": detail})
    passed = sum(1 for item in checks if item["ok"])
    total = len(checks)
    status = "passed" if total and passed == total else "failed"
    return {
        "schema_version": SCHEMA_VERSION,
        "status": status,
        "checks": checks,
        "passed": passed,
        "total": total,
    }


SELF_HELP_PATHS = [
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


def _valid_self_map():
    mapping = {}
    for flag in ("-h", "--help"):
        mapping[flag] = {"rc": 0, "stdout": "Usage: testlab\n", "stderr": ""}
    for path in SELF_HELP_PATHS:
        for flag in ("-h", "--help"):
            mapping[f"{path} {flag}"] = {
                "rc": 0, "stdout": f"Usage: testlab {path}\n", "stderr": ""}
    mapping.update({
        "nope": {"rc": 2, "stdout": "", "stderr": "use -h for help\n"},
        "env nope -h": {"rc": 2, "stdout": "", "stderr": "use -h for help\n"},
        "doctor": {"rc": 0, "stdout": json.dumps({
            "schema_version": 1, "status": "ready", "checks": {},
            "providers": {}, "blockers": []}), "stderr": ""},
        "env list": {"rc": 0, "stdout": json.dumps({
            "schema_version": 1, "environments": [
                {"id": "android-emulator", "status": "blocked"}]}), "stderr": ""},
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
            "schema_version": 1, "status": "error", "reason": "USAGE"}), "stderr": ""},
        "run --provider no-such-provider --scenario container-smoke": {"rc": 3, "stdout": json.dumps({
            "schema_version": 1, "status": "blocked",
            "reason": "unknown provider: no-such-provider"}), "stderr": ""},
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
            "schema_version": 1, "status": "ok"}), "stderr": ""},
    })
    return mapping


def _self_fixture(tmp, mapping, failing_unit=False):
    scripts = os.path.join(tmp, "scripts")
    os.makedirs(os.path.join(scripts, "testlab"), exist_ok=True)
    with open(os.path.join(scripts, "testlab", "help_text.py"), "w", encoding="utf-8") as handle:
        handle.write("COMMAND_HELP = {\n")
        for path in SELF_HELP_PATHS:
            handle.write(f"    {path!r}: 'Usage: testlab {path}\\nExit codes: 0/1/2/3',\n")
        handle.write("}\n")
    fake_cli = os.path.join(tmp, "fake_cli.py")
    with open(fake_cli, "w", encoding="utf-8") as handle:
        handle.write(FAKE_CLI)
    map_path = os.path.join(tmp, "map.json")
    with open(map_path, "w", encoding="utf-8") as handle:
        json.dump(mapping, handle)
    passing = "import unittest\nclass T(unittest.TestCase):\n    def test_ok(self):\n        self.assertTrue(True)\n"
    failing = "import unittest\nclass T(unittest.TestCase):\n    def test_bad(self):\n        self.assertTrue(False)\n"
    for name in ("test_testlab.py", "test_testlab_android.py", "test_testlab_cli.py"):
        body = failing if failing_unit and name == "test_testlab_cli.py" else passing
        with open(os.path.join(scripts, name), "w", encoding="utf-8") as handle:
            handle.write(body)
    env = {
        "PATH": os.environ.get("PATH", ""),
        "HOME": os.environ.get("HOME", ""),
        "OMNILET_FAKE_CLI_MAP": map_path,
    }
    return env, [sys.executable, fake_cli]


def self_test():
    failures = []
    planted = [
        ("help_all_paths", check_help_all_paths,
         {"env list -h": {"rc": 2, "stdout": "", "stderr": "boom"}}),
        ("help_unknown", check_help_unknown,
         {"nope": {"rc": 0, "stdout": "", "stderr": ""}}),
        ("json_contracts", check_json_contracts,
         {"cache list": {"rc": 0, "stdout": "not-json", "stderr": ""}}),
        ("error_contracts", check_error_contracts,
         {"env show missing": {"rc": 0, "stdout": json.dumps(
             {"schema_version": 1, "status": "ok"}), "stderr": ""}}),
    ]
    for check_id, fn, mutation in planted:
        with tempfile.TemporaryDirectory() as tmp:
            mapping = _valid_self_map()
            mapping.update(mutation)
            env, argv = _self_fixture(tmp, mapping)
            ok, detail = fn(tmp, env, cli_argv=argv)
            if ok:
                failures.append(f"{check_id} did not catch planted defect ({detail})")
    with tempfile.TemporaryDirectory() as tmp:
        env, _argv = _self_fixture(tmp, _valid_self_map(), failing_unit=True)
        ok, detail = check_unit_suites(tmp, env)
        if ok:
            failures.append(f"unit_suites did not catch failing test ({detail})")
    with tempfile.TemporaryDirectory() as tmp:
        os.makedirs(os.path.join(tmp, "scripts", "testlab"), exist_ok=True)
        os.makedirs(os.path.join(tmp, "docs", "modules"), exist_ok=True)
        with open(os.path.join(tmp, "scripts", "testlab", "help_text.py"),
                  "w", encoding="utf-8") as handle:
            handle.write("COMMAND_HELP = {'doctor': 'Usage: testlab doctor'}\n")
        with open(os.path.join(tmp, "docs", "modules", "testlab.md"),
                  "w", encoding="utf-8") as handle:
            handle.write("## Overview\n\n`testlab doctor`\n\n[broken](missing.md)\n")
        ok, detail = check_manual_consistency(tmp, {})
        if ok:
            failures.append(f"manual_consistency did not catch planted defect ({detail})")
    if failures:
        return False, "; ".join(failures)
    return True, "all planted defects caught"


def main(argv):
    args = argv[1:]
    if args == ["--self-test"]:
        ok, detail = self_test()
        payload = {"schema_version": SCHEMA_VERSION, "mode": "self-test",
                   "status": "passed" if ok else "failed", "detail": detail}
        print(json.dumps(payload, indent=2, sort_keys=True))
        return 0 if ok else 1
    if args:
        print("usage: testlab_acceptance.py [--self-test]", file=sys.stderr)
        return 2
    summary = run_acceptance(root=ROOT, env=dict(os.environ))
    print(json.dumps(summary, indent=2, sort_keys=True))
    return 0 if summary["status"] == "passed" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
