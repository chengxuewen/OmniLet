#!/usr/bin/env python3
"""Drift report: what this repo's agent layer and the PolyOrch submodule's share.

Decision (card 7-A): we do **not** inherit the submodule's `.agents/` — ours is
the richer layer and inheritance would be a content regression. The two layers
are allowed to diverge; what must never happen is a silent assumption that a
file is identical when it is not.

So this is a REPORT, not a gate: it never exits non-zero, it is not a `ci`
member (a `gate-*` name would make `ci-all` discover it and change the roster),
and it is surfaced by `agent-links.py status`.

usage: python3 scripts/drift-report.py
"""

import hashlib
import os
import sys

import agent_common as ac

SUB = os.path.join(ac.ROOT, "PolyOrch", ".agents")


SKIP_PREFIXES = ("memorys/",)  # per-repo ledgers are supposed to differ


def walk(root):
    """relative path -> sha256 for every file under root (stable order).

    `memorys/` is skipped: both repos keep their own ledgers, so counting them
    as "drift" would bury the file classes that actually matter (rules, skills).
    """
    out = {}
    if not os.path.isdir(root):
        return out
    for dirpath, _dirnames, filenames in os.walk(root):
        for name in filenames:
            full = os.path.join(dirpath, name)
            rel = os.path.relpath(full, root)
            if rel.startswith(SKIP_PREFIXES):
                continue
            with open(full, "rb") as handle:
                out[rel] = hashlib.sha256(handle.read()).hexdigest()
    return out


def main():
    ours = walk(os.path.join(ac.ROOT, ".agents"))
    theirs = walk(SUB)
    if not theirs:
        print("DRIFT: %s absent (submodule not initialised) -- nothing to compare" % SUB)
        return 0
    shared = sorted(set(ours) & set(theirs))
    same = [p for p in shared if ours[p] == theirs[p]]
    differ = [p for p in shared if ours[p] != theirs[p]]
    only_ours = sorted(set(ours) - set(theirs))
    print("DRIFT REPORT (informational; the two layers are allowed to diverge)")
    print("  shared %d | identical %d | differs %d | ours-only %d"
          % (len(shared), len(same), len(differ), len(only_ours)))
    for path in differ:
        print("  differs  %s" % path)
    for path in only_ours:
        print("  ours-only %s" % path)
    if not differ:
        print("  no shared file differs")
    return 0


if __name__ == "__main__":
    sys.exit(main())
