#!/usr/bin/env python3
"""Evidence paths must live under tracked docs/plans/<slug>/evidence/ (Phase 0 Task 0.5)."""
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PATTERN = re.compile(r"^docs/plans/[a-z0-9][a-z0-9-]*/evidence/[A-Za-z0-9._/-]+$")


def validate(rel, root=ROOT):
    if not isinstance(rel, str) or not rel:
        raise ValueError("empty path")
    if rel.startswith("/") or "\\" in rel or "\x00" in rel:
        raise ValueError("must be a relative POSIX path")
    parts = rel.split("/")
    if any(part in ("", ".", "..") for part in parts):
        raise ValueError("path segments . / .. / empty are forbidden")
    if not PATTERN.match(rel):
        raise ValueError("must match docs/plans/<slug>/evidence/<file> (active plans only)")
    proc = subprocess.run(["git", "-C", root, "check-ignore", "-q", "--no-index", rel],
                          stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    if proc.returncode == 0:
        raise ValueError("path is gitignored")
    return rel


def main(argv):
    if len(argv) != 2:
        print("usage: evidence_paths.py <relative-evidence-path>", file=sys.stderr)
        return 2
    try:
        validate(argv[1])
    except ValueError as exc:
        print(f"evidence-path rejected: {exc}: {argv[1]}", file=sys.stderr)
        return 1
    print(f"evidence-path ok: {argv[1]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
