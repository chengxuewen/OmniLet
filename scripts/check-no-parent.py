#!/usr/bin/env python3
"""GATE-NO-PARENT: our agent layer carries no machine-specific host paths.

Upstream's rule (card 7 / T3.3) forbids a *submodule's* agent layer from naming its
parent workspace. Here we are the parent, so the same hazard takes its real shape:
an absolute path from the author's machine (`/home/<user>/...`, `C:\\...`) leaks a
local layout into a repo-tracked rule, and breaks the moment someone else clones.

Deliberate allowances (each is a declared relationship, not a leak):
  * `PolyOrch/...` — a declared submodule, described by `.agents/shell/entry.md`;
  * `.refinfo/...` — read-only research trees, cited as provenance.

usage: python3 scripts/check-no-parent.py
exit: 0 clean, 1 findings, 2 guard
"""

import os
import re
import sys

import agent_common as ac

PREFIX = "GATE-NO-PARENT"
ROOTS = [".agents/rules", ".agents/skills", ".agents/shell", ".agents/agents", ".agents/teams"]
ABSOLUTE = re.compile(r"(?:/home/[A-Za-z0-9._-]+|/Users/[A-Za-z0-9._-]+|[A-Za-z]:\\\\Users\\\\)")


def main():
    scanned = 0
    findings = []
    for root in ROOTS:
        base = os.path.join(ac.ROOT, root)
        if not os.path.isdir(base):
            continue
        for dirpath, _dirnames, filenames in os.walk(base):
            for name in sorted(filenames):
                if not name.endswith(".md"):
                    continue
                path = os.path.join(dirpath, name)
                rel = os.path.relpath(path, ac.ROOT)
                with open(path, encoding="utf-8", errors="ignore") as handle:
                    for lineno, line in enumerate(handle, 1):
                        scanned += 1
                        hit = ABSOLUTE.search(line)
                        if hit:
                            findings.append("%s:%d leaks host path %r"
                                            % (rel, lineno, hit.group(0)))
    if scanned == 0:
        print("%s ✗ zero lines scanned (gate would be vacuous)" % PREFIX)
        return ac.EXIT_GUARD
    for finding in findings:
        print("%s ✗ %s" % (PREFIX, finding))
    if findings:
        return ac.EXIT_FINDINGS
    print("%s ✓ %d line(s), no machine-specific paths in the agent layer" % (PREFIX, scanned))
    return ac.EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
