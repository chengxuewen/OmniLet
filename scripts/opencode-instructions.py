#!/usr/bin/env python3
"""Existence check for the opencode `instructions` list (D23 ruling 12-A).

The instructions list in .opencode/opencode.json stays HAND-WRITTEN (no
generator exists in any blueprint -- adjudicated), but a hand-written list
rotting against a renamed/deleted file is exactly the silent drift this
family exists to catch. This layer is check-only: `sync` re-runs the same
check (there is nothing to materialize -- 12-A).

Exit: 0 all referenced files exist, 1 any missing.
"""

import json
import os

import agent_common as ac

PREFIX = "GATE-INSTRUCTIONS"


def run(command, targets, cfg, dry_run):
    del dry_run  # no materialization exists for this layer (12-A)
    if command == "list":
        print("%s: opencode instructions existence (hand-written list, existence-checked)" % PREFIX)
        return ac.EXIT_OK
    worst = ac.EXIT_OK
    matched = 0
    for target in targets:
        if not target.get("enabled") or not target.get("opencode_file"):
            continue
        matched += 1
        path = os.path.join(ac.ROOT, target["opencode_file"])
        if not os.path.isfile(path):
            print("%s ✗ %s missing entirely" % (PREFIX, target["opencode_file"]))
            worst = ac.EXIT_FINDINGS
            continue
        with open(path, encoding="utf-8") as handle:
            doc = json.load(handle)
        refs = doc.get("instructions") or []
        missing = [r for r in refs if not os.path.isfile(os.path.join(ac.ROOT, r))]
        if missing:
            for ref in missing:
                print("%s ✗ %s references missing file: %s" % (PREFIX, target["opencode_file"], ref))
            worst = ac.EXIT_FINDINGS
    if matched == 0:
        print("%s ✗ no enabled host declares an opencode_file (declaration drift)" % PREFIX)
        return ac.EXIT_GUARD
    if worst == ac.EXIT_OK:
        print("%s ✓ all referenced instruction files exist" % PREFIX)
    return worst
