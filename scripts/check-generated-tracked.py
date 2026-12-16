#!/usr/bin/env python3
"""GATE-GENERATED: every generated projection is tracked XOR ignored (T0.4).

Why: the old `generated_tracked` list in the config had no reader and drifted
(one projection was both tracked and ignored; a list entry matched nothing).
The host declarations are now the single source, so this gate derives the
projection set from them and enforces the two failure modes:

  tracked AND ignored -> a later `git rm --cached` silently drops the file;
  neither             -> the path shows up as untracked noise after every sync.

An empty derived set is a guard violation (exit 2), never a pass: a renamed
key must not read green.

usage: python3 scripts/check-generated-tracked.py
exit: 0 clean, 1 findings, 2 guard
"""

import subprocess
import sys

import agent_common as ac

PREFIX = "GATE-GENERATED"

EXTRA_HUBS = ("AGENTS.md", "SKILL.md", "CONSTRAINTS.md")


def git(*args, root=None):
    proc = subprocess.run(["git", "-C", root or ac.ROOT] + list(args),
                          stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    return proc


def tracked_files(path, root=None):
    proc = git("ls-files", path, root=root)
    return [line for line in proc.stdout.decode().splitlines() if line.strip()]


def projection_state(path, root=None):
    ignored = git("check-ignore", "--no-index", "-q", path, root=root).returncode == 0
    tracked = tracked_files(path, root=root)
    if ignored and tracked:
        return "conflict", tracked
    if not ignored and not tracked:
        return "neither", tracked
    return ("ignored" if ignored else "tracked"), tracked


def derived_paths(cfg, hosts):
    paths = set()
    for host in hosts:
        if not host.get("enabled"):
            continue
        for value in ac.host_paths(host).values():
            paths.add(value.rstrip("/"))
    for key in ("memory_hub", "constraints_hub"):
        if cfg.get(key):
            paths.add(cfg[key].rstrip("/"))
    paths.add(EXTRA_HUBS[1])  # SKILL.md registry (tracked by design)
    return sorted(paths)


def main():
    cfg, hosts = ac.load_hosts(ac.ROOT)
    if not hosts:
        print("%s ✗ no host declarations (renamed key? expected 'hosts')" % PREFIX)
        return ac.EXIT_GUARD
    paths = derived_paths(cfg, hosts)
    if not paths:
        print("%s ✗ derived projection set is empty (declaration drift)" % PREFIX)
        return ac.EXIT_GUARD

    worst = ac.EXIT_OK
    for path in paths:
        # `--no-index` matters: plain `check-ignore` answers "not ignored" once a
        # tracked file exists under the path, i.e. it hides the exact state this
        # gate exists to catch (proven by the planted red during T0.4).
        state, tracked = projection_state(path)
        if state == "conflict":
            print("%s ✗ %s is ignored yet carries %d tracked file(s): %s"
                  % (PREFIX, path, len(tracked), tracked[0]))
            worst = ac.EXIT_FINDINGS
        elif state == "neither":
            print("%s ✗ %s is neither tracked nor ignored (untracked noise after sync)"
                  % (PREFIX, path))
            worst = ac.EXIT_FINDINGS
        else:
            detail = "ignored" if state == "ignored" else "%d tracked file(s)" % len(tracked)
            print(" [ OK  ] %-40s %s" % (path, detail))

    # Generator backups (`<name>.bak-<stamp>`, written by agent_common.backup_name before
    # any rewrite) are a local recovery aid. Two batches swept one into a commit before
    # `*.bak-*` was ignored at all (PIT-15), so this is checked rather than assumed.
    strays = [p for p in git("ls-files").stdout.decode().splitlines() if ".bak-" in p]
    if strays:
        print("%s ✗ %d tracked backup(s): %s" % (PREFIX, len(strays), strays[0]))
        worst = ac.EXIT_FINDINGS
    else:
        print(" [ OK  ] %-40s no tracked generator backups" % "*.bak-*")

    if worst == ac.EXIT_OK:
        print("%s ✓ %d projection(s) tracked-XOR-ignored" % (PREFIX, len(paths)))
    return worst


def self_test():
    import os
    import shutil
    import tempfile
    tmp = tempfile.mkdtemp(prefix="generated-tracked-selftest-")
    try:
        git("init", "-q", root=tmp)
        with open(os.path.join(tmp, ".gitignore"), "w", encoding="utf-8") as handle:
            handle.write("gen/\nign/\n")
        for rel in ("gen/x.txt", "ign/note.txt", "tracked/y.txt", "loose/z.txt"):
            path = os.path.join(tmp, rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8") as handle:
                handle.write("x\n")
        git("add", "-f", "gen/x.txt", root=tmp)
        git("add", "tracked/y.txt", ".gitignore", root=tmp)
        conflict = projection_state("gen", root=tmp)[0] == "conflict"
        ignored = projection_state("ign", root=tmp)[0] == "ignored"
        tracked = projection_state("tracked", root=tmp)[0] == "tracked"
        neither = projection_state("loose", root=tmp)[0] == "neither"
        ok = conflict and ignored and tracked and neither
        print("%s %s self-test (planted tracked+ignored conflict red, ignored/tracked green, neither red)"
              % (PREFIX, "✓" if ok else "✗"))
        return ok
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    if "--self-test" in sys.argv[1:]:
        sys.exit(ac.EXIT_OK if self_test() else ac.EXIT_FINDINGS)
    sys.exit(main())
