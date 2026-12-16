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


def rotate(ledger, apply, mem_dir=None, limit=None):
    mem = mem_dir or MEM
    active = os.path.join(mem, ledger + ".md")
    archive = os.path.join(mem, ledger + "-archived.md")
    if not os.path.isfile(active):
        print("%s ✗ %s missing (guard)" % (ledger, active))
        return ac.EXIT_GUARD
    limit = LIMITS[ledger] if limit is None else limit
    with open(active, encoding="utf-8") as handle:
        text = handle.read()
    if len(text) <= limit:
        print("%s: %d chars <= %d, nothing to rotate" % (ledger, len(text), limit))
        return 0

    marks = blocks(text, PATTERN[ledger])
    if not marks:
        print("%s ✗ no entries found (nothing to rotate -- not a pass)" % ledger)
        return ac.EXIT_GUARD
    preamble = text[:marks[0][1]]
    archived_existing = ""
    if os.path.isfile(archive):
        with open(archive, encoding="utf-8") as handle:
            archived_existing = handle.read()
    existing_ids = set(re.findall(r"(?m)^## ((?:D\d+|PIT-\d+))\b", archived_existing))

    today = ac.datetime.date.today().isoformat()

    def pointer_for(first_id, last_id):
        return ("> Entries %s..%s were moved to [%s-archived.md](%s-archived.md) on %s "
                "(threshold %d chars). Ids are unchanged and citations still resolve.\n\n"
                % (first_id, last_id, ledger, ledger, today, limit))

    cut_index = None
    pointer = ""
    for i, (_id, _start) in enumerate(marks):
        end = marks[i + 1][1] if i + 1 < len(marks) else len(text)
        candidate_pointer = pointer_for(marks[0][0], marks[i][0])
        remaining = len(preamble) + len(candidate_pointer) + (len(text) - end)
        if remaining <= limit:
            cut_index = i
            pointer = candidate_pointer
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

    cut_at = marks[cut_index + 1][1] if cut_index + 1 < len(marks) else len(text)
    moved = text[marks[0][1]:cut_at]
    new_active = preamble + pointer + text[cut_at:]
    if len(new_active) > limit:
        print("%s ✗ computed active %d > %d (guard)" % (ledger, len(new_active), limit))
        return ac.EXIT_GUARD
    header = ("# %s — archive\n\n> Rotation archive (card F5-B). Append-only; ids are never "
              "reused. Read here when the active ledger's pointer sends you.\n\n" % ledger)
    if archived_existing:
        if archived_existing.startswith("# ") and "\n\n" in archived_existing:
            body = archived_existing.split("\n\n", 1)[1]
        elif archived_existing.startswith("# "):
            body = ""
        else:
            body = archived_existing
        new_archive = header + (body.rstrip("\n") + "\n\n" if body.strip() else "") + moved
    else:
        new_archive = header + moved
    new_archive = new_archive.rstrip("\n") + "\n"

    print("%s: %d chars > %d; would move %s (%d chars) -> active %d (pre %d, post %d), archive %d"
          % (ledger, len(text), limit, ", ".join(move_ids), len(moved),
             len(new_active), len(text), len(new_active), len(new_archive)))
    if not apply:
        return ac.EXIT_FINDINGS
    active_ids = set(re.findall(r"(?m)^## ((?:D\d+|PIT-\d+))\b", new_active))
    archive_ids = set(re.findall(r"(?m)^## ((?:D\d+|PIT-\d+))\b", new_archive))
    assert len(moved) > 0 and new_active and new_archive
    assert len(new_active) <= limit
    assert not (set(move_ids) & active_ids)
    assert set(move_ids) <= archive_ids
    with open(archive, "w", encoding="utf-8") as handle:
        handle.write(new_archive)
    with open(active, "w", encoding="utf-8") as handle:
        handle.write(new_active)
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
