#!/usr/bin/env python3
"""Gate: native HMI and web gallery layout/style parity across 7 sections and 10 states.

Compiles examples/hmi-gallery to temporary web/HMI packages, dumps both layout
trees (Rust DynamicSession vs real Chromium computed boxes/styles), and compares
geometry (<=1px), colors, borders, outlines, text, font size and full-frame
pixels for the initial sections and interactive states.
"""
import json
import os
import struct
import subprocess
import sys
import tempfile
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GALLERY = os.path.join(ROOT, "examples", "hmi-gallery")
APP_ID = "dev.omnilet.gallery"
SECTIONS = ["layout", "text", "buttons", "lists", "state", "input", "updates"]
STATES = [
    "buttons-increment",
    "buttons-echo",
    "buttons-reset",
    "lists-add-toggle",
    "state-reactive-ref",
    "state-reset",
    "input-focused",
    "input-edited",
    "updates-tick",
    "updates-reset",
]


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


def read_ppm(path):
    data = open(path, "rb").read()
    parts = data.split(b"\n", 3)
    if parts[0] != b"P6":
        raise SystemExit(f"GALLERY_PARITY_ERROR bad PPM {path}")
    w, h = (int(v) for v in parts[1].split())
    return w, h, parts[3]


def read_png_rgb(path):
    data = open(path, "rb").read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"GALLERY_PARITY_ERROR bad PNG {path}")
    idx = 8
    idat = bytearray()
    width = height = color_type = None
    while idx + 8 <= len(data):
        length, kind = struct.unpack(">I4s", data[idx:idx + 8])
        payload = data[idx + 8:idx + 8 + length]
        idx += 12 + length
        if kind == b"IHDR":
            width, height, depth, color_type, _, _, interlace = struct.unpack(">IIBBBBB", payload)
            if depth != 8 or interlace != 0 or color_type not in (2, 6):
                raise SystemExit(f"GALLERY_PARITY_ERROR unsupported PNG {path}")
        elif kind == b"IDAT":
            idat.extend(payload)
        elif kind == b"IEND":
            break
    channels = 4 if color_type == 6 else 3
    raw = zlib.decompress(bytes(idat))
    stride = width * channels
    rows = []
    prev = bytearray(stride)
    pos = 0
    for _ in range(height):
        filter_type = raw[pos]
        pos += 1
        row = bytearray(raw[pos:pos + stride])
        pos += stride
        if filter_type == 1:
            for i in range(channels, stride):
                row[i] = (row[i] + row[i - channels]) & 0xFF
        elif filter_type == 2:
            for i in range(stride):
                row[i] = (row[i] + prev[i]) & 0xFF
        elif filter_type == 3:
            for i in range(stride):
                left = row[i - channels] if i >= channels else 0
                row[i] = (row[i] + ((left + prev[i]) >> 1)) & 0xFF
        elif filter_type == 4:
            for i in range(stride):
                left = row[i - channels] if i >= channels else 0
                up = prev[i]
                upper_left = prev[i - channels] if i >= channels else 0
                p = left + up - upper_left
                pa, pb, pc = abs(p - left), abs(p - up), abs(p - upper_left)
                pred = left if pa <= pb and pa <= pc else (up if pb <= pc else upper_left)
                row[i] = (row[i] + pred) & 0xFF
        elif filter_type != 0:
            raise SystemExit(f"GALLERY_PARITY_ERROR PNG filter {filter_type}")
        rows.append(bytes(row))
        prev = row
    if channels == 3:
        return width, height, b"".join(rows)
    rgb = bytearray(width * height * 3)
    out = 0
    for row in rows:
        for x in range(width):
            rgb[out:out + 3] = row[x * 4:x * 4 + 3]
            out += 3
    return width, height, bytes(rgb)


def pixel_equal_percent(native_ppm, web_png, mask_rects=()):
    nw, nh, nrgb = read_ppm(native_ppm)
    ww, wh, wrgb = read_png_rgb(web_png)
    if (nw, nh) != (ww, wh):
        raise SystemExit(
            f"GALLERY_PARITY_ERROR frame size native={nw}x{nh} web={ww}x{wh}"
        )
    masked = set()
    for rect in mask_rects:
        if len(rect) != 4:
            raise SystemExit(f"GALLERY_PARITY_ERROR bad mask rect {rect!r}")
        x, y, width, height = (int(v) for v in rect)
        for yy in range(max(0, y), min(nh, y + height)):
            for xx in range(max(0, x), min(nw, x + width)):
                masked.add(yy * nw + xx)
    total = nw * nh - len(masked)
    if total <= 0:
        raise SystemExit("GALLERY_PARITY_ERROR mask covers the whole frame")
    equal = 0
    for index in range(nw * nh):
        if index in masked:
            continue
        offset = index * 3
        if nrgb[offset:offset + 3] == wrgb[offset:offset + 3]:
            equal += 1
    return equal * 100.0 / total


def diff_node(path, native, web, errors):
    for key in (
        "role",
        "text",
        "background",
        "border_color",
        "border_width",
        "outline_width",
        "outline_color",
        "text_color",
        "font_size",
    ):
        if native.get(key) != web.get(key):
            errors.append(f"{path}.{key}: native={native.get(key)!r} web={web.get(key)!r}")
    ntr, wtr = native.get("text_rect"), web.get("text_rect")
    if (ntr is None) != (wtr is None):
        errors.append(f"{path}.text_rect: native={ntr!r} web={wtr!r}")
    elif ntr is not None and wtr is not None:
        for index, (nc, wc) in enumerate(zip(ntr, wtr)):
            if abs(nc - wc) > 1:
                errors.append(f"{path}.text_rect[{index}]: native={nc} web={wc}")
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
        frames_dir = os.path.join(tmp, "native-frames")
        shots_dir = os.path.join(tmp, "web-shots")
        states_shots_dir = os.path.join(tmp, "web-state-shots")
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
                    "--frames-dir",
                    frames_dir,
                ]
            )
        )
        native_states = json.loads(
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
                    "--mode",
                    "states",
                    "--frames-dir",
                    frames_dir,
                ]
            )
        )
        web_data = json.loads(
            run(
                [
                    "node",
                    "compiler/tests/browser/gallery_web_layout.mjs",
                    web_dir,
                    "--shots-dir",
                    shots_dir,
                    "--states-dir",
                    states_shots_dir,
                ]
            )
        )
        if not isinstance(web_data, dict):
            raise SystemExit(
                "GALLERY_PARITY_ERROR web output must be an object with sections and states arrays"
            )
        web = web_data.get("sections")
        web_states = web_data.get("states")
        if not isinstance(web, list) or not isinstance(web_states, list):
            raise SystemExit(
                "GALLERY_PARITY_ERROR web output must be an object with sections and states arrays"
            )
        pixel_results = {}
        for section in SECTIONS:
            pixel_results[section] = pixel_equal_percent(
                os.path.join(frames_dir, f"{section}.ppm"),
                os.path.join(shots_dir, f"{section}.png"),
            )
        state_pixel_results = {}
        for state in STATES:
            state_entry = next(
                (entry for entry in native_states if entry.get("state") == state), None
            )
            mask_rects = state_entry.get("mask_rects", []) if state_entry else []
            state_pixel_results[state] = pixel_equal_percent(
                os.path.join(frames_dir, f"{state}.ppm"),
                os.path.join(states_shots_dir, f"{state}.png"),
                mask_rects,
            )

    if [entry.get("section") for entry in native] != SECTIONS:
        raise SystemExit("GALLERY_PARITY_ERROR native section catalog mismatch")
    if [entry.get("section") for entry in web] != SECTIONS:
        raise SystemExit("GALLERY_PARITY_ERROR web section catalog mismatch")
    if [entry.get("state") for entry in native_states] != STATES:
        raise SystemExit("GALLERY_PARITY_ERROR native state catalog mismatch")
    if [entry.get("state") for entry in web_states] != STATES:
        raise SystemExit("GALLERY_PARITY_ERROR web state catalog mismatch")

    errors = []
    nodes = 0
    state_nodes = 0

    def count(tree):
        return 1 + sum(count(c) for c in tree.get("children", []))

    for n_entry, w_entry in zip(native, web):
        section = n_entry["section"]
        nodes += count(n_entry["tree"])
        diff_node(section, n_entry["tree"], w_entry["tree"], errors)

    for n_entry, w_entry in zip(native_states, web_states):
        state = n_entry["state"]
        state_nodes += count(n_entry["tree"])
        diff_node(f"state:{state}", n_entry["tree"], w_entry["tree"], errors)
        mask_rects = n_entry.get("mask_rects", [])
        if not isinstance(mask_rects, list):
            errors.append(f"state:{state}.mask_rects: expected list, got {mask_rects!r}")
        elif state == "input-focused":
            if not mask_rects:
                errors.append(f"state:{state}.mask_rects: expected non-empty caret mask")
        elif mask_rects:
            errors.append(f"state:{state}.mask_rects: expected empty, got {mask_rects!r}")

    pixel_min = min(pixel_results.values())
    state_pixel_min = min(state_pixel_results.values())
    if pixel_min < 95.0:
        errors.append(
            "pixel equality below 95%: "
            + ", ".join(f"{k}={v:.2f}%" for k, v in pixel_results.items())
        )
    if state_pixel_min < 95.0:
        errors.append(
            "state pixel equality below 95%: "
            + ", ".join(f"{k}={v:.2f}%" for k, v in state_pixel_results.items())
        )
    if errors:
        sys.stderr.write("\n".join(errors[:40]) + "\n")
        raise SystemExit(
            f"GALLERY_PARITY_ERROR {len(errors)} mismatch(es) across "
            f"{len(SECTIONS)} sections and {len(STATES)} states"
        )
    print(
        f"GALLERY_PARITY ok sections={len(SECTIONS)} nodes={nodes} "
        f"states={len(STATES)} state_nodes={state_nodes} "
        f"pixel_min={pixel_min:.2f}% state_pixel_min={state_pixel_min:.2f}% "
        + " ".join(f"{k}={v:.2f}%" for k, v in pixel_results.items())
        + " "
        + " ".join(f"state_{k}={v:.2f}%" for k, v in state_pixel_results.items())
    )


if __name__ == "__main__":
    main()
