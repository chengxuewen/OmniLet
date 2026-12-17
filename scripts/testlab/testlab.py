#!/usr/bin/env python3
"""Track T TL-0 testlab doctor scaffold (Phase 0 Task 0.6). Stdlib only; no downloads."""
import json
import os
import platform
import shutil
import sys

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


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
                   system=None, root=ROOT):
    system = system or platform.system()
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
    providers = {}

    def put(name, status, blockers=None, note=None):
        entry = {"status": status, "blockers": blockers or []}
        if note:
            entry["note"] = note
        providers[name] = entry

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

    android_blockers = []
    if not checks["kvm"]["accessible"]:
        android_blockers.append("KVM /dev/kvm missing or not accessible")
    if not checks["adb"]["present"]:
        android_blockers.append("adb missing")
    if not checks["emulator"]["present"]:
        android_blockers.append("emulator missing")
    put("android-emulator", "available" if not android_blockers else "blocked", android_blockers,
        "system image/license provisioning is TL-1")

    put("qemu-windows", "not-configured", note="optional provider; bring-your-own licensed image (TL-2)")
    put("windows-runner", "not-configured", note="optional provider; native/cloud Windows runner (TL-2)")
    put("apple-local", "not-applicable" if system != "Darwin" else "available",
        note="requires Apple hardware/Xcode; no Linux-QEMU macOS path")
    put("apple-remote", "not-configured", note="optional provider; SSH/cloud Mac runner (TL-3)")

    blockers = []
    for name in ("linux-host", "linux-container", "qemu-linux", "android-emulator"):
        for item in providers[name]["blockers"]:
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
        "providers": providers,
        "blockers": blockers,
    }


def main(argv):
    if len(argv) < 2 or argv[1] != "doctor":
        print("usage: testlab doctor [--require-ready]", file=sys.stderr)
        return 2
    require_ready = "--require-ready" in argv[2:]
    report = collect_report()
    print(json.dumps(report, indent=2, sort_keys=True))
    if require_ready and report["blockers"]:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
