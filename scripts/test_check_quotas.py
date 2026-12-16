"""Quota table parser and gate: roles and team-member caps are machine-checked."""
import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
GATE = os.path.join(SCRIPTS, "check-quotas.py")


def load_gate():
    spec = importlib.util.spec_from_file_location(
        "check_quotas", GATE)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def make_fixture(roles=1, team_members=None, extra_team=None):
    tmp = tempfile.mkdtemp(prefix="quota-test-")
    agents = os.path.join(tmp, ".agents", "agents")
    teams = os.path.join(tmp, ".agents", "teams")
    os.makedirs(agents)
    os.makedirs(teams)
    readme = open(os.path.join(ROOT, ".agents", "agents", "README.md"), encoding="utf-8").read()
    with open(os.path.join(agents, "README.md"), "w", encoding="utf-8") as handle:
        handle.write(readme)
    for i in range(roles):
        with open(os.path.join(agents, "role-%d.md" % i), "w", encoding="utf-8") as handle:
            handle.write("---\nname: role-%d\n---\n" % i)
    if team_members is not None:
        with open(os.path.join(teams, "big.md"), "w", encoding="utf-8") as handle:
            handle.write("## Members\n")
            for i in range(team_members):
                handle.write("- `role-%d` — member\n" % i)
            handle.write("\n## Discipline\n")
    if extra_team:
        with open(os.path.join(teams, extra_team[0]), "w", encoding="utf-8") as handle:
            handle.write(extra_team[1])
    return tmp


def run_gate(root):
    return subprocess.run([sys.executable, GATE, "--root", root],
                          capture_output=True, text=True)


class CheckQuotasTest(unittest.TestCase):
    def test_real_table_values_parse(self):
        mod = load_gate()
        quotas = mod.parse_quotas(os.path.join(ROOT, ".agents", "agents", "README.md"))
        self.assertEqual(quotas["roles"], 9)
        self.assertEqual(quotas["team members"], 4)
        self.assertIsNone(quotas["mcp servers"])
        self.assertIn("report-only", quotas["skills"])

    def test_real_tree_is_green(self):
        proc = run_gate(ROOT)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_team_with_five_members_is_red(self):
        tmp = make_fixture(roles=1, team_members=5)
        try:
            proc = run_gate(tmp)
            self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
            self.assertIn("big.md", proc.stdout + proc.stderr)
            self.assertIn("5", proc.stdout + proc.stderr)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_role_count_over_cap_is_red(self):
        tmp = make_fixture(roles=10)
        try:
            proc = run_gate(tmp)
            self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
            self.assertIn("roles", (proc.stdout + proc.stderr).lower())
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_routing_file_without_members_section_is_ignored(self):
        tmp = make_fixture(roles=1, extra_team=("routing.md", "## Four categories\n\n- x\n"))
        try:
            proc = run_gate(tmp)
            self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


    def test_standalone_backticked_members_are_counted_and_over_cap_red(self):
        extra = ("parsed.md", "## Members\n\n`role-0` `role-1` `role-2` `role-3` `role-4`\n")
        tmp = make_fixture(roles=5, extra_team=extra)
        try:
            proc = run_gate(tmp)
            self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
            self.assertIn("parsed.md", proc.stdout + proc.stderr)
            self.assertIn("5 members", proc.stdout + proc.stderr)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_duplicate_member_names_are_deduplicated(self):
        extra = ("dup.md", "## Members\n\n- `role-0` — one\n- `role-0` — repeat\n"
                           "`role-1` `role-0` `role-2` `role-1`\n")
        tmp = make_fixture(roles=3, extra_team=extra)
        try:
            proc = run_gate(tmp)
            self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_unparseable_members_section_is_red(self):
        extra = ("broken.md", "## Members\n\n- \nmembers are chosen ad hoc\n")
        tmp = make_fixture(roles=1, extra_team=extra)
        try:
            proc = run_gate(tmp)
            self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
            self.assertIn("no recognized members", proc.stdout + proc.stderr)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

if __name__ == "__main__":
    unittest.main()
