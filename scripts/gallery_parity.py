#!/usr/bin/env python3
"""Gate: native HMI and web gallery layout/style parity across 15 sections (two groups) and 10 states.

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
FUNCTIONAL_SECTIONS = ["layout", "text", "buttons", "lists", "state", "input", "updates"]
CANVAS_SECTIONS = ["hello", "colors", "paths", "transform", "font", "align", "stress", "pointer"]
SECTIONS = FUNCTIONAL_SECTIONS + CANVAS_SECTIONS
FUNCTIONAL_PIXEL_MIN = 97.30
CANVAS_PIXEL_MIN = 95.0
STATE_PIXEL_MIN = 97.30
canvas_pixel_min = CANVAS_PIXEL_MIN
CANVAS_CHANNEL_TOLERANCE = 2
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


def run(cmd, cwd=ROOT, env=None, error_prefix="GALLERY_PARITY_ERROR"):
    proc = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, env=env)
    if proc.returncode != 0:
        sys.stderr.write(proc.stdout)
        sys.stderr.write(proc.stderr)
        raise SystemExit(f"{error_prefix} command failed: {' '.join(cmd)}")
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


def pixel_equal_percent(native_ppm, web_png, mask_rects=(), tolerance=0):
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
        if tolerance == 0:
            if nrgb[offset:offset + 3] == wrgb[offset:offset + 3]:
                equal += 1
        elif max(
            abs(nrgb[offset] - wrgb[offset]),
            abs(nrgb[offset + 1] - wrgb[offset + 1]),
            abs(nrgb[offset + 2] - wrgb[offset + 2]),
        ) <= tolerance:
            equal += 1
    return equal * 100.0 / total



BODY_LOGICAL_WIDTH = 1024
BODY_LOGICAL_HEIGHT = 712
PARITY_THRESHOLD = FUNCTIONAL_PIXEL_MIN
ALLOWED_MASK_STATES = {"input-focused"}


def downscale_box(rgb, width, height, factor):
    """Deterministic box-average downscale of an RGB byte buffer."""
    if factor == 1:
        return width, height, rgb
    if factor < 1:
        raise ValueError(f"invalid downscale factor {factor}")
    if width % factor != 0 or height % factor != 0:
        raise ValueError(
            f"frame {width}x{height} is not divisible by scale factor {factor}"
        )
    new_width = width // factor
    new_height = height // factor
    area = factor * factor
    out = bytearray(new_width * new_height * 3)
    for channel in range(3):
        plane = rgb[channel::3]
        column = bytearray(new_width * new_height)
        for y in range(new_height):
            rows = [
                plane[(y * factor + dy) * width:(y * factor + dy + 1) * width]
                for dy in range(factor)
            ]
            slices = [row[dx::factor] for row in rows for dx in range(factor)]
            column[y * new_width:(y + 1) * new_width] = bytes(
                (sum(values) + area // 2) // area for values in zip(*slices)
            )
        out[channel::3] = column
    return new_width, new_height, bytes(out)


def equal_percent_rgb(native_rgb, engine_rgb, width, height, mask_rects=(), tolerance=0):
    """Exact RGB equality percent on two same-size normalized buffers."""
    masked = bytearray(width * height)
    for rect in mask_rects:
        if len(rect) != 4:
            raise SystemExit(f"GALLERY_ERROR parity bad mask rect {rect!r}")
        x, y, mw, mh = (int(v) for v in rect)
        x0, x1 = max(0, x), min(width, x + mw)
        if x1 <= x0:
            continue
        for yy in range(max(0, y), min(height, y + mh)):
            start = yy * width
            masked[start + x0:start + x1] = b"\x01" * (x1 - x0)
    total = width * height - sum(masked)
    if total <= 0:
        raise SystemExit("GALLERY_ERROR parity mask covers the whole frame")
    equal = 0
    for index in range(width * height):
        if masked[index]:
            continue
        offset = index * 3
        if tolerance == 0:
            if native_rgb[offset:offset + 3] == engine_rgb[offset:offset + 3]:
                equal += 1
        elif max(
            abs(native_rgb[offset] - engine_rgb[offset]),
            abs(native_rgb[offset + 1] - engine_rgb[offset + 1]),
            abs(native_rgb[offset + 2] - engine_rgb[offset + 2]),
        ) <= tolerance:
            equal += 1
    return equal * 100.0 / total


def compare_normalized_frames(native_rgb, engine_rgb, width, height, factor, mask_rects=()):
    """Pixel equality after normalize-to-logical box-average downscale."""
    nw, nh, nrgb = downscale_box(native_rgb, width, height, factor)
    ew, eh, ergb = downscale_box(engine_rgb, width, height, factor)
    if (nw, nh) != (ew, eh):
        raise SystemExit(
            f"GALLERY_PARITY_ERROR normalized frame size native={nw}x{nh} engine={ew}x{eh}"
        )
    return equal_percent_rgb(nrgb, ergb, nw, nh, mask_rects)


def normalized_pixel_equal_percent(native_ppm, engine_ppm, factor, mask_rects=()):
    nw, nh, nrgb = read_ppm(native_ppm)
    ew, eh, ergb = read_ppm(engine_ppm)
    if (nw, nh) != (ew, eh):
        raise SystemExit(
            f"GALLERY_ERROR parity frame size native={nw}x{nh} engine={ew}x{eh}"
        )
    return compare_normalized_frames(nrgb, ergb, nw, nh, factor, mask_rects)


def threshold_and_mask_errors(engine, pixel_min, state_pixel_min, masks, section_pixels=None):
    errors = []
    if section_pixels:
        for section, value in section_pixels.items():
            threshold = CANVAS_PIXEL_MIN if section in CANVAS_SECTIONS else FUNCTIONAL_PIXEL_MIN
            if value < threshold:
                errors.append(
                    f"{engine}: section {section} pixel equality {value:.2f}% below {threshold:.2f}%"
                )
    elif pixel_min < PARITY_THRESHOLD:
        errors.append(
            f"{engine}: pixel equality below {PARITY_THRESHOLD:.2f}%: {pixel_min:.2f}%"
        )
    if state_pixel_min < STATE_PIXEL_MIN:
        errors.append(
            f"{engine}: state pixel equality below {STATE_PIXEL_MIN:.2f}%: {state_pixel_min:.2f}%"
        )
    for state, rects in masks.items():
        if state in ALLOWED_MASK_STATES:
            if not rects:
                errors.append(f"{engine}: state:{state}.mask_rects: expected non-empty caret mask")
        elif rects:
            errors.append(f"{engine}: state:{state}.mask_rects: expected empty, got {rects!r}")
    return errors


def macos_report_schema_errors(report, scale=None):
    errors = []
    required = (
        "engine",
        "scale_measured",
        "native_frame",
        "engine_frame",
        "pixel_min",
        "state_pixel_min",
        "masks",
        "passed",
    )
    if not isinstance(report, dict):
        return ["macos parity report must be an object"]
    if "engines" not in report:
        errors.append("macos parity report missing engines list")
        engines = []
    else:
        engines = report.get("engines")
        if not isinstance(engines, list) or not engines:
            errors.append("macos parity report engines must be a non-empty list")
            engines = []
    expected_scale = scale if scale is not None else report.get("scale_measured")
    if not isinstance(expected_scale, (int, float)) or expected_scale <= 0:
        errors.append("macos parity report scale_measured missing or invalid")
    for entry in engines:
        if not isinstance(entry, dict):
            errors.append("engine entry must be an object")
            continue
        for key in required:
            if key not in entry:
                errors.append(f"engine entry missing {key}")
        entry_scale = entry.get("scale_measured")
        for frame_key in ("native_frame", "engine_frame"):
            frame = entry.get(frame_key)
            if not isinstance(frame, dict):
                errors.append(f"engine {entry.get('engine')} {frame_key} must be an object")
                continue
            width = frame.get("width")
            height = frame.get("height")
            if not isinstance(expected_scale, (int, float)):
                continue
            want_w = int(round(BODY_LOGICAL_WIDTH * expected_scale))
            want_h = int(round(BODY_LOGICAL_HEIGHT * expected_scale))
            if (width, height) != (want_w, want_h):
                errors.append(
                    f"engine {entry.get('engine')} {frame_key} {width}x{height} != {want_w}x{want_h}"
                )
        if entry_scale != expected_scale:
            errors.append(
                f"engine {entry.get('engine')} scale_measured {entry_scale} != {expected_scale}"
            )
    if "native_frame" in report and isinstance(report["native_frame"], dict):
        want_w = int(round(BODY_LOGICAL_WIDTH * expected_scale)) if isinstance(expected_scale, (int, float)) else None
        want_h = int(round(BODY_LOGICAL_HEIGHT * expected_scale)) if isinstance(expected_scale, (int, float)) else None
        if want_w is not None and (
            report["native_frame"].get("width"),
            report["native_frame"].get("height"),
        ) != (want_w, want_h):
            errors.append("top-level native_frame dimension mismatch")
    for key in ("scale_measured", "native_frame", "masks", "passed"):
        if key not in report:
            errors.append(f"macos parity report missing {key}")
    return errors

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



def mac_tool_env():
    env = os.environ.copy()
    if not any(
        os.path.exists(os.path.join(p, "ninja")) for p in env.get("PATH", "").split(os.pathsep)
    ):
        home = os.path.expanduser("~")
        candidates = []
        mise_root = os.path.join(home, ".local", "share", "mise", "installs", "ninja")
        if os.path.isdir(mise_root):
            for name in sorted(os.listdir(mise_root)):
                bin_dir = os.path.join(mise_root, name, "bin")
                if os.path.exists(os.path.join(bin_dir, "ninja")):
                    candidates.append(bin_dir)
        if candidates:
            env["PATH"] = candidates[-1] + os.pathsep + env.get("PATH", "")
    return env


def mac_gallery_binary():
    return os.path.join(
        ROOT, "build", "gallery", "OmniLet Gallery.app", "Contents", "MacOS", "OmniLet Gallery"
    )


def dump_mac_engine(engine, web_dir, hmi_dir, out_path, env):
    run(
        [
            mac_gallery_binary(),
            "--web-dir",
            web_dir,
            "--hmi-dir",
            hmi_dir,
            "--dump-layout",
            engine,
            out_path,
        ],
        env=env,
        error_prefix="GALLERY_ERROR parity",
    )


def run_macos_parity():
    env = mac_tool_env()
    run(["bash", os.path.join(ROOT, "scripts", "build_gallery_macos_app.sh")], env=env)
    with tempfile.TemporaryDirectory(prefix="omnilet-gallery-parity-mac-") as tmp:
        web_dir = os.path.join(tmp, "web")
        hmi_dir = os.path.join(tmp, "hmi")
        compile_target("web", web_dir)
        compile_target("hmi", hmi_dir)
        dumps = {}
        for engine in ("native", "wkwebview", "cef"):
            path = os.path.join(tmp, f"{engine}.json")
            dump_mac_engine(engine, web_dir, hmi_dir, path, env)
            dumps[engine] = (path, json.loads(open(path).read()))
        native_path, native = dumps["native"]
        if native.get("engine") != "native":
            raise SystemExit("GALLERY_ERROR parity native dump engine mismatch")
        scale = native.get("scale_measured")
        if not isinstance(scale, (int, float)) or scale <= 0:
            raise SystemExit("GALLERY_ERROR parity native dump scale_measured invalid")
        factor = int(round(scale))
        if abs(scale - factor) > 1e-6 or factor < 1:
            raise SystemExit(f"GALLERY_ERROR parity unsupported scale {scale!r}")
        if [e.get("section") for e in native["sections"]] != SECTIONS:
            raise SystemExit("GALLERY_ERROR parity native section catalog mismatch")
        if [e.get("state") for e in native["states"]] != STATES:
            raise SystemExit("GALLERY_ERROR parity native state catalog mismatch")
        native_frame = {"width": int(round(BODY_LOGICAL_WIDTH * scale)), "height": int(round(BODY_LOGICAL_HEIGHT * scale))}
        masks = {
            entry["state"]: entry.get("mask_rects", [])
            for entry in native["states"]
        }
        policy_errors = threshold_and_mask_errors("native", 100.0, 100.0, masks)
        if policy_errors:
            raise SystemExit("GALLERY_ERROR parity " + "; ".join(policy_errors[:5]))
        native_frames_dir = os.path.join(os.path.dirname(native_path), native.get("frames_dir", ""))
        native_norm = {}
        for entry in native["sections"]:
            frame_path = os.path.join(native_frames_dir, entry["frame"])
            w, h, rgb = read_ppm(frame_path)
            if (w, h) != (native_frame["width"], native_frame["height"]):
                raise SystemExit(f"GALLERY_ERROR parity native frame {w}x{h} != {native_frame['width']}x{native_frame['height']}")
            native_norm[entry["section"]] = downscale_box(rgb, w, h, factor)
        for entry in native["states"]:
            frame_path = os.path.join(native_frames_dir, entry["frame"])
            w, h, rgb = read_ppm(frame_path)
            if (w, h) != (native_frame["width"], native_frame["height"]):
                raise SystemExit(f"GALLERY_ERROR parity native frame {w}x{h} != {native_frame['width']}x{native_frame['height']}")
            native_norm[entry["state"]] = downscale_box(rgb, w, h, factor)

        errors = []
        engine_reports = []
        for engine in ("wkwebview", "cef"):
            dump_path, data = dumps[engine]
            if data.get("engine") != engine:
                raise SystemExit(f"GALLERY_ERROR parity {engine} dump engine mismatch")
            if data.get("scale_measured") != scale:
                raise SystemExit(
                    f"GALLERY_ERROR parity {engine} scale_measured {data.get('scale_measured')!r} != {scale!r}"
                )
            if [e.get("section") for e in data["sections"]] != SECTIONS:
                errors.append(f"{engine}: section catalog mismatch")
            if [e.get("state") for e in data["states"]] != STATES:
                errors.append(f"{engine}: state catalog mismatch")
            engine_errors = []
            for n_entry, w_entry in zip(native["sections"], data["sections"]):
                diff_node(n_entry["section"], n_entry["tree"], w_entry["tree"], engine_errors)
            for n_entry, w_entry in zip(native["states"], data["states"]):
                diff_node(f"state:{n_entry['state']}", n_entry["tree"], w_entry["tree"], engine_errors)
            errors.extend(f"{engine}: {message}" for message in engine_errors)
            frames_dir = os.path.join(os.path.dirname(dump_path), data.get("frames_dir", ""))
            section_pixels = {}
            state_pixels = {}
            engine_frame = None
            for entry in data["sections"]:
                name = entry["section"]
                frame_path = os.path.join(frames_dir, entry["frame"])
                w, h, rgb = read_ppm(frame_path)
                if engine_frame is None:
                    engine_frame = {"width": w, "height": h}
                if (w, h) != (native_frame["width"], native_frame["height"]):
                    errors.append(f"{engine}: section {name} frame {w}x{h} != {native_frame['width']}x{native_frame['height']}")
                    continue
                ew, eh, ergb = downscale_box(rgb, w, h, factor)
                nw, nh, nrgb = native_norm[name]
                if (nw, nh) != (ew, eh):
                    errors.append(f"{engine}: section {name} normalized size mismatch")
                    continue
                section_pixels[name] = equal_percent_rgb(
                    nrgb, ergb, nw, nh,
                    tolerance=CANVAS_CHANNEL_TOLERANCE if name in CANVAS_SECTIONS else 0,
                )
            for entry in data["states"]:
                name = entry["state"]
                frame_path = os.path.join(frames_dir, entry["frame"])
                w, h, rgb = read_ppm(frame_path)
                if engine_frame is None:
                    engine_frame = {"width": w, "height": h}
                if (w, h) != (native_frame["width"], native_frame["height"]):
                    errors.append(f"{engine}: state {name} frame {w}x{h} != {native_frame['width']}x{native_frame['height']}")
                    continue
                ew, eh, ergb = downscale_box(rgb, w, h, factor)
                nw, nh, nrgb = native_norm[name]
                if (nw, nh) != (ew, eh):
                    errors.append(f"{engine}: state {name} normalized size mismatch")
                    continue
                state_pixels[name] = equal_percent_rgb(
                    nrgb, ergb, nw, nh, masks.get(name, [])
                )
            pixel_min = min(section_pixels.values()) if section_pixels else 0.0
            state_pixel_min = min(state_pixels.values()) if state_pixels else 0.0
            policy = threshold_and_mask_errors(engine, pixel_min, state_pixel_min, masks, section_pixels)
            errors.extend(policy)
            passed = not policy and not engine_errors
            print(
                f"GALLERY_PARITY engine={engine} pixel_min={pixel_min:.2f}% "
                f"state_pixel_min={state_pixel_min:.2f}%"
            )
            engine_reports.append(
                {
                    "engine": engine,
                    "scale_measured": scale,
                    "native_frame": native_frame,
                    "engine_frame": engine_frame,
                    "pixel_min": round(pixel_min, 2),
                    "state_pixel_min": round(state_pixel_min, 2),
                    "masks": masks,
                    "passed": passed,
                    "sections": {k: round(v, 2) for k, v in section_pixels.items()},
                    "states": {k: round(v, 2) for k, v in state_pixels.items()},
                }
            )

    report = {
        "scale_measured": scale,
        "native_frame": native_frame,
        "masks": masks,
        "passed": not errors,
        "engines": engine_reports,
    }
    schema_errors = macos_report_schema_errors(report, scale)
    errors.extend(schema_errors)
    report["passed"] = not errors
    active = os.path.join(ROOT, "docs", "plans", "mac-gallery-parity", "evidence")
    archived = os.path.join(ROOT, "docs", "plans", "_archive", "mac-gallery-parity", "evidence")
    evidence_dir = active if os.path.isdir(active) or not os.path.isdir(archived) else archived
    os.makedirs(evidence_dir, exist_ok=True)
    report_path = os.path.join(evidence_dir, "visual-parity-macos.json")
    with open(report_path, "w") as handle:
        json.dump(report, handle, indent=2, sort_keys=True)
        handle.write("\n")
    if errors:
        sys.stderr.write("\n".join(errors[:40]) + "\n")
        raise SystemExit(
            "GALLERY_ERROR parity " + f"{len(errors)} mismatch(es) across {len(SECTIONS)} sections and {len(STATES)} states"
        )
    print("GALLERY_PARITY ok")

def main():
    if sys.platform == "darwin":
        run_macos_parity()
        return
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
            tolerance = CANVAS_CHANNEL_TOLERANCE if section in CANVAS_SECTIONS else 0
            pixel_results[section] = pixel_equal_percent(
                os.path.join(frames_dir, f"{section}.ppm"),
                os.path.join(shots_dir, f"{section}.png"),
                tolerance=tolerance,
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
    for section, value in pixel_results.items():
        threshold = CANVAS_PIXEL_MIN if section in CANVAS_SECTIONS else FUNCTIONAL_PIXEL_MIN
        if value < threshold:
            errors.append(f"section {section} pixel equality {value:.2f}% below {threshold:.2f}%")
    if state_pixel_min < STATE_PIXEL_MIN:
        errors.append(
            f"state pixel equality below {STATE_PIXEL_MIN:.2f}%: "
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
