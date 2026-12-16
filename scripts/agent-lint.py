#!/usr/bin/env python3
"""GATE-AGENT-LINT: the role/team layer validates against its schema and quota.

Checks (card 1 / T4.6):
  * frontmatter has every required key; `name` equals the file stem;
  * `mode` in {subagent, primary, all}; `read_only` in {true, false};
  * `tools` is a subset of the semantic verb list, and a read-only role carries
    none of write/edit/shell/task;
  * every `skills:` entry exists as `.agents/skills/<name>/SKILL.md`;
  * body <= 300 lines (a prompt, not a document);
  * the role count is <= QUOTA (from the quota table) — a tenth role needs a ruling;
  * every backticked member name in `.agents/teams/*.md` resolves to a role.

`README.md` is documentation: skipped by name, and not counted toward the quota.
An empty role directory is EXIT_GUARD, not green.

usage: python3 scripts/agent-lint.py
exit: 0 clean, 1 findings, 2 guard
"""

import importlib.util
import os
import re
import sys

import agent_common as ac

PREFIX = "GATE-AGENT-LINT"
AGENTS = os.path.join(ac.ROOT, ".agents", "agents")
TEAMS = os.path.join(ac.ROOT, ".agents", "teams")
SKILLS = os.path.join(ac.ROOT, ".agents", "skills")
SKIP = {"README"}


def _load_role_cap():
    spec = importlib.util.spec_from_file_location(
        "check_quotas", os.path.join(ac.ROOT, "scripts", "check-quotas.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod.load_role_cap(ac.ROOT)


QUOTA = _load_role_cap()
TOOLS = {"read", "grep", "glob", "shell", "write", "edit", "task", "webfetch", "websearch", "skill"}
READ_ONLY_FORBIDDEN = {"write", "edit", "shell", "task"}
MODES = {"subagent", "primary", "all"}
REQUIRED = ("name", "description", "mode", "read_only", "tools", "skills", "model")
ALLOWED = set(REQUIRED)
MODELS = {"new-api/max", "new-api/flash"}
MAX_BODY = 300
MEMBER = re.compile(r"`([a-z][a-z0-9-]+)`")


def parse(path):
    text = open(path, encoding="utf-8").read()
    if not text.startswith("---\n"):
        return None, text
    end = text.find("\n---\n", 4)
    if end < 0:
        return None, text
    fm, body = text[4:end], text[end + 5:]
    data = {}
    for line in fm.splitlines():
        if ":" not in line:
            continue
        key, value = line.split(":", 1)
        data[key.strip()] = value.strip()
    return data, body


def as_list(value):
    return [v.strip() for v in value.strip("[]").split(",") if v.strip()]


def main():
    if not os.path.isdir(AGENTS):
        print("%s ✗ %s missing (role layer absent -- not a pass)" % (PREFIX, os.path.relpath(AGENTS, ac.ROOT)))
        return ac.EXIT_GUARD
    roles = sorted(f for f in os.listdir(AGENTS) if f.endswith(".md") and f[:-3] not in SKIP)
    if not roles:
        print("%s ✗ no role files (zero findings is not a pass)" % PREFIX)
        return ac.EXIT_GUARD

    findings = []
    names = set()
    for filename in roles:
        stem = filename[:-3]
        data, body = parse(os.path.join(AGENTS, filename))
        if data is None:
            findings.append("%s: missing frontmatter" % filename)
            continue
        for key in REQUIRED:
            if not data.get(key):
                findings.append("%s: missing frontmatter key `%s`" % (filename, key))
        for key in sorted(set(data) - ALLOWED):
            findings.append("%s: unknown frontmatter key `%s`" % (filename, key))
        if data.get("name") != stem:
            findings.append("%s: name `%s` != file stem" % (filename, data.get("name")))
        if data.get("name") in names:
            findings.append("%s: duplicate role name `%s`" % (filename, data.get("name")))
        names.add(data.get("name"))
        if data.get("model") not in MODELS:
            findings.append("%s: model `%s` not in %s" % (filename, data.get("model"), sorted(MODELS)))
        if data.get("mode") not in MODES:
            findings.append("%s: mode `%s` not in %s" % (filename, data.get("mode"), sorted(MODES)))
        ro = data.get("read_only")
        if ro not in ("true", "false"):
            findings.append("%s: read_only `%s` must be true|false" % (filename, ro))
        tools = set(as_list(data.get("tools", "")))
        unknown = tools - TOOLS
        if unknown:
            findings.append("%s: unknown tool(s) %s" % (filename, sorted(unknown)))
        if ro == "true":
            forbidden = tools & READ_ONLY_FORBIDDEN
            if forbidden:
                findings.append("%s: read_only role carries %s" % (filename, sorted(forbidden)))
        for skill in as_list(data.get("skills", "")):
            if not os.path.isfile(os.path.join(SKILLS, skill, "SKILL.md")):
                findings.append("%s: skill `%s` has no SKILL.md" % (filename, skill))
        if len(body.splitlines()) > MAX_BODY:
            findings.append("%s: body %d lines > %d" % (filename, len(body.splitlines()), MAX_BODY))

    if len(roles) > QUOTA:
        findings.append("role quota exceeded: %d > %d (a new role needs a ruling)" % (len(roles), QUOTA))

    teams = 0
    if os.path.isdir(TEAMS):
        for filename in sorted(os.listdir(TEAMS)):
            if not filename.endswith(".md"):
                continue
            teams += 1
            section = ""
            for lineno, line in enumerate(open(os.path.join(TEAMS, filename), encoding="utf-8"), 1):
                if line.startswith("## "):
                    section = line[3:].strip().lower()
                    continue
                if section != "members" or not line.lstrip().startswith("- "):
                    continue
                for member in MEMBER.findall(line):
                    if member not in names:
                        findings.append("%s:%d team member `%s` is not a role"
                                        % (filename, lineno, member))

    for finding in findings:
        print("%s ✗ %s" % (PREFIX, finding))
    if findings:
        return ac.EXIT_FINDINGS
    print("%s ✓ %d role(s) (quota %d), %d team file(s), schema clean"
          % (PREFIX, len(roles), QUOTA, teams))
    return ac.EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
