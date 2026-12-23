#!/usr/bin/env python3
"""A1 renderer-level benchmark harness (D51, Adjudication 1 record-only pass).

Own runtime leg: windowed Linux CEF container (linux-host launcher recipe) over
CDP. Baseline leg: Playwright Chromium executable resolved by
compiler/tests/browser/renderer-baseline.mjs, launched windowed under the same
Xvfb display over CDP. Both legs compile/load the same prod Web package and run
the same 1500-bar chart marker + 120-frame rAF measurement.
"""
import argparse
import hashlib
import json
import math
import os
import platform
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
TESTLAB = os.path.join(ROOT, "scripts", "testlab")
PROVIDERS = os.path.join(TESTLAB, "providers")
for p in (SCRIPTS, TESTLAB, PROVIDERS):
    if p not in sys.path:
        sys.path.insert(0, p)
import cdp  # noqa: E402
import linux_host  # noqa: E402

SCHEMA_VERSION = 1
PROFILE = "renderer"
DEFAULT_FIXTURE = "compiler/tests/fixtures/perf-render"
FIXTURE_APP_ID = "dev.omnilet.perf-render"
FIXTURE_VERSION = "0.1.0"
FRAME_COUNT = 120
BARS_MARKER = 1500
MEMORY_POST_READY_SECONDS = 2.0
SAMPLE_INTERVAL_SECONDS = 0.1

FRAME_JS = """
() => new Promise((resolve, reject) => {
  const chart = document.querySelector('.omnilet-chart');
  const bars = document.querySelectorAll('.omnilet-bar').length;
  if (!chart || bars < %d) { reject(new Error('chart marker missing bars=' + bars)); return; }
  const gaps = []; let last = null; let n = 0;
  function frame(now) {
    if (last !== null) gaps.push(now - last);
    last = now; n++;
    chart.style.transform = 'translateX(' + (n %% 20) + 'px)';
    if (gaps.length < %d) requestAnimationFrame(frame); else resolve(gaps);
  }
  requestAnimationFrame(frame);
})
""" % (BARS_MARKER, FRAME_COUNT)

FIRST_PAINT_JS = """
() => new Promise((resolve, reject) => {
  const deadline = performance.now() + 15000;
  function check() {
    const bars = document.querySelectorAll('.omnilet-bar').length;
    if (bars >= %d) {
      requestAnimationFrame(() => resolve({
        bars: bars, url: location.href, ready: document.readyState,
        inner: [innerWidth, innerHeight], dpr: window.devicePixelRatio
      }));
      return;
    }
    if (performance.now() > deadline) { reject(new Error('chart marker timeout bars=' + bars)); return; }
    requestAnimationFrame(check);
  }
  requestAnimationFrame(check);
})
""" % BARS_MARKER


class ValidationError(ValueError):
    pass


class ResourceError(RuntimeError):
    def __init__(self, reason, detail=""):
        super().__init__("%s: %s" % (reason, detail))
        self.reason = reason
        self.detail = detail


def summarize_samples(values):
    if not isinstance(values, list) or not values:
        raise ValidationError("sample list must be non-empty")
    if any(isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v) or v < 0 for v in values):
        raise ValidationError("samples must be finite non-negative numbers")
    ordered = sorted(float(v) for v in values)
    p50 = statistics.median(ordered)
    p95 = ordered[min(len(ordered) - 1, max(0, math.ceil(0.95 * len(ordered)) - 1))]
    return {"median": p50, "p50": p50, "p95": p95, "max": max(ordered)}


def _numeric_list(value, field):
    if not isinstance(value, list) or not value:
        raise ValidationError("%s must be a non-empty list" % field)
    for item in value:
        if isinstance(item, bool) or not isinstance(item, (int, float)) or not math.isfinite(item) or item < 0:
            raise ValidationError("%s must contain only finite non-negative numbers" % field)


def _frame_map(value, field):
    if not isinstance(value, dict):
        raise ValidationError("%s must be an object" % field)
    for key in ("p50", "p95", "max"):
        v = value.get(key)
        if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v) or v < 0:
            raise ValidationError("%s.%s must be a finite non-negative number" % (field, key))


def validate_payload(payload):
    if not isinstance(payload, dict):
        raise ValidationError("payload must be an object")
    if payload.get("schemaVersion") != SCHEMA_VERSION:
        raise ValidationError("schemaVersion must be 1")
    status = payload.get("status")
    if status not in ("pass", "blocked"):
        raise ValidationError("status must be pass or blocked")
    if payload.get("profile") != PROFILE:
        raise ValidationError("profile must be renderer")
    if status == "blocked":
        if not isinstance(payload.get("reason"), str) or not payload["reason"].strip():
            raise ValidationError("blocked payload requires non-empty reason")
        return
    if not isinstance(payload.get("runs"), int) or payload["runs"] < 1:
        raise ValidationError("runs must be a positive integer")
    if not isinstance(payload.get("warmup"), int) or payload["warmup"] < 0:
        raise ValidationError("warmup must be a non-negative integer")
    env = payload.get("environment")
    if not isinstance(env, dict):
        raise ValidationError("environment is required")
    for key in (
        "os", "arch", "cpuModel", "cpuCount", "memoryBytes", "rustVersion",
        "nodeVersion", "chromiumVersion", "displayMode", "display", "commit",
        "containerBin", "containerProfile", "harnessSha256",
    ):
        if key not in env or env[key] in ("", None):
            raise ValidationError("environment.%s is required" % key)
    if "headless" in str(env["displayMode"]).lower():
        raise ValidationError("headless display mode cannot produce a pass payload")
    fixture = payload.get("fixture")
    if not isinstance(fixture, dict):
        raise ValidationError("fixture is required")
    for key in ("source", "sha256", "target", "mode"):
        if not isinstance(fixture.get(key), str) or not fixture[key]:
            raise ValidationError("fixture.%s is required" % key)
    if fixture.get("target") != "web" or fixture.get("mode") != "prod":
        raise ValidationError("fixture must be target=web mode=prod")
    for side in ("ownRuntime", "baseline"):
        obj = payload.get(side)
        if not isinstance(obj, dict):
            raise ValidationError("%s is required" % side)
        if side == "ownRuntime" and not (isinstance(obj.get("rendererMode"), str) and obj["rendererMode"]):
            raise ValidationError("ownRuntime.rendererMode is required")
        if side == "baseline":
            if not (isinstance(obj.get("name"), str) and obj["name"]):
                raise ValidationError("baseline.name is required")
            if not (isinstance(obj.get("version"), str) and obj["version"]):
                raise ValidationError("baseline.version is required")
        _numeric_list(obj.get("startupMs"), side + ".startupMs")
        _numeric_list(obj.get("firstPaintMs"), side + ".firstPaintMs")
        _numeric_list(obj.get("memoryPeakMb"), side + ".memoryPeakMb")
        _frame_map(obj.get("frameMs"), side + ".frameMs")
        if not isinstance(obj.get("samples"), list) or not obj["samples"]:
            raise ValidationError("%s.samples must be non-empty" % side)
    size_delta = payload["ownRuntime"].get("sizeDeltaBytes")
    if isinstance(size_delta, bool) or not isinstance(size_delta, (int, float)) or size_delta < 0:
        raise ValidationError("ownRuntime.sizeDeltaBytes must be a non-negative number")
    gaps = payload.get("gaps")
    if not isinstance(gaps, list) or not gaps or not all(isinstance(g, str) and g.strip() for g in gaps):
        raise ValidationError("gaps must be a non-empty list of strings")


def blocked_payload(reason, detail, environment=None, fixture=None):
    return {
        "schemaVersion": SCHEMA_VERSION,
        "status": "blocked",
        "profile": PROFILE,
        "reason": reason,
        "detail": detail,
        "environment": environment or {},
        "fixture": fixture or {},
        "gaps": [],
    }


def _sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def _sha256_tree(path):
    h = hashlib.sha256()
    for base, dirs, files in os.walk(path):
        dirs.sort()
        for name in sorted(files):
            full = os.path.join(base, name)
            rel = os.path.relpath(full, path).replace(os.sep, "/")
            h.update(rel.encode("utf-8"))
            h.update(b"\0")
            h.update(open(full, "rb").read())
            h.update(b"\0")
    return h.hexdigest()


def _git_commit():
    try:
        out = subprocess.run(
            ["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True, text=True, timeout=10
        )
        return out.stdout.strip() if out.returncode == 0 else "unknown"
    except Exception:
        return "unknown"


def _cmd_first_line(cmd, env=None):
    try:
        out = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, timeout=15)
        return (out.stdout or out.stderr or "").strip().splitlines()[0]
    except Exception:
        return "unknown"


def _cpu_model():
    try:
        with open("/proc/cpuinfo", encoding="utf-8") as handle:
            for line in handle:
                if line.lower().startswith("model name"):
                    return line.split(":", 1)[1].strip()
    except OSError:
        pass
    return platform.processor() or "unknown"


def _memory_bytes():
    try:
        with open("/proc/meminfo", encoding="utf-8") as handle:
            for line in handle:
                if line.startswith("MemTotal:"):
                    return int(line.split()[1]) * 1024
    except (OSError, ValueError):
        pass
    return 0


def collect_environment(env, display, display_mode, chromium_version, container_bin):
    profile = "release" if os.sep + "release" + os.sep in os.path.abspath(container_bin) else "debug"
    with open(os.path.abspath(__file__), "rb") as handle:
        harness_sha = hashlib.sha256(handle.read()).hexdigest()
    return {
        "os": platform.platform(),
        "arch": platform.machine(),
        "cpuModel": _cpu_model(),
        "cpuCount": os.cpu_count() or 0,
        "memoryBytes": _memory_bytes(),
        "rustVersion": _cmd_first_line(["rustc", "--version"], env),
        "nodeVersion": _cmd_first_line(["node", "--version"], env),
        "chromiumVersion": chromium_version,
        "displayMode": display_mode,
        "display": display,
        "commit": _git_commit(),
        "containerBin": os.path.relpath(container_bin, ROOT),
        "containerProfile": profile,
        "harnessSha256": harness_sha,
    }


def resolve_display_or_raise(env=None):
    display, source, proc = linux_host.resolve_display(env)
    if not display:
        raise ResourceError(
            "HEADLESS_FALLBACK_NOT_ALLOWED",
            "no windowed DISPLAY or Xvfb available; headless rAF numbers are not valid benchmark evidence",
        )
    mode = "xvfb-windowed" if source == "xvfb" else "x11-windowed"
    return display, mode, source, proc


def _stop_display(proc):
    if proc is not None and proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(timeout=3)
        except subprocess.TimeoutExpired:
            proc.kill()


def _require_executable(path, label):
    if not path or not os.path.isfile(path) or not os.access(path, os.X_OK):
        raise ResourceError("RESOURCE_UNAVAILABLE", "%s missing or not executable: %s" % (label, path))
    return path


def resolve_container_bin(args, env):
    path = args.container_bin or env.get("OMNILET_CONTAINER_BIN") or os.path.join(ROOT, "target", "debug", "omnilet-container")
    return _require_executable(path, "container binary")


def resolve_chromium_bin(args, env):
    if args.chromium_bin:
        path = _require_executable(args.chromium_bin, "chromium binary")
        version = _cmd_first_line([path, "--version"], env).split()[-1]
        return path, version
    pnpm = shutil.which("pnpm", path=env.get("PATH"))
    if not pnpm:
        raise ResourceError("RESOURCE_UNAVAILABLE", "pnpm missing from PATH")
    try:
        proc = subprocess.run(
            [pnpm, "--dir", "compiler", "exec", "node", "tests/browser/renderer-baseline.mjs"],
            cwd=ROOT, env=env, capture_output=True, text=True, timeout=60,
        )
    except Exception as exc:
        raise ResourceError("RESOURCE_UNAVAILABLE", "chromium resolver failed: %s" % exc)
    if proc.returncode != 0:
        raise ResourceError("RESOURCE_UNAVAILABLE", "chromium resolver failed: %s" % (proc.stderr or proc.stdout)[-300:])
    try:
        info = json.loads(proc.stdout.strip().splitlines()[-1])
    except Exception as exc:
        raise ResourceError("RESOURCE_UNAVAILABLE", "chromium resolver bad output: %s" % exc)
    path = _require_executable(info.get("executablePath"), "chromium binary")
    return path, str(info.get("version", "unknown"))


def compile_fixture(fixture_arg, env, work_dir):
    source_rel = fixture_arg if not os.path.isabs(fixture_arg) else os.path.relpath(fixture_arg, ROOT)
    source_abs = fixture_arg if os.path.isabs(fixture_arg) else os.path.join(ROOT, fixture_arg)
    if not os.path.isdir(source_abs):
        raise ResourceError("RESOURCE_UNAVAILABLE", "fixture source missing: %s" % source_abs)
    pnpm = shutil.which("pnpm", path=env.get("PATH"))
    if not pnpm:
        raise ResourceError("RESOURCE_UNAVAILABLE", "pnpm missing from PATH")
    pkg = os.path.join(work_dir, "pkg")
    cmd = [
        pnpm, "--dir", "compiler", "exec", "tsx", "src/cli.ts",
        "--dir", source_abs, "--out", pkg, "--mode", "prod",
        "--app-id", FIXTURE_APP_ID, "--package-version", FIXTURE_VERSION,
    ]
    proc = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, timeout=120)
    if proc.returncode != 0:
        raise ResourceError("FIXTURE_COMPILE_FAILED", (proc.stderr or proc.stdout)[-500:])
    for required in ("index.html", "manifest.json", "manifest.sig"):
        if not os.path.isfile(os.path.join(pkg, required)):
            raise ResourceError("FIXTURE_COMPILE_FAILED", "package missing %s" % required)
    fixture_meta = {
        "source": source_rel.replace(os.sep, "/"),
        "sha256": _sha256_tree(source_abs),
        "target": "web",
        "mode": "prod",
    }
    return pkg, fixture_meta


def _free_port():
    import socket
    s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    s.bind(("127.0.0.1", 0))
    port = s.getsockname()[1]
    s.close()
    return port


def _http_json(url, timeout=2.0):
    with urllib.request.urlopen(url, timeout=timeout) as response:
        return json.loads(response.read().decode("utf-8"))


def _wait_page(port, prefix, timeout, proc):
    deadline = time.time() + timeout
    last = None
    while time.time() < deadline:
        if proc.poll() is not None:
            raise RuntimeError("process exited before CDP page ready rc=%s" % proc.returncode)
        try:
            for target in _http_json("http://127.0.0.1:%d/json/list" % port):
                if target.get("type") == "page" and str(target.get("url", "")).startswith(prefix):
                    return target
        except Exception as exc:
            last = exc
        time.sleep(0.1)
    raise RuntimeError("CDP page not ready (prefix=%s, last=%s)" % (prefix, last))


def _proc_tree_rss_mb(root_pid):
    children = {}
    rss = {}
    try:
        names = os.listdir("/proc")
    except OSError:
        return 0.0
    for name in names:
        if not name.isdigit():
            continue
        pid = int(name)
        try:
            with open("/proc/%d/stat" % pid, encoding="utf-8") as handle:
                parts = handle.read().split()
            ppid = int(parts[3])
            children.setdefault(ppid, []).append(pid)
            with open("/proc/%d/status" % pid, encoding="utf-8") as handle:
                for line in handle:
                    if line.startswith("VmRSS:"):
                        rss[pid] = int(line.split()[1]) / 1024.0
                        break
        except (OSError, ValueError, IndexError):
            continue
    total = 0.0
    stack = [root_pid]
    seen = set()
    while stack:
        pid = stack.pop()
        if pid in seen:
            continue
        seen.add(pid)
        total += rss.get(pid, 0.0)
        stack.extend(children.get(pid, []))
    return total


class _RssSampler(threading.Thread):
    def __init__(self, root_pid):
        super().__init__(daemon=True)
        self.root_pid = root_pid
        self.stop_event = threading.Event()
        self.max_mb = 0.0

    def run(self):
        while not self.stop_event.is_set():
            mb = _proc_tree_rss_mb(self.root_pid)
            if mb > self.max_mb:
                self.max_mb = mb
            self.stop_event.wait(SAMPLE_INTERVAL_SECONDS)

    def stop(self):
        self.stop_event.set()
        self.join(timeout=2.0)
        return self.max_mb


def _evaluate_with_retry(port, prefix, proc, expression, timeout=30.0):
    deadline = time.time() + timeout
    last = None
    while time.time() < deadline:
        try:
            target = _wait_page(port, prefix, min(5.0, max(0.2, deadline - time.time())), proc)
            ws_url = target.get("webSocketDebuggerUrl")
            if not ws_url:
                raise RuntimeError("page target missing webSocketDebuggerUrl")
            client = cdp.CdpClient(ws_url, timeout=20)
            try:
                return client.evaluate(expression)
            finally:
                try:
                    client.close()
                except Exception:
                    pass
        except Exception as exc:
            last = exc
            time.sleep(0.2)
    raise RuntimeError("CDP evaluate failed: %s" % last)


def _run_leg(leg, binaries, display_env, pkg, work_root, url):
    port = _free_port()
    tmp = tempfile.mkdtemp(prefix="omnilet-render-%s-" % leg, dir=work_root)
    stdout_path = os.path.join(tmp, "stdout.log")
    stderr_path = os.path.join(tmp, "stderr.log")
    env = dict(display_env)
    spawn = time.perf_counter()
    if leg == "own":
        env["LD_LIBRARY_PATH"] = os.path.join(ROOT, "target", "debug") + (
            ":" + env["LD_LIBRARY_PATH"] if env.get("LD_LIBRARY_PATH") else ""
        )
        env["OMNILET_STATE_DIR"] = os.path.join(tmp, "state")
        cmd = [binaries["own"], "--window", "--dir", pkg, "--debug-port", str(port)]
        prefix = "omnilet://app/"
    else:
        cmd = [
            binaries["chromium"], "--no-sandbox", "--disable-dev-shm-usage",
            "--no-first-run", "--no-default-browser-check", "--window-size=800,600",
            f"--remote-debugging-port={port}", f"--user-data-dir={os.path.join(tmp, 'profile')}",
            url,
        ]
        prefix = "http://127.0.0.1:"
    stdout_f = open(stdout_path, "w", encoding="utf-8")
    stderr_f = open(stderr_path, "w", encoding="utf-8")
    proc = subprocess.Popen(cmd, cwd=ROOT, env=env, stdout=stdout_f, stderr=stderr_f, start_new_session=True)
    sampler = _RssSampler(proc.pid)
    sampler.start()
    try:
        _wait_page(port, prefix, 30.0, proc)
        startup_ms = (time.perf_counter() - spawn) * 1000.0
        state = _evaluate_with_retry(port, prefix, proc, "(" + FIRST_PAINT_JS + ")()", 30.0)
        first_paint_ms = (time.perf_counter() - spawn) * 1000.0
        ready_at = time.perf_counter()
        intervals = _evaluate_with_retry(port, prefix, proc, "(" + FRAME_JS + ")()", 30.0)
        if not isinstance(intervals, list) or len(intervals) != FRAME_COUNT:
            raise RuntimeError("unexpected rAF sample shape: %r" % (intervals,))
        intervals = [float(v) for v in intervals]
        wait_left = ready_at + MEMORY_POST_READY_SECONDS - time.perf_counter()
        if wait_left > 0:
            time.sleep(wait_left)
        memory_peak = sampler.stop()
        return {
            "startupMs": startup_ms,
            "firstPaintMs": first_paint_ms,
            "memoryPeakMb": memory_peak,
            "frameIntervalsMs": intervals,
            "state": state,
        }
    finally:
        try:
            sampler.stop()
        except Exception:
            pass
        try:
            os.killpg(os.getpgid(proc.pid), signal.SIGTERM)
        except Exception:
            try:
                proc.terminate()
            except Exception:
                pass
        try:
            proc.wait(timeout=8)
        except Exception:
            try:
                os.killpg(os.getpgid(proc.pid), signal.SIGKILL)
            except Exception:
                pass
        stdout_f.close()
        stderr_f.close()
        shutil.rmtree(tmp, ignore_errors=True)


class _QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass


def _start_http_server(pkg):
    handler = lambda *a, **kw: _QuietHandler(*a, directory=pkg, **kw)  # noqa: E731
    server = ThreadingHTTPServer(("127.0.0.1", 0), handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    return server, server.server_address[1]


def _strip_and_size(path, work_dir, name):
    dst = os.path.join(work_dir, name)
    shutil.copy2(path, dst)
    strip = shutil.which("strip")
    if strip:
        subprocess.run([strip, dst], capture_output=True, timeout=60)
    return os.path.getsize(dst), _sha256_file(dst)


def measure_size_delta(env, work_dir):
    release = env.get("OMNILET_SIZE_BIN") or os.path.join(ROOT, "target", "release", "omnilet-container")
    if not os.path.isfile(release):
        raise ResourceError(
            "RESOURCE_UNAVAILABLE",
            "stripped release container binary missing: %s (run `pixi run cargo build --release -p omnilet-container`)" % release,
        )
    bin_bytes, bin_sha = _strip_and_size(release, work_dir, "runtime-bin")
    stub_src = os.path.join(work_dir, "stub.rs")
    stub_bin = os.path.join(work_dir, "stub-bin")
    with open(stub_src, "w", encoding="utf-8") as handle:
        handle.write("fn main() {}\n")
    rustc = shutil.which("rustc", path=env.get("PATH"))
    if not rustc:
        raise ResourceError("RESOURCE_UNAVAILABLE", "rustc missing from PATH")
    proc = subprocess.run([rustc, "-O", stub_src, "-o", stub_bin], cwd=work_dir, env=env, capture_output=True, text=True, timeout=120)
    if proc.returncode != 0:
        raise ResourceError("RESOURCE_UNAVAILABLE", "minimal stub build failed: %s" % (proc.stderr or "")[-300:])
    stub_size, stub_sha = _strip_and_size(stub_bin, work_dir, "stub-stripped")
    return {
        "sizeDeltaBytes": int(bin_bytes - stub_size),
        "size": {
            "runtimeBin": os.path.relpath(release, ROOT),
            "runtimeBytes": bin_bytes,
            "runtimeSha256": bin_sha,
            "stubBytes": stub_size,
            "stubSha256": stub_sha,
        },
    }


def _summarize_leg(runs):
    startup = [r["startupMs"] for r in runs]
    first_paint = [r["firstPaintMs"] for r in runs]
    memory = [r["memoryPeakMb"] for r in runs]
    all_frames = [v for r in runs for v in r["frameIntervalsMs"]]
    frame_summary = summarize_samples(all_frames)
    return {
        "startupMs": startup,
        "firstPaintMs": first_paint,
        "memoryPeakMb": memory,
        "frameMs": {"p50": frame_summary["p50"], "p95": frame_summary["p95"], "max": frame_summary["max"]},
        "samples": [
            {
                "startupMs": r["startupMs"],
                "firstPaintMs": r["firstPaintMs"],
                "memoryPeakMb": r["memoryPeakMb"],
                "frameIntervalsMs": r["frameIntervalsMs"],
            }
            for r in runs
        ],
    }


def parse_args(argv):
    parser = argparse.ArgumentParser(description="A1 renderer-level benchmark harness")
    parser.add_argument("--out", required=True)
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--warmup", type=int, default=2)
    parser.add_argument("--fixture", default=DEFAULT_FIXTURE)
    parser.add_argument("--container-bin")
    parser.add_argument("--chromium-bin")
    return parser.parse_args(argv)


def main(argv=None):
    args = parse_args(sys.argv[1:] if argv is None else argv)
    env = dict(os.environ)
    display_proc = None
    work_dir = None
    server = None
    try:
        if args.runs < 1 or args.warmup < 0:
            raise ResourceError("RESOURCE_UNAVAILABLE", "runs must be >=1 and warmup >=0")
        own_bin = resolve_container_bin(args, env)
        chromium_bin, chromium_version = resolve_chromium_bin(args, env)
        display, display_mode, source, display_proc = resolve_display_or_raise(env)
        display_env = dict(env)
        display_env["DISPLAY"] = display
        display_env.pop("WAYLAND_DISPLAY", None)
        work_dir = tempfile.mkdtemp(prefix="omnilet-renderer-")
        pkg, fixture_meta = compile_fixture(args.fixture, env, work_dir)
        size_info = measure_size_delta(env, work_dir)
        server, http_port = _start_http_server(pkg)
        url = "http://127.0.0.1:%d/index.html" % http_port
        own_runs = []
        base_runs = []
        for leg, target, sink in (("own", own_bin, own_runs), ("baseline", chromium_bin, base_runs)):
            for _ in range(args.warmup):
                _run_leg(leg, {"own": own_bin, "chromium": chromium_bin}, display_env, pkg, work_dir, url)
            for _ in range(args.runs):
                sink.append(_run_leg(leg, {"own": own_bin, "chromium": chromium_bin}, display_env, pkg, work_dir, url))
        own = _summarize_leg(own_runs)
        own["rendererMode"] = "standard-cef"
        own["sizeDeltaBytes"] = size_info["sizeDeltaBytes"]
        own["size"] = size_info["size"]
        base = _summarize_leg(base_runs)
        base["name"] = "playwright-chromium"
        base["version"] = chromium_version
        payload = {
            "schemaVersion": SCHEMA_VERSION,
            "status": "pass",
            "profile": PROFILE,
            "runs": args.runs,
            "warmup": args.warmup,
            "environment": collect_environment(env, display, display_mode, chromium_version, own_bin),
            "fixture": fixture_meta,
            "ownRuntime": own,
            "baseline": base,
            "gaps": [
                "HMI self-draw renderer not built; own runtime measured on standard CEF WebView path",
                "own runtime performance leg uses the debug container host binary; size_delta_b uses the stripped release binary",
                "frameMs is 120 rAF intervals while a CDP transform mutates the 1500-bar chart (no CSS keyframes); not a paint-breakdown trace",
                "labels are hidden by fixture CSS for deterministic layout; firstPaintMs is spawn to the first rAF after the DOM marker + CDP round-trip, not a paint trace",
                "memoryPeakMb is max summed process-tree RSS sampled every 100ms from spawn through 2s after ready (not GNU time wait4 peak RSS)",
                "baseline Chromium version may differ from CEF Chromium version",
            ],
        }
        validate_payload(payload)
        parent = os.path.dirname(os.path.abspath(args.out))
        if parent:
            os.makedirs(parent, exist_ok=True)
        with open(args.out, "w", encoding="utf-8") as handle:
            handle.write(json.dumps(payload, indent=2, sort_keys=True) + "\n")
        print("renderer_benchmark: pass (%d runs, warmup %d)" % (args.runs, args.warmup))
        return 0
    except ResourceError as exc:
        payload = blocked_payload(exc.reason, exc.detail)
        parent = os.path.dirname(os.path.abspath(args.out))
        if parent:
            os.makedirs(parent, exist_ok=True)
        with open(args.out, "w", encoding="utf-8") as handle:
            handle.write(json.dumps(payload, indent=2, sort_keys=True) + "\n")
        print("renderer_benchmark: blocked (%s): %s" % (exc.reason, exc.detail))
        return 3
    except ValidationError as exc:
        payload = blocked_payload("VALIDATION_FAILED", str(exc))
        parent = os.path.dirname(os.path.abspath(args.out))
        if parent:
            os.makedirs(parent, exist_ok=True)
        with open(args.out, "w", encoding="utf-8") as handle:
            handle.write(json.dumps(payload, indent=2, sort_keys=True) + "\n")
        print("renderer_benchmark: blocked (VALIDATION_FAILED): %s" % exc)
        return 1
    finally:
        if server is not None:
            try:
                server.shutdown()
                server.server_close()
            except Exception:
                pass
        if work_dir:
            shutil.rmtree(work_dir, ignore_errors=True)
        _stop_display(display_proc)


if __name__ == "__main__":
    sys.exit(main())
