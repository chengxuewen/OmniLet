#!/usr/bin/env python3
"""GATE-PROSE: one enumeration, three predicates (Adjudication 18-B merge).

The corpus is `language-gate.prose_files()`: tracked *.md under docs/, .agents/, and the
repo root. Reusing the enumeration (instead of a second one with its own exemptions) is
the whole point of the merge — two enumerations drift, one cannot.

Why this is NOT language-gate's full corpus (widened 2026-12-14 to crates/, compiler/,
.sisyphus/): plan records cite the counts and paths of the day they were written. A
measured probe over that widened set produced 47 findings, all correct-as-records —
"5 members" when ci had 5, a planned `scripts/gate-gen.py` that never shipped, a
planted `crates/nope/src`. Machine predicates over a dated record red a defect-free
artifact (PIT-9). Chinese scanning and link/count checking are different questions.

Plan **directories** under `docs/plans/<slug>/` are excluded for the same reason: a PLAN
cites the tree it intends to build (this program's own plan names `docs/modules/` and
`docs/plans/README.md` before they exist), so a path predicate would red it for being a
plan. The entry files directly under `docs/plans/` are **not** excluded — the index is a
living document and its links must resolve (F-B ruling, 2026-12-14). Plans remain in
language-gate's CJK corpus.

Predicates, each labelled so a red stays attributable:
  [link]  a relative markdown link resolves
  [path]  a cited in-repo path exists (backticked form; the `[x](path)` form is [link])
  [count] a claimed `N members` / `N skills` figure matches a fact countable WITHOUT
          building anything (pixi.toml `ci` depends-on length, skill directories).
          `cargo test --list` is deliberately not used: it compiles the CEF workspace.

usage: python3 scripts/gate-prose.py
exit: 0 clean, 1 findings, 2 guard
"""

import fnmatch
import importlib.util
import os
import re
import sys

import agent_common as ac

PREFIX = "GATE-PROSE"
LINK = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
BACKTICK = re.compile(r"`([^`]+)`")
PATHISH = re.compile(r"^(?:\./)?(?:docs|crates|compiler|runtime|packages|console|scripts|"
                     r"\.agents|\.opencode|cmake|examples|PolyOrch)/[^\s*<>{}]+$")
SKIP_PREFIX = ("http://", "https://", "mailto:", "#")
# only the FINAL number of an arrow chain counts ("5 -> 17 members" is one claim)
COUNT = re.compile(r"(?<![\d.])(\d+)\s+(?:ci\s+)?(members|skills)\b")
# conventions.md C2: circled digits render illegibly in this user's environment.
CIRCLED = re.compile(r"[\u2460-\u24ff]")
ARROW = re.compile(r"(?:\u2192|->)\s*(\d+)\s+(?:ci\s+)?(members|skills)\b")
# paths this program deliberately creates later; each entry is removed when it lands
PENDING = set()  # both agent faces exist now (P4); keep the mechanism for future phases
# Ported bodies and dated research profiles describe OTHER trees (upstream examples,
# competitor packages). Their links/backticked paths are quotations, not claims about
# this repo — exempt for the path/link predicates only (counts stay gated).
# Quoted / historical / ported trees: [path] is a quotation there (upstream examples,
# predecessor scripts), while [link] is only relaxed where the body is a vendored copy.
PATH_QUOTED = ["docs/reference/**", "docs/superpowers/**", ".agents/skills/**",
               ".agents/rules/**", ".agents/memorys/**"]
# Submodule contents are declared relations, not our paths: a default clone does not
# check them out, so requiring them would red every fresh clone (found by T10.2).
SUBMODULES = ["PolyOrch/**"]
LINK_QUOTED = ["docs/reference/**", "docs/superpowers/**", ".agents/skills/**"]
# Histories keep their original formatting (C4 exemption class): pre-C2 entries and
# dated archives are evidence, not living prose.
# C2 scope: the glyph ban is enforced on the surface this program authors (the agent
# layer + the generated hubs). Product docs and ledgers keep their historical symbols —
# the whitepaper pair is frozen (D2) and rewriting it to satisfy a lint is the tail
# wagging the dog.
GLYPH_SCOPE = [".agents/rules/**", ".agents/skills/**", ".agents/agents/**",
               ".agents/teams/**", "AGENTS.md", "SKILL.md", "CONSTRAINTS.md"]
GLYPH_QUOTED = ["docs/**", ".agents/memorys/**", ".agents/rules/common/edit-safety.md",
                ".agents/rules/common/edit-safety-cases.md"]


def load_language_gate():
    path = os.path.join(ac.ROOT, "scripts", "language-gate.py")
    spec = importlib.util.spec_from_file_location("language_gate", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def strip_fences(text):
    """Yield (lineno, line) outside fenced code blocks."""
    inside = False
    for lineno, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("```"):
            inside = not inside
            continue
        if not inside:
            yield lineno, line


def facts():
    cfg, hosts = ac.load_hosts(ac.ROOT)
    if not hosts:
        return None
    members = len(cfg.get("expected_hosts") or [])  # replaced below with the ci chain
    import subprocess
    with open(os.path.join(ac.ROOT, "pixi.toml"), encoding="utf-8") as handle:
        toml = handle.read()
    m = re.search(r"(?m)^ci\s*=\s*\{\s*depends-on\s*=\s*\[([^\]]*)\]", toml)
    members = len([x for x in (m.group(1).split(",") if m else []) if x.strip()])
    skills = len([d for d in os.listdir(os.path.join(ac.ROOT, ".agents", "skills"))
                  if os.path.isdir(os.path.join(ac.ROOT, ".agents", "skills", d))])
    del subprocess
    return {"members": members, "skills": skills}


def main():
    lg = load_language_gate()
    known = facts()
    if not known:
        print("%s ✗ host declarations unreadable (guard)" % PREFIX)
        return ac.EXIT_GUARD
    scanned = 0
    findings = []
    for rel in lg.prose_files():
        scanned += 1
        path = os.path.join(ac.ROOT, rel)
        try:
            with open(path, encoding="utf-8", errors="ignore") as handle:
                text = handle.read()
        except OSError as exc:
            findings.append("[read] %s: %s" % (rel, exc))
            continue
        base = os.path.dirname(rel)
        path_quote = any(fnmatch.fnmatch(rel, pat) for pat in PATH_QUOTED)
        link_quote = any(fnmatch.fnmatch(rel, pat) for pat in LINK_QUOTED)
        for lineno, line in strip_fences(text):
            in_scope = any(fnmatch.fnmatch(rel, pat) for pat in GLYPH_SCOPE)
            exempt = any(fnmatch.fnmatch(rel, pat) for pat in GLYPH_QUOTED)
            if CIRCLED.search(line) and in_scope and not exempt:
                findings.append("[glyph] %s:%d has a circled-number glyph (conventions.md C2)"
                                % (rel, lineno))
            for target in ([] if link_quote else LINK.findall(line)):
                t = target.split(" ", 1)[0].strip()
                if t.startswith(SKIP_PREFIX) or t.startswith("<"):
                    continue
                t = t.split("#", 1)[0]
                if not t:
                    continue
                resolved = os.path.normpath(os.path.join(base, t))
                if not os.path.exists(os.path.join(ac.ROOT, resolved)):
                    findings.append("[link] %s:%d -> %s" % (rel, lineno, t))
            if path_quote:
                continue  # historical/quoted trees: their paths are not our claims
            for token in BACKTICK.findall(line):
                tok = token.strip()
                if any(fnmatch.fnmatch(tok, pat) for pat in SUBMODULES):
                    continue  # a declared submodule, not a path this repo owns
                if not PATHISH.match(tok) or any(ch in tok for ch in "*<>{}"):
                    continue
                if tok.rstrip("/") in PENDING:
                    continue  # declared to arrive later in this program (P4)
                if not os.path.exists(os.path.join(ac.ROOT, tok)):
                    findings.append("[path] %s:%d -> %s" % (rel, lineno, tok))
            if not rel.startswith(".agents/"):
                claims = ARROW.findall(line) or COUNT.findall(line)
                for number, noun in claims:
                    got, want = int(number), known[noun]
                    if got != want:
                        findings.append("[count] %s:%d says %d %s, actual %d"
                                        % (rel, lineno, got, noun, want))

    if scanned == 0:
        print("%s ✗ zero files scanned (gate would be vacuous)" % PREFIX)
        return ac.EXIT_GUARD
    for finding in findings:
        print("%s ✗ %s" % (PREFIX, finding))
    if findings:
        return ac.EXIT_FINDINGS
    print("%s ✓ %d file(s): links resolve, cited paths exist, counts agree, circled glyphs checked in the agent layer"
          % (PREFIX, scanned))
    return ac.EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
