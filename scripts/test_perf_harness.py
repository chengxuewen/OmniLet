"""Phase 5 Task 5.1: performance harness schema, protocol, and blocked-contract tests."""
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, SCRIPTS)
import perf_harness as PH  # noqa: E402

HARNESS = os.path.join(SCRIPTS, "perf_harness.py")


def _valid_payload():
    thresholds = PH.read_thresholds()
    return {
        "schemaVersion": 1,
        "profile": "lite",
        "referenceOnly": False,
        "environment": {
            "os": "Linux",
            "arch": "x86_64",
            "cpuModel": "test-cpu",
            "cpuCount": 8,
            "memoryBytes": 16 * 1024 * 1024 * 1024,
            "rustVersion": "rustc test",
            "buildProfile": "release",
            "commit": "0" * 40,
        },
        "metrics": {
            "coldStartMs": 10.0,
            "memoryPeakMb": 5.0,
            "sizeDeltaBytes": 1024,
            "firstFrameMs": 12.0,
        },
        "thresholds": thresholds,
        "status": "pass",
        "gaps": [],
    }


class PerfHarnessTest(unittest.TestCase):
    def test_thresholds_file_is_exact_and_read_only_for_runs(self):
        with open(PH.THRESHOLDS_PATH, "rb") as handle:
            before = handle.read()
        thresholds = PH.read_thresholds()
        self.assertEqual(thresholds, {
            "schemaVersion": 1,
            "thresholds": {"g1": {
                "coldStartMsMax": 50, "memoryMbMax": 15, "sizeDeltaMbMax": 5,
            }},
        })
        with tempfile.TemporaryDirectory() as tmp:
            for args in (
                ["--profile", "standard",
                 "--probe", os.path.join(tmp, "missing-probe"),
                 "--package-dir", os.path.join(tmp, "missing-package"),
                 "--out", os.path.join(tmp, "standard.json")],
                ["--profile", "lite", "--reference-sim", "--out", os.path.join(tmp, "ref.json")],
            ):
                proc = subprocess.run(
                    [sys.executable, HARNESS, *args],
                    cwd=PH.ROOT, capture_output=True, text=True, timeout=60,
                )
                self.assertEqual(proc.returncode, 3, proc.stdout + proc.stderr)
                payload = json.loads(proc.stdout)
                self.assertEqual(payload["status"], "blocked")
        with open(PH.THRESHOLDS_PATH, "rb") as handle:
            self.assertEqual(handle.read(), before)

    def test_missing_environment_field_fails_validation(self):
        payload = _valid_payload()
        PH.validate_output(payload, PH.read_thresholds())
        del payload["environment"]["commit"]
        with self.assertRaises(PH.ValidationError):
            PH.validate_output(payload, PH.read_thresholds())

    def test_reference_only_cannot_produce_pass(self):
        payload = _valid_payload()
        payload["referenceOnly"] = True
        with self.assertRaises(PH.ValidationError):
            PH.validate_output(payload, PH.read_thresholds())
        with tempfile.TemporaryDirectory() as tmp:
            proc = subprocess.run(
                [sys.executable, HARNESS, "--profile", "lite", "--reference-sim",
                 "--out", os.path.join(tmp, "ref.json")],
                cwd=PH.ROOT, capture_output=True, text=True, timeout=60,
            )
            self.assertEqual(proc.returncode, 3)
            result = json.loads(proc.stdout)
            self.assertTrue(result["referenceOnly"])
            self.assertEqual(result["status"], "blocked")

    def test_standard_profile_missing_probe_is_blocked_nonzero_and_never_copies_lite(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = os.path.join(tmp, "standard.json")
            proc = subprocess.run(
                [sys.executable, HARNESS, "--profile", "standard",
                 "--probe", os.path.join(tmp, "missing-probe"),
                 "--package-dir", os.path.join(tmp, "missing-package"),
                 "--out", out],
                cwd=PH.ROOT, capture_output=True, text=True, timeout=60,
            )
            self.assertEqual(proc.returncode, 3)
            payload = json.loads(proc.stdout)
            self.assertEqual(payload["status"], "blocked")
            self.assertEqual(payload["reason"], "PLATFORM_RESOURCE_UNAVAILABLE")
            self.assertEqual(payload["profile"], "standard")
            with open(out, encoding="utf-8") as handle:
                self.assertEqual(json.load(handle), payload)
            self.assertEqual(payload["metrics"]["coldStartMs"], 0)

    def test_standard_profile_fake_probe_records_metrics_without_g1_gate(self):
        with tempfile.TemporaryDirectory() as tmp:
            probe = os.path.join(tmp, "fake-probe")
            with open(probe, "w", encoding="utf-8") as handle:
                handle.write('#!/bin/sh\nprintf \'FRAME {"seq":1}\\nREADY {"ok":true}\\n\'\n')
            os.chmod(probe, os.stat(probe).st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
            package = os.path.join(tmp, "package")
            os.makedirs(package)
            payload, code = PH.measure_profile(
                "standard", probe, package, _valid_payload()["environment"],
                PH.read_thresholds(), probe_bytes=1000, baseline_stub_bytes=100,
                warmup=1, runs=3)
            self.assertEqual(code, 0, payload)
            self.assertEqual(payload["profile"], "standard")
            self.assertEqual(payload["status"], "pass")
            self.assertEqual(payload["thresholds"], {})
            self.assertEqual(len(payload["samples"]["coldStartMs"]), 3)
            self.assertEqual(payload["metrics"]["sizeDeltaBytes"], 900)
            self.assertTrue(any("renderer/CEF" in gap for gap in payload["gaps"]))
            self.assertTrue(any("snapshot" in gap for gap in payload["gaps"]))
            PH.validate_output(payload, PH.read_thresholds())

    def test_standard_pass_not_bound_by_g1_thresholds(self):
        thresholds = PH.read_thresholds()
        payload = _valid_payload()
        payload["profile"] = "standard"
        payload["metrics"] = {
            "coldStartMs": 200.0,
            "memoryPeakMb": 100.0,
            "sizeDeltaBytes": 20 * 1024 * 1024,
            "firstFrameMs": 200.0,
        }
        PH.validate_output(payload, thresholds)
        payload["profile"] = "lite"
        with self.assertRaises(PH.ValidationError):
            PH.validate_output(payload, thresholds)

    def test_fake_probe_protocol_and_output_schema(self):
        with tempfile.TemporaryDirectory() as tmp:
            probe = os.path.join(tmp, "fake-probe")
            with open(probe, "w", encoding="utf-8") as handle:
                handle.write('#!/bin/sh\nprintf \'FRAME {"seq":1}\\nREADY {"ok":true}\\n\'\n')
            os.chmod(probe, os.stat(probe).st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
            package = os.path.join(tmp, "package")
            os.makedirs(package)
            env = _valid_payload()["environment"]
            thresholds = PH.read_thresholds()
            payload, code = PH.measure_profile(
                "lite",
                probe, package, env, thresholds,
                probe_bytes=1000, baseline_stub_bytes=100, warmup=1, runs=3)
            self.assertIn(code, (0, 1))
            self.assertEqual(len(payload["samples"]["coldStartMs"]), 3)
            self.assertEqual(len(payload["samples"]["memoryPeakMb"]), 3)
            self.assertEqual(len(payload["samples"]["firstFrameMs"]), 3)
            self.assertEqual(payload["metrics"]["sizeDeltaBytes"], 900)
            self.assertEqual(payload["artifactSizes"],
                             {"probeBytes": 1000, "baselineStubBytes": 100})
            PH.validate_output(payload, thresholds)

    def test_missing_probe_returns_blocked_nonzero(self):
        with tempfile.TemporaryDirectory() as tmp:
            payload, code = PH.measure_profile(
                "lite",
                os.path.join(tmp, "missing"), tmp, _valid_payload()["environment"],
                PH.read_thresholds())
            self.assertEqual(code, 3)
            self.assertEqual(payload["status"], "blocked")
            self.assertEqual(payload["reason"], "PLATFORM_RESOURCE_UNAVAILABLE")

    def test_probe_build_uses_profile_feature_gate(self):
        with open(os.path.join(SCRIPTS, "perf_harness.py"), encoding="utf-8") as handle:
            source = handle.read()
        self.assertIn(
            '"--release", "-p", "omnilet-perf-probe", "--features", profile',
            source)
        cargo = os.path.join(
            PH.ROOT, "crates", "omnilet-perf-probe", "Cargo.toml")
        with open(cargo, encoding="utf-8") as handle:
            manifest = handle.read()
        self.assertIn('lite = ["dep:omnilet-abi", "omnilet-abi/lite"]', manifest)
        self.assertIn('standard = ["dep:omnilet-abi", "omnilet-abi/v8"]', manifest)

    def test_memory_metric_is_not_parent_python_rss(self):
        with tempfile.TemporaryDirectory() as tmp:
            probe = os.path.join(tmp, "fake-probe")
            with open(probe, "w", encoding="utf-8") as handle:
                handle.write('#!/bin/sh\nprintf \'FRAME {"seq":1}\\nREADY {"ok":true}\\n\'\n')
            os.chmod(probe, os.stat(probe).st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
            package = os.path.join(tmp, "package")
            os.makedirs(package)
            blob = bytearray(48 * 1024 * 1024)
            for index in range(0, len(blob), 4096):
                blob[index] = 1
            self.assertEqual(blob[0], 1)
            payload, _code = PH.measure_profile(
                "lite",
                probe, package, _valid_payload()["environment"],
                PH.read_thresholds(), probe_bytes=1000, baseline_stub_bytes=100,
                warmup=0, runs=1)
            value = payload["samples"]["memoryPeakMb"][0]
            self.assertGreater(value, 0)
            self.assertLess(value, 15.0, payload)


if __name__ == "__main__":
    unittest.main()
