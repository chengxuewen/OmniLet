#!/usr/bin/env python3
"""Release-gate composition (Phase 5 Task 5.3).

Runs the fixed required suite list from pixi.toml against the target root and
reports every member as a result envelope. Any fail exits 1; any blocked or
missing suite/command exits 3 when no fail exists; all pass exits 0.
"""
import argparse
import json
import os
import re
import shlex
import subprocess
import sys

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SUITE_TIMEOUT_SECONDS = 1200
SUITES = [
    ("test-unit", "test-unit", []),
    ("test-int", "test-int", []),
    ("test-ui-web", "test-ui-web", []),
    ("test-e2e-container", "test-e2e-container", []),
    ("test-e2e-console", "test-e2e-console", []),
    ("test-e2e-mobile --platform android", "test-e2e-mobile",
     ["--platform", "android"]),
    ("test-e2e-mobile --platform ios", "test-e2e-mobile",
     ["--platform", "ios"]),
    ("engine-consistency", "engine-consistency", []),
    ("check-signature", "check-signature", []),
    ("check-goldens", "check-goldens", []),
    ("accept-mvp", "accept-mvp", []),
]
STRING_RE = r'("(?:[^"\\]|\\.)*"|\'[^\']*\')'


def _decode_string(token):
    if token.startswith('"'):
        return json.loads(token)
    return token[1:-1]


def parse_tasks(text):
    tasks = {}
    in_tasks = False
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("[") and stripped.endswith("]"):
            in_tasks = stripped == "[tasks]"
            continue
        if not in_tasks or not stripped or stripped.startswith("#"):
            continue
        match = re.match(r"^([A-Za-z0-9_-]+)\s*=\s*(.+)$", stripped)
        if not match:
            continue
        name, raw = match.group(1), match.group(2).strip()
        if raw.startswith("{"):
            cmd_match = re.search(r"\bcmd\s*=\s*" + STRING_RE, raw)
            if not cmd_match:
                continue
            command = _decode_string(cmd_match.group(1))
        else:
            cmd_match = re.match(STRING_RE, raw)
            if not cmd_match:
                continue
            command = _decode_string(cmd_match.group(1))
        tasks[name] = command
    return tasks


def load_tasks(root):
    path = os.path.join(root, "pixi.toml")
    if not os.path.isfile(path):
        return {}
    try:
        with open(path, encoding="utf-8") as handle:
            return parse_tasks(handle.read())
    except OSError:
        return {}


def extract_reason(stdout, stderr):
    for text in (stdout, stderr):
        if not text:
            continue
        candidates = [text.strip()]
        start = text.find("{")
        end = text.rfind("}")
        if start != -1 and end > start:
            candidates.append(text[start:end + 1])
        for candidate in candidates:
            try:
                payload = json.loads(candidate)
            except ValueError:
                continue
            if not isinstance(payload, dict):
                continue
            reason = payload.get("reason")
            if isinstance(reason, str) and reason.strip():
                return reason.strip()
            reasons = payload.get("reasons")
            if isinstance(reasons, list) and reasons:
                return ",".join(str(item) for item in reasons)
    return ""


def _envelope(name, command, exit_code, status, reason):
    return {
        "name": name,
        "command": command,
        "exit_code": exit_code,
        "status": status,
        "reason": reason,
    }


def run_suite(root, tasks, display_name, task_name, extra_args):
    if task_name not in tasks:
        return _envelope(display_name, "", 127, "blocked",
                         "MISSING_SUITE: %s" % task_name)
    base = tasks[task_name]
    if not base.strip():
        return _envelope(display_name, base, 127, "blocked",
                         "MISSING_COMMAND: %s" % task_name)
    command = base
    if extra_args:
        command = base + " " + " ".join(shlex.quote(arg) for arg in extra_args)
    try:
        proc = subprocess.run(
            ["/bin/bash", "-c", command],
            cwd=root, env=dict(os.environ), capture_output=True, text=True,
            timeout=SUITE_TIMEOUT_SECONDS,
        )
    except OSError as exc:
        return _envelope(display_name, command, 127, "blocked",
                         "MISSING_COMMAND: %s (%s)" % (task_name, exc))
    except subprocess.TimeoutExpired:
        return _envelope(display_name, command, 124, "fail", "TIMEOUT")
    if proc.returncode == 0:
        return _envelope(display_name, command, 0, "pass", "ok")
    reason = extract_reason(proc.stdout, proc.stderr)
    if proc.returncode == 127:
        return _envelope(display_name, command, 127, "blocked",
                         reason or "MISSING_COMMAND: %s" % task_name)
    if proc.returncode == 3:
        return _envelope(display_name, command, 3, "blocked",
                         reason or "BLOCKED_EXIT_3")
    return _envelope(display_name, command, proc.returncode, "fail",
                     reason or "EXIT_CODE_%d" % proc.returncode)


def main(argv=None):
    parser = argparse.ArgumentParser(description="MVP release-gate composition")
    parser.add_argument("--root", default=ROOT)
    args = parser.parse_args(argv)
    root = os.path.abspath(args.root)
    tasks = load_tasks(root)
    results = [
        run_suite(root, tasks, display, task, extra)
        for display, task, extra in SUITES
    ]
    statuses = [item["status"] for item in results]
    if "fail" in statuses:
        overall, exit_code = "fail", 1
    elif "blocked" in statuses:
        overall, exit_code = "blocked", 3
    else:
        overall, exit_code = "pass", 0
    payload = {
        "schema_version": SCHEMA_VERSION,
        "status": overall,
        "exit_code": exit_code,
        "results": results,
    }
    print(json.dumps(payload, indent=2, sort_keys=True))
    return exit_code


if __name__ == "__main__":
    sys.exit(main())
