#!/usr/bin/env python3
"""GATE-RULING-EVIDENCE: coverage/test claims in recent decisions name evidence.

Scans decision entries from D34 onward (active and archived ledgers). A sentence
claiming coverage/testing (`covered by`, `tested by`, `verified by`, etc.) must
carry a backticked name, a test command, or a script/test path in the same sentence.

usage: python3 scripts/gate-ruling-evidence.py [--root <dir>] [--self-test]
exit: 0 clean, 1 findings, 2 guard, 3 internal error
"""
import argparse
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
APPLIES_FROM = 34
HEADING = re.compile(r"^##\s+(D\d+)\b")
CLAIM = re.compile(
    r"(?i)\b(?:covered by|stays covered|remains covered|is tested|are tested|"
    r"tested by|verified by|proven by|is checked by|are checked by)\b"
)
EVIDENCE = re.compile(
    r"`[^`]+`"
    r"|\b(?:pixi run|python3|cargo|pnpm|node|bash|npm)\s+\S+"
    r"|\b[\w.-]+/[\w./-]+\.(?:py|sh|mjs|js|ts|rs|toml|md)\b"
    r"|\btest_[\w-]+\.py\b"
)
LEDGERS = (".agents/memorys/decisions.md", ".agents/memorys/decisions-archived.md")


def decision_number(token):
    return int(token[1:])


def sentences(line):
    return [part for part in re.split(r"(?<=[.!?])\s+", line.strip()) if part]


def check_text(rel, text):
    findings = []
    entries = 0
    current = None
    for lineno, line in enumerate(text.splitlines(), 1):
        match = HEADING.match(line)
        if match:
            number = decision_number(match.group(1))
            current = match.group(1) if number >= APPLIES_FROM else None
            if current:
                entries += 1
            continue
        if not current:
            continue
        for sentence in sentences(line):
            if not CLAIM.search(sentence):
                continue
            if EVIDENCE.search(sentence):
                continue
            findings.append("%s:%d: %s: unnamed claim: %s" % (rel, lineno, current, sentence[:140]))
    return findings, entries


def self_test():
    red_root = "## D34: planted\n- This is covered by the tests.\n"
    green_root = "## D34: planted\n- Covered by `scripts/test_x.py`.\n"
    red_findings, red_entries = check_text("fixture", red_root)
    green_findings, green_entries = check_text("fixture", green_root)
    ok = bool(red_entries and red_findings) and bool(green_entries and not green_findings)
    print("GATE-RULING-EVIDENCE %s self-test (planted unnamed claim red, planted named claim green)"
          % ("✓" if ok else "✗"))
    return ok


def main(argv):
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=ROOT)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv[1:])
    if args.self_test:
        return 0 if self_test() else 1
    if not self_test():
        return 2
    root = os.path.abspath(args.root)
    findings = []
    entries = 0
    for rel in LEDGERS:
        path = os.path.join(root, rel)
        if not os.path.isfile(path):
            continue
        with open(path, encoding="utf-8", errors="ignore") as handle:
            file_findings, file_entries = check_text(rel, handle.read())
        findings.extend(file_findings)
        entries += file_entries
    if not entries:
        print("GATE-RULING-EVIDENCE ✗ no decision entries from D%d onward found (guard)" % APPLIES_FROM)
        return 2
    if findings:
        print("\n".join(findings))
        print("GATE-RULING-EVIDENCE ✗ %d unnamed claim(s) across %d entry/entries"
              % (len(findings), entries))
        return 1
    print("GATE-RULING-EVIDENCE ✓ %d entry/entries from D%d onward carry evidence"
          % (entries, APPLIES_FROM))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except Exception as exc:  # noqa: BLE001 - exit-code contract
        print("GATE-RULING-EVIDENCE ✗ internal error: %s" % exc, file=sys.stderr)
        sys.exit(3)
