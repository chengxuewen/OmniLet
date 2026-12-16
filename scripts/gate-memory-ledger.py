#!/usr/bin/env python3
"""GATE-MEMORY-LEDGER: active memory ledgers stay within their rotation thresholds.

Thresholds come from scripts/memory-rotate.py LIMITS (single source):
decisions 60,000 chars, pitfalls 40,000 chars. Archived files are exempt.

usage: python3 scripts/gate-memory-ledger.py [--root <dir>]
exit: 0 clean, 1 findings, 2 guard, 3 internal error
"""
import argparse
import importlib.util
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))


def load_limits():
    spec = importlib.util.spec_from_file_location(
        "memory_rotate", os.path.join(SCRIPT_DIR, "memory-rotate.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod.LIMITS


def main(argv):
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=ROOT)
    args = parser.parse_args(argv[1:])
    root = os.path.abspath(args.root)
    limits = load_limits()
    mem = os.path.join(root, ".agents", "memorys")
    findings = []
    rows = []
    present = 0
    for ledger, limit in sorted(limits.items()):
        path = os.path.join(mem, ledger + ".md")
        if not os.path.isfile(path):
            continue
        present += 1
        rel = os.path.relpath(path, root)
        with open(path, encoding="utf-8", errors="ignore") as handle:
            size = len(handle.read())
        rows.append((rel, size, limit))
        if size > limit:
            findings.append("%s: %d chars > %d limit (+%d)" % (rel, size, limit, size - limit))
    if not present:
        print("GATE-MEMORY-LEDGER ✗ no active ledgers under %s (guard)" % mem)
        return 2
    if findings:
        print("\n".join(findings))
        print("GATE-MEMORY-LEDGER ✗ %d over-limit ledger(s)" % len(findings))
        return 1
    print("GATE-MEMORY-LEDGER ✓ " + "; ".join("%s %d <= %d" % row for row in rows))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except Exception as exc:  # noqa: BLE001 - exit-code contract
        print("GATE-MEMORY-LEDGER ✗ internal error: %s" % exc, file=sys.stderr)
        sys.exit(3)
