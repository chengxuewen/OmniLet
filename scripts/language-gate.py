#!/usr/bin/env python3
"""language-gate: tracked prose stays English (14-B ruling), with explicit exemptions.

Scope: tracked *.md under docs/, the repo root, and .agents/ (the governance surface).
Out of scope BY DESIGN: compiler/**, runtime/**, crates/** — CJK there is product data
(diagnostic copy faces Chinese DSL authors; spec-verbatim wording tables are load-bearing
test anchors) and is governed by the specs, not by this gate.

Exemption classes (every hit must live in exactly one; the gate is green only then):
  TERMS       term-level, permanent. Product name (万应) stays inside EN prose by the
              terminology ruling — stripped before scanning, everything else still gated.
  FUNCTIONAL  file-level, permanent. User-ruling verbatim quotes (decision
              ledgers keep the original words as evidence), and skill bodies — Chinese
              trigger phrases ARE the routing function (host intent matching), not debt.
  HISTORICAL  permanent. Dated SDD snapshots under docs/superpowers/ — archives, not
              living docs; rewriting history is worse than leaving it.
  GRACE       temporary, one line per file, annotated with the owning batch. Migrating
              a file removes its line and the gate tightens automatically. Empty since
              batch 5.3 (all living docs migrated); kept as the mechanism for any
              future transitional file.

Exit codes: 0 clean, 1 hits outside every list, 2 internal error.
Stdlib only; Python 3.8 compatible.
"""

import argparse
import fnmatch
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CJK = re.compile(r"[\u4e00-\u9fff\u3000-\u303f\uff01-\uff5e]")
TERMS = ["万应"]  # product name kept inside EN prose by the terminology ruling

FUNCTIONAL = [
    "AGENTS.md",                    # product name 万应 + verbatim ruling quotes
    "docs/AGENTS.md",               # verbatim ruling quotes ("same-day measurement")
    ".agents/memorys/*",            # decision ledgers: original words are evidence
    ".agents/memorys/**",
    ".agents/skills/*/SKILL.md",    # trigger phrases + routing tables (the function itself)
    "docs/*.zh.md",                 # verbatim ZH originals — authoritative side of each
                                    # translation pair (D2 pair semantics, batches 5.2/5.3)
]

HISTORICAL = [
    "docs/superpowers/*",           # dated SDD snapshots — archives, not living docs
    "docs/superpowers/**",
    "docs/reference/*",             # batch-5.3 ruling: 17 dated competitor profiles are
    "docs/reference/**",            # research records, not living docs (README migrated)
]

GRACE = [
    # empty since batch 5.3: all living docs migrated to EN pairs; the class stays
    # as the mechanism for any future transitional file (one line per file, annotated)
]


def _in_patterns(path, patterns):
    return any(fnmatch.fnmatch(path, pat) for pat in patterns)


def tracked_files():
    out = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True)
    if out.returncode != 0:
        sys.stderr.write("LANGUAGE-GATE ✗ git ls-files failed\n")
        sys.exit(2)
    for path in out.stdout.splitlines():
        if not path.endswith(".md"):
            continue
        if path.startswith(("docs/", ".agents/")) or "/" not in path:
            yield path


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    args = parser.parse_args(argv[1:])

    scanned = 0
    exempt = {"functional": 0, "historical": 0, "grace": 0}
    findings = []
    for path in tracked_files():
        scanned += 1
        if _in_patterns(path, FUNCTIONAL):
            exempt["functional"] += 1
            continue
        if _in_patterns(path, HISTORICAL):
            exempt["historical"] += 1
            continue
        grace = _in_patterns(path, GRACE)
        if grace:
            exempt["grace"] += 1
        try:
            with open(os.path.join(ROOT, path), encoding="utf-8", errors="ignore") as handle:
                for lineno, line in enumerate(handle, 1):
                    bare = line
                    for term in TERMS:
                        bare = bare.replace(term, "")
                    if CJK.search(bare):
                        snippet = line.strip()[:60]
                        if grace:
                            findings.append((path, lineno, snippet, "grace"))
                        else:
                            findings.append((path, lineno, snippet, "RED"))
        except OSError as exc:
            findings.append((path, 0, "unreadable: %s" % exc, "RED"))

    reds = [f for f in findings if f[3] == "RED"]
    if reds:
        for path, lineno, snippet, _tag in reds[:20]:
            print("%s:%s  %s" % (path, lineno or "?", snippet))
        if len(reds) > 20:
            print("... and %d more" % (len(reds) - 20))
        print(
            "LANGUAGE-GATE ✗ %d hit(s) outside every exemption list — migrate the file "
            "to English, or (only for product-functional CJK) add a justified line to "
            "the FUNCTIONAL list in scripts/language-gate.py" % len(reds)
        )
        return 1
    print(
        "LANGUAGE-GATE ✓ %d file(s) scanned: %d functional, %d historical, "
        "%d grace"
        % (scanned, exempt["functional"], exempt["historical"], exempt["grace"])
    )
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except Exception as exc:  # noqa: BLE001 - exit-code contract, not a lint rule
        print("LANGUAGE-GATE ✗ internal error: %s" % exc, file=sys.stderr)
        sys.exit(2)
