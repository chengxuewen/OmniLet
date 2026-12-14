#!/usr/bin/env python3
"""commit-lint: the message being born, judged at commit time (T8.1, F2-B).

Shape (measured on this repo's own history — p50 subject 91 chars):
  * subject: `type(scope): summary` — the allowed types are READ FROM
    `rules/common/development-workflow.md` (single source, never hardcoded here);
  * subject > 120 chars is an error, > 100 a warning;
  * blank line between subject and body; body lines are bullets, numbered items or
    2-space continuation, each <= 120 chars; trailer lines (`Key: value`) exempt;
  * merge / revert / `fixup!` / `squash!` subjects skip (rebase plumbing).

Memory disposition (T8.3, judged on the STAGED set):
  * if a durable path is staged and no `.agents/memorys/` file is staged, the
    message must carry `- Memory: <reason>` — `none` needs a parenthetical reason;
  * an empty staged set prints an explicit `skipped (no staged change)` line and is
    never reported as a pass (amend and pathspec commits have nothing staged).

History is never walked: no range mode exists (D24-1 keeps local history as it is).

usage:
    python3 scripts/commit-lint.py --message-file <path> [--memory]
exit: 0 ok, 1 finding, 2 guard
"""

import argparse
import os
import re
import subprocess
import sys

import agent_common as ac

PREFIX = "COMMIT-LINT"
HARD = 120
SOFT = 100
BODY_HARD = 120
WORKFLOW = os.path.join(ac.ROOT, ".agents", "rules", "common", "development-workflow.md")
SKIP_SUBJECT = re.compile(r"^(Merge |Revert |fixup!|squash!)")
TRAILER = re.compile(r"^[A-Za-z][A-Za-z0-9-]*: ")
BULLET = re.compile(r"^([-*] |\d+\. |  )")
TYPES_LINE = re.compile(r"(?im)^\s*Types?:\s*(.+)$")
MEMORY_TRAILER = re.compile(r"(?m)^- Memory:\s*(.+)$")

DURABLE = ("crates/", "compiler/", "runtime/", "packages/", "console/", "scripts/",
           "docs/", ".agents/rules/", ".agents/skills/", ".agents/agents/", ".agents/teams/",
           "cmake/", ".github/", ".githooks/", "pixi.toml", "pixi.lock", "Cargo.toml",
           "Cargo.lock", "deny.toml", "clippy.toml", "CMakeLists.txt",
           "AGENTS.md", "SKILL.md", "CONSTRAINTS.md")


def allowed_types():
    with open(WORKFLOW, encoding="utf-8") as handle:
        text = handle.read()
    match = TYPES_LINE.search(text)
    if not match:
        return None
    raw = match.group(1)
    types = [t.strip().strip("`") for t in re.split(r"[,/]", raw) if t.strip()]
    return [t for t in types if re.match(r"^[a-z]+$", t)] or None


def staged():
    proc = subprocess.run(["git", "-C", ac.ROOT, "diff", "--cached", "--name-only"],
                          capture_output=True, text=True)
    if proc.returncode != 0:
        return None
    return [line for line in proc.stdout.splitlines() if line.strip()]


def check_shape(lines, types, findings):
    subject = lines[0].rstrip()
    if SKIP_SUBJECT.match(subject):
        return
    if len(subject) > HARD:
        findings.append("subject is %d chars (> %d)" % (len(subject), HARD))
    elif len(subject) > SOFT:
        print("%s ! subject is %d chars (warn at %d)" % (PREFIX, len(subject), SOFT),
              file=sys.stderr)
    head = subject.split(":", 1)[0]
    kind = head.split("(", 1)[0]
    if ":" not in subject or kind not in types:
        findings.append("subject must be `type(scope): summary` with type in %s (got %r)"
                        % ("|".join(types), kind))
    if len(lines) > 1:
        if lines[1].strip():
            findings.append("line 2 must be blank (body starts on line 3)")
        body = lines[2:]
        in_trailers = False
        for lineno, line in enumerate(body, 3):
            if not line.strip():
                continue
            if TRAILER.match(line):
                in_trailers = True
                continue
            in_trailers = False
            if len(line) > BODY_HARD:
                findings.append("line %d is %d chars (> %d)" % (lineno, len(line), BODY_HARD))
            if not BULLET.match(line) and not in_trailers:
                findings.append("line %d is neither a bullet, a numbered item, a continuation "
                                "nor a trailer: %r" % (lineno, line[:40]))


def check_memory(lines, findings):
    """Returns one of ok / declared / skipped / failed (never silently 'ok')."""
    files = staged()
    if files is None:
        findings.append("could not read the staged set (is this a git work tree?)")
        return "failed"
    if not files:
        print("%s   memory-disposition: skipped (no staged change)" % PREFIX)
        return "skipped"
    durable = [f for f in files if f.startswith(DURABLE)]
    memory = [f for f in files if f.startswith(".agents/memorys/")]
    text = "\n".join(lines)
    trailer = MEMORY_TRAILER.search(text)
    if memory:
        print("%s   memory-disposition: ok (%d ledger file(s) staged)" % (PREFIX, len(memory)))
        return "ok"
    if not durable:
        print("%s   memory-disposition: skipped (no durable path staged)" % PREFIX)
        return "skipped"
    if not trailer:
        findings.append("%d durable path(s) staged but no memory file and no `- Memory:` line "
                        "(e.g. `- Memory: none (docs-only wording fix)`); first: %s"
                        % (len(durable), durable[0]))
        return "failed"
    reason = trailer.group(1).strip()
    if reason.lower().startswith("none"):
        inner = re.search(r"\((.+)\)", reason)
        if not inner or len(inner.group(1)) < 20:
            findings.append("`- Memory: none (…)` needs a reason of at least 20 characters")
            return "failed"
    elif len(reason) < 20:
        findings.append("`- Memory: <…>` needs at least 20 characters naming the entry or file")
        return "failed"
    print("%s   memory-disposition: declared (%s)" % (PREFIX, reason[:60]))
    return "declared"


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--message-file", required=True)
    parser.add_argument("--memory", action="store_true",
                        help="also judge the staged set's memory disposition")
    args = parser.parse_args(argv[1:])
    if not os.path.isfile(args.message_file):
        print("%s ✗ message file not found: %s" % (PREFIX, args.message_file))
        return ac.EXIT_GUARD
    types = allowed_types()
    if not types:
        print("%s ✗ no `Types:` line in %s (the gate reads its vocabulary from there)"
              % (PREFIX, os.path.relpath(WORKFLOW, ac.ROOT)))
        return ac.EXIT_GUARD
    with open(args.message_file, encoding="utf-8") as handle:
        raw = handle.read()
    lines = raw.splitlines()
    while lines and not lines[-1].strip():
        lines.pop()
    if not lines:
        print("%s ✗ empty commit message" % PREFIX)
        return ac.EXIT_FINDINGS

    findings = []
    check_shape(lines, types, findings)
    memory_state = check_memory(lines, findings) if args.memory else None
    for finding in findings:
        print("%s ✗ %s" % (PREFIX, finding))
    if findings:
        return ac.EXIT_FINDINGS
    suffix = " (memory: %s)" % memory_state if memory_state else ""
    print("%s ✓ %r%s" % (PREFIX, lines[0][:60], suffix))
    return ac.EXIT_OK


if __name__ == "__main__":
    sys.exit(main(sys.argv))
