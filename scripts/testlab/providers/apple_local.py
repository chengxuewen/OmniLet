#!/usr/bin/env python3
"""apple-local TL-3 provider: builds and drives the iOS Simulator demo host."""
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
TESTLAB_DIR = os.path.dirname(HERE)
ROOT = os.path.dirname(os.path.dirname(TESTLAB_DIR))
SCENARIO_DIR = os.path.join(TESTLAB_DIR, "scenarios")
sys.path.insert(0, TESTLAB_DIR)

SCHEMA_VERSION = 1
BUNDLE_ID = "dev.omnilet.demo"
EVENTS_REL = os.path.join("Library", "Application Support", "omnilet-e2e", "events.jsonl")
SCREENSHOT_REL = os.path.join("docs", "plans", "mvp-roadmap", "evidence", "phase4", "e2e", "ios", "screenshots")


def capabilities():
    return {
        "platform": "ios",
        "modes": ["simulator"],
        "actions": ["build", "deploy", "run", "input", "screenshot", "device-log", "reset"],
        "provider_kind": "xcode-simulator",
    }


def _find_tool(name, root, env, which=shutil.which):
    path = env.get("PATH", os.environ.get("PATH", ""))
    found = which(name, path=path)
    if found:
        return found
    candidate = os.path.join(root, ".pixi", "envs", "default", "bin", name)
    return candidate if os.path.isfile(candidate) else None


def _blocked_state(reason, detail):
    return {
        "status": "blocked",
        "reason": reason,
        "detail": detail,
        "blockers": [f"{reason}: {detail}"],
        "device_udid": None,
        "runtime": None,
    }


def provider_state(root=ROOT, env=None, system=None, which=shutil.which,
                   preferred_device=None, preferred_runtime=None):
    env = dict(os.environ if env is None else env)
    system = system or platform.system()
    if system != "Darwin":
        return _blocked_state("APPLE_PROVIDER_UNAVAILABLE",
                              f"apple-local requires Darwin (host is {system})")
    xcodebuild = _find_tool("xcodebuild", root, env, which=which)
    xcrun = _find_tool("xcrun", root, env, which=which)
    if not xcodebuild or not xcrun:
        return _blocked_state("APPLE_PROVIDER_UNAVAILABLE",
                              "xcodebuild/xcrun missing on this host")
    try:
        proc = subprocess.run(
            [xcrun, "simctl", "list", "devices", "available", "-j"],
            capture_output=True, text=True, timeout=60, env=env,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        return _blocked_state("APPLE_PROVIDER_UNAVAILABLE", f"simctl list failed: {exc}")
    if proc.returncode != 0:
        return _blocked_state("APPLE_PROVIDER_UNAVAILABLE",
                              "simctl list failed: " + (proc.stderr or proc.stdout)[-300:])
    try:
        payload = json.loads(proc.stdout)
    except ValueError as exc:
        return _blocked_state("APPLE_PROVIDER_UNAVAILABLE", f"simctl json invalid: {exc}")
    devices_by_runtime = payload.get("devices", {})
    candidates = []
    for runtime_key, devices in devices_by_runtime.items():
        runtime = runtime_key.rsplit(".", 1)[-1].replace(".", "-")
        for device in devices:
            name = device.get("name", "")
            if not device.get("isAvailable", False) or not name.startswith("iPhone"):
                continue
            if preferred_runtime and runtime != preferred_runtime:
                continue
            if preferred_device and name != preferred_device:
                continue
            candidates.append((runtime, name, device.get("udid"), device.get("state", "")))
    if not candidates:
        return _blocked_state("APPLE_SIMULATOR_MISSING",
                              f"no available iPhone simulator for {preferred_device}/{preferred_runtime}")
    candidates.sort(key=lambda item: (item[0], item[1]), reverse=True)
    runtime, name, udid, state = candidates[0]
    return {
        "status": "available",
        "reason": None,
        "detail": f"{name} {runtime} ({state})",
        "blockers": [],
        "device_udid": udid,
        "runtime": runtime,
    }


def device_log(lines):
    """Convert events.jsonl lines into Android-compatible marker text."""
    out = []
    for line in lines:
        if not line.strip():
            continue
        try:
            item = json.loads(line)
        except ValueError:
            continue
        kind = item.get("type")
        if kind == "event":
            out.append(f"event kind={item.get('kind')} msg={item.get('message')}")
        elif kind == "lifecycle":
            marker = item.get("marker")
            mapping = {"foreground": 2, "background": 3, "destroyed": 4}
            if marker in mapping:
                out.append(f"event kind={mapping[marker]} msg={marker}")
    return "\n".join(out)


def _load_events(path):
    if not os.path.isfile(path):
        return None
    with open(path, encoding="utf-8") as handle:
        return [json.loads(line) for line in handle if line.strip()]


def _first_state(items, phase, fallback_index):
    states = [item for item in items if item.get("type") == "state"]
    for item in states:
        if item.get("phase") == phase:
            return item.get("state")
    if 0 <= fallback_index < len(states):
        return states[fallback_index].get("state")
    return None


def _run(cmd, root, env, timeout):
    return subprocess.run(cmd, cwd=root, env=env, capture_output=True, text=True, timeout=timeout)


def _write_report(out_dir, report):
    os.makedirs(out_dir, exist_ok=True)
    with open(os.path.join(out_dir, "report.json"), "w", encoding="utf-8") as handle:
        json.dump(report, handle, indent=2, sort_keys=True)


def _finish(out_dir, report, status, reason, code, steps, detail=None):
    report["status"] = status
    report["reason"] = reason
    report["steps"] = steps
    if detail:
        report["detail"] = detail
    _write_report(out_dir, report)
    return report, code


def run_scenario(scenario, root=ROOT, out_dir=None, env=None, update_baselines=False):
    import mobile_e2e as ME
    env = dict(os.environ if env is None else env)
    path = scenario if os.path.isfile(scenario) else os.path.join(SCENARIO_DIR, scenario + ".json")
    with open(path, encoding="utf-8") as handle:
        cfg = json.load(handle)
    if not out_dir:
        out_dir = os.path.join(root, cfg.get("evidence_dir", SCREENSHOT_REL))
    out_dir = os.path.abspath(out_dir)
    shots_dir = os.path.join(out_dir, "screenshots")
    os.makedirs(shots_dir, exist_ok=True)
    steps = []
    shots = []
    report = {
        "schema_version": SCHEMA_VERSION,
        "provider": "apple-local",
        "platform": "ios",
        "engine": cfg.get("engine", "jsc"),
        "t4_real_device": "pending",
        "device_udid": None,
        "runtime": cfg.get("runtime"),
        "xcode_version": None,
        "steps": steps,
        "screenshots": shots,
    }

    def record(name, ok, **extra):
        entry = {"step": name, "ok": bool(ok)}
        entry.update(extra)
        steps.append(entry)
        return bool(ok)

    state = provider_state(root=root, env=env, preferred_device=cfg.get("device"),
                           preferred_runtime=cfg.get("runtime"))
    if state["status"] != "available":
        return _finish(out_dir, report, "blocked", state["reason"], 3, steps, state.get("detail"))
    udid = state["device_udid"]
    report["device_udid"] = udid
    report["runtime"] = state["runtime"]
    xcrun = _find_tool("xcrun", root, env)
    xcodebuild = _find_tool("xcodebuild", root, env)
    expect = cfg.get("expect", {})
    work = tempfile.mkdtemp(prefix="omnilet-ios-pkg-")
    try:
        try:
            info = ME.build_signed_package(root, env, cfg.get("fixture", {}), work)
            record("fixture_package", True, app_id=info["app_id"])
        except Exception as exc:  # noqa: BLE001
            record("fixture_package", False, error=str(exc))
            return _finish(out_dir, report, "failed", "IOS_FIXTURE_BUILD_FAILED", 1, steps, str(exc))
        try:
            build = _run([
                "bash", os.path.join("scripts", "build_ios_host.sh"),
                "--configuration", "debug", "--device-udid", udid,
                "--package-dir", info["package_dir"],
            ], root, env, 600)
        except Exception as exc:  # noqa: BLE001
            record("build_ios", False, error=str(exc))
            return _finish(out_dir, report, "failed", "IOS_BUILD_FAILED", 1, steps, str(exc))
        if build.returncode != 0:
            record("build_ios", False, error=(build.stderr or build.stdout)[-800:])
            return _finish(out_dir, report, "failed", "IOS_BUILD_FAILED", 1, steps,
                           (build.stderr or build.stdout)[-800:])
        record("build_ios", True)
        _run([xcrun, "simctl", "boot", udid], root, env, 120)
        boot = _run([xcrun, "simctl", "bootstatus", udid, "-b"], root, env, 240)
        record("boot", boot.returncode == 0, detail=(boot.stderr or boot.stdout)[-400:])
        if boot.returncode != 0:
            return _finish(out_dir, report, "failed", "IOS_BOOT_FAILED", 1, steps)
        app_path = os.path.join(root, "mobile", "ios", "build", "Build", "Products",
                                "Debug-iphonesimulator", "OmniLetDemo.app")
        install = _run([xcrun, "simctl", "install", udid, app_path], root, env, 120)
        record("install", install.returncode == 0, detail=(install.stderr or install.stdout)[-400:])
        if install.returncode != 0:
            return _finish(out_dir, report, "failed", "IOS_INSTALL_FAILED", 1, steps)
        _run([xcrun, "simctl", "terminate", udid, BUNDLE_ID], root, env, 30)
        try:
            test = _run([
                xcodebuild, "test",
                "-project", os.path.join("mobile", "ios", "OmniLetDemo.xcodeproj"),
                "-scheme", "OmniLetDemo", "-configuration", "Debug",
                "-destination", f"platform=iOS Simulator,id={udid}",
                "-derivedDataPath", os.path.join("mobile", "ios", "build"),
                "-only-testing:OmniLetDemoUITests/OmniLetE2ETests",
            ], root, env, cfg.get("timeouts", {}).get("test_seconds", 300))
        except Exception as exc:  # noqa: BLE001
            record("launch", False, error=str(exc))
            return _finish(out_dir, report, "failed", "IOS_E2E_FAILED", 1, steps, str(exc))
        record("launch", test.returncode == 0, detail=None if test.returncode == 0 else test.stderr[-800:])
        if test.returncode != 0:
            return _finish(out_dir, report, "failed", "IOS_E2E_FAILED", 1, steps, test.stderr[-800:])
        container = _run([xcrun, "simctl", "get_app_container", udid, BUNDLE_ID, "data"], root, env, 60)
        if container.returncode != 0:
            record("events_container", False, error=container.stderr[-400:])
            return _finish(out_dir, report, "failed", "IOS_EVENTS_FILE_MISSING", 1, steps)
        events_path = os.path.join(container.stdout.strip(), EVENTS_REL)
        items = _load_events(events_path)
        if items is None:
            record("events_file", False, path=events_path)
            return _finish(out_dir, report, "failed", "IOS_EVENTS_FILE_MISSING", 1, steps)
        record("events_file", True, count=len(items))
        log_text = device_log([json.dumps(item) for item in items])
        initial = _first_state(items, "initial", 0)
        tapped = _first_state(items, "tapped", 1)
        final = _first_state(items, "final", len([i for i in items if i.get("type") == "state"]) - 1)
        try:
            ME.assert_initial_state(initial, expect)
            record("probe=0", True, texts=(initial or {}).get("texts"), url=(initial or {}).get("url"))
        except Exception as exc:  # noqa: BLE001
            record("probe=0", False, error=str(exc))
            return _finish(out_dir, report, "failed", "IOS_E2E_ASSERTION_FAILED", 1, steps, str(exc))
        try:
            ME.assert_tapped_state(tapped, expect)
            record("probe=1", True, texts=(tapped or {}).get("texts"))
        except Exception as exc:  # noqa: BLE001
            record("probe=1", False, error=str(exc))
            return _finish(out_dir, report, "failed", "IOS_E2E_ASSERTION_FAILED", 1, steps, str(exc))
        try:
            ME.assert_worker_marker(final, log_text)
            record("worker_l1", True)
        except Exception as exc:  # noqa: BLE001
            record("worker_l1", False, error=str(exc))
            return _finish(out_dir, report, "failed", "IOS_E2E_ASSERTION_FAILED", 1, steps, str(exc))
        try:
            ME.assert_engine_storage_marker(final)
            record("engine_storage_bridge", True)
        except Exception as exc:  # noqa: BLE001
            record("engine_storage_bridge", False, error=str(exc))
            return _finish(out_dir, report, "failed", "IOS_E2E_ASSERTION_FAILED", 1, steps, str(exc))
        storage_values = [item.get("value") for item in items
                          if item.get("type") == "storage" and item.get("op") == "get"]
        try:
            if not storage_values:
                raise ME.E2EAssertionError("storage get result missing")
            ME.assert_storage_value(storage_values[-1], expect.get("storage_value", "persist"))
            record("storage_write_read", True, key=expect.get("storage_key", "probe"))
        except Exception as exc:  # noqa: BLE001
            record("storage_write_read", False, error=str(exc))
            return _finish(out_dir, report, "failed", "IOS_E2E_ASSERTION_FAILED", 1, steps, str(exc))
        try:
            foreground_index = max(
                (i for i, item in enumerate(items)
                 if item.get("type") == "lifecycle" and item.get("marker") == "foreground"),
                default=-1,
            )
            persisted = [item.get("value") for i, item in enumerate(items)
                         if i > foreground_index and item.get("type") == "storage"
                         and item.get("op") == "get"]
            if not persisted:
                raise ME.E2EAssertionError("storage read after foreground missing")
            ME.assert_storage_value(persisted[-1], expect.get("storage_value", "persist"))
            record("storage_persisted", True, key=expect.get("storage_key", "probe"))
        except Exception as exc:  # noqa: BLE001
            record("storage_persisted", False, error=str(exc))
            return _finish(out_dir, report, "failed", "IOS_E2E_ASSERTION_FAILED", 1, steps, str(exc))
        try:
            ME.assert_lifecycle(log_text)
            record("lifecycle_background", True)
            record("lifecycle_foreground", True)
            record("lifecycle_destroyed", True)
            record("lifecycle_markers", True)
        except Exception as exc:  # noqa: BLE001
            record("lifecycle_markers", False, error=str(exc))
            return _finish(out_dir, report, "failed", "IOS_E2E_ASSERTION_FAILED", 1, steps, str(exc))
        try:
            shot = os.path.join(shots_dir, "01-final.png")
            _run([xcrun, "simctl", "io", udid, "screenshot", shot], root, env, 60)
            if os.path.isfile(shot):
                shots.append(os.path.relpath(shot, root))
                record("screenshot_final", True, path=os.path.relpath(shot, root))
        except Exception as exc:  # noqa: BLE001
            record("screenshot_final", False, error=str(exc))
        ver = _run([xcodebuild, "-version"], root, env, 30)
        report["xcode_version"] = (ver.stdout or "").splitlines()[0] if ver.returncode == 0 else None
        return _finish(out_dir, report, "passed", None, 0, steps)
    finally:
        shutil.rmtree(work, ignore_errors=True)
