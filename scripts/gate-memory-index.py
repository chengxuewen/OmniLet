#!/usr/bin/env python3
"""GATE-MEMORY-INDEX: active ledgers over 100 KiB carry a matching index block.

An active ledger (decisions.md / pitfalls.md) larger than 100 KiB must contain:
    <!-- BEGIN:memory-index ... -->
    ... data rows ...
    <!-- END:memory-index -->
whose data row count equals the number of `## ` headings in that ledger.
Archived files are exempt.

usage: python3 scripts/gate-memory-index.py [--root <dir>]
exit: 0 clean, 1 findings, 2 guard, 3 internal error
"""
import argparse
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
INDEX_BYTES = 100 * 1024
LEDGERS = ("decisions.md", "pitfalls.md")
HEADING = re.compile(r"(?m)^## ")
ID_TOKEN = re.compile(r"\b(?:D\d+|PIT-\d+)\b")
BLOCK = re.compile(
    r"<!--\s*BEGIN:memory-index\b[^>]*-->(.*?)<!--\s*END:memory-index\s*-->", re.S)
OPEN = re.compile(r"<!--\s*BEGIN:memory-index\b")
SEPARATOR = re.compile(r"^\s*\|[\s:|-]+\|\s*$")


def count_rows(block):
    lines = [line.strip() for line in block.splitlines() if line.strip()]
    table = [line for line in lines if line.startswith("|")]
    if table:
        data = [line for line in table if not SEPARATOR.match(line)]
        if data and not ID_TOKEN.search(data[0]):
            data = data[1:]
        return len(data)
    return len(lines)


def main(argv):
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=ROOT)
    args = parser.parse_args(argv[1:])
    root = os.path.abspath(args.root)
    mem = os.path.join(root, ".agents", "memorys")
    findings = []
    checked = 0
    for name in LEDGERS:
        path = os.path.join(mem, name)
        if not os.path.isfile(path):
            continue
        checked += 1
        rel = os.path.relpath(path, root)
        with open(path, encoding="utf-8", errors="ignore") as handle:
            text = handle.read()
        if len(text.encode("utf-8")) <= INDEX_BYTES:
            continue
        headings = len(HEADING.findall(text))
        blocks = BLOCK.findall(text)
        if not blocks:
            if OPEN.search(text):
                findings.append("%s: malformed memory-index block (missing END marker)" % rel)
            else:
                findings.append("%s: %d bytes > %d KiB and no memory-index block"
                                % (rel, len(text.encode("utf-8")), INDEX_BYTES // 1024))
            continue
        rows = sum(count_rows(block) for block in blocks)
        if rows != headings:
            findings.append("%s: index row count %d != %d heading(s)"
                            % (rel, rows, headings))
    if not checked:
        print("GATE-MEMORY-INDEX ✗ no active ledgers under %s (guard)" % mem)
        return 2
    if findings:
        print("\n".join(findings))
        print("GATE-MEMORY-INDEX ✗ %d finding(s)" % len(findings))
        return 1
    print("GATE-MEMORY-INDEX ✓ %d active ledger(s) checked" % checked)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except Exception as exc:  # noqa: BLE001 - exit-code contract
        print("GATE-MEMORY-INDEX ✗ internal error: %s" % exc, file=sys.stderr)
        sys.exit(3)
