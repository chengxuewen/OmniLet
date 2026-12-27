#!/usr/bin/env python3
"""Compare before/during X11 screenshots for IME candidate-window changes."""

import argparse
import json
import sys

from PIL import Image, ImageChops, ImageDraw


def parse_rect(text, size):
    parts = text.split(",")
    if len(parts) != 4:
        raise ValueError(f"input-rect must be X,Y,W,H, got {text!r}")
    try:
        x, y, w, h = (int(part) for part in parts)
    except ValueError as exc:
        raise ValueError(f"input-rect must contain integers, got {text!r}") from exc
    width, height = size
    if x < 0 or y < 0 or w < 0 or h < 0:
        raise ValueError(f"input-rect must be non-negative, got {text!r}")
    if x + w > width or y + h > height:
        raise ValueError(
            f"input-rect {text} exceeds image size {width}x{height}"
        )
    return x, y, w, h


def mask_count(mask):
    return mask.histogram()[255]


def compute_diff(before_path, during_path, rect_text):
    with Image.open(before_path) as before_img:
        before = before_img.convert("RGB")
    with Image.open(during_path) as during_img:
        during = during_img.convert("RGB")
    if before.size != during.size:
        raise ValueError(
            f"image size mismatch before={before.size} during={during.size}"
        )
    x, y, w, h = parse_rect(rect_text, before.size)
    diff = ImageChops.difference(before, during)
    r, g, b = diff.split()
    max_diff = ImageChops.lighter(ImageChops.lighter(r, g), b)
    changed = max_diff.point(lambda value: 255 if value > 0 else 0)
    inside_region = Image.new("L", before.size, 0)
    if w > 0 and h > 0:
        ImageDraw.Draw(inside_region).rectangle([x, y, x + w - 1, y + h - 1], fill=255)
    inside = ImageChops.darker(changed, inside_region)
    outside = ImageChops.subtract(changed, inside_region)
    bbox = changed.getbbox()
    outside_bbox = outside.getbbox()
    return {
        "bbox": list(bbox) if bbox else None,
        "outside_bbox": list(outside_bbox) if outside_bbox else None,
        "inside_pixels": mask_count(inside),
        "outside_pixels": mask_count(outside),
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--before", required=True)
    parser.add_argument("--during", required=True)
    parser.add_argument("--input-rect", required=True)
    args = parser.parse_args(argv)
    try:
        result = compute_diff(args.before, args.during, args.input_rect)
    except Exception as exc:
        print(f"ime_screenshot_diff: error: {exc}", file=sys.stderr)
        return 1
    print(json.dumps(result))
    return 0


if __name__ == "__main__":
    sys.exit(main())
