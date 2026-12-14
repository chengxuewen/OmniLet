#!/usr/bin/env python3
"""language-gate: every tracked byte stays English (D27), with explicit exemptions.

Two corpora, one enumeration -- the split is load-bearing, not taste:
  cjk_files()   what THIS gate scans for Chinese: every *.md under docs/, .agents/,
                crates/, compiler/, .sisyphus/ and the repo root, plus comment lines in
                tracked source/config (*.rs .ts .tsx .js .mjs .py .sh .toml .cmake,
                CMakeLists.txt) outside .agents/ -- skill bodies stay functional-CJK
                because Chinese trigger phrases ARE the routing key.
  prose_files() the NARROWER corpus scripts/gate-prose.py reuses for its link/path/count
                predicates: *.md under docs/, .agents/ and the root only. Plan records
                under .sisyphus/ are excluded there on purpose -- they cite the counts
                and paths of the day they were written ("5 members" when ci had 5
                members, a planned `scripts/gate-gen.py` that never shipped, a planted
                `crates/nope/src` failure sample). A machine predicate over them reds a
                defect-free record: PIT-9's class, measured 2026-12-14 at 47 findings.

Exemption classes (every hit must live in exactly one; the gate is green only then):
  TERMS       term-level, permanent. Product name (万应) stays inside EN prose by the
              terminology ruling — stripped before scanning, everything else still gated.
  FUNCTIONAL  file-level, permanent. User-ruling verbatim quotes (decision
              ledgers keep the original words as evidence), and skill bodies — Chinese
              trigger phrases ARE the routing function (host intent matching), not debt.
  HISTORICAL  permanent. Dated SDD snapshots under docs/superpowers/ and the 17 dated
              competitor profiles under docs/reference/ — archives, not living docs;
              rewriting a dated record is worse than leaving it.
  RECORD      permanent, the eleven named records migrated on 2026-12-14: three plans
              plus the eight slice-2 evidence files that came with them. A named list,
              never a directory wildcard: a wildcard would legalize any future Chinese
              plan the moment it was archived, which is exactly what F2 forbids; an
              evidence directory does not inherit the exemption either. New plans are
              English (C4); a ruling quotation goes into the ledger, which is FUNCTIONAL,
              not into a plan.
  GRACE       temporary, one line per file, annotated with the owning batch. Migrating
              a file removes its line and the gate tightens automatically. Empty since
              batch 5.3 (all living docs migrated); kept as the mechanism for any
              future transitional file.

shortcut: the code-comment leg only reads lines whose stripped text STARTS with a comment
marker, so a trailing `foo(); // 中文` slips through. Parsing every language's comment
grammar is more machinery than the rule is worth; if a trailing-comment hit is ever found
in review, upgrade this leg to a per-language tokenizer instead of widening the prefix list.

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

# Roots whose *.md is part of the shipped project (crates/, compiler/, .sisyphus/ joined
# 2026-12-14: SDD.md was 62 of 83 lines Chinese while AGENTS.md called it the single
# source for CEF behavior, and C4 has named plan artifacts since D23).
ROOTS = ("docs/", ".agents/", "crates/", "compiler/", ".sisyphus/")
PROSE_ROOTS = ("docs/", ".agents/")  # gate-prose's corpus — see module docstring
CODE_SUFFIXES = (".rs", ".ts", ".tsx", ".js", ".mjs", ".py", ".sh", ".toml", ".cmake",
                 ".yml", ".yaml", ".jsonc", ".html", ".css")
CODE_BASENAMES = ("CMakeLists.txt",)
COMMENT_MARKS = ("//", "#", "*", "/*", "<!--", "--")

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

# F-A (2026-12-14): the plan records written in Chinese before the boundary existed, plus
# the eight slice-2 evidence files that joined them when F5 moved that evidence into the
# repo (ruled the same day). Exact paths, no glob: see the RECORD class note in the
# docstring. An evidence directory never inherits an exemption — each file is named here.
# Any later `git mv` of one of these must update its line here in the same commit.
RECORD = [
    "docs/plans/compile-slice1/PLAN.md",
    "docs/plans/compile-slice1/design.md",
    "docs/plans/slice2-web-container/PLAN.md",
    "docs/plans/slice2-web-container/evidence/sdd/progress.md",
    "docs/plans/slice2-web-container/evidence/sdd/task-1-brief.md",
    "docs/plans/slice2-web-container/evidence/sdd/task-1-report.md",
    "docs/plans/slice2-web-container/evidence/sdd/task-2-brief.md",
    "docs/plans/slice2-web-container/evidence/sdd/task-2-report.md",
    "docs/plans/slice2-web-container/evidence/sdd/task-3-brief.md",
    "docs/plans/slice2-web-container/evidence/sdd/task-3-report.md",
    "docs/plans/slice2-web-container/evidence/sdd/task-4-brief.md",
]

GRACE = [
    # empty since batch 5.3: all living docs migrated to EN pairs; the class stays
    # as the mechanism for any future transitional file (one line per file, annotated)
]


def _in_patterns(path, patterns):
    return any(fnmatch.fnmatch(path, pat) for pat in patterns)


def _git_files():
    out = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True)
    if out.returncode != 0:
        sys.stderr.write("LANGUAGE-GATE ✗ git ls-files failed\n")
        sys.exit(2)
    return out.stdout.splitlines()


def _is_code(path):
    if path.startswith(".agents/"):
        # Whole-tree carve-out, wider than "trigger phrases": skill helper code may also
        # DESCRIBE CJK data (book-to-skill's chapter classifiers quote Chinese ordinals).
        # Known limit: an ordinary Chinese explanatory comment here is not caught.
        return False
    if path.startswith(".githooks/"):
        return True  # extensionless shell hooks
    return path.endswith(CODE_SUFFIXES) or os.path.basename(path) in CODE_BASENAMES


def cjk_files():
    for path in _git_files():
        if path.endswith(".md"):
            yield path  # every tracked markdown file, no root filter (D27's claim is "every byte")
        elif _is_code(path):
            yield path


def prose_files():
    """gate-prose's corpus: live docs only (never plan records — see docstring).

    Plan **directories** are excluded (`docs/plans/<slug>/…`): a PLAN cites the tree it
    intends to build, so a path predicate reds it for being a plan (PIT-9). The entry
    files directly under `docs/plans/` are NOT excluded — an index is a living document
    and its links must resolve (F-B ruling, 2026-12-14). Plans stay in `cjk_files()`, so
    the language rule still binds them.
    """
    for path in _git_files():
        if path.startswith("docs/plans/") and "/" in path[len("docs/plans/"):]:
            continue
        if path.endswith(".md") and (path.startswith(PROSE_ROOTS) or "/" not in path):
            yield path


def _hits(path, handle):
    code = not path.endswith(".md")
    for lineno, line in enumerate(handle, 1):
        if code and not line.lstrip().startswith(COMMENT_MARKS):
            continue
        bare = line
        for term in TERMS:
            bare = bare.replace(term, "")
        if CJK.search(bare):
            yield lineno, line.strip()[:60]


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.parse_args(argv[1:])

    scanned = 0
    exempt = {"functional": 0, "historical": 0, "record": 0, "grace": 0}
    findings = []
    for path in cjk_files():
        scanned += 1
        if _in_patterns(path, FUNCTIONAL):
            exempt["functional"] += 1
            continue
        if _in_patterns(path, HISTORICAL):
            exempt["historical"] += 1
            continue
        if _in_patterns(path, RECORD):
            exempt["record"] += 1
            continue
        grace = _in_patterns(path, GRACE)
        if grace:
            exempt["grace"] += 1
        try:
            with open(os.path.join(ROOT, path), encoding="utf-8", errors="ignore") as handle:
                for lineno, snippet in _hits(path, handle):
                    findings.append((path, lineno, snippet, "grace" if grace else "RED"))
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
        "%d record, %d grace"
        % (
            scanned,
            exempt["functional"],
            exempt["historical"],
            exempt["record"],
            exempt["grace"],
        )
    )
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except Exception as exc:  # noqa: BLE001 - exit-code contract, not a lint rule
        print("LANGUAGE-GATE ✗ internal error: %s" % exc, file=sys.stderr)
        sys.exit(2)
