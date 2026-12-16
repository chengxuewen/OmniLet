#!/usr/bin/env python3
"""Mechanical 2D governance report: one row per nine governance assets.

Runs each asset's mechanical gate command and prints a markdown table with a
PASS/FAIL result. The script only collects proof; audits judge the judgment
column. Exits 1 if any row fails.

usage: python3 scripts/report-2d.py
exit: 0 all rows PASS, 1 any FAIL
"""
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PYTHON = sys.executable


def build_rows():
    """[(asset, display command, [argv...])] for the nine governance assets."""
    return [
        ("roles", "python3 scripts/agent-lint.py",
         [[PYTHON, "scripts/agent-lint.py"]]),
        ("teams", "python3 scripts/check-quotas.py",
         [[PYTHON, "scripts/check-quotas.py"]]),
        ("skills", "python3 scripts/skill-lint.py",
         [[PYTHON, "scripts/skill-lint.py"]]),
        ("rules", "python3 scripts/rules-lint.py",
         [[PYTHON, "scripts/rules-lint.py"]]),
        ("constraints", "python3 scripts/agent-links.py check",
         [[PYTHON, "scripts/agent-links.py", "check"]]),
        ("config", "python3 scripts/agent-links.py check",
         [[PYTHON, "scripts/agent-links.py", "check"]]),
        ("scripts", "python3 scripts/scripts-lint.py",
         [[PYTHON, "scripts/scripts-lint.py"]]),
        ("MCP", "python3 scripts/gate-mcp.py",
         [[PYTHON, "scripts/gate-mcp.py"]]),
        ("memory", "python3 scripts/gate-memory-ledger.py && python3 scripts/gate-memory-index.py",
         [[PYTHON, "scripts/gate-memory-ledger.py"],
          [PYTHON, "scripts/gate-memory-index.py"]]),
    ]


def report(rows, cwd=ROOT):
    results = []
    for asset, display, commands in rows:
        ok = True
        for argv in commands:
            proc = subprocess.run(argv, cwd=cwd, stdout=subprocess.PIPE,
                                  stderr=subprocess.STDOUT, text=True)
            if proc.returncode != 0:
                ok = False
        results.append((asset, display, "PASS" if ok else "FAIL"))
    print("| Asset | Mechanical gate | Result |")
    print("|---|---|---|")
    for asset, display, result in results:
        print("| %s | `%s` | %s |" % (asset, display, result))
    print()
    print("Judgment column reminder: audits judge; this script only collects proof.")
    print("| Asset | Mechanical result | Judgment |")
    print("|---|---|---|")
    return 0 if all(result == "PASS" for _a, _d, result in results) else 1


def main():
    return report(build_rows())


if __name__ == "__main__":
    sys.exit(main())
