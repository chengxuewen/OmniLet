#!/usr/bin/env python3
"""G1/G2 performance measurement harness (Phase 5 Task 5.1, D42 P5-1 / D46 card 2).

G1 lite runs a minimal release C-ABI lite probe against a fixed signed counter
package on the fixed Linux x86_64 host. Thresholds are read-only.
"""
import argparse
import hashlib
import json
import os
import platform
import shutil
import statistics
import subprocess
import sys
import tempfile
import threading
import time

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
THRESHOLDS_PATH = os.path.join(ROOT, "scripts", "perf_baselines.json")
ENV_FIELDS = [
    "os", "arch", "cpuModel", "cpuCount", "memoryBytes",
    "rustVersion", "buildProfile", "commit",
]
METRIC_FIELDS = ["coldStartMs", "memoryPeakMb", "sizeDeltaBytes", "firstFrameMs"]
WARMUP_RUNS = 2
MEASURED_RUNS = 10
PROBE_TIMEOUT_SECONDS = 30
FIXTURE_SOURCE = "compiler/tests/fixtures/counter"
FIXTURE_ARGS = [
    "--target", "web", "--mode", "dev",
    "--app-id", "dev.omnilet.counter", "--package-version", "0.1.0",
]


class ValidationError(ValueError):
    pass


class ResourceError(RuntimeError):
    pass


class ProbeError(RuntimeError):
    pass


def read_thresholds(path=THRESHOLDS_PATH):
    with open(path, encoding="utf-8") as handle:
        data = json.load(handle)
    g1 = data["thresholds"]["g1"]
    if g1 != {"coldStartMsMax": 50, "memoryMbMax": 15, "sizeDeltaMbMax": 5}:
        raise ValidationError("G1 thresholds changed; thresholds are frozen")
    return data


def _read_first(path, prefix):
    try:
        with open(path, encoding="utf-8", errors="ignore") as handle:
            for line in handle:
                if line.startswith(prefix):
                    return line.split(":", 1)[1].strip() if ":" in line else line.strip()
    except OSError:
        return ""
    return ""


def collect_environment(root=ROOT, env=None):
    child = dict(os.environ if env is None else env)
    rust = shutil.which("rustc", path=child.get("PATH"))
    if not rust:
        raise ResourceError("rustc missing from PATH")
    rust_proc = subprocess.run([rust, "--version"], capture_output=True, text=True)
    if rust_proc.returncode != 0:
        raise ResourceError("rustc --version failed")
    git = shutil.which("git", path=child.get("PATH"))
    if not git:
        raise ResourceError("git missing from PATH")
    commit_proc = subprocess.run(
        [git, "rev-parse", "HEAD"], cwd=root, capture_output=True, text=True)
    if commit_proc.returncode != 0:
        raise ResourceError("git rev-parse HEAD failed")
    mem_kb = 0
    with open("/proc/meminfo", encoding="utf-8") as handle:
        for line in handle.read().splitlines():
            if line.startswith("MemTotal:"):
                mem_kb = int(line.split()[1])
                break
    cpu_model = _read_first("/proc/cpuinfo", "model name") or (platform.processor() or "")
    environment = {
        "os": platform.system() or "",
        "arch": platform.machine() or "",
        "cpuModel": cpu_model,
        "cpuCount": os.cpu_count() or 0,
        "memoryBytes": mem_kb * 1024,
        "rustVersion": rust_proc.stdout.strip(),
        "buildProfile": "release",
        "commit": commit_proc.stdout.strip(),
    }
    if any(not str(environment[field]).strip() or environment[field] in (0, None)
           for field in ENV_FIELDS):
        raise ResourceError("missing environment metadata")
    return environment


def validate_output(payload, thresholds=None):
    if not isinstance(payload, dict):
        raise ValidationError("output must be a JSON object")
    for key in ("schemaVersion", "profile", "referenceOnly", "environment",
                "metrics", "thresholds", "status", "gaps"):
        if key not in payload:
            raise ValidationError(f"missing top-level field: {key}")
    if payload["schemaVersion"] != SCHEMA_VERSION:
        raise ValidationError("schemaVersion must be 1")
    if payload["profile"] not in ("lite", "standard"):
        raise ValidationError("profile must be lite or standard")
    if not isinstance(payload["referenceOnly"], bool):
        raise ValidationError("referenceOnly must be bool")
    if payload["status"] not in ("pass", "fail", "blocked"):
        raise ValidationError("status must be pass|fail|blocked")
    if not isinstance(payload.get("gaps"), list):
        raise ValidationError("gaps must be a list")
    env = payload.get("environment")
    if not isinstance(env, dict):
        raise ValidationError("environment must be an object")
    for field in ENV_FIELDS:
        if field not in env:
            raise ValidationError(f"missing environment field: {field}")
        if not str(env[field]).strip() or env[field] in (0, None):
            raise ValidationError(f"empty environment field: {field}")
    metrics = payload.get("metrics")
    if not isinstance(metrics, dict):
        raise ValidationError("metrics must be an object")
    for field in METRIC_FIELDS:
        if field not in metrics or not isinstance(metrics[field], (int, float)):
            raise ValidationError(f"missing or non-numeric metric: {field}")
    if payload["referenceOnly"] and payload["status"] == "pass":
        raise ValidationError("referenceOnly:true cannot produce pass")
    if thresholds is not None and payload["status"] == "pass" and payload["profile"] == "lite":
        g1 = thresholds["thresholds"]["g1"]
        if metrics["coldStartMs"] > g1["coldStartMsMax"]:
            raise ValidationError("pass contradicts coldStartMsMax")
        if metrics["memoryPeakMb"] > g1["memoryMbMax"]:
            raise ValidationError("pass contradicts memoryMbMax")
        if metrics["sizeDeltaBytes"] > g1["sizeDeltaMbMax"] * 1024 * 1024:
            raise ValidationError("pass contradicts sizeDeltaMbMax")
    return payload


def _status_exit_code(status):
    if os.WIFEXITED(status):
        return os.WEXITSTATUS(status)
    if os.WIFSIGNALED(status):
        return -os.WTERMSIG(status)
    return 1


def _run_probe_once(probe, package_dir, data_dir, timeout=PROBE_TIMEOUT_SECONDS):
    time_bin = shutil.which("time") or "/usr/bin/time"
    if not (os.path.isfile(time_bin) and os.access(time_bin, os.X_OK)):
        raise ProbeError("GNU time missing; cannot measure child peak RSS")
    start = time.perf_counter()
    fd, rss_path = tempfile.mkstemp(prefix="omnilet-perf-rss-")
    os.close(fd)
    try:
        # GNU time wraps the probe from a tiny parent process; its %M is the
        # child's wait4 peak RSS. Python's own wait4 inherits the interpreter's
        # pre-exec RSS high-water mark and would measure the harness instead.
        proc = subprocess.Popen(
            [time_bin, "-f", "%M", "-o", rss_path, probe,
             "--package", package_dir, "--data-dir", data_dir],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, bufsize=1,
        )
        events = []

        def reader():
            for line in proc.stdout:
                events.append((time.perf_counter(), line.strip()))

        thread = threading.Thread(target=reader, daemon=True)
        thread.start()
        deadline = time.monotonic() + timeout
        waited = None
        while time.monotonic() < deadline:
            pid, status, _usage = os.wait4(proc.pid, os.WNOHANG)
            if pid == proc.pid:
                waited = status
                break
            time.sleep(0.002)
        if waited is None:
            proc.kill()
            _, status, _usage = os.wait4(proc.pid, 0)
            proc.returncode = _status_exit_code(status)
            thread.join(timeout=1)
            raise ProbeError("probe timed out")
        proc.returncode = _status_exit_code(waited)
        thread.join(timeout=2)
        stderr = proc.stderr.read() if proc.stderr else ""
        if proc.stderr:
            proc.stderr.close()
        if proc.stdout:
            proc.stdout.close()
        if proc.returncode != 0:
            raise ProbeError(f"probe exit {proc.returncode}: {stderr.strip()[:200]}")
        ready = next(((ts, line) for ts, line in events if line.startswith("READY ")), None)
        frame = next(((ts, line) for ts, line in events if line.startswith("FRAME ")), None)
        if ready is None:
            raise ProbeError("probe emitted no READY event")
        if frame is None:
            raise ProbeError("probe emitted no FRAME event")
        with open(rss_path, encoding="utf-8") as handle:
            rss_text = handle.read().strip()
        try:
            rss_kb = int(rss_text.splitlines()[-1].strip())
        except (ValueError, IndexError) as exc:
            raise ProbeError("GNU time reported no RSS: %s" % exc) from exc
        return {
            "coldStartMs": (ready[0] - start) * 1000.0,
            "memoryPeakMb": rss_kb / 1024.0,
            "firstFrameMs": (frame[0] - start) * 1000.0,
        }
    finally:
        try:
            os.remove(rss_path)
        except OSError:
            pass


def measure_profile(profile, probe_path, package_dir, environment, thresholds,
                    probe_bytes=None, baseline_stub_bytes=None,
                    warmup=WARMUP_RUNS, runs=MEASURED_RUNS):
    if profile not in ("lite", "standard"):
        raise ValidationError("profile must be lite or standard")
    if not (os.path.isfile(probe_path) and os.access(probe_path, os.X_OK)):
        return _blocked(profile, "PLATFORM_RESOURCE_UNAVAILABLE",
                        "probe missing", thresholds, environment), 3
    if not os.path.isdir(package_dir):
        return _blocked(profile, "PLATFORM_RESOURCE_UNAVAILABLE",
                        "fixture package missing", thresholds, environment), 3
    if probe_bytes is None:
        probe_bytes = os.path.getsize(probe_path)
    if baseline_stub_bytes is None:
        baseline_stub_bytes = 0
    samples = {"coldStartMs": [], "memoryPeakMb": [], "firstFrameMs": []}
    try:
        for index in range(warmup + runs):
            with tempfile.TemporaryDirectory(prefix="omnilet-perf-run-") as data_dir:
                measured = _run_probe_once(probe_path, package_dir, data_dir)
            if index >= warmup:
                samples["coldStartMs"].append(round(measured["coldStartMs"], 3))
                samples["memoryPeakMb"].append(round(measured["memoryPeakMb"], 3))
                samples["firstFrameMs"].append(round(measured["firstFrameMs"], 3))
    except ProbeError as exc:
        payload = _base_payload(profile)
        payload["environment"] = environment
        payload["samples"] = samples
        payload["artifactSizes"] = {"probeBytes": probe_bytes, "baselineStubBytes": baseline_stub_bytes}
        payload["thresholds"] = thresholds
        payload["status"] = "fail"
        payload["reason"] = "PROBE_RUN_FAILED"
        payload["gaps"] = [str(exc)]
        return payload, 1
    metrics = {
        "coldStartMs": round(statistics.median(samples["coldStartMs"]), 3),
        "memoryPeakMb": round(max(samples["memoryPeakMb"]), 3),
        "firstFrameMs": round(statistics.median(samples["firstFrameMs"]), 3),
        "sizeDeltaBytes": probe_bytes - baseline_stub_bytes,
    }
    if profile == "lite":
        g1 = thresholds["thresholds"]["g1"]
        passed = (
            metrics["coldStartMs"] <= g1["coldStartMsMax"]
            and metrics["memoryPeakMb"] <= g1["memoryMbMax"]
            and metrics["sizeDeltaBytes"] <= g1["sizeDeltaMbMax"] * 1024 * 1024
        )
        gaps = [
            "firstFrameMs is spawn-to-first OM_EVENT_FRAME (logic-to-host setData), not rendered paint; lite probe has no renderer",
            "sizeDeltaBytes is stripped release probe binary minus stripped release minimal stub binary",
        ]
    else:
        # D47: G2 standard records measured-and-locked Linux V8 baseline numbers;
        # no new pass/fail thresholds are invented for the standard column.
        passed = True
        gaps = [
            "firstFrameMs is spawn-to-first OM_EVENT_FRAME (logic-to-host setData), not rendered paint; standard probe has no renderer/CEF",
            "sizeDeltaBytes is stripped release V8 probe binary minus stripped release minimal stub binary",
            "V8 snapshot/code-cache tuning not applied; JSC/iOS numbers not measured (blocked under D44); no G2 pass/fail threshold",
        ]
    payload = {
        "schemaVersion": SCHEMA_VERSION,
        "profile": profile,
        "referenceOnly": False,
        "environment": environment,
        "metrics": metrics,
        "samples": samples,
        "artifactSizes": {"probeBytes": probe_bytes, "baselineStubBytes": baseline_stub_bytes},
        "thresholds": thresholds if profile == "lite" else {},
        "status": "pass" if passed else "fail",
        "gaps": gaps,
    }
    return payload, 0 if passed else 1


def _sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def generate_probe_key(node, work_dir):
    """Generate a harness-only ephemeral Ed25519 key for the release probe fixture.

    The release verifier refuses to embed dev-1, so the measurement probe is built
    against this throwaway key and the fixture is signed with the same key.
    """
    script = (
        "const crypto=require('crypto');const fs=require('fs');"
        "const {publicKey,privateKey}=crypto.generateKeyPairSync('ed25519');"
        "fs.writeFileSync(process.argv[1],privateKey.export({type:'pkcs8',format:'pem'}));"
        "const der=publicKey.export({type:'spki',format:'der'});"
        "fs.writeFileSync(process.argv[2],der.subarray(der.length-32));"
    )
    private_path = os.path.join(work_dir, "perf-private.pem")
    public_raw = os.path.join(work_dir, "perf-public.raw")
    proc = subprocess.run(
        [node, "-e", script, private_path, public_raw],
        capture_output=True, text=True, timeout=30,
    )
    if proc.returncode != 0 or not os.path.isfile(private_path) or not os.path.isfile(public_raw):
        raise ResourceError("perf probe key generation failed")
    return {
        "privateKeyPath": private_path,
        "publicKeyRawPath": public_raw,
        "keyId": "perf-probe-test",
    }


def build_probe_artifacts(profile="lite", root=ROOT, env=None, key=None):
    if profile not in ("lite", "standard"):
        raise ValidationError("profile must be lite or standard")
    child = dict(os.environ if env is None else env)
    cargo = shutil.which("cargo", path=child.get("PATH"))
    rustc = shutil.which("rustc", path=child.get("PATH"))
    strip = shutil.which("strip", path=child.get("PATH"))
    if not cargo or not rustc:
        raise ResourceError("cargo or rustc missing from PATH")
    if not strip:
        raise ResourceError("strip missing from PATH")
    if key:
        child["OMNILET_RELEASE_KEY_ID"] = key["keyId"]
        child["OMNILET_RELEASE_PUBLIC_KEY_FILE"] = key["publicKeyRawPath"]
    build = subprocess.run(
        [cargo, "build", "--release", "-p", "omnilet-perf-probe", "--features", profile],
        cwd=root, env=child, capture_output=True, text=True,
    )
    if build.returncode != 0:
        raise ResourceError("perf probe release build failed: " + build.stderr[-300:])
    probe = os.path.join(root, "target", "release", "omnilet-perf-probe")
    if not os.path.isfile(probe):
        raise ResourceError("perf probe binary missing after build")
    with tempfile.TemporaryDirectory(prefix="omnilet-perf-size-") as tmp:
        stripped_probe = os.path.join(tmp, "probe")
        subprocess.run([strip, "--strip-all", "-o", stripped_probe, probe], check=True)
        stub_src = os.path.join(tmp, "stub.rs")
        stub_bin = os.path.join(tmp, "stub")
        with open(stub_src, "w", encoding="utf-8") as handle:
            handle.write("fn main() {}\n")
        compiled = subprocess.run(
            [rustc, "-O", "-C", "strip=symbols", "-o", stub_bin, stub_src],
            cwd=root, env=child, capture_output=True, text=True,
        )
        if compiled.returncode != 0:
            raise ResourceError("baseline stub build failed")
        probe_bytes = os.path.getsize(stripped_probe)
        stub_bytes = os.path.getsize(stub_bin)
        kept_probe = os.path.join(tmp, "probe-kept")
        shutil.copy2(stripped_probe, kept_probe)
        # Move the stripped probe into a stable temp path owned by caller.
        stable = tempfile.mkdtemp(prefix="omnilet-perf-probe-")
        final_probe = os.path.join(stable, "omnilet-perf-probe")
        shutil.copy2(kept_probe, final_probe)
        os.chmod(final_probe, 0o755)
    return {"probe": final_probe, "probeBytes": probe_bytes,
            "baselineStubBytes": stub_bytes, "workDir": stable}


def prepare_fixture(root=ROOT, env=None, key=None, work_dir=None):
    child = dict(os.environ if env is None else env)
    pnpm = shutil.which("pnpm", path=child.get("PATH"))
    node = shutil.which("node", path=child.get("PATH"))
    if not pnpm or not node:
        raise ResourceError("pnpm or node missing from PATH")
    work = work_dir or tempfile.mkdtemp(prefix="omnilet-perf-fixture-")
    package = os.path.join(work, "package")
    source = os.path.join(root, FIXTURE_SOURCE)
    cmd = [pnpm, "--dir", "compiler", "exec", "tsx", "src/cli.ts",
           "--dir", source, "--out", package, *FIXTURE_ARGS]
    compiled = subprocess.run(cmd, cwd=root, env=child, capture_output=True, text=True, timeout=180)
    if compiled.returncode != 0:
        raise ResourceError("fixture compile failed: " + (compiled.stderr or compiled.stdout)[-300:])
    with open(os.path.join(package, "app.js"), "w", encoding="utf-8") as handle:
        handle.write("omnilet.setData('/perf', 1);\nJSON.stringify({ perf: 'lite-probe' });\n")
    sign_env = dict(child)
    if key:
        sign_env["OMNILET_SIGNING_KEY"] = key["privateKeyPath"]
        sign_env["OMNILET_SIGNING_KEY_ID"] = key["keyId"]
    signed = subprocess.run(
        [node, os.path.join(root, "scripts", "sign-package.mjs"), package],
        cwd=root, env=sign_env, capture_output=True, text=True, timeout=60,
    )
    if signed.returncode != 0:
        raise ResourceError("fixture sign failed: " + (signed.stderr or signed.stdout)[-300:])
    manifest = os.path.join(package, "manifest.json")
    return package, work, {
        "source": FIXTURE_SOURCE,
        "args": FIXTURE_ARGS,
        "manifestSha256": _sha256(manifest),
    }


def _base_payload(profile):
    return {
        "schemaVersion": SCHEMA_VERSION,
        "profile": profile,
        "referenceOnly": False,
        "environment": {},
        "metrics": {field: 0 for field in METRIC_FIELDS},
        "samples": {field: [] for field in ("coldStartMs", "memoryPeakMb", "firstFrameMs")},
        "artifactSizes": {"probeBytes": 0, "baselineStubBytes": 0},
        "thresholds": {},
        "status": "blocked",
        "gaps": [],
    }


def _blocked(profile, reason, detail, thresholds=None, environment=None, reference_only=False):
    payload = _base_payload(profile)
    payload["referenceOnly"] = reference_only
    payload["reason"] = reason
    payload["detail"] = detail
    payload["thresholds"] = thresholds or {}
    payload["environment"] = environment or {}
    payload["gaps"] = [detail]
    return payload


def main(argv=None):
    parser = argparse.ArgumentParser(description="OmniLet performance harness")
    parser.add_argument("--profile", choices=["lite", "standard"], default="lite")
    parser.add_argument("--out", required=True)
    parser.add_argument("--reference-sim", action="store_true")
    parser.add_argument("--probe", help=argparse.SUPPRESS)
    parser.add_argument("--package-dir", help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    try:
        thresholds = read_thresholds()
    except (OSError, ValueError, KeyError) as exc:
        payload = _blocked(args.profile, "THRESHOLDS_UNAVAILABLE", str(exc))
        print(json.dumps(payload, indent=2, sort_keys=True))
        return 3
    try:
        environment = collect_environment(ROOT)
    except ResourceError as exc:
        environment = {}
        env_error = str(exc)
    else:
        env_error = None
    if args.reference_sim:
        payload = _blocked(args.profile, "REFERENCE_ONLY",
                           "reference-sim is non-release reference only", thresholds,
                           environment, reference_only=True)
        code = 3
    elif env_error:
        payload = _blocked(args.profile, "ENVIRONMENT_METADATA_MISSING", env_error, thresholds)
        code = 3
    elif args.probe and args.package_dir:
        payload, code = measure_profile(
            args.profile, args.probe, args.package_dir, environment, thresholds,
            warmup=WARMUP_RUNS, runs=MEASURED_RUNS)
    else:
        resources = None
        key_dir = None
        try:
            node = shutil.which("node")
            if not node:
                raise ResourceError("node missing from PATH")
            key_dir = tempfile.mkdtemp(prefix="omnilet-perf-key-")
            key = generate_probe_key(node, key_dir)
            resources = build_probe_artifacts(profile=args.profile, root=ROOT, key=key)
            package, work, fixture_meta = prepare_fixture(ROOT, key=key)
            payload, code = measure_profile(
                args.profile, resources["probe"], package, environment, thresholds,
                probe_bytes=resources["probeBytes"],
                baseline_stub_bytes=resources["baselineStubBytes"],
                warmup=WARMUP_RUNS, runs=MEASURED_RUNS)
            payload["fixture"] = fixture_meta
            shutil.rmtree(work, ignore_errors=True)
        except ResourceError as exc:
            payload = _blocked(args.profile, "PLATFORM_RESOURCE_UNAVAILABLE", str(exc), thresholds, environment)
            code = 3
        finally:
            if resources:
                shutil.rmtree(resources["workDir"], ignore_errors=True)
            if key_dir:
                shutil.rmtree(key_dir, ignore_errors=True)
    if payload.get("status") == "pass":
        try:
            validate_output(payload, thresholds)
        except ValidationError as exc:
            payload["status"] = "fail"
            payload["reason"] = "OUTPUT_VALIDATION_FAILED"
            payload["gaps"].append(str(exc))
            code = 1
    text = json.dumps(payload, indent=2, sort_keys=True)
    print(text)
    out_dir = os.path.dirname(os.path.abspath(args.out))
    os.makedirs(out_dir, exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as handle:
        handle.write(text + "\n")
    return code


if __name__ == "__main__":
    sys.exit(main())
