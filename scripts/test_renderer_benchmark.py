"""A1 renderer benchmark harness tests (Task 3)."""
import copy
import json
import os
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
sys.path.insert(0, SCRIPTS)
import renderer_benchmark as rb  # noqa: E402


def complete_payload():
    return {
        "schemaVersion": 1,
        "status": "pass",
        "profile": "renderer",
        "runs": 5,
        "warmup": 2,
        "environment": {
            "os": "linux",
            "arch": "x86_64",
            "cpuModel": "fixture-cpu",
            "cpuCount": 4,
            "memoryBytes": 1024,
            "rustVersion": "rustc 1.97.1",
            "nodeVersion": "v24",
            "chromiumVersion": "136.0.7103.25",
            "displayMode": "xvfb-windowed",
            "display": ":99",
            "commit": "abc123",
            "containerBin": "target/debug/omnilet-container",
            "containerProfile": "debug",
            "harnessSha256": "b" * 64,
        },
        "fixture": {"source": "compiler/tests/fixtures/perf-render", "sha256": "a" * 64, "target": "web", "mode": "prod"},
        "ownRuntime": {
            "rendererMode": "standard-cef",
            "startupMs": [120.0, 118.0],
            "firstPaintMs": [180.0, 179.0],
            "frameMs": {"p50": 16.6, "p95": 17.2, "max": 19.0},
            "memoryPeakMb": [120.0, 121.0],
            "sizeDeltaBytes": 1234,
            "samples": [{"frameIntervalsMs": [16.6, 16.7]}],
        },
        "baseline": {
            "name": "playwright-chromium",
            "version": "136.0.7103.25",
            "startupMs": [100.0, 101.0],
            "firstPaintMs": [160.0, 161.0],
            "frameMs": {"p50": 16.6, "p95": 17.0, "max": 18.0},
            "memoryPeakMb": [150.0, 151.0],
            "samples": [{"frameIntervalsMs": [16.6, 16.7]}],
        },
        "gaps": ["HMI self-draw renderer not built; own runtime measured on standard CEF WebView path"],
    }


class ValidatePayloadTest(unittest.TestCase):
    def test_validate_payload_accepts_complete_payload(self):
        rb.validate_payload(complete_payload())

    def test_validate_payload_rejects_logic_only_or_missing_fields(self):
        mutations = {
            "missing environment": lambda p: p.pop("environment"),
            "missing displayMode": lambda p: p["environment"].pop("displayMode"),
            "empty startup samples": lambda p: p["ownRuntime"].__setitem__("startupMs", []),
            "non-numeric metric": lambda p: p["ownRuntime"].__setitem__("startupMs", ["fast"]),
            "missing baseline version": lambda p: p["baseline"].pop("version"),
            "missing size_delta_b": lambda p: p["ownRuntime"].pop("sizeDeltaBytes"),
            "missing gaps": lambda p: p.pop("gaps"),
            "empty gaps": lambda p: p.__setitem__("gaps", []),
            "headless as pass": lambda p: p["environment"].__setitem__("displayMode", "headless"),
            "missing rendererMode": lambda p: p["ownRuntime"].pop("rendererMode"),
            "negative startup sample": lambda p: p["ownRuntime"].__setitem__("startupMs", [-1.0]),
            "negative frame metric": lambda p: p["ownRuntime"]["frameMs"].__setitem__("max", -0.1),
            "negative size delta": lambda p: p["ownRuntime"].__setitem__("sizeDeltaBytes", -5),
        }
        for label, mutate in mutations.items():
            with self.subTest(label=label):
                payload = copy.deepcopy(complete_payload())
                mutate(payload)
                with self.assertRaises(rb.ValidationError):
                    rb.validate_payload(payload)

    def test_summarize_samples(self):
        summary = rb.summarize_samples([1.0, 2.0, 3.0, 4.0, 5.0])
        self.assertEqual(summary["median"], 3.0)
        self.assertEqual(summary["p50"], 3.0)
        self.assertEqual(summary["p95"], 5.0)
        self.assertEqual(summary["max"], 5.0)
        with self.assertRaises(rb.ValidationError):
            rb.summarize_samples([])
        with self.assertRaises(rb.ValidationError):
            rb.summarize_samples([16.0, -0.1, 17.0])


class MainBlockedTest(unittest.TestCase):
    def test_missing_resources_return_blocked_nonzero(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = os.path.join(tmp, "a1.json")
            rc = rb.main(["--out", out, "--container-bin", "/nonexistent/container", "--chromium-bin", "/nonexistent/chrome"])
            self.assertEqual(rc, 3)
            with open(out, encoding="utf-8") as handle:
                payload = json.load(handle)
            self.assertEqual(payload["status"], "blocked")
            self.assertEqual(payload["reason"], "RESOURCE_UNAVAILABLE")
            self.assertNotIn("pass", json.dumps(payload).lower())

    def test_headless_fallback_is_blocked(self):
        original = rb.resolve_display_or_raise

        def fake_resolver(env=None):
            raise rb.ResourceError("HEADLESS_FALLBACK_NOT_ALLOWED", "no windowed display")

        rb.resolve_display_or_raise = fake_resolver
        try:
            with tempfile.TemporaryDirectory() as tmp:
                out = os.path.join(tmp, "a1.json")
                rc = rb.main(["--out", out, "--container-bin", sys.executable, "--chromium-bin", sys.executable])
                self.assertEqual(rc, 3)
                with open(out, encoding="utf-8") as handle:
                    payload = json.load(handle)
                self.assertEqual(payload["status"], "blocked")
                self.assertEqual(payload["reason"], "HEADLESS_FALLBACK_NOT_ALLOWED")
                self.assertNotIn("pass", json.dumps(payload).lower())
        finally:
            rb.resolve_display_or_raise = original


if __name__ == "__main__":
    unittest.main()
