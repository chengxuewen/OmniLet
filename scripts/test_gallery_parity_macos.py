#!/usr/bin/env python3
"""Unit tests for the macOS normalized visual parity gate helpers."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gallery_parity as gp


def solid_frame(width, height, color=(255, 255, 255)):
    return bytes(color) * (width * height)


def draw_box(rgb, width, height, x, y, box_w, box_h, color=(0, 0, 0)):
    data = bytearray(rgb)
    for yy in range(y, min(height, y + box_h)):
        for xx in range(x, min(width, x + box_w)):
            offset = (yy * width + xx) * 3
            data[offset:offset + 3] = bytes(color)
    return bytes(data)


class MacGalleryParityTests(unittest.TestCase):
    def test_shifted_style_fails_structure_and_pixels(self):
        native = {
            "role": "box",
            "text": None,
            "rect": [0, 0, 100, 40],
            "text_rect": None,
            "background": "#ffffff",
            "border_color": None,
            "border_width": None,
            "outline_width": 0,
            "outline_color": None,
            "text_color": None,
            "font_size": None,
            "children": [],
        }
        shifted = dict(native, rect=[8, 0, 100, 40])
        errors = []
        gp.diff_node("planted", native, shifted, errors)
        self.assertTrue(any("rect[0]" in message for message in errors), errors)

        width, height = 40, 20
        base = solid_frame(width, height)
        native_rgb = draw_box(base, width, height, 4, 4, 16, 12)
        engine_rgb = draw_box(base, width, height, 4 + 16, 4, 16, 12)
        percent = gp.compare_normalized_frames(
            native_rgb, engine_rgb, width, height, 2
        )
        self.assertLess(percent, gp.PARITY_THRESHOLD)

    def test_scale_two_box_average_downscale_is_deterministic(self):
        width, height = 4, 4
        data = bytearray()
        for y in range(height):
            for x in range(width):
                data.extend((x * 10, y * 20, 5))
        first = gp.downscale_box(bytes(data), width, height, 2)
        second = gp.downscale_box(bytes(data), width, height, 2)
        self.assertEqual(first, second)
        nw, nh, rgb = first
        self.assertEqual((nw, nh), (2, 2))
        # top-left 2x2 block: R=(0+10+0+10)/4=5, G=(0+0+20+20)/4=10, B=5
        self.assertEqual(tuple(rgb[0:3]), (5, 10, 5))
        # bottom-right 2x2 block: R=(20+30+20+30)/4=25, G=(40+40+60+60)/4=50
        self.assertEqual(tuple(rgb[9:12]), (25, 50, 5))

    def test_macos_parity_report_schema(self):
        frame = {"width": 2048, "height": 1424}
        masks = {"input-focused": [[10, 20, 2, 18]]}
        report = {
            "scale_measured": 2.0,
            "native_frame": frame,
            "masks": masks,
            "passed": True,
            "engines": [
                {
                    "engine": engine,
                    "scale_measured": 2.0,
                    "native_frame": frame,
                    "engine_frame": frame,
                    "pixel_min": 97.5,
                    "state_pixel_min": 98.1,
                    "masks": masks,
                    "passed": True,
                }
                for engine in ("wkwebview", "cef")
            ],
        }
        self.assertEqual(gp.macos_report_schema_errors(report, 2.0), [])
        broken = {
            **report,
            "engines": [
                {**report["engines"][0], "engine_frame": {"width": 1024, "height": 712}}
            ],
        }
        errors = gp.macos_report_schema_errors(broken, 2.0)
        self.assertTrue(any("engine_frame" in message for message in errors), errors)
        missing = {"scale_measured": 2.0}
        self.assertTrue(gp.macos_report_schema_errors(missing, 2.0))

    def test_group_thresholds_and_mask_policy(self):
        masks = {"input-focused": [[1, 2, 3, 4]]}
        self.assertEqual(
            gp.threshold_and_mask_errors("cef", 97.30, 97.30, masks), []
        )
        self.assertEqual(
            gp.threshold_and_mask_errors(
                "cef", 95.0, 97.30, masks, {"layout": 97.30, "hello": 95.0}
            ),
            [],
        )
        errors = gp.threshold_and_mask_errors("cef", 94.99, 98.0, masks)
        self.assertTrue(any("below 97.30%" in message for message in errors), errors)
        errors = gp.threshold_and_mask_errors("cef", 98.0, 94.5, {})
        self.assertTrue(any("below 97.30%" in message for message in errors), errors)
        errors = gp.threshold_and_mask_errors(
            "cef", 98.0, 97.30, masks, {"layout": 97.29, "hello": 94.99}
        )
        self.assertTrue(any("layout" in message for message in errors), errors)
        self.assertTrue(any("hello" in message for message in errors), errors)
        # an undeclared mask cannot rescue a low score or a non-caret state
        errors = gp.threshold_and_mask_errors(
            "cef",
            94.0,
            98.0,
            {"buttons-increment": [[0, 0, 10, 10]]},
        )
        self.assertTrue(any("below 97.30%" in message for message in errors), errors)
        self.assertTrue(any("mask_rects" in message for message in errors), errors)
        errors = gp.threshold_and_mask_errors("cef", 98.0, 98.0, {"input-focused": []})
        self.assertTrue(any("expected non-empty caret mask" in message for message in errors), errors)


if __name__ == "__main__":
    unittest.main()
