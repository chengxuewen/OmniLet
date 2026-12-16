#!/usr/bin/env python3
"""GATE-PROMISES: summary docs have no dangling paths or delivered/planned overclaims.

Checks docs/README.md and docs/architecture.md:
  * every cited in-repo path exists;
  * no same sentence pairs delivered/shipped/available/supported/complete/implemented
    with planned/in progress/coming soon/pending/roadmap.
A small allowlist (scripts/promise-allowlist.txt, path:line) exists for genuine
historical claims; entries are not expected.

usage: python3 scripts/gate-promises.py [--root <dir>] [--self-test]
exit: 0 clean, 1 findings, 2 guard, 3 internal error
"""
import argparse
import os
import re
import shutil
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DOCS = ("docs/README.md", "docs/architecture.md")
ALLOWLIST = "scripts/promise-allowlist.txt"
POS = re.compile(r"(?i)\b(?:delivered|shipped|available|supported|complete|implemented)\b")
NEG = re.compile(r"(?i)\b(?:planned|in progress|coming soon|pending|roadmap)\b")
LINK = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
TICK = re.compile(r"`([^`\n]+)`")
BARE = re.compile(r"^[\w.-]+\.(?:md|json|rs|ts|tsx|toml|sh|mjs|py|yaml|yml|lock)$")
PLAIN = re.compile(
    r"(?<![\w/.-])((?:[\w.-]+/)+[\w-]+\.[A-Za-z][A-Za-z0-9]*"
    r"|(?:[\w.-]+/)+[\w-]+/"
    r"|[\w.-]+\.(?:md|json|rs|ts|tsx|toml|sh|mjs|py|yaml|yml|lock))(?![\w/.-])"
)
SKIP_DIRS = {".git", ".pixi", "node_modules", "target", "build", ".refinfo", "PolyOrch"}


def sentences(line):
    return [part for part in re.split(r"(?<=[.!?])\s+", line.strip()) if part]


def allowlist(root):
    entries = set()
    path = os.path.join(root, ALLOWLIST)
    if not os.path.isfile(path):
        return entries
    with open(path, encoding="utf-8", errors="ignore") as handle:
        for line in handle:
            token = line.split("#", 1)[0].strip()
            if token:
                entries.add(token.split()[0])
    return entries


def basename_index(root):
    names = set()
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS]
        for name in filenames:
            names.add(name)
        for name in dirnames:
            names.add(name)
    return names


def path_exists(root, docdir, token, basenames):
    if token.startswith(".refinfo/"):
        return True  # read-only reference archive, absent on fresh clones by design
    if token.startswith("http://") or token.startswith("https://") or token.startswith("mailto:"):
        return True
    clean = token.split("#", 1)[0].split("?", 1)[0]
    if not clean:
        return True
    check_dir = clean.endswith("/")
    for base in (root, docdir):
        candidate = os.path.join(base, clean.rstrip("/"))
        if (os.path.isdir(candidate) if check_dir else os.path.exists(candidate)):
            return True
    return "/" not in clean.rstrip("/") and clean.rstrip("/") in basenames


def candidate_token(token):
    token = token.strip()
    if not token or any(ch in token for ch in ' <>{}$*|="()\\'):
        return False
    if token.startswith(("#", ".refinfo/")):
        return False
    if "/" in token:
        last = token.rstrip("/").rsplit("/", 1)[-1]
        return token.endswith("/") or "." in last
    return bool(BARE.match(token))


def check_doc(root, rel, basenames, allowed):
    path = os.path.join(root, rel)
    findings = []
    if not os.path.isfile(path):
        return ["%s: missing summary document" % rel]
    docdir = os.path.dirname(path)
    in_fence = False
    with open(path, encoding="utf-8", errors="ignore") as handle:
        lines = handle.read().splitlines()
    for lineno, line in enumerate(lines, 1):
        stripped = line.strip()
        if stripped.startswith("```"):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        for sentence in sentences(line):
            if POS.search(sentence) and NEG.search(sentence):
                key = "%s:%d" % (rel, lineno)
                if key not in allowed:
                    findings.append("%s:%d: overclaim: %s" % (rel, lineno, sentence[:140]))
        tokens = set()
        for match in LINK.finditer(line):
            tokens.add(match.group(1).strip().strip("<>"))
        for match in TICK.finditer(line):
            tokens.add(match.group(1))
        for match in PLAIN.finditer(line):
            tokens.add(match.group(1))
        for token in sorted(tokens):
            if not candidate_token(token):
                continue
            if not path_exists(root, docdir, token, basenames):
                key = "%s:%d" % (rel, lineno)
                if key not in allowed:
                    findings.append("%s:%d: dangling cited path: %s" % (rel, lineno, token))
    return findings


def check_root(root):
    allowed = allowlist(root)
    basenames = basename_index(root)
    findings = []
    for rel in DOCS:
        findings.extend(check_doc(root, rel, basenames, allowed))
    return findings


def self_test():
    tmp = tempfile.mkdtemp(prefix="gate-promises-selftest-")
    try:
        os.makedirs(os.path.join(tmp, "docs"), exist_ok=True)
        with open(os.path.join(tmp, "docs/guide.md"), "w", encoding="utf-8") as handle:
            handle.write("guide\n")
        with open(os.path.join(tmp, "docs/README.md"), "w", encoding="utf-8") as handle:
            handle.write("Feature is delivered, but planned next quarter.\n")
        with open(os.path.join(tmp, "docs/architecture.md"), "w", encoding="utf-8") as handle:
            handle.write("See docs/not-there.md.\n")
        bad = check_root(tmp)
        with open(os.path.join(tmp, "docs/README.md"), "w", encoding="utf-8") as handle:
            handle.write("See `guide.md`; the guide is delivered.\n")
        with open(os.path.join(tmp, "docs/architecture.md"), "w", encoding="utf-8") as handle:
            handle.write("Design baseline; nothing here is implemented yet.\n")
        good = check_root(tmp)
        ok = bool(bad) and not good
        print("GATE-PROMISES %s self-test (planted overclaim/dangling red, valid text green)"
              % ("✓" if ok else "✗"))
        return ok
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main(argv):
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=ROOT)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv[1:])
    if args.self_test:
        return 0 if self_test() else 1
    root = os.path.abspath(args.root)
    findings = check_root(root)
    if findings:
        print("\n".join(findings))
        print("GATE-PROMISES ✗ %d finding(s)" % len(findings))
        return 1
    print("GATE-PROMISES ✓ summary docs have no dangling paths or overclaims")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except Exception as exc:  # noqa: BLE001 - exit-code contract
        print("GATE-PROMISES ✗ internal error: %s" % exc, file=sys.stderr)
        sys.exit(3)
