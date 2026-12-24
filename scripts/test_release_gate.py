"""Phase 5 Task 5.3: release-gate fixed suite list and exit semantics tests."""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
GATE = os.path.join(SCRIPTS, "release_gate.py")
EXPECTED_NAMES = [
    "test-unit",
    "test-int",
    "test-ui-web",
    "test-e2e-container",
    "test-e2e-console",
    "test-e2e-mobile --platform android",
    "test-e2e-mobile --platform ios",
    "engine-consistency",
    "check-signature",
    "check-goldens",
    "accept-mvp",
]
BASE_TASKS = {
    "test-unit": "sh ok.sh",
    "test-int": "sh ok.sh",
    "test-ui-web": "sh ok.sh",
    "test-e2e-container": "sh ok.sh",
    "test-e2e-console": "sh ok.sh",
    "test-e2e-mobile": "sh mobile.sh",
    "engine-consistency": "sh ok.sh",
    "check-signature": "sh ok.sh",
    "check-goldens": "sh ok.sh",
    "accept-mvp": "sh ok.sh",
}

OK_SH = "#!/bin/sh\nexit 0\n"
FAIL_SH = "#!/bin/sh\necho '{\"reason\":\"PLANTED_FAILURE\"}'\nexit 1\n"
MOBILE_SH = """#!/bin/sh
case " $* " in
  *" --platform ios "*) echo '{"status":"blocked","reason":"APPLE_PROVIDER_UNAVAILABLE"}'; exit 3;;
esac
exit 0
"""
BLOCKED_ENGINE_SH = """#!/bin/sh
echo '{"status":"blocked","r1":"open","reasons":["JSC_REQUIRES_MACOS"]}'
exit 3
"""


class ReleaseGateTest(unittest.TestCase):
    def _root(self, overrides=None, omit=(), mobile_script=MOBILE_SH):
        tmp = tempfile.mkdtemp(prefix="omnilet-release-gate-")
        self.addCleanup(shutil.rmtree, tmp, ignore_errors=True)
        with open(os.path.join(tmp, "ok.sh"), "w", encoding="utf-8") as handle:
            handle.write(OK_SH)
        with open(os.path.join(tmp, "fail.sh"), "w", encoding="utf-8") as handle:
            handle.write(FAIL_SH)
        with open(os.path.join(tmp, "mobile.sh"), "w", encoding="utf-8") as handle:
            handle.write(mobile_script)
        with open(os.path.join(tmp, "blocked-engine.sh"), "w",
                  encoding="utf-8") as handle:
            handle.write(BLOCKED_ENGINE_SH)
        tasks = dict(BASE_TASKS)
        if overrides:
            tasks.update(overrides)
        for name in omit:
            tasks.pop(name, None)
        lines = ["[tasks]"]
        for index, (name, command) in enumerate(tasks.items()):
            if index == 0:
                lines.append('%s = "%s"' % (name, command))
            else:
                lines.append('%s = { cmd = "%s" }' % (name, command))
        with open(os.path.join(tmp, "pixi.toml"), "w", encoding="utf-8") as handle:
            handle.write("\n".join(lines) + "\n")
        return tmp

    def _run(self, root, evidence=None):
        cmd = [sys.executable, GATE, "--root", root]
        if evidence is not None:
            cmd.extend(["--evidence", evidence])
        proc = subprocess.run(
            cmd, cwd=ROOT, capture_output=True, text=True, timeout=60,
        )
        return proc, json.loads(proc.stdout)

    def _git(self, root, *args):
        env = dict(os.environ)
        env.update({
            "GIT_AUTHOR_NAME": "OmniLet Test",
            "GIT_AUTHOR_EMAIL": "test@omnilet.invalid",
            "GIT_COMMITTER_NAME": "OmniLet Test",
            "GIT_COMMITTER_EMAIL": "test@omnilet.invalid",
        })
        return subprocess.run(
            ["git", "-C", root, *args],
            capture_output=True, text=True, env=env, timeout=60,
        )

    def _evidence_fixture(self, overrides=None):
        import hashlib
        root = self._root(overrides=overrides)
        assert self._git(root, "init", "-q").returncode == 0
        assert self._git(root, "add", ".").returncode == 0
        assert self._git(root, "commit", "-q", "-m", "fixture").returncode == 0
        run_commit = self._git(root, "rev-parse", "HEAD").stdout.strip()
        report_rel = "docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json"
        report_abs = os.path.join(root, report_rel)
        os.makedirs(os.path.dirname(report_abs), exist_ok=True)
        report_body = b'{"schema_version": 1, "status": "passed", "engine": "jsc"}\n'
        with open(report_abs, "wb") as handle:
            handle.write(report_body)
        record = {
            "schema_version": 1,
            "run_commit": run_commit,
            "results": [{
                "name": "test-e2e-mobile --platform ios",
                "command": "sh mobile.sh --platform ios",
                "status": "pass",
                "exit_code": 0,
                "report": report_rel,
                "report_sha256": hashlib.sha256(report_body).hexdigest(),
            }],
        }
        evidence_rel = "docs/plans/mvp-roadmap/evidence/phase5/release-gate/apple-ios-suite.json"
        evidence_abs = os.path.join(root, evidence_rel)
        os.makedirs(os.path.dirname(evidence_abs), exist_ok=True)
        with open(evidence_abs, "w", encoding="utf-8") as handle:
            json.dump(record, handle)
        return root, run_commit, record, report_rel, evidence_rel, evidence_abs

    def _commit_docs(self, root):
        assert self._git(root, "add", "docs").returncode == 0
        assert self._git(root, "commit", "-q", "-m", "docs evidence").returncode == 0

    def test_external_evidence_adopts_blocked_ios_suite_and_exits_zero(self):
        root, _, _, _, evidence_rel, _ = self._evidence_fixture()
        self._commit_docs(root)
        proc, payload = self._run(root, evidence_rel)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["status"], "pass")
        self.assertTrue(by_name["test-e2e-mobile --platform ios"]["reason"].startswith(
            "EXTERNAL_EVIDENCE:"))

    def test_external_evidence_rejected_when_code_changed_since_run_commit(self):
        root, run_commit, record, report_rel, evidence_rel, evidence_abs = self._evidence_fixture()
        os.makedirs(os.path.join(root, "crates"), exist_ok=True)
        with open(os.path.join(root, "crates", "example.rs"), "w", encoding="utf-8") as handle:
            handle.write("// code changed\n")
        assert self._git(root, "add", "crates/example.rs").returncode == 0
        assert self._git(root, "commit", "-q", "-m", "code").returncode == 0
        record["run_commit"] = run_commit
        with open(evidence_abs, "w", encoding="utf-8") as handle:
            json.dump(record, handle)
        self._commit_docs(root)
        proc, payload = self._run(root, evidence_rel)
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["status"], "blocked")

    def test_external_evidence_adopts_after_docs_only_change(self):
        root, _, _, _, evidence_rel, _ = self._evidence_fixture()
        self._commit_docs(root)
        with open(os.path.join(root, "docs", "note.md"), "w", encoding="utf-8") as handle:
            handle.write("docs-only follow-up\n")
        self._commit_docs(root)
        proc, payload = self._run(root, evidence_rel)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_external_evidence_rejects_untracked_evidence_file(self):
        root, _, _, _, evidence_rel, _ = self._evidence_fixture()
        proc, payload = self._run(root, evidence_rel)
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["status"], "blocked")
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["reason"],
                         "EXTERNAL_EVIDENCE_INVALID")

    def test_external_evidence_rejects_evidence_path_outside_root(self):
        root, _, _, _, _, _ = self._evidence_fixture()
        self._commit_docs(root)
        outside = os.path.join(tempfile.gettempdir(), "omnilet-outside-evidence.json")
        with open(outside, "w", encoding="utf-8") as handle:
            handle.write("{}")
        proc, payload = self._run(root, outside)
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["status"], "blocked")

    def test_external_evidence_rejects_dirty_code(self):
        root, _, _, _, evidence_rel, _ = self._evidence_fixture()
        self._commit_docs(root)
        os.makedirs(os.path.join(root, "crates"), exist_ok=True)
        with open(os.path.join(root, "crates", "dirty.rs"), "w", encoding="utf-8") as handle:
            handle.write("// dirty\n")
        proc, payload = self._run(root, evidence_rel)
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["reason"],
                         "EXTERNAL_EVIDENCE_DIRTY_WORKTREE")

    def test_external_evidence_allows_dirty_docs(self):
        root, _, _, _, evidence_rel, _ = self._evidence_fixture()
        self._commit_docs(root)
        with open(os.path.join(root, "docs", "note.md"), "w", encoding="utf-8") as handle:
            handle.write("dirty docs\n")
        proc, payload = self._run(root, evidence_rel)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_local_fail_never_overridden_by_external_pass(self):
        root, _, record, _, evidence_rel, evidence_abs = self._evidence_fixture(overrides={
            "check-signature": "sh fail.sh",
            "accept-mvp": "sh ok.sh",
        })
        # add a second record for the locally failing suite
        report_rel = "docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json"
        import hashlib
        digest = hashlib.sha256(open(os.path.join(root, report_rel), "rb").read()).hexdigest()
        record["results"].append({
            "name": "check-signature",
            "command": "sh fail.sh",
            "status": "pass",
            "exit_code": 0,
            "report": report_rel,
            "report_sha256": digest,
        })
        with open(evidence_abs, "w", encoding="utf-8") as handle:
            json.dump(record, handle)
        self._commit_docs(root)
        proc, payload = self._run(root, evidence_rel)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["check-signature"]["status"], "fail")

    def test_external_evidence_rejects_name_command_hash_mismatch(self):
        for field, value in (("name", "other"), ("command", "sh other"), ("report_sha256", "0" * 64)):
            root, _, record, _, evidence_rel, evidence_abs = self._evidence_fixture()
            record["results"][0][field] = value
            with open(evidence_abs, "w", encoding="utf-8") as handle:
                json.dump(record, handle)
            self._commit_docs(root)
            proc, payload = self._run(root, evidence_rel)
            self.assertEqual(proc.returncode, 3, (field, proc.stdout + proc.stderr))
            by_name = {item["name"]: item for item in payload["results"]}
            self.assertEqual(by_name["test-e2e-mobile --platform ios"]["status"], "blocked")

    def test_external_evidence_rejects_missing_or_traversal_report(self):
        for bad in ("docs/missing.json", "../outside.json"):
            root, _, record, _, evidence_rel, evidence_abs = self._evidence_fixture()
            record["results"][0]["report"] = bad
            with open(evidence_abs, "w", encoding="utf-8") as handle:
                json.dump(record, handle)
            self._commit_docs(root)
            proc, payload = self._run(root, evidence_rel)
            self.assertEqual(proc.returncode, 3, (bad, proc.stdout + proc.stderr))
            by_name = {item["name"]: item for item in payload["results"]}
            self.assertEqual(by_name["test-e2e-mobile --platform ios"]["status"], "blocked")

    def test_external_evidence_invalid_schema_leaves_blocked(self):
        root, _, _, _, evidence_rel, evidence_abs = self._evidence_fixture()
        with open(evidence_abs, "w", encoding="utf-8") as handle:
            handle.write("{not json")
        self._commit_docs(root)
        proc, payload = self._run(root, evidence_rel)
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["status"], "blocked")
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["reason"],
                         "EXTERNAL_EVIDENCE_INVALID")

    def test_default_without_evidence_unchanged(self):
        root = self._root()
        proc, payload = self._run(root)
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["reason"],
                         "APPLE_PROVIDER_UNAVAILABLE")

    def test_all_pass_fixture_reports_fixed_list_and_exits_zero(self):
        proc, payload = self._run(self._root(overrides={
            "test-e2e-mobile": "sh ok.sh",
        }))
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertEqual(payload["status"], "pass")
        self.assertEqual(payload["exit_code"], 0)
        results = payload["results"]
        self.assertEqual([item["name"] for item in results], EXPECTED_NAMES)
        for item in results:
            self.assertEqual(set(item),
                             {"name", "command", "exit_code", "status", "reason"})
            self.assertEqual(item["status"], "pass")
            self.assertEqual(item["exit_code"], 0)
        by_name = {item["name"]: item for item in results}
        self.assertIn("--platform android", by_name[
            "test-e2e-mobile --platform android"]["command"])
        self.assertIn("--platform ios", by_name[
            "test-e2e-mobile --platform ios"]["command"])

    def test_failed_suite_exits_one(self):
        root = self._root(overrides={"check-signature": "sh fail.sh"})
        proc, payload = self._run(root)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertEqual(payload["status"], "fail")
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["check-signature"]["status"], "fail")
        self.assertEqual(by_name["check-signature"]["exit_code"], 1)
        self.assertIn("PLANTED_FAILURE", by_name["check-signature"]["reason"])

    def test_blocked_suite_exits_three_and_keeps_named_reason(self):
        root = self._root()
        proc, payload = self._run(root)
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        self.assertEqual(payload["status"], "blocked")
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["test-e2e-mobile --platform android"]["status"], "pass")
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["status"], "blocked")
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["reason"],
                         "APPLE_PROVIDER_UNAVAILABLE")
        self.assertEqual(by_name["test-e2e-mobile --platform ios"]["exit_code"], 3)

        root = self._root(overrides={
            "engine-consistency": "sh blocked-engine.sh",
            "test-e2e-mobile": "sh ok.sh",
        })
        proc, payload = self._run(root)
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["engine-consistency"]["status"], "blocked")
        self.assertEqual(by_name["engine-consistency"]["reason"],
                         "JSC_REQUIRES_MACOS")

    def test_missing_suite_and_missing_command_are_blocked_never_pass(self):
        proc, payload = self._run(self._root(omit=("check-goldens",)))
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(len(payload["results"]), 11)
        self.assertEqual(by_name["check-goldens"]["status"], "blocked")
        self.assertIn("MISSING_SUITE", by_name["check-goldens"]["reason"])

        proc, payload = self._run(self._root(overrides={
            "check-signature": "definitely-not-a-real-command-omnilet",
        }))
        self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["check-signature"]["status"], "blocked")
        self.assertIn("MISSING_COMMAND", by_name["check-signature"]["reason"])
        self.assertNotEqual(by_name["check-signature"]["status"], "pass")

    def test_accept_mvp_failure_blocks_all_pass_exit(self):
        root = self._root(overrides={
            "test-e2e-mobile": "sh ok.sh",
            "accept-mvp": "sh fail.sh",
        })
        proc, payload = self._run(root)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        by_name = {item["name"]: item for item in payload["results"]}
        self.assertEqual(by_name["accept-mvp"]["status"], "fail")


if __name__ == "__main__":
    unittest.main()
