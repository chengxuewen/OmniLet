#!/usr/bin/env python3
"""R2 signature fail-closed check (Phase 5 Task 5.2).

Verifies the required verify::tests cases are discoverable, then runs them;
missing/renamed/zero-hit cases or any non-zero cargo exit cannot pass. Reuses
the existing container signature tests rather than duplicating signature logic.
"""
import argparse
import json
import os
import shutil
import subprocess
import sys

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
POSITIVE_CASES = [
    "a_well_signed_package_verifies",
]
NEGATIVE_CASES = [
    "a_tampered_file_is_refused",
    "a_tampered_manifest_is_refused",
    "the_wrong_key_is_refused",
    "a_missing_signature_is_refused",
    "an_unknown_key_id_is_refused_not_downgraded_to_the_dev_key",
]
REQUIRED_CASES = POSITIVE_CASES + NEGATIVE_CASES
RUN_COMMAND = "cargo test -p omnilet-container verify::tests"
LIST_COMMAND = RUN_COMMAND + " -- --list"


def parse_test_list(text):
    cases = []
    for line in text.splitlines():
        line = line.strip()
        if not line.endswith(": test"):
            continue
        full = line[:-len(": test")].strip()
        case = full.split("::")[-1]
        if case and case not in cases:
            cases.append(case)
    return cases


def _emit(payload, out, code):
    text = json.dumps(payload, indent=2, sort_keys=True)
    print(text)
    if out:
        parent = os.path.dirname(os.path.abspath(out))
        os.makedirs(parent, exist_ok=True)
        with open(out, "w", encoding="utf-8") as handle:
            handle.write(text + "\n")
    return code


def main(argv=None):
    parser = argparse.ArgumentParser(description="R2 signature fail-closed check")
    parser.add_argument("--out", help="write the r2 JSON report to this path")
    args = parser.parse_args(argv)
    payload = {
        "schema_version": SCHEMA_VERSION,
        "status": "fail",
        "command": RUN_COMMAND,
        "required_cases": list(REQUIRED_CASES),
        "observed_cases": [],
        "exit_code": 1,
    }
    env = dict(os.environ)
    cargo = shutil.which("cargo", path=env.get("PATH"))
    if not cargo:
        payload["reason"] = "CARGO_UNAVAILABLE"
        return _emit(payload, args.out, 1)
    list_cmd = [cargo, "test", "-p", "omnilet-container", "verify::tests",
                "--", "--list"]
    try:
        listed = subprocess.run(list_cmd, cwd=ROOT, env=env, capture_output=True,
                                text=True, timeout=240)
    except (OSError, subprocess.TimeoutExpired) as exc:
        payload["reason"] = "CARGO_INVOCATION_FAILED: %s" % exc
        return _emit(payload, args.out, 1)
    if listed.returncode != 0:
        payload["exit_code"] = listed.returncode if listed.returncode > 0 else 1
        payload["reason"] = "LIST_COMMAND_FAILED"
        return _emit(payload, args.out, 1)
    observed = sorted(parse_test_list(listed.stdout or ""))
    payload["observed_cases"] = observed
    if not observed:
        payload["exit_code"] = 1
        payload["reason"] = "ZERO_OBSERVED_CASES"
        return _emit(payload, args.out, 1)
    missing = [case for case in REQUIRED_CASES if case not in observed]
    if missing:
        payload["exit_code"] = 1
        payload["reason"] = "MISSING_REQUIRED_CASES: " + ",".join(missing)
        return _emit(payload, args.out, 1)
    run_cmd = [cargo, "test", "-p", "omnilet-container", "verify::tests"]
    try:
        ran = subprocess.run(run_cmd, cwd=ROOT, env=env, capture_output=True,
                             text=True, timeout=300)
    except (OSError, subprocess.TimeoutExpired) as exc:
        payload["reason"] = "CARGO_INVOCATION_FAILED: %s" % exc
        return _emit(payload, args.out, 1)
    if ran.returncode != 0:
        payload["exit_code"] = ran.returncode if ran.returncode > 0 else 1
        payload["reason"] = "TESTS_FAILED"
        return _emit(payload, args.out, 1)
    payload["status"] = "pass"
    payload["exit_code"] = 0
    return _emit(payload, args.out, 0)


if __name__ == "__main__":
    sys.exit(main())
