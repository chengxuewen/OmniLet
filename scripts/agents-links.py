#!/usr/bin/env python3
"""Agents layer: render `.agents/agents/*.md` to each host's agents face.

Single source: `.agents/agents/<role>.md` (frontmatter + body). A host declares
`agents_source` / `agents_target` and an `agents` surface in scripts/agent-targets.json;
this layer copies each role there with a generated banner so a reader knows it is a
projection. `README.md` is not a role and is never rendered.

Exit codes match the other layers: 0 clean/actions applied, 1 findings, 2 guard.
"""

import os
import shutil
import sys

import agent_common as ac

PREFIX = "GATE-AGENTS-LINKS"
SKIP = {"README"}
BANNER = ("<!-- generated from .agents/agents/%s — edit that file, then pixi run agent-sync -->\n")


def roles(root):
    src = os.path.join(root, ".agents", "agents")
    if not os.path.isdir(src):
        return src, []
    return src, sorted(f for f in os.listdir(src) if f.endswith(".md") and f[:-3] not in SKIP)


def run(command, targets, cfg, dry_run):
    del cfg
    src, names = roles(ac.ROOT)
    if not names:
        print("%s ✗ no role files under .agents/agents (nothing to project -- not a pass)" % PREFIX)
        return ac.EXIT_GUARD

    hosts = [t for t in targets if t.get("enabled") and t.get("agents_target")
             and "agents" in (t.get("surfaces") or [])]
    if not hosts:
        print("%s ! no host declares an agents face (nothing projected)" % PREFIX)
        return ac.EXIT_OK

    worst = ac.EXIT_OK
    for host in hosts:
        target_rel = host["agents_target"].rstrip("/")
        target_dir = os.path.join(ac.ROOT, target_rel)
        if command == "list":
            print("%-34s -> %s (%d role(s))" % ("agents", target_rel, len(names)))
            continue
        reasons = ac.guard_reasons(target_dir, os.path.realpath(src))
        if reasons:
            print("%s ✗ guard %s: %s" % (PREFIX, target_rel, "; ".join(reasons)))
            return ac.EXIT_GUARD

        expected = set(names)
        if command == "check":
            if not os.path.isdir(target_dir):
                print("%s ✗ %s missing (run: pixi run agent-sync)" % (PREFIX, target_rel))
                worst = max(worst, ac.EXIT_FINDINGS)
                continue
            present = set(f for f in os.listdir(target_dir) if f.endswith(".md"))
            for name in sorted(expected - present):
                print("%s ✗ %s missing role %s" % (PREFIX, target_rel, name))
                worst = max(worst, ac.EXIT_FINDINGS)
            for name in sorted(present - expected):
                print("%s ✗ %s has unexpected %s" % (PREFIX, target_rel, name))
                worst = max(worst, ac.EXIT_FINDINGS)
            for name in sorted(expected & present):
                want = open(os.path.join(src, name), encoding="utf-8").read()
                got = open(os.path.join(target_dir, name), encoding="utf-8").read()
                want_rendered = render(name, want)
                if got != want_rendered:
                    print("%s ✗ %s/%s drifted from its source" % (PREFIX, target_rel, name))
                    worst = max(worst, ac.EXIT_FINDINGS)
            continue

        # sync
        os.makedirs(target_dir, exist_ok=True)
        changed = 0
        for name in names:
            text = render(name, open(os.path.join(src, name), encoding="utf-8").read())
            dest = os.path.join(target_dir, name)
            old = open(dest, encoding="utf-8").read() if os.path.isfile(dest) else None
            if old == text:
                continue
            changed += 1
            if not dry_run:
                with open(dest, "w", encoding="utf-8") as handle:
                    handle.write(text)
        for name in sorted(set(f for f in os.listdir(target_dir) if f.endswith(".md")) - expected):
            print("%s ✗ %s/%s is not a role (remove it by hand)" % (PREFIX, target_rel, name))
            worst = max(worst, ac.EXIT_FINDINGS)
        print("%s ✓ %s (%d role(s), %d updated)" % (PREFIX, target_rel, len(names), changed))

    if command == "check" and worst == ac.EXIT_OK:
        print("%s ✓ agents faces match their sources" % PREFIX)
    return worst


def render(name, text):
    return BANNER % name + text


if __name__ == "__main__":
    sys.exit(run("check", [], {}, False))
