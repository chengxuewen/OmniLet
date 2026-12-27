"""CLI contract tests for scripts/ime_screenshot_diff.py."""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

try:
    from PIL import Image

    HAS_PIL = True
except ImportError:
    Image = None
    HAS_PIL = False

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "ime_screenshot_diff.py"


def run_diff(before, during, rect):
    return subprocess.run(
        [
            sys.executable,
            str(SCRIPT),
            "--before",
            str(before),
            "--during",
            str(during),
            "--input-rect",
            rect,
        ],
        capture_output=True,
        text=True,
    )


@unittest.skipUnless(HAS_PIL, "Pillow is not installed in this interpreter")
class ImeScreenshotDiffTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="ime-diff-test-")
        self.dir = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def save(self, name, fill, changes=()):
        image = Image.new("RGB", (40, 30), fill)
        for x, y, color in changes:
            image.putpixel((x, y), color)
        path = self.dir / name
        image.save(path)
        return path

    def test_identical_images(self):
        before = self.save("before.png", (10, 20, 30))
        during = self.save("during.png", (10, 20, 30))
        proc = run_diff(before, during, "0,0,10,10")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertEqual(
            json.loads(proc.stdout),
            {
                "bbox": None,
                "outside_bbox": None,
                "inside_pixels": 0,
                "outside_pixels": 0,
            },
        )

    def test_difference_only_inside_input_rect(self):
        before = self.save("before.png", (10, 20, 30))
        during = self.save(
            "during.png",
            (10, 20, 30),
            changes=[(4, 4, (255, 255, 255)), (5, 5, (255, 255, 255))],
        )
        proc = run_diff(before, during, "0,0,10,10")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        data = json.loads(proc.stdout)
        self.assertIsNone(data["outside_bbox"])
        self.assertEqual(data["outside_pixels"], 0)
        self.assertEqual(data["inside_pixels"], 2)
        self.assertEqual(data["bbox"], [4, 4, 6, 6])

    def test_difference_outside_input_rect(self):
        before = self.save("before.png", (10, 20, 30))
        during = self.save(
            "during.png",
            (10, 20, 30),
            changes=[(12, 6, (255, 255, 255)), (13, 7, (255, 255, 255))],
        )
        proc = run_diff(before, during, "0,0,10,10")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        data = json.loads(proc.stdout)
        self.assertEqual(data["outside_bbox"], [12, 6, 14, 8])
        self.assertEqual(data["outside_pixels"], 2)
        self.assertEqual(data["inside_pixels"], 0)
        self.assertEqual(data["bbox"], [12, 6, 14, 8])

    def test_zero_size_input_rect_counts_all_changes_outside(self):
        before = self.save("before.png", (10, 20, 30))
        during = self.save(
            "during.png",
            (10, 20, 30),
            changes=[(0, 0, (255, 255, 255)), (1, 0, (255, 255, 255))],
        )
        proc = run_diff(before, during, "0,0,0,0")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        data = json.loads(proc.stdout)
        self.assertEqual(data["outside_bbox"], [0, 0, 2, 1])
        self.assertEqual(data["outside_pixels"], 2)
        self.assertEqual(data["inside_pixels"], 0)

    def test_errors_return_nonzero_with_diagnostic(self):
        before = self.save("before.png", (10, 20, 30))
        small = self.save("small.png", (10, 20, 30))  # overwritten below
        Image.new("RGB", (20, 10), (10, 20, 30)).save(small)
        cases = [
            (before, self.dir / "missing.png", "0,0,10,10"),
            (before, small, "0,0,10,10"),
            (before, before, "-1,0,10,10"),
            (before, before, "0,0,50,10"),
            (before, before, "0,0,10"),
        ]
        for before_path, during_path, rect in cases:
            with self.subTest(rect=rect, during=Path(during_path).name):
                proc = run_diff(before_path, during_path, rect)
                self.assertNotEqual(proc.returncode, 0)
                self.assertTrue(proc.stderr.strip())


if __name__ == "__main__":
    unittest.main()
