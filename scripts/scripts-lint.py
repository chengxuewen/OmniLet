#!/usr/bin/env python3
"""GATE-SCRIPTS-LINT: every script parses, and no script is dead weight.

Three legs (card 4 / T3.4):
  1. `bash -n` on every tracked `*.sh`;
  2. `ast.parse` on every tracked `*.py` (a syntax error in a gate is the
     silent-green family: the gate never runs, nobody notices);
  3. orphan report — a script nobody invokes (pixi task, hook, gate, generator)
     is either dead or a gate someone forgot to wire. WARN only: a script may be
     legitimately manual.

usage: python3 scripts/scripts-lint.py
exit: 0 clean (orphans warn only), 1 syntax findings, 2 guard
"""

import ast
import os
import subprocess
import sys

import agent_common as ac

PREFIX = "GATE-SCRIPTS-LINT"
SCRIPTS = os.path.join(ac.ROOT, "scripts")


def tracked(ext):
    out = subprocess.run(["git", "-C", ac.ROOT, "ls-files", "scripts"], capture_output=True, text=True)
    return [p for p in out.stdout.splitlines() if p.endswith(ext)]


def callers_text():
    """Every tracked file a script could be invoked from."""
    out = subprocess.run(["git", "-C", ac.ROOT, "ls-files"], capture_output=True, text=True)
    keep = []
    for path in out.stdout.splitlines():
        if path.startswith("scripts/") or path in ("pixi.toml", "AGENTS.md", "CONSTRAINTS.md"):
            keep.append(path)
        elif path.startswith(".githooks/") or path.startswith(".github/"):
            keep.append(path)
    blobs = []
    for path in keep:
        full = os.path.join(ac.ROOT, path)
        try:
            with open(full, encoding="utf-8", errors="ignore") as handle:
                blobs.append((path, handle.read()))
        except OSError:
            continue
    return blobs


def check_syntax(root, shs, pys):
    findings = []
    for rel in shs:
        proc = subprocess.run(["bash", "-n", os.path.join(root, rel)], capture_output=True, text=True)
        if proc.returncode != 0:
            findings.append("%s does not parse: %s" % (rel, proc.stderr.strip().splitlines()[0]))
    for rel in pys:
        try:
            ast.parse(open(os.path.join(root, rel), encoding="utf-8").read(), filename=rel)
        except SyntaxError as exc:
            findings.append("%s does not parse: %s (line %s)" % (rel, exc.msg, exc.lineno))
    return findings


def self_test():
    import shutil
    import tempfile
    tmp = tempfile.mkdtemp(prefix="scripts-lint-selftest-")
    try:
        with open(os.path.join(tmp, "ok.sh"), "w", encoding="utf-8") as handle:
            handle.write("#!/bin/sh\necho ok\n")
        with open(os.path.join(tmp, "ok.py"), "w", encoding="utf-8") as handle:
            handle.write("print('ok')\n")
        clean = not check_syntax(tmp, ["ok.sh"], ["ok.py"])
        with open(os.path.join(tmp, "bad.sh"), "w", encoding="utf-8") as handle:
            handle.write("#!/bin/sh\nif then\n")
        with open(os.path.join(tmp, "bad.py"), "w", encoding="utf-8") as handle:
            handle.write("def broken(:\n")
        bad = check_syntax(tmp, ["bad.sh"], ["bad.py"])
        ok = clean and len(bad) == 2
        print("%s %s self-test (planted shell and Python syntax errors red, clean fixture green)"
              % (PREFIX, "✓" if ok else "✗"))
        return ok
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    shs = tracked(".sh")
    pys = tracked(".py")
    if not shs and not pys:
        print("%s ✗ no tracked scripts found (nothing to check -- not a pass)" % PREFIX)
        return ac.EXIT_GUARD

    findings = check_syntax(ac.ROOT, shs, pys)
    blobs = callers_text()
    orphans = []
    for rel in sorted(shs + pys):
        name = os.path.basename(rel)
        stem = os.path.splitext(name)[0]  # agent-links loads layers by stem
        hits = 0
        for path, text in blobs:
            if path == rel:
                continue
            if name in text or stem in text:
                hits += 1
        if hits == 0:
            orphans.append(rel)

    for finding in findings:
        print("%s ✗ %s" % (PREFIX, finding))
    for rel in orphans:
        print("%s ! orphan: %s (no pixi task / hook / gate / generator names it)" % (PREFIX, rel))
    if findings:
        return ac.EXIT_FINDINGS
    print("%s ✓ %d shell + %d python script(s) parse; %d orphan(s)"
          % (PREFIX, len(shs), len(pys), len(orphans)))
    return ac.EXIT_OK


if __name__ == "__main__":
    if "--self-test" in sys.argv[1:]:
        sys.exit(ac.EXIT_OK if self_test() else ac.EXIT_FINDINGS)
    sys.exit(main())
