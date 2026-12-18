"""android-emulator provider for Phase 4 Task 4.1 (boot smoke; build/deploy arrives in Task 4.2)."""
import hashlib
import json
import os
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

CAPABILITIES = {
    "platform": "android",
    "modes": ["headless"],
    "actions": ["run", "screenshot", "device-log", "reset"],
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
    report, code = _boot_emulator(cfg, state, out_dir, env, root=root)
    _write_report(out_dir, report)
    return report, code
