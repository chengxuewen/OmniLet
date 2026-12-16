#!/usr/bin/env python3
"""GATE-RULES-LINT: the rules tree stays parseable and the always-on annex is intact.

Checks (card T1.1/T1.2):
  1. the `always-on-core` annex in rules/common/constraints.md parses:
     exactly five rows, indices 1..5 in order, no empty cell;
  2. every `rules/**/*.md` starts with a `# ` title (a file without one is
     invisible to the hub digest and to a reader);
  3. the layer-2 language folders are the ones declared (no stray folder that
     silently never gets projected).

An empty rules tree is a guard violation (exit 2), never a pass.

usage: python3 scripts/rules-lint.py
exit: 0 clean, 1 findings, 2 guard
"""

import os
import re
import sys

import agent_common as ac

PREFIX = "GATE-RULES-LINT"
RULES = os.path.join(ac.ROOT, ".agents", "rules")
CONSTRAINTS = os.path.join(RULES, "common", "constraints.md")
ANNEX_ROWS = 5


def check_annex(path=None):
    constraints = path or CONSTRAINTS
    if not os.path.isfile(constraints):
        return ["%s missing" % os.path.relpath(constraints, ac.ROOT)]
    text = open(constraints, encoding="utf-8").read()
    if text.count("<!-- BEGIN:always-on-core -->") != 1 or text.count("<!-- END:always-on-core -->") != 1:
        return ["always-on core annex markers are not exactly one BEGIN/END pair"]
    body = text.split("<!-- BEGIN:always-on-core -->")[1].split("<!-- END:always-on-core -->")[0]
    rows = []
    for line in body.splitlines():
        m = re.match(r"^\|\s*(\d+)\s*\|\s*(.+?)\s*\|\s*(.+?)\s*\|\s*$", line)
        if m:
            rows.append((int(m.group(1)), m.group(2), m.group(3)))
    problems = []
    if len(rows) != ANNEX_ROWS:
        problems.append("annex has %d rows, expected %d" % (len(rows), ANNEX_ROWS))
    indices = [n for n, _c, _w in rows]
    if indices != list(range(1, ANNEX_ROWS + 1)):
        problems.append("annex indices not sequential: %s" % indices)
    for n, c, w in rows:
        if not c.strip() or not w.strip():
            problems.append("annex row %d has an empty cell" % n)
    return problems


def check_titles(files, root=None):
    problems = []
    for path in files:
        with open(path, encoding="utf-8") as handle:
            lines = handle.read().splitlines()
        idx = 0
        if lines and lines[0].strip() == "---":          # YAML frontmatter (paths: ...)
            for i in range(1, len(lines)):
                if lines[i].strip() == "---":
                    idx = i + 1
                    break
        while idx < len(lines) and (not lines[idx].strip() or lines[idx].lstrip().startswith(">")):
            idx += 1  # leading blockquote preamble is allowed (the web/ files use it)
        if idx >= len(lines) or not lines[idx].startswith("# "):
            problems.append("%s has no `# ` title (frontmatter is allowed, a body without a "
                            "title is not)" % os.path.relpath(path, root or ac.ROOT))
    return problems


def check_layers(rules_dir=None):
    rules_dir = rules_dir or RULES
    declared = {"common", "cpp", "csharp", "dart", "golang", "java", "kotlin",
                "perl", "php", "python", "rust", "swift", "typescript", "web"}
    present = {d for d in os.listdir(rules_dir) if os.path.isdir(os.path.join(rules_dir, d))}
    stray = sorted(present - declared)
    return ["stray layer-2 folder `%s` (not declared, never projected)" % s for s in stray]


def main():
    files = []
    for dirpath, _dirnames, filenames in os.walk(RULES):
        for name in sorted(filenames):
            if name.endswith(".md"):
                files.append(os.path.join(dirpath, name))
    if not files:
        print("%s ✗ no rule files under %s (zero findings is not a pass)"
              % (PREFIX, os.path.relpath(RULES, ac.ROOT)))
        return ac.EXIT_GUARD

    problems = check_annex() + check_titles(files) + check_layers()
    for problem in problems:
        print("%s ✗ %s" % (PREFIX, problem))
    if problems:
        return ac.EXIT_FINDINGS
    print("%s ✓ annex %d/5 rows, %d rule files titled, %d layer-2 folders"
          % (PREFIX, ANNEX_ROWS, len(files), len({os.path.basename(os.path.dirname(f)) for f in files})))
    return ac.EXIT_OK


def self_test():
    import shutil
    import tempfile
    tmp = tempfile.mkdtemp(prefix="rules-lint-selftest-")
    try:
        rules = os.path.join(tmp, ".agents", "rules")
        common = os.path.join(rules, "common")
        os.makedirs(common)
        annex = os.path.join(common, "constraints.md")
        valid = ["<!-- BEGIN:always-on-core -->"]
        for i in range(1, 6):
            valid.append("| %d | rule %d | why %d |" % (i, i, i))
        valid.append("<!-- END:always-on-core -->")
        with open(annex, "w", encoding="utf-8") as handle:
            handle.write("\n".join(valid) + "\n")
        rule_file = os.path.join(common, "good.md")
        with open(rule_file, "w", encoding="utf-8") as handle:
            handle.write("# good rule\n\nbody\n")
        clean = (not check_annex(annex) and not check_titles([rule_file], root=tmp)
                 and not check_layers(rules))
        with open(rule_file, "w", encoding="utf-8") as handle:
            handle.write("body without title\n")
        missing_title = bool(check_titles([rule_file], root=tmp))
        bad_annex = os.path.join(common, "bad.md")
        with open(bad_annex, "w", encoding="utf-8") as handle:
            handle.write("<!-- BEGIN:always-on-core -->\n| 1 | only | one |\n"
                         "<!-- END:always-on-core -->\n")
        bad_rows = bool(check_annex(bad_annex))
        ok = clean and missing_title and bad_rows
        print("%s %s self-test (planted missing title red, bad annex row red, clean fixture green)"
              % (PREFIX, "✓" if ok else "✗"))
        return ok
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    if "--self-test" in sys.argv[1:]:
        sys.exit(ac.EXIT_OK if self_test() else ac.EXIT_FINDINGS)
    sys.exit(main())
