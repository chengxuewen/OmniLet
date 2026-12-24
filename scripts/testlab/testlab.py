#!/usr/bin/env python3
"""Track T TL-0 testlab doctor scaffold (Phase 0 Task 0.6). Stdlib only; no downloads."""
import json
import os
import platform
import shutil
import sys

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import help_text  # noqa: E402
import providers  # noqa: E402
import registry  # noqa: E402

GROUPS = {
    "env": ("list", "show", "config", "provision"),
    "cache": ("list", "verify", "gc"),
    "provider": ("list", "status", "up", "down"),
}


def _mem_bytes():
    try:
        with open("/proc/meminfo", encoding="utf-8") as handle:
            for line in handle:
                if line.startswith("MemTotal:"):
                    return int(line.split()[1]) * 1024
    except OSError:
        pass
    return 0


def _disk_free_bytes(path):
    try:
        return shutil.disk_usage(path).free
    except OSError:
        return 0


def collect_report(which=shutil.which, kvm_path="/dev/kvm", kvm_ok=None,
                   system=None, root=ROOT, env=None):
    system = system or platform.system()
    env = dict(os.environ if env is None else env)
    if kvm_ok is None:
        kvm_ok = os.path.exists(kvm_path) and os.access(kvm_path, os.R_OK | os.W_OK)
    binaries = {name: which(name) for name in ("qemu-system-x86_64", "adb", "emulator", "docker", "podman")}
    checks = {
        "kvm": {"path": kvm_path, "present": os.path.exists(kvm_path), "accessible": bool(kvm_ok)},
        "qemu": {"binary": "qemu-system-x86_64", "present": bool(binaries["qemu-system-x86_64"])},
        "adb": {"binary": "adb", "present": bool(binaries["adb"])},
        "emulator": {"binary": "emulator", "present": bool(binaries["emulator"])},
        "container_runtime": {
            "present": bool(binaries["docker"] or binaries["podman"]),
            "binary": binaries["docker"] or binaries["podman"] or None,
        },
    }
    providers_report = {}

    def put(name, status, blockers=None, note=None):
        entry = {"status": status, "blockers": blockers or []}
        if note:
            entry["note"] = note
        providers_report[name] = entry

    if system != "Linux":
        put("linux-host", "blocked", [f"linux-host requires Linux (host is {system})"])
    else:
        put("linux-host", "available")

    container_blockers = []
    if not checks["container_runtime"]["present"]:
        container_blockers.append("container runtime missing (docker or podman)")
    put("linux-container", "available" if not container_blockers else "blocked", container_blockers)

    qemu_blockers = []
    if not checks["qemu"]["present"]:
        qemu_blockers.append("qemu-system-x86_64 missing")
    if not checks["kvm"]["accessible"]:
        qemu_blockers.append("KVM /dev/kvm missing or not accessible")
    put("qemu-linux", "available" if not qemu_blockers else "blocked", qemu_blockers,
        "image provisioning is TL-1; doctor checks tooling only")

    from providers import android_emulator as android_provider
    android_state = android_provider.provider_state(
        root=root, env=env, which=which, kvm_ok=kvm_ok)
    put("android-emulator", android_state["status"], android_state["blockers"],
        "TL-1 android-emulator provider; provisioned system image/license record required")
    if android_state.get("reason"):
        providers_report["android-emulator"]["reason"] = android_state["reason"]

    put("qemu-windows", "not-configured", note="optional provider; bring-your-own licensed image (TL-2)")
    put("windows-runner", "not-configured", note="optional provider; native/cloud Windows runner (TL-2)")
    from providers import apple_local as apple_provider
    apple_state = apple_provider.provider_state(root=root, env=env, system=system, which=which)
    put("apple-local", apple_state["status"], apple_state.get("blockers"),
        "requires Apple hardware/Xcode; no Linux-QEMU macOS path")
    if apple_state.get("reason"):
        providers_report["apple-local"]["reason"] = apple_state["reason"]
    put("apple-remote", "not-configured", note="optional provider; SSH/cloud Mac runner (TL-3)")

    blockers = []
    for name in ("linux-host", "linux-container", "qemu-linux", "android-emulator"):
        for item in providers_report[name]["blockers"]:
            blockers.append(f"{name}: {item}")
    status = "ready" if not blockers else "provisioning-required"
    return {
        "schema_version": SCHEMA_VERSION,
        "status": status,
        "host": {
            "arch": platform.machine(),
            "cpus": os.cpu_count() or 0,
            "memory_bytes": _mem_bytes(),
            "disk_free_bytes": _disk_free_bytes(root),
        },
        "checks": checks,
        "providers": providers_report,
        "blockers": blockers,
    }


def _parse_run_args(args):
    provider = scenario = out_dir = None
    update = False
    i = 0
    while i < len(args):
        arg = args[i]
        if arg == "--provider":
            if i + 1 >= len(args):
                return None, "usage: testlab run --provider <name> --scenario <name|path> [--out-dir <dir>] [--update-baselines]"
            provider = args[i + 1]
            i += 1
        elif arg == "--scenario":
            if i + 1 >= len(args):
                return None, "usage: testlab run --provider <name> --scenario <name|path> [--out-dir <dir>] [--update-baselines]"
            scenario = args[i + 1]
            i += 1
        elif arg == "--out-dir":
            if i + 1 >= len(args):
                return None, "usage: testlab run --provider <name> --scenario <name|path> [--out-dir <dir>] [--update-baselines]"
            out_dir = args[i + 1]
            i += 1
        elif arg == "--update-baselines":
            update = True
        else:
            return None, f"unknown arg: {arg}"
        i += 1
    if not provider or not scenario:
        return None, "usage: testlab run --provider <name> --scenario <name|path> [--out-dir <dir>] [--update-baselines]"
    return (provider, scenario, out_dir, update), None


def _write_blocked_report(out_dir, report):
    if not out_dir:
        return
    os.makedirs(out_dir, exist_ok=True)
    with open(os.path.join(out_dir, "report.json"), "w", encoding="utf-8") as handle:
        json.dump(report, handle, indent=2, sort_keys=True)
        handle.write("\n")


def _blocked_run(report, out_dir):
    _write_blocked_report(out_dir, report)
    print(json.dumps(report, indent=2, sort_keys=True))
    return 3


def _run_cli(args):
    parsed, err = _parse_run_args(args)
    if err:
        print(err, file=sys.stderr)
        return 2
    provider, scenario, out_dir, update = parsed
    try:
        reg = registry.load_registry(ROOT)
        declared = sorted({entry.get("provider") for entry in reg["environments"]
                           if entry.get("provider")})
        entry = next((e for e in reg["environments"]
                      if e.get("provider") == provider), None)
    except registry.RegistryError:
        declared = list(providers.IMPLEMENTED_PROVIDERS)
        entry = None
    module = providers.get_provider(provider) if entry is not None else None
    if entry is not None and module is None:
        report = {
            "schema_version": SCHEMA_VERSION,
            "status": "blocked",
            "provider": provider,
            "scenario": scenario,
            "reason": "PROVIDER_NOT_IMPLEMENTED",
        }
        return _blocked_run(report, out_dir)
    if entry is None or module is None:
        report = {
            "schema_version": SCHEMA_VERSION,
            "status": "blocked",
            "provider": provider,
            "scenario": scenario,
            "reason": f"unknown provider: {provider} (declared: {', '.join(declared)})",
        }
        return _blocked_run(report, out_dir)
    report, code = module.run_scenario(
        scenario, root=ROOT, out_dir=out_dir, env=dict(os.environ), update_baselines=update
    )
    if report.get("status") == "blocked":
        target = out_dir or report.get("out_dir")
        if target:
            _write_blocked_report(target, report)
    print(json.dumps(report, indent=2, sort_keys=True))
    return code


def _dispatch_leaf(group, sub, args):
    if group == "provider":
        import provider_cmd
        code, payload = provider_cmd.run(sub, args, root=ROOT, env=dict(os.environ))
        print(json.dumps(payload, indent=2, sort_keys=True))
        return code
    if group == "env":
        import env_cmd
        code, payload = env_cmd.run(sub, args, root=ROOT, env=dict(os.environ))
        print(json.dumps(payload, indent=2, sort_keys=True))
        return code
    if group == "cache":
        import cache_cmd
        code, payload = cache_cmd.run(sub, args, root=ROOT, env=dict(os.environ))
        print(json.dumps(payload, indent=2, sort_keys=True))
        return code
    payload = {
        "schema_version": SCHEMA_VERSION,
        "status": "blocked",
        "reason": "NOT_IMPLEMENTED",
        "command": f"{group} {sub}",
    }
    print(json.dumps(payload, indent=2, sort_keys=True))
    return 3


def main(argv):
    args = argv[1:]
    if not args:
        print(help_text.TOP_HELP, file=sys.stderr)
        return 2
    first = args[0]
    if first in ("-h", "--help"):
        print(help_text.TOP_HELP)
        return 0
    if first == "doctor":
        if any(arg in ("-h", "--help") for arg in args[1:]):
            print(help_text.help_for("doctor"))
            return 0
        require_ready = "--require-ready" in args[1:]
        report = collect_report()
        print(json.dumps(report, indent=2, sort_keys=True))
        if require_ready and report["blockers"]:
            return 1
        return 0
    if first == "run":
        if any(arg in ("-h", "--help") for arg in args[1:]):
            print(help_text.help_for("run"))
            return 0
        return _run_cli(args[1:])
    if first in GROUPS:
        rest = args[1:]
        if not rest:
            print(f"usage: testlab {first} <subcommand> [options]\nuse -h for help", file=sys.stderr)
            return 2
        if rest[0] in ("-h", "--help"):
            print(help_text.help_for(first))
            return 0
        sub = rest[0]
        if sub not in GROUPS[first]:
            print(f"unknown {first} subcommand: {sub}\nuse testlab {first} -h for help", file=sys.stderr)
            return 2
        if any(arg in ("-h", "--help") for arg in rest[1:]):
            print(help_text.help_for(f"{first} {sub}"))
            return 0
        return _dispatch_leaf(first, sub, rest[1:])
    print(f"unknown command: {first}\nuse -h for help", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
