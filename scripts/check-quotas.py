#!/usr/bin/env python3
"""GATE-QUOTAS: role and team-member caps come from the machine-readable table.

Parses `.agents/agents/README.md` quota table (columns: Asset | Hard cap |
Counting rule | Over-cap action), counts roles and team members, reports MCP and
skill counts as report-only, and exits non-zero on an over-cap role/team count.

usage: python3 scripts/check-quotas.py [--root <dir>]
exit: 0 clean, 1 findings, 2 guard, 3 internal error
"""
import argparse
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HEADER = ["asset", "hard cap", "counting rule", "over-cap action"]


def parse_quotas(readme_path):
    with open(readme_path, encoding="utf-8") as handle:
        lines = handle.read().splitlines()
    header_idx = None
    for idx, line in enumerate(lines):
        cells = [c.strip().lower() for c in line.strip().strip("|").split("|")]
        if cells == HEADER:
            header_idx = idx
            break
    if header_idx is None:
        raise ValueError("quota table header not found (%s)" % os.path.basename(readme_path))
    quotas = {}
    for line in lines[header_idx + 2:]:
        if not line.strip().startswith("|"):
            break
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) != 4:
            continue
        asset, cap_text = cells[0].lower(), cells[1]
        if asset in ("roles", "team members"):
            match = re.search(r"\d+", cap_text)
            if not match:
                raise ValueError("non-numeric hard cap for %s: %r" % (asset, cap_text))
            quotas[asset] = int(match.group(0))
        elif "mcp" in asset:
            quotas[asset] = None
        else:
            quotas[asset] = cap_text
    for required in ("roles", "team members"):
        if required not in quotas:
            raise ValueError("quota table missing %s row" % required)
    return quotas


def load_role_cap(root):
    readme = os.path.join(root, ".agents", "agents", "README.md")
    return parse_quotas(readme)["roles"]


def count_roles(root):
    agents = os.path.join(root, ".agents", "agents")
    if not os.path.isdir(agents):
        return []
    return sorted(f for f in os.listdir(agents)
                  if f.endswith(".md") and f[:-3] != "README")


def team_counts(root):
    teams = os.path.join(root, ".agents", "teams")
    if not os.path.isdir(teams):
        return [], []
    out = []
    problems = []
    for filename in sorted(os.listdir(teams)):
        if not filename.endswith(".md"):
            continue
        with open(os.path.join(teams, filename), encoding="utf-8") as handle:
            lines = handle.read().splitlines()
        start = None
        for idx, line in enumerate(lines):
            if line.strip() == "## Members":
                start = idx + 1
                break
        if start is None:
            continue
        members = []
        seen = set()
        content = False

        def add_member(raw):
            name = raw.strip().strip("`")
            if name and name not in seen:
                seen.add(name)
                members.append(name)

        for line in lines[start:]:
            if line.startswith("## "):
                break
            if line.strip():
                content = True
            bullet = re.match(r"^\s*[-*]\s+(.*)$", line)
            if bullet:
                body = bullet.group(1).strip()
                if not body:
                    continue
                quoted = re.search(r"`([^`]+)`", body)
                add_member(quoted.group(1) if quoted else body.split()[0])
            else:
                for token in re.findall(r"`([^`]+)`", line):
                    add_member(token)
        if content and not members:
            problems.append("%s: ## Members section has no recognized members" % filename)
        out.append((filename, len(members)))
    return out, problems


def report_counts(root):
    mcp_count = 0
    pinned = 0
    registry = os.path.join(root, "scripts", "mcp-servers.json")
    if os.path.isfile(registry):
        with open(registry, encoding="utf-8") as handle:
            data = json.load(handle)
        mcp_count = len(data)
        pinned = sum(1 for spec in data.values() if spec.get("version"))
    skills_dir = os.path.join(root, ".agents", "skills")
    skills = 0
    if os.path.isdir(skills_dir):
        skills = sum(1 for entry in os.listdir(skills_dir)
                     if os.path.isdir(os.path.join(skills_dir, entry)))
    return mcp_count, pinned, skills


def main(argv):
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=ROOT)
    args = parser.parse_args(argv[1:])
    root = os.path.abspath(args.root)
    readme = os.path.join(root, ".agents", "agents", "README.md")
    if not os.path.isfile(readme):
        print("GATE-QUOTAS ✗ quota table source missing: %s (guard)" % readme)
        return 2
    try:
        quotas = parse_quotas(readme)
    except (OSError, ValueError) as exc:
        print("GATE-QUOTAS ✗ %s (guard)" % exc)
        return 2
    findings = []
    roles = count_roles(root)
    role_cap = quotas["roles"]
    role_line = "roles %d/%d" % (len(roles), role_cap)
    if len(roles) > role_cap:
        findings.append("%s over cap: %d > %d (a new role needs a ruling)" % (role_line, len(roles), role_cap))
    team_cap = quotas["team members"]
    teams, team_problems = team_counts(root)
    team_bad = []
    for filename, count in teams:
        if count > team_cap:
            team_bad.append("%s: %d members > %d" % (filename, count, team_cap))
    if team_bad:
        findings.extend(team_bad)
    if team_problems:
        findings.extend(team_problems)
    mcp_count, pinned, skills = report_counts(root)
    for finding in findings:
        print("GATE-QUOTAS ✗ %s" % finding)
    if findings:
        print("GATE-QUOTAS ✗ %d quota finding(s)" % len(findings))
        return 1
    team_summary = "teams %d (max %d/team)" % (len(teams), team_cap)
    print("GATE-QUOTAS ✓ %s; %s; mcp %d (%d pinned, report-only); skills %d (report-only)"
          % (role_line, team_summary, mcp_count, pinned, skills))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except Exception as exc:  # noqa: BLE001 - exit-code contract
        print("GATE-QUOTAS ✗ internal error: %s" % exc, file=sys.stderr)
        sys.exit(3)
