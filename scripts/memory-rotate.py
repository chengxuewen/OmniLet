#!/usr/bin/env python3
"""Memory rotation: move the oldest contiguous block of a ledger to its archive.

Why (card F5-B): both ledgers are append-only and grow forever. Rotating keeps
the active file readable while ids keep resolving — the archive is part of the
id space (`rule-ref-lint` reads it) and continuity is judged over the union
(`check-numbering`).

Safety model:
  * dry run by default — prints what it *would* move;
  * `--apply` writes only after every assertion passes (block boundaries found,
    nothing lost: pre/post character accounting is printed);
  * never renumbers, never edits an entry's body;
  * an archive already carrying an id blocks the move (half-moved state).

Thresholds (chars): decisions 60 000, pitfalls 40 000.

usage: python3 scripts/memory-rotate.py [--apply] [--ledger decisions|pitfalls]
exit: 0 nothing to do or done, 1 would rotate (dry run), 2 guard
"""

import os
import re
import sys

import agent_common as ac

MEM = os.path.join(ac.ROOT, ".agents", "memorys")
LIMITS = {"decisions": 60000, "pitfalls": 40000}
PATTERN = {"decisions": re.compile(r"^## (D\d+)\b"), "pitfalls": re.compile(r"^## (PIT-\d+)\b")}


def blocks(text, pattern):
    """[(id, start_offset)] for each `## <id>` heading, in file order."""
    out = []
    for m in re.finditer(r"(?m)^## .*$", text):
        hit = pattern.match(m.group(0))
        if hit:
            out.append((hit.group(1), m.start()))
    return out


def rotate(ledger, apply):
    active = os.path.join(MEM, ledger + ".md")
    archive = os.path.join(MEM, ledger + "-archived.md")
    text = open(active, encoding="utf-8").read()
    limit = LIMITS[ledger]
    if len(text) <= limit:
        print("%s: %d chars <= %d, nothing to rotate" % (ledger, len(text), limit))
        return 0

    marks = blocks(text, PATTERN[ledger])
    if not marks:
        print("%s ✗ no entries found (nothing to rotate -- not a pass)" % ledger)
        return ac.EXIT_GUARD
    preamble = text[:marks[0][1]]
    archived_existing = open(archive, encoding="utf-8").read() if os.path.isfile(archive) else ""
    existing_ids = set(re.findall(r"(?m)^## ((?:D|PIT)\d+)\b", archived_existing))

    cut_index = None
    for i, (_id, start) in enumerate(marks):
        end = marks[i + 1][1] if i + 1 < len(marks) else len(text)
        remaining = len(preamble) + (len(text) - end)
        if remaining <= limit:
            cut_index = i
            break
    if cut_index is None:
        print("%s ✗ even rotating every entry cannot reach %d chars" % (ledger, limit))
        return ac.EXIT_GUARD

    move_ids = [marks[i][0] for i in range(cut_index + 1)]
    clash = sorted(set(move_ids) & existing_ids)
    if clash:
        print("%s ✗ %s already in the archive (half-moved state; fix by hand)"
              % (ledger, ", ".join(clash)))
        return ac.EXIT_FINDINGS

    cut_at = marks[cut_index + 1][1]
    moved = text[marks[0][1]:cut_at]
    pointer = ("> Entries %s..%s were moved to [%s-archived.md](%s-archived.md) on %s "
               "(threshold %d chars). Ids are unchanged and citations still resolve.\n\n"
               % (move_ids[0], move_ids[-1], ledger, ledger,
                  ac.datetime.date.today().isoformat(), limit))
    new_active = preamble + pointer + text[cut_at:]
    header = ("# %s — archive\n\n> Rotation archive (card F5-B). Append-only; ids are never "
              "reused. Read here when the active ledger's pointer sends you.\n\n" % ledger)
    new_archive = (header + archived_existing.split("\n\n", 1)[-1].rstrip("\n") + "\n\n" + moved
                   if archived_existing else header + moved)
    new_archive = new_archive.rstrip("\n") + "\n"

    print("%s: %d chars > %d; would move %s (%d chars) -> %d active / %d archive"
          % (ledger, len(text), limit, ", ".join(move_ids), len(moved),
             len(new_active), len(new_archive)))
    if not apply:
        return ac.EXIT_FINDINGS
    assert len(moved) > 0 and new_active and new_archive
    open(archive, "w", encoding="utf-8").write(new_archive)
    open(active, "w", encoding="utf-8").write(new_active)
    print("%s: rotated (apply)" % ledger)
    return 0


def main(argv):
    apply = "--apply" in argv
    ledgers = [a.split("=", 1)[1] for a in argv if a.startswith("--ledger=")]
    targets = ledgers or list(LIMITS)
    worst = 0
    for ledger in targets:
        worst = max(worst, rotate(ledger, apply))
    return worst


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
