"""Evidence-path guard tests (Phase 0 Task 0.5), incl. planted-red rejection."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac
import evidence_paths


class EvidencePathsTest(unittest.TestCase):
    def test_accepts_active_plan_evidence(self):
        path = "docs/plans/mvp-roadmap/evidence/phase0/clean.log"
        self.assertEqual(evidence_paths.validate(path), path)

    def test_rejects_outside_or_non_evidence_paths(self):
        for bad in ("target/clean.log", "docs/plans/mvp-roadmap/PLAN.md",
                    "../outside.log", "/tmp/outside.log",
                    "docs/plans/_archive/slice2-web-container/evidence/x.log",
                    "docs/plans/mvp-roadmap/evidence/../PLAN.md"):
            with self.subTest(bad=bad):
                with self.assertRaises(ValueError):
                    evidence_paths.validate(bad, ac.ROOT)


if __name__ == "__main__":
    unittest.main()
