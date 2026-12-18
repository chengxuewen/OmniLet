"""`testlab env` commands: list, show, config, provision."""
import os
import platform
import subprocess

from providers import android_emulator
import registry as registry_mod

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def _env_dict(env):
    return dict(os.environ if env is None else env)


def env_status(entry, root=ROOT, env=None):
    env = _env_dict(env)
    provider = entry.get("provider")
    if provider == "android-emulator":
        state = android_emulator.provider_state(root=root, env=env)
        return {
            "status": state.get("status", "blocked"),
            "blockers": list(state.get("blockers", [])),
            "reason": state.get("reason"),
        }
    if provider == "linux-host":
        system = platform.system()
        if system == "Linux":
            return {"status": "available", "blockers": [], "reason": None}
        return {
            "status": "blocked",
            "blockers": [f"linux-host requires Linux (host is {system})"],
            "reason": "LINUX_HOST_UNAVAILABLE",
        }
    if provider in ("qemu-kvm", "ova"):
        var = "OMNILET_VM_IMAGE" if provider == "qemu-kvm" else "OMNILET_OVA_PATH"
        missing_reason = ("QEMU_IMAGE_NOT_PROVIDED" if provider == "qemu-kvm"
                          else "OVA_IMAGE_NOT_PROVIDED")
        image = env.get(var)
        if not image or not os.path.isfile(image):
            return {
                "status": "blocked",
                "blockers": [f"{var} not provided or not an existing file"],
                "reason": missing_reason,
            }
        return {
            "status": "blocked",
            "blockers": ["provider lifecycle is not implemented"],
            "reason": "PROVIDER_NOT_IMPLEMENTED",
        }
    return {
        "status": "blocked",
        "blockers": [f"provider not implemented: {provider}"],
        "reason": "PROVIDER_NOT_IMPLEMENTED",
    }


def _effective_config(entry, root, env):
    provider = entry.get("provider")
    if provider == "android-emulator":
        license_rec = entry.get("license", {}).get("record")
        return (
            {
                "sdk_root": android_emulator.sdk_root(root, env),
                "avd_home": android_emulator.avd_home(env),
                "license_record": license_rec,
            },
            {
                "sdk_root": ("env:ANDROID_SDK_ROOT" if env.get("ANDROID_SDK_ROOT")
                              else "default:.tools/android-sdk"),
                "avd_home": ("env:ANDROID_AVD_HOME" if env.get("ANDROID_AVD_HOME")
                             else "default:HOME/.android/avd"),
                "license_record": f"registry:{entry.get('id')}.license.record",
            },
        )
    return (
        {"sdk_root": None, "avd_home": None, "license_record": None},
        {"sdk_root": "not-applicable", "avd_home": "not-applicable",
         "license_record": "not-applicable"},
    )


def _show_license(entry, root, env):
    lic = entry.get("license")
    if not isinstance(lic, dict) or not lic.get("required"):
        return None
    ok, _reason, _detail = android_emulator.check_license(root=root, env=env)
    return {
        "record": lic.get("record"),
        "required": True,
        "accepted": bool(ok),
    }


def _error(reason):
    return {"schema_version": SCHEMA_VERSION, "status": "error", "reason": reason}


def _load(root):
    return registry_mod.load_registry(root=root)


def _list(args, root, env):
    if args:
        return 2, _error("USAGE: testlab env list")
    reg = _load(root)
    rows = []
    for entry in reg.get("environments", []):
        state = env_status(entry, root=root, env=env)
        rows.append({
            "id": entry["id"],
            "provider": entry.get("provider"),
            "kind": entry.get("kind"),
            "status": state["status"],
            "blockers": state["blockers"],
        })
    return 0, {"schema_version": SCHEMA_VERSION, "environments": rows}


def _show(args, root, env):
    if len(args) != 1:
        return 2, _error("USAGE: testlab env show <id>")
    reg = _load(root)
    entry = registry_mod.get_environment(reg, args[0])
    state = env_status(entry, root=root, env=env)
    pixi_bin = os.path.join(root, ".pixi", "envs", "default", "bin")
    is_android = entry.get("provider") == "android-emulator"
    paths = {
        "sdk_root": android_emulator.sdk_root(root, env) if is_android else None,
        "avd_home": android_emulator.avd_home(env) if is_android else None,
        "pixi_bin": pixi_bin if os.path.isdir(pixi_bin) else None,
    }
    environment = dict(entry)
    environment.update({
        "status": state["status"],
        "blockers": state["blockers"],
        "reason": state.get("reason"),
        "license": _show_license(entry, root, env),
        "paths": paths,
    })
    return 0, {"schema_version": SCHEMA_VERSION, "environment": environment}


def _config(args, root, env):
    if len(args) != 1:
        return 2, _error("USAGE: testlab env config <id>")
    reg = _load(root)
    entry = registry_mod.get_environment(reg, args[0])
    effective, sources = _effective_config(entry, root, env)
    return 0, {
        "schema_version": SCHEMA_VERSION,
        "environment": entry["id"],
        "effective": effective,
        "sources": sources,
    }


def _provision(args, root, env, runner):
    env_id = None
    check_only = False
    for arg in args:
        if arg == "--check-only":
            check_only = True
        elif arg.startswith("-"):
            return 2, _error("USAGE: testlab env provision <id> [--check-only]")
        elif env_id is None:
            env_id = arg
        else:
            return 2, _error("USAGE: testlab env provision <id> [--check-only]")
    if not env_id:
        return 2, _error("USAGE: testlab env provision <id> [--check-only]")
    reg = _load(root)
    entry = registry_mod.get_environment(reg, env_id)
    provision = entry.get("provision")
    if not isinstance(provision, dict) or provision.get("kind") != "script" or not provision.get("script"):
        return 3, {
            "schema_version": SCHEMA_VERSION,
            "status": "blocked",
            "environment": env_id,
            "reason": "PROVISION_UNSUPPORTED",
        }
    cmd = ["bash", provision["script"]]
    if check_only:
        cmd.append("--check-only")
    try:
        proc = runner(
            cmd, cwd=root, env=env, capture_output=True, text=True,
            stdin=subprocess.DEVNULL, timeout=1800)
    except Exception:
        return 1, {
            "schema_version": SCHEMA_VERSION,
            "status": "failed",
            "environment": env_id,
            "reason": "PROVISION_FAILED",
        }
    if proc.returncode == 0:
        return 0, {
            "schema_version": SCHEMA_VERSION,
            "status": "ok",
            "environment": env_id,
            "check_only": check_only,
            "scope": "license-record-only" if check_only else "full",
        }
    output = (proc.stdout or "") + "\n" + (proc.stderr or "")
    if proc.returncode != 0 and "ANDROID_SDK_LICENSE_NOT_ACCEPTED" in output:
        return 3, {
            "schema_version": SCHEMA_VERSION,
            "status": "blocked",
            "environment": env_id,
            "reason": "ANDROID_SDK_LICENSE_NOT_ACCEPTED",
        }
    return 1, {
        "schema_version": SCHEMA_VERSION,
        "status": "failed",
        "environment": env_id,
        "reason": "PROVISION_FAILED",
    }


def run(leaf, args, root=ROOT, env=None, runner=subprocess.run):
    env = _env_dict(env)
    try:
        if leaf == "list":
            return _list(args, root, env)
        if leaf == "show":
            return _show(args, root, env)
        if leaf == "config":
            return _config(args, root, env)
        if leaf == "provision":
            return _provision(args, root, env, runner)
    except registry_mod.RegistryError as exc:
        return 2, _error(str(exc))
    return 2, _error(f"USAGE: unknown env command: {leaf}")
