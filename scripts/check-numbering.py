#!/usr/bin/env python3
"""GATE-NUMBERING: registry ids are continuous, unique, and voids are registered.

Card 4 + F5-B. Continuity is judged over the **union of a ledger and its
`*-archived.md` file**: rotation moves the oldest block out, and the active file
then legally starts at a higher number — a gate that only reads the active file
would red on its own success.

Rules:
  1. inside each registry (D / C / PIT), every number from 1 to the highest must
     exist as an entry or as a registered void line;
  2. an id must not exist twice across the active file and its archive
     (a half-moved entry is the real hazard, and it also mirrors `memory-aggregate`'s
     duplicate check on the active file);
  3. voids must be recognisable: a heading line containing "intentional void".

usage: python3 scripts/check-numbering.py
exit: 0 clean, 1 findings, 2 guard
"""

import os
import re
import sys

import agent_common as ac

PREFIX = "GATE-NUMBERING"
MEM = os.path.join(ac.ROOT, ".agents", "memorys")
REGISTRIES = {
    "D": ("decisions.md", "decisions-archived.md", re.compile(r"^#{2,3}\s+(D\d+)\b")),
    "C": ("conventions.md", None, re.compile(r"^#{2,3}\s+(C\d+)\b")),
    "PIT": ("pitfalls.md", "pitfalls-archived.md", re.compile(r"^#{2,3}\s+(PIT-\d+)\b")),
}


def scan(path, pattern):
    ids = []
    voids = set()
    if not os.path.isfile(path):
        return ids, voids
    with open(path, encoding="utf-8", errors="ignore") as handle:
        for line in handle:
            m = pattern.match(line)
            if not m:
                continue
            ids.append(m.group(1))
            if "intentional void" in line.lower():
                voids.add(m.group(1))
    return ids, voids


def main():
    worst = ac.EXIT_OK
    total = 0
    for kind, (active, archive, pattern) in REGISTRIES.items():
        active_path = os.path.join(MEM, active)
        if not os.path.isfile(active_path):
            print("%s ✗ %s missing" % (PREFIX, active))
            worst = ac.EXIT_FINDINGS
            continue
        ids, voids = scan(active_path, pattern)
        if archive:
            archived_ids, archived_voids = scan(os.path.join(MEM, archive), pattern)
            both = set(ids) & set(archived_ids)
            if both:
                print("%s ✗ %s appears in both %s and %s (half-moved entry)"
                      % (PREFIX, sorted(both)[0], active, archive))
                worst = ac.EXIT_FINDINGS
            ids.extend(archived_ids)
            voids |= archived_voids
        if not ids:
            print("%s ✗ no %s entries found (nothing to check -- not a pass)" % (PREFIX, kind))
            return ac.EXIT_GUARD
        total += len(ids)
        numbers = sorted({int(re.sub(r"\D", "", i)) for i in ids})
        missing = [n for n in range(1, numbers[-1] + 1) if n not in numbers]
        if missing:
            print("%s ✗ %s gap(s) with no entry and no registered void: %s"
                  % (PREFIX, kind, ", ".join("%s%d" % (kind, n) for n in missing[:12])))
            worst = ac.EXIT_FINDINGS
        print("  %-4s %2d id(s), max %s%d, %d void(s)"
              % (kind, len(ids), kind, numbers[-1], len(voids)))
    if worst == ac.EXIT_OK:
        print("%s ✓ %d ids continuous across %d registries (archives included)"
              % (PREFIX, total, len(REGISTRIES)))
    return worst


if __name__ == "__main__":
    sys.exit(main())
