#!/usr/bin/env python3
"""Unit tests for the macOS acceptance runner validators and report schema."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import accept_macos_gallery as am


class AcceptMacosGalleryTests(unittest.TestCase):
    def test_validator_accepts_exact_linux_and_mac_lines(self):
        self.assertEqual(am.validate_check_lines(am.linux_check_lines(), "linux", 1), [])
        mac_lines = am.mac_check_lines(2)
        self.assertEqual(am.validate_check_lines(mac_lines, "macos", 2), [])
        self.assertIn(
            "GALLERY_DISPLAY logical=1024x768 scale=2 physical=2048x1536 topbar=112",
            mac_lines,
        )
        self.assertEqual(am.validate_smoke_line(am.linux_smoke_line(), "linux"), [])
        mac_smoke = am.mac_smoke_line(2)
        self.assertEqual(am.validate_smoke_line(mac_smoke, "macos", 2), [])
        self.assertEqual(
            mac_smoke,
            "GALLERY_WINDOW_SMOKE native=ok web=ok cef=ok toggle=ok sections=7 "
            "caret=exact edit=ok state=ok ime=ok clipboard=ok keymap=ok "
            "input=cgevent scale=2",
        )

    def test_validator_rejects_missing_or_reordered_mac_lines(self):
        lines = am.mac_check_lines(2)
        missing = lines[:2] + lines[3:]
        errors = am.validate_check_lines(missing, "macos", 2)
        self.assertTrue(any("MISSING_LINE" in error for error in errors), errors)
        reordered = lines[:2] + [lines[3], lines[2]] + lines[4:]
        errors = am.validate_check_lines(reordered, "macos", 2)
        self.assertTrue(any("LINE_ORDER_MISMATCH" in error for error in errors), errors)
        extra = lines + ["GALLERY_CHECK ok scale=2"]
        self.assertTrue(am.validate_check_lines(extra, "macos", 2))

    def test_display_line_scale_dimensions_checked(self):
        good = "GALLERY_DISPLAY logical=1024x768 scale=2 physical=2048x1536 topbar=112"
        self.assertEqual(am.validate_display_line(good, 2), [])
        bad_physical = "GALLERY_DISPLAY logical=1024x768 scale=2 physical=1024x768 topbar=112"
        errors = am.validate_display_line(bad_physical, 2)
        self.assertTrue(any("SCALE_DIMENSION_MISMATCH" in error for error in errors), errors)
        bad_topbar = "GALLERY_DISPLAY logical=1024x768 scale=2 physical=2048x1536 topbar=56"
        errors = am.validate_display_line(bad_topbar, 2)
        self.assertTrue(any("SCALE_DIMENSION_MISMATCH" in error for error in errors), errors)
        bad_scale = "GALLERY_DISPLAY logical=1024x768 scale=1 physical=1024x768 topbar=56"
        errors = am.validate_display_line(bad_scale, 2)
        self.assertTrue(any("SCALE_DIMENSION_MISMATCH" in error for error in errors), errors)

    def test_failure_line_validation_and_acceptance_stage_names(self):
        self.assertEqual(
            am.acceptance_failure_line("SMOKE"), "GALLERY_ERROR acceptance SMOKE"
        )
        for stage in am.ACCEPTANCE_STAGES:
            self.assertTrue(am.validate_acceptance_stage(stage))
        self.assertFalse(am.validate_acceptance_stage("NOT_A_STAGE"))
        self.assertEqual(
            am.validate_error_line(
                "GALLERY_ERROR web_engine CEF_BOOT_FAILED", "web_engine", "CEF_BOOT_FAILED"
            ),
            [],
        )
        self.assertTrue(
            am.validate_error_line("GALLERY_ERROR web_engine OTHER", "web_engine", "CEF_BOOT_FAILED")
        )
        self.assertEqual(
            am.validate_error_line("GALLERY_ERROR smoke EDIT_ASSERTION_FAILED", "smoke"), []
        )
        self.assertTrue(am.validate_error_line("something else", "smoke"))

    def test_acceptance_report_schema(self):
        report = {
            "platform": {
                "system": "Darwin",
                "arch": "x86_64",
                "macos_version": "26.6.2",
                "scale": 2,
            },
            "scale_measured": 2.0,
            "stages": [
                {
                    "name": "SHELL_SYNTAX",
                    "command": "bash -n ...",
                    "status": "passed",
                    "returncode": 0,
                    "log": "docs/plans/mac-gallery-parity/evidence/logs/01-shell_syntax.log",
                },
                {
                    "name": "SMOKE",
                    "command": "./omnilet.sh gallery --smoke",
                    "status": "passed",
                    "returncode": 0,
                    "log": "docs/plans/mac-gallery-parity/evidence/logs/13-smoke.log",
                },
            ],
            "unverified": am.UNVERIFIED_LIMITS,
            "passed": True,
        }
        self.assertEqual(am.acceptance_report_errors(report), [])
        broken = dict(report, stages=[], unverified=[])
        self.assertTrue(am.acceptance_report_errors(broken))
        broken = dict(report, passed=True)
        broken["stages"] = [
            {"name": "SMOKE", "command": "x", "status": "failed", "returncode": 1}
        ]
        errors = am.acceptance_report_errors(broken)
        self.assertTrue(any("failed stage" in error for error in errors), errors)
        broken = dict(report)
        broken["stages"] = [{"name": "BOGUS", "command": "x", "status": "passed"}]
        errors = am.acceptance_report_errors(broken)
        self.assertTrue(any("unknown stage name" in error for error in errors), errors)


if __name__ == "__main__":
    unittest.main()
