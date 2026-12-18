"""android-emulator provider for Phase 4 Task 4.1 (boot smoke; build/deploy arrives in Task 4.2)."""
import hashlib
import json
import os
import re
import shutil
import subprocess
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
SCENARIO_DIR = os.path.join(ROOT, "scripts", "testlab", "scenarios")
PROVISIONING_DIR = os.path.join(ROOT, "scripts", "testlab", "provisioning")
VERSIONS_PATH = os.path.join(PROVISIONING_DIR, "android_versions.env")
LICENSE_RECORD_REL = os.path.join(
    "docs", "plans", "mvp-roadmap", "evidence", "phase4", "android-sdk-license.txt")
SCHEMA_VERSION = 1

import mobile_e2e as ME  # noqa: E402

CAPABILITIES = {
    "platform": "android",
    "modes": ["headless"],
    "actions": ["build", "deploy", "run", "input", "screenshot", "device-log", "reset"],
    "provider_kind": "official-avd",
}


def capabilities():
    return json.loads(json.dumps(CAPABILITIES))


def load_versions(path=None):
    out = {}
    with open(path or VERSIONS_PATH, encoding="utf-8") as handle:
        for line in handle:
            line = line.strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            key, value = line.split("=", 1)
            value = value.strip()
            if len(value) >= 2 and value[0] == value[-1] and value[0] in ("'", '"'):
                value = value[1:-1]
            out[key.strip()] = value
    return out


def sdk_root(root=ROOT, env=None):
    env = os.environ if env is None else env
    return env.get("ANDROID_SDK_ROOT") or os.path.join(root, ".tools", "android-sdk")


def license_record_path(root=ROOT):
    return os.path.join(root, LICENSE_RECORD_REL)


def licenses_digest(licenses_dir):
    """SHA256 over sorted <relative-path>\\t<file-sha256>\\n lines; empty string if absent."""
    if not os.path.isdir(licenses_dir):
        return ""
    rows = []
    for base, _dirs, files in os.walk(licenses_dir):
        for name in files:
            full = os.path.join(base, name)
            rel = os.path.relpath(full, licenses_dir).replace(os.sep, "/")
            h = hashlib.sha256()
            with open(full, "rb") as handle:
                for chunk in iter(lambda: handle.read(65536), b""):
                    h.update(chunk)
            rows.append((rel, h.hexdigest()))
    if not rows:
        return ""
    material = "".join(f"{rel}\t{digest}\n" for rel, digest in sorted(rows))
    return hashlib.sha256(material.encode("utf-8")).hexdigest()


def parse_license_record(root=ROOT):
    path = license_record_path(root)
    if not os.path.isfile(path):
        return None
    values = {}
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            line = line.strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            key, value = line.split("=", 1)
            values[key.strip()] = value.strip()
    return values


def check_license(root=ROOT, env=None, sdk_root_path=None):
    """Returns (ok, reason, detail). Human acceptance is recorded, never manufactured here."""
    sdk = sdk_root_path or sdk_root(root, env)
    values = parse_license_record(root)
    if values is None:
        return False, "ANDROID_SDK_LICENSE_NOT_ACCEPTED", "android SDK license record missing"
    if not values.get("accepted_by", "").strip():
        return False, "ANDROID_SDK_LICENSE_NOT_ACCEPTED", "accepted_by is empty"
    if not values.get("accepted_at", "").strip():
        return False, "ANDROID_SDK_LICENSE_NOT_ACCEPTED", "accepted_at is empty"
    digest = licenses_digest(os.path.join(sdk, "licenses"))
    if not digest:
        return False, "ANDROID_SDK_LICENSE_NOT_ACCEPTED", "sdk licenses directory missing or empty"
    if values.get("licenses_sha256") != digest:
        return False, "ANDROID_SDK_LICENSE_NOT_ACCEPTED", "license digest mismatch"
    return True, None, None


def avd_home(env=None):
    env = os.environ if env is None else env
    return env.get("ANDROID_AVD_HOME") or os.path.join(
        env.get("HOME") or os.path.expanduser("~"), ".android", "avd")


def avd_installed(avd_name, env=None):
    return os.path.isdir(os.path.join(avd_home(env), f"{avd_name}.avd"))


def find_tool(name, root=ROOT, env=None, which=shutil.which):
    env = dict(os.environ if env is None else env)
    sdk = sdk_root(root, env)
    candidates = []
    if name == "adb":
        candidates.append(os.path.join(sdk, "platform-tools", "adb"))
    elif name == "emulator":
        candidates.append(os.path.join(sdk, "emulator", "emulator"))
    for candidate in candidates:
        if os.path.isfile(candidate) and os.access(candidate, os.X_OK):
            return candidate
    if which is shutil.which:
        return shutil.which(name, path=env.get("PATH"))
    return which(name)


def provider_state(root=ROOT, env=None, which=shutil.which, kvm_ok=None):
    env = dict(os.environ if env is None else env)
    versions = load_versions()
    avd = versions.get("ANDROID_AVD_NAME", "omnilet_api35")

    def find(name):
        return find_tool(name, root=root, env=env, which=which)

    if kvm_ok is None:
        kvm_ok = os.path.exists("/dev/kvm") and os.access("/dev/kvm", os.R_OK | os.W_OK)
    blockers = []
    if not kvm_ok:
        blockers.append("KVM /dev/kvm missing or not accessible")
    if not find("adb"):
        blockers.append("adb missing")
    if not find("emulator"):
        blockers.append("emulator missing")
    if not avd_installed(avd, env):
        blockers.append(f"AVD {avd} missing")
    license_ok, license_reason, detail = check_license(root, env)
    if not license_ok:
        blockers.append(f"android SDK license record invalid: {detail}")
        reason = license_reason
    else:
        reason = "ANDROID_EMULATOR_UNAVAILABLE" if blockers else None
    return {
        "status": "available" if not blockers else "blocked",
        "blockers": blockers,
        "reason": reason,
        "avd": avd,
    }



def prepare_env(root=ROOT, env=None):
    env = dict(os.environ if env is None else env)
    pixi_bin = os.path.join(root, ".pixi", "envs", "default", "bin")
    if not shutil.which("cargo", path=env.get("PATH")) and os.path.isdir(pixi_bin):
        env["PATH"] = pixi_bin + os.pathsep + env.get("PATH", "")
    if not env.get("JAVA_HOME") and os.path.isfile(os.path.join(pixi_bin, "java")):
        env["JAVA_HOME"] = os.path.join(root, ".pixi", "envs", "default")
        env["PATH"] = os.path.join(env["JAVA_HOME"], "bin") + os.pathsep + env.get("PATH", "")
    sdk = sdk_root(root, env)
    env.setdefault("ANDROID_SDK_ROOT", sdk)
    env.setdefault("ANDROID_HOME", sdk)
    return env


def engine_feature(flavor):
    if flavor == "standard":
        return "v8"
    if flavor == "lite":
        return "lite"
    raise ValueError(f"unknown android flavor: {flavor}")


def build_apk(root=ROOT, env=None, flavor="standard", package_dir=None):
    env = prepare_env(root, env)
    versions = load_versions()
    try:
        engine_feature(flavor)
    except ValueError as err:
        return None, f"UNKNOWN_FLAVOR: {err}"
    if os.path.isfile(os.path.join(root, "runtime", "package.json")):
        pnpm = shutil.which("pnpm", path=env.get("PATH"))
        if not pnpm:
            candidate = os.path.join(root, ".pixi", "envs", "default", "bin", "pnpm")
            pnpm = candidate if os.path.isfile(candidate) else None
        if not pnpm:
            return None, "RUNTIME_BUILD_FAILED: pnpm missing from PATH"
        built = subprocess.run(
            [pnpm, "--dir", "runtime", "build"], cwd=root, env=env,
            capture_output=True, text=True, timeout=180)
        if built.returncode != 0:
            return None, "RUNTIME_BUILD_FAILED: " + (built.stderr or built.stdout)[-1000:]
    jni_script = os.path.join(root, "scripts", "build_android_jni.sh")
    if not os.path.isfile(jni_script):
        return None, "BUILD_SCRIPT_MISSING"
    jni = subprocess.run(
        ["bash", jni_script, "--flavor", flavor], env=env, capture_output=True, text=True, timeout=600)
    if jni.returncode != 0:
        output = (jni.stderr or jni.stdout)[-2000:]
        for marker in ("V8_PREBUILT_UNAVAILABLE", "RQUICKJS_ANDROID_BUILD_FAILED"):
            if marker in output:
                return None, f"{marker}: {output}"
        return None, "ANDROID_JNI_BUILD_FAILED: " + output
    gradle = os.path.join(root, ".tools", f"gradle-{versions.get('GRADLE_VERSION', '8.9')}", "bin", "gradle")
    if not os.path.isfile(gradle):
        return None, f"GRADLE_MISSING: {gradle}"
    task = f":app:assemble{flavor.capitalize()}Debug"
    cmd = [gradle, "-p", os.path.join(root, "mobile", "android")]
    if package_dir:
        cmd.append("-PomniletPackageDir=" + os.path.abspath(package_dir))
    cmd.extend([task, "--no-daemon"])
    proc = subprocess.run(
        cmd, env=env, capture_output=True, text=True, timeout=600)
    apk = os.path.join(
        root, "mobile", "android", "app", "build", "outputs", "apk", flavor, "debug",
        f"app-{flavor}-debug.apk")
    if proc.returncode != 0 or not os.path.isfile(apk):
        return None, "ANDROID_GRADLE_BUILD_FAILED: " + (proc.stderr or proc.stdout)[-2000:]
    return apk, ""


def deploy_apk(apk, root=ROOT, env=None):
    env = prepare_env(root, env)
    adb = find_tool("adb", root=root, env=env)
    if not adb:
        return False, "adb missing"
    proc = subprocess.run([adb, "install", "-r", apk], env=env, capture_output=True, text=True, timeout=180)
    if proc.returncode != 0:
        return False, (proc.stdout + proc.stderr)[-1000:]
    return True, proc.stdout.strip()


def reset_app(adb, env, package="dev.omnilet.demo"):
    proc = _run_cmd([adb, "shell", "pm", "clear", package], env, 30)
    return proc.returncode == 0 and "Success" in (proc.stdout + proc.stderr), proc.stdout.strip()


def device_log(adb, env):
    return _run_cmd([adb, "logcat", "-d", "-s", "OmniLetDemo:I"], env, 10).stdout


def launch_activity(adb, activity, env):
    proc = _run_cmd([adb, "shell", "am", "start", "-W", "-n", activity], env, 30)
    detail = (proc.stdout + proc.stderr)[-500:]
    return proc.returncode == 0 and "Error" not in detail, detail


def input_keyevent(adb, keycode, env):
    return _run_cmd([adb, "shell", "input", "keyevent", keycode], env, 10).returncode == 0


def screenshot(adb, env, path):
    return ME.take_screenshot(adb, env, path)


def _start_emulator(cfg, env, root, out_dir):
    versions = load_versions()
    avd = cfg.get("avd") or versions.get("ANDROID_AVD_NAME", "omnilet_api35")
    emulator = find_tool("emulator", root=root, env=env)
    adb = find_tool("adb", root=root, env=env)
    if not emulator or not adb:
        return None, None, None, "ANDROID_EMULATOR_UNAVAILABLE"
    os.makedirs(out_dir, exist_ok=True)
    log_path = os.path.join(out_dir, "emulator.log")
    with open(log_path, "wb") as log:
        proc = subprocess.Popen(
            [emulator, "-avd", avd, "-no-window", "-no-audio", "-no-boot-anim",
             "-gpu", "swiftshader_indirect"],
            env=env, stdout=log, stderr=subprocess.STDOUT)
    return proc, adb, log_path, None


def _wait_boot(proc, adb, env, timeout):
    deadline = time.time() + timeout
    while time.time() < deadline:
        if proc.poll() is not None:
            return False
        check = _run_cmd([adb, "shell", "getprop", "sys.boot_completed"], env, 10)
        if check.returncode == 0 and check.stdout.strip() == "1":
            return True
        time.sleep(2)
    return False


def _stop_emulator(proc, adb, env, timeout=15):
    if adb:
        _run_cmd([adb, "emu", "kill"], env, 10)
    try:
        proc.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.wait(timeout=5)


def _run_install_smoke(cfg, out_dir, env, root):
    env = prepare_env(root, env)
    os.makedirs(out_dir, exist_ok=True)
    steps = []
    flavor = cfg.get("flavor", "standard")
    apk, err = build_apk(root=root, env=env, flavor=flavor)
    if not apk:
        for marker in ("V8_PREBUILT_UNAVAILABLE", "RQUICKJS_ANDROID_BUILD_FAILED"):
            if err.startswith(marker):
                return {
                    "schema_version": SCHEMA_VERSION, "status": "blocked",
                    "provider": "android-emulator", "scenario": cfg.get("name", "android-install-smoke"),
                    "reason": marker, "detail": err, "steps": steps,
                }, 3
        return {
            "schema_version": SCHEMA_VERSION, "status": "failed",
            "provider": "android-emulator", "scenario": cfg.get("name", "android-install-smoke"),
            "reason": "ANDROID_BUILD_FAILED", "detail": err,
        }, 1
    apk_sha = hashlib.sha256(open(apk, "rb").read()).hexdigest()
    steps.append({"step": "build", "ok": True, "apk": apk, "apk_sha256": apk_sha})
    timeout = cfg.get("timeouts", {}).get("boot_seconds", 180)
    proc, adb, log_path, reason = _start_emulator(cfg, env, root, out_dir)
    if proc is None:
        return {
            "schema_version": SCHEMA_VERSION, "status": "blocked",
            "provider": "android-emulator", "scenario": cfg.get("name", "android-install-smoke"),
            "reason": reason or "ANDROID_EMULATOR_UNAVAILABLE", "steps": steps,
        }, 3
    try:
        booted = _wait_boot(proc, adb, env, timeout)
        steps.append({"step": "boot", "ok": booted})
        if not booted:
            return {
                "schema_version": SCHEMA_VERSION, "status": "failed",
                "provider": "android-emulator", "scenario": cfg.get("name", "android-install-smoke"),
                "reason": "ANDROID_EMULATOR_BOOT_FAILED", "steps": steps,
            }, 1
        ok, detail = deploy_apk(apk, root=root, env=env)
        steps.append({"step": "install", "ok": ok, "detail": detail})
        if not ok:
            return {
                "schema_version": SCHEMA_VERSION, "status": "failed",
                "provider": "android-emulator", "scenario": cfg.get("name", "android-install-smoke"),
                "reason": "ANDROID_INSTALL_FAILED", "detail": detail, "steps": steps,
            }, 1
        _run_cmd([adb, "logcat", "-c"], env, 10)
        activity = cfg.get("activity", "dev.omnilet.demo/.MainActivity")
        launch = _run_cmd([adb, "shell", "am", "start", "-W", "-n", activity], env, 30)
        started = launch.returncode == 0 and "Error" not in (launch.stdout + launch.stderr)
        steps.append({"step": "launch", "ok": started, "detail": (launch.stdout + launch.stderr)[-500:]})
        expected_markers = cfg.get("expected_markers", [])
        markers = {}
        deadline = time.time() + cfg.get("timeouts", {}).get("ui_seconds", 30)
        while time.time() < deadline:
            logcat = _run_cmd([adb, "logcat", "-d", "-s", "OmniLetDemo:I"], env, 10).stdout
            markers = {
                "abi": "abiVersion=1" in logcat,
                "open_ok": "open=0" in logcat,
                "ready": "event kind=1" in logcat,
                "page": "page finished" in logcat,
            }
            for marker in expected_markers:
                markers[marker] = marker in logcat
            if all(markers.values()):
                break
            time.sleep(1)
        logcat = _run_cmd([adb, "logcat", "-d", "-s", "OmniLetDemo:I"], env, 10).stdout
        logcat_path = os.path.join(out_dir, "logcat.txt")
        with open(logcat_path, "w", encoding="utf-8") as handle:
            handle.write(logcat)
        steps.append({"step": "markers", "ok": all(markers.values()), "markers": markers})
        shot_path = os.path.join(out_dir, "install-smoke.png")
        cap = subprocess.run([adb, "exec-out", "screencap", "-p"], env=env, capture_output=True, timeout=30)
        if cap.returncode == 0 and cap.stdout:
            with open(shot_path, "wb") as handle:
                handle.write(cap.stdout)
        passed = started and all(markers.values()) and os.path.isfile(shot_path)
        return {
            "schema_version": SCHEMA_VERSION,
            "status": "passed" if passed else "failed",
            "provider": "android-emulator",
            "scenario": cfg.get("name", "android-install-smoke"),
            "flavor": flavor,
            "reason": None if passed else "ANDROID_INSTALL_SMOKE_FAILED",
            "apk": apk, "apk_sha256": apk_sha, "steps": steps,
            "markers": markers, "logcat": logcat_path, "screenshot": shot_path,
        }, (0 if passed else 1)
    finally:
        _stop_emulator(proc, adb, env, cfg.get("timeouts", {}).get("shutdown_seconds", 15))


def _write_report(out_dir, report):
    if not out_dir:
        return
    os.makedirs(out_dir, exist_ok=True)
    with open(os.path.join(out_dir, "report.json"), "w", encoding="utf-8") as handle:
        json.dump(report, handle, indent=2, sort_keys=True)
        handle.write("\n")


def _resolve_scenario(scenario):
    if os.path.isfile(scenario):
        return scenario
    for candidate in (os.path.join(SCENARIO_DIR, scenario),
                      os.path.join(SCENARIO_DIR, scenario.replace("-", "_") + ".json")):
        if os.path.isfile(candidate):
            return candidate
    raise FileNotFoundError(f"scenario not found: {scenario}")


def _run_cmd(cmd, env, timeout):
    return subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=timeout)


def _boot_emulator(cfg, state, out_dir, env, root=ROOT):
    steps = []
    env = dict(env)
    env.setdefault("ANDROID_SDK_ROOT", sdk_root(root, env))
    env.setdefault("ANDROID_AVD_HOME", avd_home(env))
    emulator = find_tool("emulator", root=root, env=env)
    adb = find_tool("adb", root=root, env=env)
    if not emulator or not adb:
        return {
            "schema_version": SCHEMA_VERSION, "status": "blocked",
            "provider": "android-emulator", "scenario": cfg.get("name", "android-smoke"),
            "reason": "ANDROID_EMULATOR_UNAVAILABLE", "blockers": ["adb or emulator missing"],
        }, 3
    out_dir = out_dir or tempfile.mkdtemp(prefix="omnilet-android-")
    os.makedirs(out_dir, exist_ok=True)
    timeout = cfg.get("timeouts", {}).get("boot_seconds", 180)
    log_path = os.path.join(out_dir, "emulator.log")
    avd = cfg.get("avd") or state["avd"]
    with open(log_path, "wb") as log:
        proc = subprocess.Popen(
            [emulator, "-avd", avd, "-no-window", "-no-audio", "-no-boot-anim",
             "-gpu", "swiftshader_indirect"],
            env=env, stdout=log, stderr=subprocess.STDOUT)
        try:
            deadline = time.time() + timeout
            booted = False
            while time.time() < deadline:
                if proc.poll() is not None:
                    break
                check = _run_cmd([adb, "shell", "getprop", "sys.boot_completed"], env, 10)
                if check.returncode == 0 and check.stdout.strip() == "1":
                    booted = True
                    break
                time.sleep(2)
            steps.append({"step": "boot", "ok": booted})
            if not booted:
                return {
                    "schema_version": SCHEMA_VERSION, "status": "failed",
                    "provider": "android-emulator", "scenario": cfg.get("name", "android-smoke"),
                    "reason": "ANDROID_EMULATOR_BOOT_FAILED", "steps": steps,
                    "emulator_log": log_path,
                }, 1
            shot = os.path.join(out_dir, "boot.png")
            cap = subprocess.run([adb, "exec-out", "screencap", "-p"], env=env,
                                 capture_output=True, timeout=30)
            if cap.returncode != 0 or not cap.stdout:
                steps.append({"step": "screenshot", "ok": False})
                return {
                    "schema_version": SCHEMA_VERSION, "status": "failed",
                    "provider": "android-emulator", "scenario": cfg.get("name", "android-smoke"),
                    "reason": "ANDROID_SCREENSHOT_FAILED", "steps": steps,
                }, 1
            with open(shot, "wb") as handle:
                handle.write(cap.stdout)
            steps.append({"step": "screenshot", "ok": True, "path": shot})
            versions = load_versions()
            report = {
                "schema_version": SCHEMA_VERSION, "status": "passed",
                "provider": "android-emulator", "scenario": cfg.get("name", "android-smoke"),
                "avd": avd, "platform": versions.get("ANDROID_PLATFORM"),
                "system_image": versions.get("ANDROID_SYSTEM_IMAGE"),
                "steps": steps, "screenshot": shot,
            }
            return report, 0
        finally:
            _run_cmd([adb, "emu", "kill"], env, 10)
            try:
                proc.wait(timeout=cfg.get("timeouts", {}).get("shutdown_seconds", 15))
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=5)


def _run_mobile_e2e(cfg, out_dir, env, root):
    env = prepare_env(root, env)
    scenario = cfg.get("name", "mobile-android")
    if not out_dir:
        evidence = cfg.get("evidence_dir")
        out_dir = os.path.join(root, evidence) if evidence else tempfile.mkdtemp(prefix="omnilet-mobile-e2e-")
    out_dir = os.path.abspath(out_dir)
    os.makedirs(out_dir, exist_ok=True)
    shots_dir = os.path.join(out_dir, "screenshots")
    os.makedirs(shots_dir, exist_ok=True)
    versions = load_versions()
    flavor = cfg.get("flavor", "lite")
    activity = cfg.get("activity", "dev.omnilet.demo/.MainActivity")
    expect = cfg.get("expect", {})
    times = cfg.get("timeouts", {})
    ui_timeout = times.get("ui_seconds", 30)
    cdp_timeout = times.get("cdp_seconds", 30)
    steps = []
    screenshots = []
    pkg_info = None
    apk = None
    apk_sha = None
    proc = None
    adb = None
    client = None
    work_dir = tempfile.mkdtemp(prefix="omnilet-mobile-pkg-")

    def record(name, ok, **extra):
        entry = {"step": name, "ok": bool(ok)}
        entry.update(extra)
        steps.append(entry)
        return bool(ok)

    def finish(status, reason=None, code=1, detail=None):
        logcat_path = os.path.join(out_dir, "logcat.txt")
        logcat = ""
        if adb and proc is not None:
            try:
                logcat = device_log(adb, env)
            except Exception:  # noqa: BLE001
                logcat = ""
        with open(logcat_path, "w", encoding="utf-8") as handle:
            handle.write(logcat)
        engine = None
        ready_match = re.search(r"event kind=1 msg=(\{.*\})", logcat)
        if ready_match:
            try:
                engine = json.loads(ready_match.group(1)).get("engine")
            except ValueError:
                engine = None
        step_map = {entry["step"]: entry["ok"] for entry in steps}
        markers = {
            "ready": step_map.get("ready", False),
            "probe=0": step_map.get("probe=0", False),
            "probe=1": step_map.get("probe=1", False),
            "worker_l1": step_map.get("worker_l1", False),
            "engine_storage_bridge": step_map.get("engine_storage_bridge", False),
            "storage_bridge": step_map.get("storage_write_read", False) and step_map.get("storage_persisted", False),
            "lifecycle_foreground": step_map.get("lifecycle_foreground", False),
            "lifecycle_background": step_map.get("lifecycle_background", False),
            "lifecycle_destroyed": step_map.get("lifecycle_destroyed", False),
        }
        manifest_sha = pkg_info.get("manifest_sha256") if pkg_info else None
        report = {
            "schema_version": SCHEMA_VERSION,
            "status": status,
            "provider": "android-emulator",
            "scenario": scenario,
            "avd": cfg.get("avd") or versions.get("ANDROID_AVD_NAME"),
            "platform": versions.get("ANDROID_PLATFORM"),
            "system_image": versions.get("ANDROID_SYSTEM_IMAGE"),
            "flavor": flavor,
            "engine": engine,
            "apk": apk,
            "apk_sha256": apk_sha,
            "manifest_sha256": manifest_sha,
            "package_manifest_sha256": manifest_sha,
            "fixture_package": {
                "app_id": pkg_info.get("app_id") if pkg_info else None,
                "package_version": pkg_info.get("package_version") if pkg_info else None,
                "manifest_sha256": manifest_sha,
            },
            "steps": steps,
            "markers": markers,
            "screenshots": screenshots,
            "logcat": logcat_path,
            "t4_real_device": "pending",
            "reason": reason,
            "out_dir": out_dir,
        }
        if detail:
            report["detail"] = detail
        return report, code

    try:
        try:
            pkg_info = ME.build_signed_package(root, env, cfg.get("fixture", {}), work_dir)
            record(
                "fixture_package", True,
                manifest_sha256=pkg_info["manifest_sha256"],
                app_id=pkg_info["app_id"],
                package_version=pkg_info["package_version"],
            )
        except Exception as err:  # noqa: BLE001
            record("fixture_package", False, error=str(err))
            return finish("failed", "ANDROID_FIXTURE_BUILD_FAILED", 1, str(err))

        apk, err = build_apk(
            root=root, env=env, flavor=flavor, package_dir=pkg_info["package_dir"])
        if not apk:
            record("build_apk", False, error=err)
            for marker in ("V8_PREBUILT_UNAVAILABLE", "RQUICKJS_ANDROID_BUILD_FAILED", "RUNTIME_BUILD_FAILED"):
                if err.startswith(marker):
                    if marker == "RUNTIME_BUILD_FAILED":
                        return finish("failed", marker, 1, err)
                    return finish("blocked", marker, 3, err)
            return finish("failed", "ANDROID_BUILD_FAILED", 1, err)
        apk_sha = hashlib.sha256(open(apk, "rb").read()).hexdigest()
        record("build_apk", True, apk=apk, apk_sha256=apk_sha, flavor=flavor)

        proc, adb, _log_path, start_reason = _start_emulator(cfg, env, root, out_dir)
        if proc is None:
            record("emulator", False, error=start_reason)
            return finish("blocked", start_reason or "ANDROID_EMULATOR_UNAVAILABLE", 3)
        booted = _wait_boot(proc, adb, env, times.get("boot_seconds", 180))
        record("boot", booted)
        if not booted:
            return finish("failed", "ANDROID_EMULATOR_BOOT_FAILED", 1)
        ok, detail = deploy_apk(apk, root=root, env=env)
        record("install", ok, detail=detail)
        if not ok:
            return finish("failed", "ANDROID_INSTALL_FAILED", 1, detail)
        reset_ok, reset_detail = reset_app(adb, env)
        record("reset", reset_ok, detail=reset_detail)
        if not reset_ok:
            return finish("failed", "ANDROID_RESET_FAILED", 1, reset_detail)
        _run_cmd([adb, "logcat", "-c"], env, 10)
        started, launch_detail = launch_activity(adb, activity, env)
        record("launch", started, detail=launch_detail)
        if not started:
            return finish("failed", "ANDROID_LAUNCH_FAILED", 1, launch_detail)

        deadline = time.time() + ui_timeout
        logcat = ""
        while time.time() < deadline:
            logcat = device_log(adb, env)
            if "event kind=1" in logcat and "page finished" in logcat:
                break
            time.sleep(0.5)
        ready_ok = "event kind=1" in logcat
        page_ok = "page finished" in logcat
        record("ready", ready_ok and page_ok, ready=ready_ok, page=page_ok)
        if not (ready_ok and page_ok):
            return finish("failed", "ANDROID_READY_FAILED", 1)

        try:
            client = ME.connect_webview(adb, env, timeout=cdp_timeout)
            record("cdp_connect", True)
        except Exception as err:  # noqa: BLE001
            record("cdp_connect", False, error=str(err))
            return finish("failed", "ANDROID_CDP_FAILED", 1, str(err))

        state = None
        last_err = None
        deadline = time.time() + ui_timeout
        while time.time() < deadline:
            try:
                state = ME.read_page_state(client)
                ME.assert_initial_state(state, expect)
                last_err = None
                break
            except Exception as err:  # noqa: BLE001
                last_err = str(err)
                time.sleep(0.25)
        if last_err is not None or state is None:
            record("probe=0", False, error=last_err or "page state timeout")
            return finish("failed", "ANDROID_INITIAL_STATE_FAILED", 1, last_err)
        record("probe=0", True, texts=state.get("texts"), url=state.get("url"))
        try:
            shot_initial = os.path.join(shots_dir, "01-initial.png")
            screenshot(adb, env, shot_initial)
            screenshots.append(shot_initial)
            record("screenshot_initial", True, path=shot_initial)
        except Exception as err:  # noqa: BLE001
            record("screenshot_initial", False, error=str(err))
            return finish("failed", "ANDROID_SCREENSHOT_FAILED", 1, str(err))

        try:
            rect = ME.tap_button(client)
            tapped_state = None
            tap_err = None
            deadline = time.time() + ui_timeout
            while time.time() < deadline:
                tapped_state = ME.read_page_state(client)
                try:
                    ME.assert_tapped_state(tapped_state, expect)
                    tap_err = None
                    break
                except Exception as err:  # noqa: BLE001
                    tap_err = str(err)
                    time.sleep(0.2)
            if tap_err is not None or tapped_state is None:
                raise ME.E2EAssertionError(tap_err or "tap state timeout")
            record("probe=1", True, texts=tapped_state.get("texts"), rect=rect)
        except Exception as err:  # noqa: BLE001
            record("probe=1", False, error=str(err))
            return finish("failed", "ANDROID_TAP_STATE_FAILED", 1, str(err))
        try:
            shot_tap = os.path.join(shots_dir, "02-tapped.png")
            screenshot(adb, env, shot_tap)
            screenshots.append(shot_tap)
            record("screenshot_tapped", True, path=shot_tap)
        except Exception as err:  # noqa: BLE001
            record("screenshot_tapped", False, error=str(err))

        worker_err = None
        worker_state_ok = False
        engine_storage_ok = False
        deadline = time.time() + ui_timeout
        while time.time() < deadline:
            try:
                final_state = ME.read_page_state(client)
                logcat = device_log(adb, env)
                ME.assert_worker_marker(final_state, logcat)
                worker_state_ok = True
                try:
                    ME.assert_engine_storage_marker(final_state)
                    engine_storage_ok = True
                except Exception:  # noqa: BLE001
                    engine_storage_ok = False
                worker_err = None
                break
            except Exception as err:  # noqa: BLE001
                worker_err = str(err)
                time.sleep(0.25)
        record("worker_l1", worker_state_ok, error=None if worker_state_ok else worker_err)
        if not worker_state_ok:
            return finish("failed", "ANDROID_WORKER_MARKER_FAILED", 1, worker_err)
        record("engine_storage_bridge", engine_storage_ok)
        if not engine_storage_ok:
            return finish("failed", "ANDROID_ENGINE_STORAGE_FAILED", 1)

        key = expect.get("storage_key", "probe")
        value = expect.get("storage_value", "persist")
        try:
            got = ME.storage_write_read(client, key, value)
            ME.assert_storage_value(got, value)
            record("storage_write_read", True, key=key)
        except Exception as err:  # noqa: BLE001
            record("storage_write_read", False, error=str(err))
            return finish("failed", "ANDROID_STORAGE_FAILED", 1, str(err))

        fg_before = device_log(adb, env).count("event kind=2 msg=foreground")
        input_keyevent(adb, "KEYCODE_HOME", env)
        bg_ok = False
        deadline = time.time() + ui_timeout
        while time.time() < deadline:
            if "event kind=3 msg=background" in device_log(adb, env):
                bg_ok = True
                break
            time.sleep(0.3)
        record("lifecycle_background", bg_ok)
        if not bg_ok:
            return finish("failed", "ANDROID_LIFECYCLE_FAILED", 1)
        started_again, again_detail = launch_activity(adb, activity, env)
        fg_ok = False
        deadline = time.time() + ui_timeout
        while time.time() < deadline:
            if device_log(adb, env).count("event kind=2 msg=foreground") > fg_before:
                fg_ok = True
                break
            time.sleep(0.3)
        record("lifecycle_foreground", fg_ok, relaunch=started_again, detail=again_detail)
        if not fg_ok:
            return finish("failed", "ANDROID_LIFECYCLE_FAILED", 1)

        try:
            try:
                persisted = ME.storage_read(client, key)
            except Exception:  # noqa: BLE001
                client.close()
                client = ME.connect_webview(adb, env, timeout=cdp_timeout)
                persisted = ME.storage_read(client, key)
            ME.assert_storage_value(persisted, value)
            record("storage_persisted", True, key=key)
        except Exception as err:  # noqa: BLE001
            record("storage_persisted", False, error=str(err))
            return finish("failed", "ANDROID_STORAGE_PERSIST_FAILED", 1, str(err))
        try:
            shot_fg = os.path.join(shots_dir, "03-foreground.png")
            screenshot(adb, env, shot_fg)
            screenshots.append(shot_fg)
            record("screenshot_foreground", True, path=shot_fg)
        except Exception as err:  # noqa: BLE001
            record("screenshot_foreground", False, error=str(err))

        try:
            client.close()
        except Exception:  # noqa: BLE001
            pass
        client = None
        input_keyevent(adb, "KEYCODE_BACK", env)
        destroyed_ok = False
        deadline = time.time() + ui_timeout
        while time.time() < deadline:
            if "event kind=4 msg=destroyed" in device_log(adb, env):
                destroyed_ok = True
                break
            time.sleep(0.3)
        record("lifecycle_destroyed", destroyed_ok)
        if not destroyed_ok:
            return finish("failed", "ANDROID_LIFECYCLE_FAILED", 1)
        logcat = device_log(adb, env)
        try:
            ME.assert_lifecycle(logcat)
            record("lifecycle_markers", True)
        except Exception as err:  # noqa: BLE001
            record("lifecycle_markers", False, error=str(err))
            return finish("failed", "ANDROID_LIFECYCLE_FAILED", 1, str(err))
        return finish("passed", None, 0)
    finally:
        if client is not None:
            try:
                client.close()
            except Exception:  # noqa: BLE001
                pass
        if proc is not None and adb is not None:
            _stop_emulator(proc, adb, env, times.get("shutdown_seconds", 15))
        shutil.rmtree(work_dir, ignore_errors=True)


def run_scenario(scenario, root=ROOT, out_dir=None, env=None, update_baselines=False):
    env = dict(os.environ if env is None else env)
    path = _resolve_scenario(scenario)
    with open(path, encoding="utf-8") as handle:
        cfg = json.load(handle)
    state = provider_state(root=root, env=env)
    name = cfg.get("name", os.path.basename(path))
    if state["status"] != "available":
        report = {
            "schema_version": SCHEMA_VERSION, "status": "blocked",
            "provider": "android-emulator", "scenario": name,
            "reason": state.get("reason") or "ANDROID_EMULATOR_UNAVAILABLE",
            "blockers": state["blockers"],
        }
        _write_report(out_dir, report)
        return report, 3
    if cfg.get("kind") == "install-smoke":
        report, code = _run_install_smoke(cfg, out_dir or tempfile.mkdtemp(prefix="omnilet-android-"), env, root)
    elif cfg.get("kind") == "mobile-e2e":
        target = out_dir
        if not target and cfg.get("evidence_dir"):
            target = os.path.join(root, cfg["evidence_dir"])
        report, code = _run_mobile_e2e(cfg, target, env, root)
    else:
        report, code = _boot_emulator(cfg, state, out_dir, env, root=root)
    _write_report(out_dir or report.get("out_dir"), report)
    return report, code
