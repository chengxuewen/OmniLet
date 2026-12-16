#!/usr/bin/env python3
"""GATE-CITATIONS: every C/D/PIT token in the live corpus resolves.

Corpus: tracked files under docs/ (excluding docs/plans/<slug>/** records, keeping
docs/plans/README.md), scripts/, crates/, compiler/, .opencode/, and root
*.md/*.toml/*.json. Skips generated/ignored trees and memory-ledger self-references.
Resolution: memory headings (active + archived) plus scripts/rule-ref-allowlist.txt.
No silent regex exceptions: non-citation tokens belong in the allowlist with a
justified source comment.

usage: python3 scripts/gate-citations.py [--root <dir>]
exit: 0 clean, 1 findings, 2 guard, 3 internal error
"""
import argparse
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REF = re.compile(r"(?<![A-Za-z0-9])(?:C\d+|D\d+|PIT-\d+)(?![A-Za-z0-9])")
MEMORY_FILES = {
    "conventions": (".agents/memorys/conventions.md", re.compile(r"^#{2,3}\s+(C\d+)\b")),
    "decisions": (".agents/memorys/decisions.md", re.compile(r"^#{2,3}\s+(D\d+)\b")),
    "pitfalls": (".agents/memorys/pitfalls.md", re.compile(r"^#{2,3}\s+(PIT-\d+)\b")),
    "decisions-archived": (".agents/memorys/decisions-archived.md", re.compile(r"^#{2,3}\s+(D\d+)\b")),
    "pitfalls-archived": (".agents/memorys/pitfalls-archived.md", re.compile(r"^#{2,3}\s+(PIT-\d+)\b")),
}
ALLOWLIST = "scripts/rule-ref-allowlist.txt"
SKIP_PREFIXES = (
    ".refinfo/", ".pixi/", "PolyOrch/", "node_modules/", "target/", "build/",
    ".git/", ".sisyphus/", ".omo/", ".superpowers/", ".agents/memorys/",
)
SCAN_PREFIXES = ("docs/", "scripts/", "crates/", "compiler/", ".opencode/")
ROOT_EXTS = (".md", ".toml", ".json")


def local_ids(root):
    ids = set()
    for _kind, (rel, heading) in MEMORY_FILES.items():
        path = os.path.join(root, rel)
        if not os.path.isfile(path):
            continue
        with open(path, encoding="utf-8", errors="ignore") as handle:
            for line in handle:
                match = heading.match(line)
                if match:
                    ids.add(match.group(1))
    return ids


def allow_ids(root):
    ids = set()
    path = os.path.join(root, ALLOWLIST)
    if not os.path.isfile(path):
        return ids
    with open(path, encoding="utf-8", errors="ignore") as handle:
        for line in handle:
            token = line.split("#", 1)[0].strip()
            if token:
                ids.add(token.split()[0])
    return ids


def in_scope(path):
    if path.startswith(SKIP_PREFIXES):
        return False
    if path.startswith("docs/"):
        if path.startswith("docs/plans/") and path != "docs/plans/README.md":
            return False
        return True
    if path.startswith(SCAN_PREFIXES):
        return True
    return "/" not in path and path.endswith(ROOT_EXTS)


def tracked_files(root):
    try:
        out = subprocess.check_output(["git", "-C", root, "ls-files"], text=True)
    except (OSError, subprocess.CalledProcessError):
        return None
    return out.splitlines()


def scan(root, local, allow):
    files = tracked_files(root)
    if files is None:
        return None
    findings = []
    scanned = 0
    for rel in files:
        if not in_scope(rel):
            continue
        path = os.path.join(root, rel)
        if not os.path.isfile(path):
            continue
        try:
            with open(path, encoding="utf-8", errors="ignore") as handle:
                text = handle.read()
        except OSError:
            continue
        if "\x00" in text:
            continue
        scanned += 1
        for lineno, line in enumerate(text.splitlines(), 1):
            for match in REF.finditer(line):
                ref = match.group(0)
                if ref in local or ref in allow:
                    continue
                findings.append("%s:%d: %s" % (rel, lineno, ref))
    return findings, scanned


def main(argv):
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=ROOT)
    args = parser.parse_args(argv[1:])
    root = os.path.abspath(args.root)
    local = local_ids(root)
    if not local:
        print("GATE-CITATIONS ✗ no local memory ids under %s (ledger missing -- not a pass)" % root)
        return 2
    allow = allow_ids(root)
    result = scan(root, local, allow)
    if result is None:
        print("GATE-CITATIONS ✗ not a git work tree: %s" % root)
        return 2
    findings, scanned = result
    if findings:
        print("\n".join(findings))
        print("GATE-CITATIONS ✗ %d unresolved citation(s) across %d file(s)"
              % (len(findings), scanned))
        return 1
    print("GATE-CITATIONS ✓ %d file(s) scanned (%d local ids, %d allowlisted)"
          % (scanned, len(local), len(allow)))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except Exception as exc:  # noqa: BLE001 - exit-code contract, not a lint rule
        print("GATE-CITATIONS ✗ internal error: %s" % exc, file=sys.stderr)
        sys.exit(3)
