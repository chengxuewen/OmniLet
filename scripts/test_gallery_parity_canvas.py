#!/usr/bin/env python3
"""Unit checks for the Canvas gallery parity gate configuration and dump pipeline."""
import importlib.util
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def load_parity():
    path = os.path.join(ROOT, "scripts", "gallery_parity.py")
    spec = importlib.util.spec_from_file_location("gallery_parity", path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def read(rel):
    with open(os.path.join(ROOT, rel), encoding="utf-8") as handle:
        return handle.read()


def main():
    parity = load_parity()
    assert parity.FUNCTIONAL_SECTIONS == [
        "layout", "text", "buttons", "lists", "state", "input", "updates"
    ], parity.FUNCTIONAL_SECTIONS
    assert parity.CANVAS_SECTIONS == [
        "hello", "colors", "paths", "transform", "font", "align", "stress", "pointer"
    ], parity.CANVAS_SECTIONS
    assert parity.SECTIONS == parity.FUNCTIONAL_SECTIONS + parity.CANVAS_SECTIONS
    assert len(parity.SECTIONS) == 15
    assert parity.canvas_pixel_min == 95.0
    assert parity.CANVAS_PIXEL_MIN == 95.0
    assert parity.FUNCTIONAL_PIXEL_MIN == 97.30
    assert parity.STATE_PIXEL_MIN == 97.30

    # Planted-red samples below each group threshold must be rejected.
    bad = parity.threshold_and_mask_errors(
        "planted",
        94.9,
        94.9,
        {},
        {"layout": 97.29, "hello": 94.99},
    )
    assert any("layout" in error and "97.30" in error for error in bad), bad
    assert any("hello" in error and "95.00" in error for error in bad), bad
    good = parity.threshold_and_mask_errors(
        "planted",
        95.0,
        97.30,
        {},
        {"layout": 97.30, "hello": 95.0},
    )
    assert good == [], good

    # Pixel comparison helper rejects a planted one-pixel mismatch below 100%.
    native = bytes([0, 0, 0] * 10)
    web_red = bytes([255, 0, 0] + [0, 0, 0] * 9)
    assert parity.equal_percent_rgb(native, native, 5, 2) == 100.0
    ratio = parity.equal_percent_rgb(native, web_red, 5, 2)
    assert ratio == 90.0, ratio
    assert parity.threshold_and_mask_errors("planted", ratio, 100.0, {}) != []

    layout = read("crates/omnilet-gallery/src/layout_dump/sections.rs")
    scripts = read("crates/omnilet-gallery/src/layout_dump/scripts.rs")
    orchestration = read("crates/omnilet-gallery/src/layout_dump.rs")
    example = read("crates/omnilet-gallery/examples/layout_dump.rs")
    web_layout = read("compiler/tests/browser/gallery_web_layout.mjs")
    assert "CANVAS_SECTIONS" in layout and "NATIVE_SECTIONS" in layout
    assert "selectGroupCanvas" in layout and "selectGroupFunctional" in layout
    assert 'NodeRole::Canvas => "canvas"' in scripts
    assert "mod sections;" in orchestration and "mod scripts;" in orchestration
    assert "selectGroupCanvas" in example and 'NodeRole::Canvas => "canvas"' in example
    assert "tag === 'canvas' ? 'canvas'" in web_layout
    assert "'Canvas', label, name" in web_layout or "'Canvas'" in web_layout

    for rel in (
        "crates/omnilet-gallery/src/layout_dump.rs",
        "crates/omnilet-gallery/src/layout_dump/sections.rs",
        "crates/omnilet-gallery/src/layout_dump/scripts.rs",
        "crates/omnilet-gallery/examples/layout_dump.rs",
        "compiler/tests/browser/gallery_web_layout.mjs",
    ):
        count = len(read(rel).splitlines())
        assert count < 800, f"{rel} has {count} lines (>=800)"
    print("test_gallery_parity_canvas ok")


if __name__ == "__main__":
    try:
        main()
    except AssertionError as exc:
        sys.stderr.write(f"TEST_GALLERY_PARITY_CANVAS_FAILED: {exc}\n")
        sys.exit(1)
