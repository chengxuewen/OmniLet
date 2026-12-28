#!/usr/bin/env python3
"""Gate: native HMI and web gallery layout/style parity across all 7 sections.

Compiles examples/hmi-gallery to temporary web/HMI packages, dumps both layout
trees (Rust DynamicSession vs real Chromium computed boxes/styles), and compares
geometry (<=1px), colors, borders, text and font size node by node.
"""
import json
import os
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GALLERY = os.path.join(ROOT, "examples", "hmi-gallery")
APP_ID = "dev.omnilet.gallery"
SECTIONS = ["layout", "text", "buttons", "lists", "state", "input", "updates"]


def run(cmd, cwd=ROOT):
    proc = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if proc.returncode != 0:
        sys.stderr.write(proc.stdout)
        sys.stderr.write(proc.stderr)
        raise SystemExit(f"GALLERY_PARITY_ERROR command failed: {' '.join(cmd)}")
    return proc.stdout


def compile_target(target, out):
    run(
        [
            "pnpm",
            "--dir",
            "compiler",
            "exec",
            "tsx",
            "src/cli.ts",
            "--dir",
            GALLERY,
            "--out",
            out,
            "--target",
            target,
            "--app-id",
            APP_ID,
        ]
    )


def diff_node(path, native, web, errors):
    for key in ("role", "text", "background", "border_color", "border_width", "text_color", "font_size"):
        if native.get(key) != web.get(key):
            errors.append(f"{path}.{key}: native={native.get(key)!r} web={web.get(key)!r}")
    if len(native.get("children", [])) != len(web.get("children", [])):
        errors.append(
            f"{path}.children: native={len(native.get('children', []))} web={len(web.get('children', []))}"
        )
    for index, (nc, wc) in enumerate(zip(native["rect"], web["rect"])):
        if abs(nc - wc) > 1:
            errors.append(f"{path}.rect[{index}]: native={nc} web={wc}")
    for index, (nc, wc) in enumerate(zip(native.get("children", []), web.get("children", []))):
        role = nc.get("role", "node")
        text = (nc.get("text") or "")[:20]
        diff_node(f"{path}/{role}:{text!r}[{index}]", nc, wc, errors)


def main():
    with tempfile.TemporaryDirectory(prefix="omnilet-gallery-parity-") as tmp:
        web_dir = os.path.join(tmp, "web")
        hmi_dir = os.path.join(tmp, "hmi")
        compile_target("web", web_dir)
        compile_target("hmi", hmi_dir)
        native = json.loads(
            run(
                [
                    "cargo",
                    "run",
                    "--quiet",
                    "-p",
                    "omnilet-gallery",
                    "--example",
                    "layout_dump",
                    "--",
                    "--hmi-dir",
                    hmi_dir,
                ]
            )
        )
        web = json.loads(run(["node", "compiler/tests/browser/gallery_web_layout.mjs", web_dir]))

    if [entry["section"] for entry in native] != SECTIONS:
        raise SystemExit("GALLERY_PARITY_ERROR native section catalog mismatch")
    if [entry["section"] for entry in web] != SECTIONS:
        raise SystemExit("GALLERY_PARITY_ERROR web section catalog mismatch")

    errors = []
    nodes = 0

    def count(tree):
        return 1 + sum(count(c) for c in tree.get("children", []))

    for n_entry, w_entry in zip(native, web):
        section = n_entry["section"]
        nodes += count(n_entry["tree"])
        diff_node(section, n_entry["tree"], w_entry["tree"], errors)

    if errors:
        sys.stderr.write("\n".join(errors[:40]) + "\n")
        raise SystemExit(f"GALLERY_PARITY_ERROR {len(errors)} mismatch(es) across {len(SECTIONS)} sections")
    print(f"GALLERY_PARITY ok sections={len(SECTIONS)} nodes={nodes}")


if __name__ == "__main__":
    main()
