"""Pixi task aliases exist and are non-empty (Phase 0 Task 0.4/0.5/0.6)."""
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac


def tasks():
    with open(os.path.join(ac.ROOT, "pixi.toml"), encoding="utf-8") as handle:
        text = handle.read()
    block = text.split("[tasks]", 1)[1].split("\n[", 1)[0]
    out = {}
    for line in block.splitlines():
        hit = re.match(r"^([A-Za-z0-9_-]+)\s*=\s*(.+)$", line.strip())
        if hit:
            out[hit.group(1)] = hit.group(2)
    return out


class PixiTasksTest(unittest.TestCase):
    def test_required_phase0_aliases_exist(self):
        found = tasks()
        for name in ("test-unit", "test-int", "test-ui-web", "test-linux-clean", "testlab", "test-e2e-container"):
            self.assertIn(name, found, f"missing pixi task: {name}")
            self.assertIn("cmd", found[name], f"task has no cmd: {name}")
        self.assertIn("testlab.py run --provider linux-host --scenario container-smoke",
                      found["test-e2e-container"])

    def test_test_unit_covers_cargo_and_vitest(self):
        cmd = tasks()["test-unit"]
        self.assertIn("cargo test --workspace", cmd)
        self.assertIn("pnpm -r test", cmd)

    def test_phase2_test_dist_alias_exists(self):
        found = tasks()
        self.assertIn("test-dist", found)
        self.assertIn("test_dist.py", found["test-dist"])

    def test_phase3_test_e2e_console_alias_exists(self):
        found = tasks()
        self.assertIn("test-e2e-console", found)
        self.assertIn("console_e2e.py", found["test-e2e-console"])

    def test_phase4_test_e2e_mobile_alias_exists(self):
        found = tasks()
        self.assertIn("test-e2e-mobile", found)
        self.assertIn("mobile_e2e.py", found["test-e2e-mobile"])

    def test_phase4_engine_consistency_alias_exists(self):
        found = tasks()
        self.assertIn("engine-consistency", found)
        self.assertIn("engine_consistency.py", found["engine-consistency"])

    def test_phase5_measure_perf_alias_exists(self):
        found = tasks()
        self.assertIn("measure-perf", found)
        self.assertIn("perf_harness.py", found["measure-perf"])

    def test_phase5_redline_aliases_exist(self):
        found = tasks()
        self.assertIn("check-goldens", found)
        self.assertIn("check_goldens.py", found["check-goldens"])
        self.assertIn("check-signature", found)
        self.assertIn("check_signature_fail_closed.py", found["check-signature"])

    def test_phase5_acceptance_aliases_exist(self):
        found = tasks()
        self.assertIn("accept-mvp", found)
        self.assertIn("accept_mvp.py", found["accept-mvp"])
        self.assertIn("release-gate", found)
        self.assertIn("release_gate.py", found["release-gate"])

    def test_testlab_acceptance_aliases_and_ci_membership(self):
        found = tasks()
        for name in ("testlab-accept", "gate-testlab"):
            self.assertIn(name, found)
            self.assertIn("testlab_acceptance.py", found[name])
        self.assertIn('"gate-testlab"', found["ci"])
