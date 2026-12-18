#!/usr/bin/env python3
"""R3 golden-output check (Phase 5 Task 5.2).

Compiles the pinned counter fixture to a temporary directory, compares the full
output file set against the checked-in baseline bytes, and accepts only diffs
covered by an exact path + sha256 whitelist entry with non-empty approval fields.
There is no environment-variable bypass or automatic rewrite path.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BASELINE_REL = "compiler/tests/golden-output/counter-web-dev"
WHITELIST_REL = "compiler/tests/golden-whitelist.json"
FIXTURE_ARGS = [
    "--target", "web",
    "--mode", "dev",
    "--app-id", "dev.omnilet.counter",
    "--package-version", "0.1.0",
]
FIXTURE_TAIL = " ".join(FIXTURE_ARGS)
PINNED_COMMAND = (
    "pnpm --dir compiler exec tsx src/cli.ts --dir tests/fixtures/counter "
    "--out <tmp> " + FIXTURE_TAIL
)
HEX_RE = re.compile(r"^[0-9a-f]{64}$")
# The fixture signature must remain the deterministic TEST-ONLY dev-1 output;
# caller signing overrides or golden-recording flags must not alter the gate.
SCRUB_ENV = (
    "RECORD_GOLDEN",
    "OMNILET_SIGNING_KEY",
    "OMNILET_SIGNING_KEY_ID",
)


def sha256_bytes(data):
    return hashlib.sha256(data).hexdigest()


def snapshot_directory(root):
    files = {}
    for base, dirs, names in os.walk(root):
        dirs.sort()
        names.sort()
        for name in names:
            path = os.path.join(base, name)
            rel = os.path.relpath(path, root).replace(os.sep, "/")
            with open(path, "rb") as handle:
                files[rel] = sha256_bytes(handle.read())
    return files


def _safe_rel_path(path):
    if not isinstance(path, str) or not path or path.startswith("/") or "\\" in path:
        return False
    return all(part not in ("", ".", "..") for part in path.split("/"))


def load_whitelist(path):
    entries = []
    errors = []
    if not os.path.isfile(path):
        return entries, ["MISSING_WHITELIST: %s" % path]
    try:
        with open(path, encoding="utf-8") as handle:
            data = json.load(handle)
    except (OSError, ValueError) as exc:
        return entries, ["MALFORMED_WHITELIST: %s" % exc]
    if not isinstance(data, dict):
        return entries, ["MALFORMED_WHITELIST: root must be an object"]
    if data.get("schemaVersion") != SCHEMA_VERSION:
        errors.append("MALFORMED_WHITELIST: schemaVersion must be 1")
    raw_entries = data.get("entries")
    if not isinstance(raw_entries, list):
        errors.append("MALFORMED_WHITELIST: entries must be an array")
        raw_entries = []
    seen = set()
    for index, raw in enumerate(raw_entries):
        if not isinstance(raw, dict):
            errors.append("MALFORMED_WHITELIST: entry %d must be an object" % index)
            continue
        values = {}
        for field in ("path", "sha256", "reason", "approvedBy", "approvedAt"):
            value = raw.get(field)
            if not isinstance(value, str) or not value.strip():
                errors.append(
                    "MALFORMED_WHITELIST: entry %d field %s must be non-empty"
                    % (index, field))
                value = None
            values[field] = value
        if values["path"] is not None and not _safe_rel_path(values["path"]):
            errors.append(
                "MALFORMED_WHITELIST: entry %d path is not a safe relative path"
                % index)
        if values["sha256"] is not None and not HEX_RE.match(values["sha256"]):
            errors.append(
                "MALFORMED_WHITELIST: entry %d sha256 must be lowercase hex64"
                % index)
        if values["path"] is not None:
            if values["path"] in seen:
                errors.append(
                    "DUPLICATE_WHITELIST_ENTRY: %s" % values["path"])
            seen.add(values["path"])
        if all(values[field] is not None for field in values):
            entries.append(values)
    return entries, errors


def compute_diff(actual, baseline):
    diff = []
    for path in sorted(set(actual) | set(baseline)):
        if path not in actual:
            diff.append({"path": path, "sha256": baseline[path]})
        elif path not in baseline:
            diff.append({"path": path, "sha256": actual[path]})
        elif actual[path] != baseline[path]:
            diff.append({"path": path, "sha256": actual[path]})
    return diff


def evaluate(actual_dir, baseline_dir, whitelist_path, command=PINNED_COMMAND,
             baseline_label=None, whitelist_label=None):
    errors = []
    diff = []
    whitelisted = []
    actual = None
    baseline = None
    if not os.path.isdir(baseline_dir):
        errors.append("MISSING_BASELINE: %s" % baseline_dir)
    else:
        try:
            baseline = snapshot_directory(baseline_dir)
        except OSError as exc:
            errors.append("BASELINE_READ_FAILED: %s" % exc)
    if not os.path.isdir(actual_dir):
        errors.append("MISSING_ACTUAL: %s" % actual_dir)
    else:
        try:
            actual = snapshot_directory(actual_dir)
        except OSError as exc:
            errors.append("ACTUAL_READ_FAILED: %s" % exc)
    if baseline is not None and actual is not None:
        diff = compute_diff(actual, baseline)

    entries, whitelist_errors = load_whitelist(whitelist_path)
    errors.extend(whitelist_errors)
    diff_by_path = {item["path"]: item["sha256"] for item in diff}
    for item in diff:
        matched = any(entry["path"] == item["path"]
                      and entry["sha256"] == item["sha256"] for entry in entries)
        if matched:
            whitelisted.append({"path": item["path"], "sha256": item["sha256"]})
        else:
            errors.append("UNWHITELISTED_DIFF: %s %s"
                          % (item["path"], item["sha256"]))
    for entry in entries:
        if diff_by_path.get(entry["path"]) != entry["sha256"]:
            errors.append("STALE_WHITELIST_ENTRY: %s %s"
                          % (entry["path"], entry["sha256"]))
    code = 0 if not errors else 1
    payload = {
        "schema_version": SCHEMA_VERSION,
        "status": "pass" if code == 0 else "fail",
        "command": command,
        "baseline": baseline_label or baseline_dir,
        "whitelist": whitelist_label or whitelist_path,
        "diff": diff,
        "whitelisted": whitelisted,
        "errors": errors,
        "exit_code": code,
    }
    return payload, code


def compile_fixture(root):
    env = dict(os.environ)
    for name in SCRUB_ENV:
        env.pop(name, None)
    pnpm = shutil.which("pnpm", path=env.get("PATH"))
    if not pnpm:
        return None, None, ["COMPILE_RESOURCE_UNAVAILABLE: pnpm not found"]
    work_dir = tempfile.mkdtemp(prefix="omnilet-golden-")
    out_dir = os.path.join(work_dir, "pkg")
    cmd = [
        pnpm, "--dir", "compiler", "exec", "tsx", "src/cli.ts",
        "--dir", "tests/fixtures/counter", "--out", out_dir, *FIXTURE_ARGS,
    ]
    try:
        proc = subprocess.run(cmd, cwd=root, env=env, capture_output=True,
                              text=True, timeout=180)
    except (OSError, subprocess.TimeoutExpired) as exc:
        return None, work_dir, ["COMPILE_FAILED: %s" % exc]
    if proc.returncode != 0:
        detail = (proc.stderr or proc.stdout or "").strip()[-300:]
        return None, work_dir, ["COMPILE_FAILED: rc=%d %s"
                                % (proc.returncode, detail)]
    if not os.path.isdir(out_dir):
        return None, work_dir, ["COMPILE_FAILED: output directory missing"]
    return out_dir, work_dir, []


def main(argv=None):
    parser = argparse.ArgumentParser(description="R3 golden output whitelist check")
    parser.add_argument("--root", default=ROOT)
    parser.add_argument("--actual", help="compare an existing output dir (diagnostics/tests)")
    parser.add_argument("--out", help="write the JSON report to this path")
    args = parser.parse_args(argv)
    root = os.path.abspath(args.root)
    baseline_dir = os.path.join(root, BASELINE_REL)
    whitelist_path = os.path.join(root, WHITELIST_REL)
    work_dir = None
    try:
        if args.actual:
            actual_dir = os.path.abspath(args.actual)
            command = "check-goldens --actual <dir>"
        else:
            actual_dir, work_dir, compile_errors = compile_fixture(root)
            command = PINNED_COMMAND
            if compile_errors:
                payload = {
                    "schema_version": SCHEMA_VERSION,
                    "status": "fail",
                    "command": command,
                    "baseline": BASELINE_REL,
                    "whitelist": WHITELIST_REL,
                    "diff": [],
                    "whitelisted": [],
                    "errors": compile_errors,
                    "exit_code": 1,
                }
                print(json.dumps(payload, indent=2, sort_keys=True))
                if args.out:
                    parent = os.path.dirname(os.path.abspath(args.out))
                    os.makedirs(parent, exist_ok=True)
                    with open(args.out, "w", encoding="utf-8") as handle:
                        handle.write(json.dumps(payload, indent=2, sort_keys=True) + "\n")
                for error in compile_errors:
                    print("GATE-GOLDENS ✗ %s" % error, file=sys.stderr)
                return 1
        payload, code = evaluate(
            actual_dir, baseline_dir, whitelist_path, command=command,
            baseline_label=BASELINE_REL, whitelist_label=WHITELIST_REL)
    finally:
        if work_dir:
            shutil.rmtree(work_dir, ignore_errors=True)
    text = json.dumps(payload, indent=2, sort_keys=True)
    print(text)
    if args.out:
        parent = os.path.dirname(os.path.abspath(args.out))
        os.makedirs(parent, exist_ok=True)
        with open(args.out, "w", encoding="utf-8") as handle:
            handle.write(text + "\n")
    for error in payload["errors"]:
        print("GATE-GOLDENS ✗ %s" % error, file=sys.stderr)
    return code


if __name__ == "__main__":
    sys.exit(main())
