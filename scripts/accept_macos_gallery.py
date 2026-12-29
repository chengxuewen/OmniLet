#!/usr/bin/env python3
"""Single macOS acceptance entry point for the gallery parity round."""
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ACTIVE_EVIDENCE_DIR = os.path.join(ROOT, "docs", "plans", "mac-gallery-parity", "evidence")
ARCHIVED_EVIDENCE_DIR = os.path.join(ROOT, "docs", "plans", "_archive", "mac-gallery-parity", "evidence")
EVIDENCE_DIR = (
    ARCHIVED_EVIDENCE_DIR
    if os.path.isdir(ARCHIVED_EVIDENCE_DIR) and not os.path.isdir(ACTIVE_EVIDENCE_DIR)
    else ACTIVE_EVIDENCE_DIR
)
LOG_DIR = os.path.join(EVIDENCE_DIR, "logs")
REPORT_PATH = os.path.join(EVIDENCE_DIR, "acceptance-report.json")
PARITY_REPORT_PATH = os.path.join(EVIDENCE_DIR, "visual-parity-macos.json")
BODY_LOGICAL_WIDTH = 1024
BODY_LOGICAL_HEIGHT = 712
WINDOW_LOGICAL_WIDTH = 1024
WINDOW_LOGICAL_HEIGHT = 768
TOP_BAR_LOGICAL = 56
SCIM_SOURCE = "com.apple.inputmethod.SCIM.ITABC"

ACCEPTANCE_STAGES = (
    "SHELL_SYNTAX",
    "CLI_CONTRACT",
    "TEST_CEF",
    "TEST_HMI_RENDER",
    "TEST_HMI_HOST",
    "TEST_GALLERY",
    "APP_BUILD",
    "INPUT_BUILD",
    "INPUT_STATUS",
    "LIST_BACKENDS",
    "WEB_PROBE",
    "CHECK",
    "SMOKE",
    "PARITY_TESTS",
    "PARITY",
    "FAULT_INJECTION",
    "ACCEPTANCE_TESTS",
    "DOC_LANGUAGE",
    "DOC_MEMORY_BUDGET",
    "DOC_NUMBERING",
    "DOC_CITATIONS",
    "DOC_RULING_EVIDENCE",
    "DOC_MEMORY_LEDGER",
    "EVIDENCE",
)

UNVERIFIED_LIMITS = [
    {
        "environment": "1x non-Retina real display",
        "reason": "acceptance host is a Retina scale=2 display; 1x real-display parity is unmeasured",
    },
    {
        "environment": "arm64",
        "reason": "acceptance host is x86_64; arm64 CEF/WKWebView parity is unmeasured",
    },
    {
        "environment": "other macOS versions",
        "reason": "measured only on the recorded macOS version; other releases are unmeasured",
    },
]


class AcceptanceError(Exception):
    def __init__(self, stage, detail=""):
        super().__init__(detail)
        self.stage = stage
        self.detail = detail


def format_scale(value):
    number = float(value)
    if number.is_integer():
        return str(int(number))
    return f"{number:g}"


def acceptance_failure_line(stage):
    return f"GALLERY_ERROR acceptance {stage}"


def validate_acceptance_stage(stage):
    return stage in ACCEPTANCE_STAGES


def linux_check_lines():
    return [
        "GALLERY_NATIVE sections=7 input=ok edit=ok",
        "GALLERY_WEB painted=1 served=4 click=ok key=ok",
        "GALLERY_BACKENDS native_enabled=1 webgl=disabled webgpu=disabled",
        "GALLERY_CHECK ok",
    ]


def mac_check_lines(scale):
    s = format_scale(scale)
    physical_w = int(round(WINDOW_LOGICAL_WIDTH * float(scale)))
    physical_h = int(round(WINDOW_LOGICAL_HEIGHT * float(scale)))
    topbar = int(round(TOP_BAR_LOGICAL * float(scale)))
    return [
        "GALLERY_NATIVE sections=7 input=ok edit=ok",
        (
            f"GALLERY_DISPLAY logical={WINDOW_LOGICAL_WIDTH}x{WINDOW_LOGICAL_HEIGHT} "
            f"scale={s} physical={physical_w}x{physical_h} topbar={topbar}"
        ),
        "GALLERY_WEB engine=wkwebview painted=1 served=4 click=ok key=ok",
        "GALLERY_WEB engine=cef painted=1 served=4 click=ok key=ok",
        "GALLERY_BACKENDS native_enabled=1 webgl=disabled webgpu=disabled",
        f"GALLERY_CHECK ok scale={s}",
    ]


def validate_display_line(line, scale):
    errors = []
    match = re.fullmatch(
        r"GALLERY_DISPLAY logical=(\d+)x(\d+) scale=(\S+) physical=(\d+)x(\d+) topbar=(\d+)",
        line.strip(),
    )
    if not match:
        return [f"BAD_DISPLAY_LINE {line!r}"]
    lw, lh, actual_scale, pw, ph, topbar = match.groups()
    expected_scale = format_scale(scale)
    want_w = int(round(WINDOW_LOGICAL_WIDTH * float(scale)))
    want_h = int(round(WINDOW_LOGICAL_HEIGHT * float(scale)))
    want_top = int(round(TOP_BAR_LOGICAL * float(scale)))
    if (
        int(lw) != WINDOW_LOGICAL_WIDTH
        or int(lh) != WINDOW_LOGICAL_HEIGHT
        or actual_scale != expected_scale
        or int(pw) != want_w
        or int(ph) != want_h
        or int(topbar) != want_top
    ):
        errors.append(
            f"SCALE_DIMENSION_MISMATCH expected physical={want_w}x{want_h} "
            f"scale={expected_scale} topbar={want_top} got {line.strip()}"
        )
    return errors


def validate_check_lines(lines, platform_name="macos", scale=2):
    if isinstance(lines, str):
        raw = [line.strip() for line in lines.splitlines()]
    else:
        raw = [str(line).strip() for line in lines]
    actual = [line for line in raw if line.startswith("GALLERY_")]
    if platform_name == "macos":
        expected = mac_check_lines(scale)
    elif platform_name == "linux":
        expected = linux_check_lines()
    else:
        return [f"UNKNOWN_PLATFORM {platform_name}"]
    errors = []
    for line in expected:
        if line not in actual:
            errors.append(f"MISSING_LINE {line}")
    for line in actual:
        if line not in expected:
            errors.append(f"UNEXPECTED_LINE {line}")
    if not errors and actual != expected:
        errors.append("LINE_ORDER_MISMATCH")
    if platform_name == "macos":
        for line in actual:
            if line.startswith("GALLERY_DISPLAY "):
                errors.extend(validate_display_line(line, scale))
    return errors


def linux_smoke_line():
    return (
        "GALLERY_WINDOW_SMOKE native=ok web=ok toggle=ok sections=7 "
        "caret=exact input=xtest"
    )


def mac_smoke_line(scale):
    return (
        "GALLERY_WINDOW_SMOKE native=ok web=ok cef=ok toggle=ok sections=7 "
        "caret=exact edit=ok state=ok ime=ok clipboard=ok keymap=ok "
        f"input=cgevent scale={format_scale(scale)}"
    )


def validate_smoke_line(line, platform_name="macos", scale=2):
    expected = mac_smoke_line(scale) if platform_name == "macos" else linux_smoke_line()
    if line.strip() == expected:
        return []
    return [f"SMOKE_LINE_MISMATCH expected={expected!r} got={line.strip()!r}"]


def validate_error_line(text, stage, reason=None):
    lines = [line.strip() for line in str(text).splitlines()]
    if reason is None:
        prefix = f"GALLERY_ERROR {stage} "
        if any(line.startswith(prefix) for line in lines):
            return []
        return [f"MISSING_ERROR_LINE {prefix.rstrip()}"]
    expected = f"GALLERY_ERROR {stage} {reason}"
    if expected in lines:
        return []
    return [f"MISSING_ERROR_LINE {expected}"]


def validate_probe_line(line, engine, scale):
    pattern = (
        rf"^GALLERY_WEB_PROBE engine={re.escape(engine)} loaded=1 served=(\d+) "
        rf"bridge=ok scale={re.escape(format_scale(scale))}$"
    )
    match = re.fullmatch(pattern, line.strip())
    if not match:
        return [f"PROBE_LINE_MISMATCH engine={engine} got={line.strip()!r}"]
    if int(match.group(1)) < 4:
        return [f"PROBE_SERVED_TOO_LOW engine={engine} served={match.group(1)}"]
    return []


def input_status_errors(text):
    try:
        data = json.loads(text)
    except Exception as error:
        return [f"INPUT_STATUS_JSON_INVALID {error}"]
    errors = []
    if data.get("axTrusted") is not True:
        errors.append("AX_TRUSTED_MISSING")
    sources = data.get("sources")
    if not isinstance(sources, list) or SCIM_SOURCE not in sources:
        errors.append("INPUT_SOURCE_MISSING")
    if not isinstance(data.get("inputSource"), str):
        errors.append("INPUT_SOURCE_FIELD_MISSING")
    return errors


def list_backends_errors(text):
    lines = [line.strip() for line in text.splitlines()]
    errors = []
    if not any(line.startswith("BACKEND id=metal ") and "status=enabled" in line for line in lines):
        errors.append("METAL_BACKEND_NOT_ENABLED")
    wk = [line for line in lines if line.startswith("WEB_ENGINE id=wkwebview ")]
    cef = [line for line in lines if line.startswith("WEB_ENGINE id=cef ")]
    if not wk or "status=enabled" not in wk[0] or "default=1" not in wk[0]:
        errors.append("WKWEBVIEW_BACKEND_LINE_INVALID")
    if not cef or "status=enabled" not in cef[0]:
        errors.append("CEF_BACKEND_LINE_NOT_ENABLED")
    return errors


def parity_errors(stdout, stderr, returncode, scale, report_path=PARITY_REPORT_PATH):
    errors = []
    if returncode != 0:
        errors.append(f"PARITY_RC {returncode}")
    lines = [line.strip() for line in stdout.splitlines()]
    engine_lines = {}
    for engine in ("wkwebview", "cef"):
        matches = [
            line
            for line in lines
            if line.startswith(f"GALLERY_PARITY engine={engine} ")
        ]
        if len(matches) != 1:
            errors.append(f"PARITY_ENGINE_LINE_MISSING {engine}")
            continue
        match = re.fullmatch(
            rf"GALLERY_PARITY engine={engine} pixel_min=(\d+(?:\.\d+)?)% "
            r"state_pixel_min=(\d+(?:\.\d+)?)%",
            matches[0],
        )
        if not match:
            errors.append(f"PARITY_ENGINE_LINE_INVALID {matches[0]!r}")
            continue
        pixel_min = float(match.group(1))
        state_pixel_min = float(match.group(2))
        if pixel_min < 95.0 or state_pixel_min < 95.0:
            errors.append(
                f"PARITY_BELOW_95 {engine} pixel_min={pixel_min:.2f}% state_pixel_min={state_pixel_min:.2f}%"
            )
        engine_lines[engine] = (pixel_min, state_pixel_min)
    if "GALLERY_PARITY ok" not in lines:
        errors.append("PARITY_OK_LINE_MISSING")
    if "GALLERY_ERROR parity" in stderr:
        errors.append("PARITY_ERROR_STDERR")
    try:
        report = json.load(open(report_path))
    except Exception as error:
        errors.append(f"PARITY_REPORT_UNREADABLE {error}")
        return errors
    if report.get("passed") is not True:
        errors.append("PARITY_REPORT_NOT_PASSED")
    if report.get("scale_measured") != float(scale):
        errors.append("PARITY_REPORT_SCALE_MISMATCH")
    engines = {entry.get("engine"): entry for entry in report.get("engines", [])}
    want_w = int(round(BODY_LOGICAL_WIDTH * float(scale)))
    want_h = int(round(BODY_LOGICAL_HEIGHT * float(scale)))
    for engine in ("wkwebview", "cef"):
        entry = engines.get(engine)
        if not entry:
            errors.append(f"PARITY_REPORT_ENGINE_MISSING {engine}")
            continue
        if entry.get("passed") is not True:
            errors.append(f"PARITY_REPORT_ENGINE_FAILED {engine}")
        for key in ("native_frame", "engine_frame"):
            frame = entry.get(key, {})
            if (frame.get("width"), frame.get("height")) != (want_w, want_h):
                errors.append(f"PARITY_REPORT_FRAME_MISMATCH {engine} {key}")
        if entry.get("pixel_min", 0.0) < 95.0 or entry.get("state_pixel_min", 0.0) < 95.0:
            errors.append(f"PARITY_REPORT_PIXEL_THRESHOLD {engine}")
    return errors


def acceptance_report_errors(report):
    errors = []
    if not isinstance(report, dict):
        return ["report must be an object"]
    for key in ("platform", "scale_measured", "stages", "unverified", "passed"):
        if key not in report:
            errors.append(f"missing {key}")
    scale = report.get("scale_measured")
    if not isinstance(scale, (int, float)) or scale <= 0:
        errors.append("invalid scale_measured")
    platform_info = report.get("platform")
    if not isinstance(platform_info, dict):
        errors.append("platform must be an object")
    else:
        for key in ("system", "arch", "macos_version", "scale"):
            if key not in platform_info:
                errors.append(f"platform missing {key}")
    stages = report.get("stages")
    if not isinstance(stages, list) or not stages:
        errors.append("stages must be a non-empty list")
        stages = []
    seen = set()
    for entry in stages:
        if not isinstance(entry, dict):
            errors.append("stage entry must be an object")
            continue
        name = entry.get("name")
        status = entry.get("status")
        if not validate_acceptance_stage(name):
            errors.append(f"unknown stage name {name!r}")
        if name in seen:
            errors.append(f"duplicate stage {name}")
        seen.add(name)
        if status not in ("passed", "failed"):
            errors.append(f"stage {name} invalid status {status!r}")
        if "command" not in entry:
            errors.append(f"stage {name} missing command")
    unverified = report.get("unverified")
    if not isinstance(unverified, list) or not unverified:
        errors.append("unverified declarations missing")
    else:
        text = " ".join(json.dumps(item) for item in unverified).lower()
        for token in ("non-retina", "arm64", "other macos"):
            if token not in text:
                errors.append(f"unverified declaration missing {token}")
    if report.get("passed") is True:
        if any(entry.get("status") != "passed" for entry in stages if isinstance(entry, dict)):
            errors.append("passed report contains failed stage")
    return errors


def tool_env():
    env = os.environ.copy()
    if not any(
        os.path.exists(os.path.join(path, "ninja"))
        for path in env.get("PATH", "").split(os.pathsep)
    ):
        mise_root = os.path.expanduser("~/.local/share/mise/installs/ninja")
        if os.path.isdir(mise_root):
            for name in sorted(os.listdir(mise_root)):
                bin_dir = os.path.join(mise_root, name, "bin")
                if os.path.exists(os.path.join(bin_dir, "ninja")):
                    env["PATH"] = bin_dir + os.pathsep + env.get("PATH", "")
    env.setdefault("OMNILET_MACOS_INPUT_HELPER", os.path.join(ROOT, "build", "gallery", "macos_input"))
    return env


def detect_scale(env):
    try:
        proc = subprocess.run(
            [
                "swift",
                "-e",
                "import AppKit; import Foundation; print(NSScreen.mainScreen?.backingScaleFactor ?? 1)",
            ],
            capture_output=True,
            text=True,
            env=env,
            timeout=30,
        )
        if proc.returncode == 0:
            value = float(proc.stdout.strip().splitlines()[-1])
            if value > 0:
                return value
    except Exception:
        pass
    return 2.0


def write_png_rgb(path, width, height, rgb):
    def chunk(kind, payload):
        return (
            len(payload).to_bytes(4, "big")
            + kind
            + payload
            + zlib.crc32(kind + payload).to_bytes(4, "big")
        )

    raw = bytearray()
    stride = width * 3
    for y in range(height):
        raw.append(0)
        raw.extend(rgb[y * stride:(y + 1) * stride])
    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", width.to_bytes(4, "big") + height.to_bytes(4, "big") + bytes((8, 2, 0, 0, 0)))
    png += chunk(b"IDAT", zlib.compress(bytes(raw), 6))
    png += chunk(b"IEND", b"")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as handle:
        handle.write(png)


def ppm_to_png(ppm_path, png_path):
    data = open(ppm_path, "rb").read()
    parts = data.split(b"\n", 3)
    if parts[0] != b"P6":
        raise ValueError(f"bad PPM {ppm_path}")
    width, height = (int(v) for v in parts[1].split())
    write_png_rgb(png_path, width, height, parts[3])


class Runner:
    def __init__(self, env, scale):
        self.env = env
        self.scale = scale
        self.stages = []
        self.started = None

    def _log_path(self, name):
        index = len(self.stages) + 1
        return os.path.join(LOG_DIR, f"{index:02d}-{name.lower()}.log")

    def record(self, name, command, log_text, returncode, status, details=None):
        os.makedirs(LOG_DIR, exist_ok=True)
        log_path = self._log_path(name)
        with open(log_path, "w") as handle:
            handle.write(f"$ {command}\n")
            handle.write(log_text)
            handle.write(f"\n[exit={returncode}]\n")
        entry = {
            "name": name,
            "command": command,
            "status": status,
            "returncode": returncode,
            "log": os.path.relpath(log_path, ROOT),
        }
        if details:
            entry["details"] = details
        self.stages.append(entry)

    def run(self, name, cmd, env=None, expect_rc=0, timeout=600, validator=None, shell=False, cwd=ROOT):
        run_env = self.env if env is None else env
        try:
            proc = subprocess.run(
                cmd,
                cwd=cwd,
                env=run_env,
                capture_output=True,
                text=True,
                timeout=timeout,
                shell=shell,
            )
            stdout, stderr, returncode = proc.stdout, proc.stderr, proc.returncode
        except subprocess.TimeoutExpired as exc:
            stdout = exc.stdout or ""
            stderr = (exc.stderr or "") + f"\nTIMEOUT after {timeout}s\n"
            if isinstance(stdout, bytes):
                stdout = stdout.decode(errors="replace")
            if isinstance(stderr, bytes):
                stderr = stderr.decode(errors="replace")
            returncode = 124
        log_text = ""
        if stdout:
            log_text += "--- stdout ---\n" + stdout
            if not stdout.endswith("\n"):
                log_text += "\n"
        if stderr:
            log_text += "--- stderr ---\n" + stderr
            if not stderr.endswith("\n"):
                log_text += "\n"
        command_text = cmd if isinstance(cmd, str) else " ".join(cmd)
        if returncode != expect_rc:
            self.record(name, command_text, log_text, returncode, "failed")
            raise AcceptanceError(name, f"command exited {returncode}")
        details = None
        if validator is not None:
            errors, details = validator(stdout, stderr, returncode)
            if errors:
                self.record(name, command_text, log_text, returncode, "failed", details)
                raise AcceptanceError(name, "; ".join(errors[:5]))
        self.record(name, command_text, log_text, returncode, "passed", details)
        return stdout


    def run_multi(self, name, runs, timeout=600):
        logs = []
        details = []
        commands = []
        for cmd, options in runs:
            run_env = options.get("env", self.env)
            shell = options.get("shell", False)
            validator = options.get("validator")
            expect_rc = options.get("expect_rc", 0)
            command_text = cmd if isinstance(cmd, str) else " ".join(cmd)
            commands.append(command_text)
            try:
                proc = subprocess.run(
                    cmd,
                    cwd=ROOT,
                    env=run_env,
                    capture_output=True,
                    text=True,
                    timeout=options.get("timeout", timeout),
                    shell=shell,
                )
                stdout, stderr, returncode = proc.stdout, proc.stderr, proc.returncode
            except subprocess.TimeoutExpired as exc:
                stdout = exc.stdout or ""
                stderr = (exc.stderr or "") + "\nTIMEOUT\n"
                returncode = 124
            logs.append(f"$ {command_text}\n--- stdout ---\n{stdout}\n--- stderr ---\n{stderr}\n[exit={returncode}]\n")
            if returncode != expect_rc:
                self.record(name, " ; ".join(commands), "".join(logs), returncode, "failed")
                raise AcceptanceError(name, f"command exited {returncode}: {command_text}")
            if validator is not None:
                errors, detail = validator(stdout, stderr, returncode)
                if errors:
                    self.record(name, " ; ".join(commands), "".join(logs), returncode, "failed", details)
                    raise AcceptanceError(name, "; ".join(errors[:5]))
                details.append(detail)
            else:
                details.append(None)
        self.record(name, "; ".join(commands), "".join(logs), 0, "passed", details)
        return details

def validator_lines(validator):
    def wrapped(stdout, stderr, returncode):
        errors = validator(stdout)
        return errors, None

    return wrapped


def build_report(runner, scale, passed, platform_info):
    report = {
        "platform": platform_info,
        "scale_measured": scale,
        "stages": runner.stages,
        "unverified": UNVERIFIED_LIMITS,
        "passed": passed,
        "notes": [
            "candidate-window screenshot: not captured (screen-recording permission not asserted; OSR/WK scale-2 frames captured)",
            "Linux regression gates are executed on a Linux host and are out of scope on this macOS host",
        ],
    }
    return report


def write_report(report):
    os.makedirs(EVIDENCE_DIR, exist_ok=True)
    with open(REPORT_PATH, "w") as handle:
        json.dump(report, handle, indent=2, sort_keys=True)
        handle.write("\n")


def run_acceptance():
    if sys.platform != "darwin":
        raise AcceptanceError("SHELL_SYNTAX", "acceptance runner is macOS-only")
    env = tool_env()
    scale = detect_scale(env)
    runner = Runner(env, scale)
    os.makedirs(LOG_DIR, exist_ok=True)
    platform_info = {
        "system": platform.system(),
        "arch": platform.machine(),
        "macos_version": platform.mac_ver()[0],
        "scale": scale,
    }
    try:
        shell_files = (
            "omnilet.sh scripts/run_gallery.sh scripts/build_gallery_macos_app.sh "
            "scripts/build_macos_input.sh scripts/test_gallery_macos_cli.sh"
        )
        runner.run(
            "SHELL_SYNTAX",
            f"for f in {shell_files}; do bash -n \"$f\" || exit 1; done",
            shell=True,
        )
        runner.run(
            "CLI_CONTRACT",
            ["bash", "scripts/test_gallery_macos_cli.sh"],
            validator=validator_lines(
                lambda out: [] if "GALLERY_MACOS_CLI_CONTRACT ok" in out else ["CLI_CONTRACT_LINE_MISSING"]
            ),
        )
        for stage, package in (
            ("TEST_CEF", "omnilet-cef"),
            ("TEST_HMI_RENDER", "omnilet-hmi-render"),
            ("TEST_HMI_HOST", "omnilet-hmi-host"),
            ("TEST_GALLERY", "omnilet-gallery"),
        ):
            runner.run(
                stage,
                ["cargo", "test", "-p", package],
                validator=validator_lines(
                    lambda out: [] if "test result: ok" in out and "FAILED" not in out else ["CARGO_TEST_FAILED"]
                ),
            )
        runner.run("APP_BUILD", ["bash", "scripts/build_gallery_macos_app.sh"])
        runner.run("INPUT_BUILD", ["bash", "scripts/build_macos_input.sh"])
        runner.run(
            "INPUT_STATUS",
            [os.path.join(ROOT, "build", "gallery", "macos_input"), "status"],
            validator=lambda out, err, rc: (input_status_errors(out), json.loads(out)),
        )
        runner.run(
            "LIST_BACKENDS",
            ["./omnilet.sh", "gallery", "--list-backends"],
            validator=validator_lines(list_backends_errors),
        )
        probe_runs = []
        for engine in ("wkwebview", "cef"):
            probe_runs.append(
                (
                    [
                        "./omnilet.sh",
                        "gallery",
                        "--web-probe",
                        engine,
                        "--web-dir",
                        "build/gallery/web",
                        "--hmi-dir",
                        "build/gallery/hmi",
                    ],
                    {
                        "validator": lambda out, err, rc, engine=engine: (
                            validate_probe_line(
                                next(
                                    (line for line in out.splitlines() if line.startswith("GALLERY_WEB_PROBE ")),
                                    "",
                                ),
                                engine,
                                scale,
                            ),
                            next(
                                (line for line in out.splitlines() if line.startswith("GALLERY_WEB_PROBE ")),
                                "",
                            ),
                        )
                    },
                )
            )
        runner.run_multi("WEB_PROBE", probe_runs)
        runner.run(
            "CHECK",
            [
                "./omnilet.sh",
                "gallery",
                "--check",
                "--web-dir",
                "build/gallery/web",
                "--hmi-dir",
                "build/gallery/hmi",
            ],
            validator=lambda out, err, rc: (
                validate_check_lines(out, "macos", scale),
                [line for line in out.splitlines() if line.startswith("GALLERY_")],
            ),
        )
        smoke_runs = []
        for _ in range(3):
            smoke_runs.append(
                (
                    [
                        "./omnilet.sh",
                        "gallery",
                        "--smoke",
                        "--web-dir",
                        "build/gallery/web",
                        "--hmi-dir",
                        "build/gallery/hmi",
                    ],
                    {
                        "timeout": 180,
                        "validator": lambda out, err, rc: (
                            validate_smoke_line(
                                next(
                                    (line for line in out.splitlines() if line.startswith("GALLERY_WINDOW_SMOKE ")),
                                    "",
                                ),
                                "macos",
                                scale,
                            ),
                            next(
                                (line for line in out.splitlines() if line.startswith("GALLERY_WINDOW_SMOKE ")),
                                "",
                            ),
                        ),
                    },
                )
            )
        runner.run_multi("SMOKE", smoke_runs)
        runner.run(
            "PARITY_TESTS",
            ["python3.10", "-m", "unittest", "scripts/test_gallery_parity_macos.py"],
            validator=lambda out, err, rc: (
                [] if "OK" in (out + err) else ["PARITY_TESTS_FAILED"],
                None,
            ),
        )
        runner.run(
            "PARITY",
            ["python3.10", "scripts/gallery_parity.py"],
            timeout=420,
            validator=lambda out, err, rc: (
                parity_errors(out, err, rc, scale),
                [line for line in out.splitlines() if line.startswith("GALLERY_PARITY")],
            ),
        )
        # Fault injection: fail-closed or degradation lines.
        fault_fail = env.copy()
        fault_fail["OMNILET_TEST_CEF_BOOT_FAIL"] = "1"
        fault_outputs = []
        for label, args, expect_error in (
            (
                "probe",
                ["--web-probe", "cef", "--web-dir", "build/gallery/web", "--hmi-dir", "build/gallery/hmi"],
                True,
            ),
            (
                "check",
                ["--check", "--web-dir", "build/gallery/web", "--hmi-dir", "build/gallery/hmi"],
                True,
            ),
            (
                "smoke",
                ["--smoke", "--web-dir", "build/gallery/web", "--hmi-dir", "build/gallery/hmi"],
                True,
            ),
        ):
            proc = subprocess.run(
                ["./omnilet.sh", "gallery", *args],
                cwd=ROOT,
                env=fault_fail,
                capture_output=True,
                text=True,
                timeout=240,
            )
            combined = proc.stdout + "\n" + proc.stderr
            fault_outputs.append(f"--- fault {label} rc={proc.returncode} ---\n{combined}")
            errors = []
            if expect_error and proc.returncode == 0:
                errors.append(f"FAULT_{label.upper()}_DID_NOT_FAIL")
            errors.extend(validate_error_line(proc.stderr, "web_engine", "CEF_BOOT_FAILED"))
            if errors:
                # Record under FAULT_INJECTION and fail.
                runner.record(
                    "FAULT_INJECTION",
                    f"OMNILET_TEST_CEF_BOOT_FAIL=1 ./omnilet.sh gallery {label}",
                    "\n".join(fault_outputs),
                    proc.returncode,
                    "failed",
                )
                raise AcceptanceError("FAULT_INJECTION", "; ".join(errors))
        fault_list = subprocess.run(
            ["./omnilet.sh", "gallery", "--list-backends"],
            cwd=ROOT,
            env=fault_fail,
            capture_output=True,
            text=True,
            timeout=60,
        )
        fault_outputs.append(f"--- fault list-backends rc={fault_list.returncode} ---\n{fault_list.stdout}\n{fault_list.stderr}")
        cef_line = next(
            (line for line in fault_list.stdout.splitlines() if line.startswith("WEB_ENGINE id=cef ")), ""
        )
        if (
            fault_list.returncode != 0
            or "status=disabled" not in cef_line
            or "reason=CEF_BOOT_FAILED" not in cef_line
        ):
            runner.record(
                "FAULT_INJECTION",
                "OMNILET_TEST_CEF_BOOT_FAIL=1 ./omnilet.sh gallery --list-backends",
                "\n".join(fault_outputs),
                fault_list.returncode,
                "failed",
            )
            raise AcceptanceError("FAULT_INJECTION", "list-backends degradation line missing")
        # One record for all fault injections.
        os.makedirs(LOG_DIR, exist_ok=True)
        log_path = os.path.join(LOG_DIR, f"{len(runner.stages) + 1:02d}-fault_injection.log")
        with open(log_path, "w") as handle:
            handle.write("$ OMNILET_TEST_CEF_BOOT_FAIL=1 probes/check/smoke/list-backends\n")
            handle.write("\n".join(fault_outputs))
            handle.write("\n[fault-injection passed]\n")
        runner.stages.append(
            {
                "name": "FAULT_INJECTION",
                "command": "OMNILET_TEST_CEF_BOOT_FAIL=1 --web-probe cef / --check / --smoke / --list-backends",
                "status": "passed",
                "returncode": 0,
                "log": os.path.relpath(log_path, ROOT),
            }
        )
        runner.run(
            "ACCEPTANCE_TESTS",
            ["python3.10", "-m", "unittest", "scripts/test_accept_macos_gallery.py"],
            validator=lambda out, err, rc: (
                [] if "OK" in (out + err) else ["ACCEPTANCE_TESTS_FAILED"],
                None,
            ),
        )
        for stage, script in (
            ("DOC_LANGUAGE", "scripts/language-gate.py"),
            ("DOC_MEMORY_BUDGET", "scripts/check-memory-budget.py"),
            ("DOC_NUMBERING", "scripts/check-numbering.py"),
            ("DOC_CITATIONS", "scripts/gate-citations.py"),
            ("DOC_RULING_EVIDENCE", "scripts/gate-ruling-evidence.py"),
            ("DOC_MEMORY_LEDGER", "scripts/gate-memory-ledger.py"),
        ):
            runner.run(stage, ["python3.10", script])
        # Evidence: planted-red output and scale-2 frame screenshots.
        planted = subprocess.run(
            [
                "python3.10",
                "-m",
                "unittest",
                "scripts.test_gallery_parity_macos.MacGalleryParityTests.test_shifted_style_fails_structure_and_pixels",
                "-v",
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=60,
        )
        with open(os.path.join(EVIDENCE_DIR, "parity-planted-red.log"), "w") as handle:
            handle.write(planted.stdout)
            handle.write(planted.stderr)
        if planted.returncode != 0:
            raise AcceptanceError("EVIDENCE", "planted-red fixture failed")
        with tempfile.TemporaryDirectory(prefix="omnilet-accept-frames-") as tmp:
            app = os.path.join(ROOT, "build", "gallery", "OmniLet Gallery.app", "Contents", "MacOS", "OmniLet Gallery")
            frames_dir = os.path.join(EVIDENCE_DIR, "frames")
            os.makedirs(frames_dir, exist_ok=True)
            for engine in ("native", "wkwebview", "cef"):
                dump_path = os.path.join(tmp, f"{engine}.json")
                proc = subprocess.run(
                    [
                        app,
                        "--web-dir",
                        os.path.join(ROOT, "build", "gallery", "web"),
                        "--hmi-dir",
                        os.path.join(ROOT, "build", "gallery", "hmi"),
                        "--dump-layout",
                        engine,
                        dump_path,
                    ],
                    cwd=ROOT,
                    env=env,
                    capture_output=True,
                    text=True,
                    timeout=180,
                )
                if proc.returncode != 0:
                    raise AcceptanceError("EVIDENCE", f"frame dump failed for {engine}: {proc.stderr[-400:]}")
                ppm = os.path.join(tmp, f"{engine}-frames", "layout.ppm")
                ppm_to_png(ppm, os.path.join(frames_dir, f"{engine}-layout.png"))
        # Write environment/limits note.
        with open(os.path.join(EVIDENCE_DIR, "environment-limits.md"), "w") as handle:
            handle.write("# macOS gallery acceptance environment limits\n\n")
            handle.write(
                f"- Host: {platform_info['system']} {platform_info['macos_version']} "
                f"{platform_info['arch']} scale={format_scale(scale)}\n"
            )
            for item in UNVERIFIED_LIMITS:
                handle.write(f"- Unverified: {item['environment']} - {item['reason']}\n")
            handle.write(
                "- Candidate-window screenshot: best-effort not captured; "
                "scale-2 native/WKWebView/CEF layout frames are in `evidence/frames/`\n"
            )
        os.makedirs(LOG_DIR, exist_ok=True)
        evidence_log = os.path.join(LOG_DIR, f"{len(runner.stages) + 1:02d}-evidence.log")
        with open(evidence_log, "w") as handle:
            handle.write("planted-red fixture passed; scale-2 frames written; environment limits written\n")
        runner.stages.append(
            {
                "name": "EVIDENCE",
                "command": "planted-red fixture + scale-2 frame export + environment limits",
                "status": "passed",
                "returncode": 0,
                "log": os.path.relpath(evidence_log, ROOT),
            }
        )
        report = build_report(runner, scale, True, platform_info)
        errors = acceptance_report_errors(report)
        if errors:
            raise AcceptanceError("EVIDENCE", "; ".join(errors[:5]))
        write_report(report)
        print(f"GALLERY_MACOS_ACCEPTANCE ok scale={format_scale(scale)}")
        return 0
    except AcceptanceError as error:
        report = build_report(runner, scale, False, platform_info)
        try:
            write_report(report)
        except Exception:
            pass
        sys.stderr.write(acceptance_failure_line(error.stage) + "\n")
        if error.detail:
            sys.stderr.write(f"detail: {error.detail}\n")
        return 1
    except Exception as error:
        report = build_report(runner, scale, False, platform_info)
        try:
            write_report(report)
        except Exception:
            pass
        sys.stderr.write(acceptance_failure_line("EVIDENCE") + "\n")
        sys.stderr.write(f"detail: {error}\n")
        return 1


def main():
    return run_acceptance()


if __name__ == "__main__":
    raise SystemExit(main())
