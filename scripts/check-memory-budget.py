#!/usr/bin/env python3
"""GATE-MEMORY-BUDGET: the resident context stays under the ruled cap.

Counted set (card F1-A / F1b): the `.opencode/opencode.json` `instructions` list
only. Root `AGENTS.md` is auto-injected too, but it has its own `HUB_LIMIT` gate,
so it is printed here as information and never drives the verdict.
`.agents/AGENTS.md` is not injected and is not counted.

Cap: 18 000 tokens hard, 17 000 warn, estimated as chars/4 (the same metric the
plan's baselines were measured with).

Zero counted files is a guard violation (exit 2), never a pass.

usage: python3 scripts/check-memory-budget.py
exit: 0 clean, 1 findings, 2 guard
"""

import json
import os
import sys

import agent_common as ac

PREFIX = "GATE-MEMORY-BUDGET"
OPENCODE = os.path.join(ac.ROOT, ".opencode", "opencode.json")
RESIDENT_HARD = 18000  # tokens (chars/4), ruled F1-A
RESIDENT_WARN = 17000


def token_estimate(path):
    with open(path, encoding="utf-8") as handle:
        return len(handle.read()) / 4.0


def main():
    if not os.path.isfile(OPENCODE):
        print("%s ✗ %s missing" % (PREFIX, os.path.relpath(OPENCODE, ac.ROOT)))
        return ac.EXIT_GUARD
    with open(OPENCODE, encoding="utf-8") as handle:
        refs = json.load(handle).get("instructions") or []
    if not refs:
        print("%s ✗ instruction list is empty (nothing to measure -- not a pass)" % PREFIX)
        return ac.EXIT_GUARD

    rows = []
    for ref in refs:
        path = os.path.join(ac.ROOT, ref)
        if not os.path.isfile(path):
            print("%s ✗ listed instruction file is missing: %s" % (PREFIX, ref))
            return ac.EXIT_FINDINGS
        rows.append((token_estimate(path), ref))
    rows.sort(reverse=True)
    total = sum(tok for tok, _ref in rows)
    for tok, ref in rows:
        print("  %7.0f tok  %s" % (tok, ref))
    hub = os.path.join(ac.ROOT, "AGENTS.md")
    hub_note = ""
    if os.path.isfile(hub):
        hub_note = " (+ root AGENTS.md %.0f tok, info only -- HUB_LIMIT governs it)" % token_estimate(hub)
    print("%s total %.0f tok over %d file(s)%s" % (PREFIX, total, len(rows), hub_note))

    if total > RESIDENT_HARD:
        print("%s ✗ %.0f > %d hard cap (move content on demand, do not raise the cap)"
              % (PREFIX, total, RESIDENT_HARD))
        return ac.EXIT_FINDINGS
    if total > RESIDENT_WARN:
        print("%s ! %.0f > %d warn (headroom nearly gone)" % (PREFIX, total, RESIDENT_WARN))
    print("%s ✓ %.0f <= %d" % (PREFIX, total, RESIDENT_HARD))
    return ac.EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
