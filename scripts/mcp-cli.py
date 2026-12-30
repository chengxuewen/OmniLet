#!/usr/bin/env python3
"""MCP lifecycle CLI: install / index / sync / status.

Single entry point for the local MCP layer. Run it through pixi so `node`
resolves (the MCP npm packages are launched with the pixi-provided node):

    pixi run mcp -h
    pixi run mcp status

Design notes:
- Subcommands: `setup` (install at pin), `index` (init on first run, full rebuild
  after), `sync` (incremental), `status` (read-only).
- `status` is read-only and always exits 0; missing `node` exits 127 with a hint.
- `setup` repairs installs explicitly; both setup and the launcher call the shared
  scripts/mcp-install.mjs, which installs the exact pin into the isolated prefix on
  a clean clone and fails with a hint on pin drift.
- Pins live in scripts/mcp-servers.json (single source) and install into the
  gitignored isolated prefix .cache/mcp/<name> through the shared
  scripts/mcp-install.mjs; the tracked root package.json is never modified.
"""

import argparse
import json
import os
import platform
import re
import shutil
import tempfile
import subprocess
import sys

import agent_common as ac

PREFIX = "MCP"
SPECS = os.path.join("scripts", "mcp-servers.json")
NODE_HINT = "node not found on PATH -- run via: pixi run mcp <subcommand>"
NPM_HINT = "npm not found on PATH -- run via: pixi run mcp setup"


def _specs():
    with open(os.path.join(ac.ROOT, SPECS)) as handle:
        return json.load(handle)


def _prefix(name):
    """Isolated install prefix shared with scripts/mcp-install.mjs."""
    return os.path.join(ac.ROOT, ".cache", "mcp", name)


def _installed_version(name, pkg):
    """Version of `pkg` currently in the isolated prefix, or None when absent."""
    parts = pkg.split("/") if pkg.startswith("@") else [pkg]
    manifest = os.path.join(_prefix(name), "node_modules", *parts, "package.json")
    if not os.path.exists(manifest):
        return None
    try:
        with open(manifest) as handle:
            return json.load(handle).get("version")
    except (OSError, ValueError):
        return None


def _bin_path(name, bin_name):
    base = bin_name + ".cmd" if os.name == "nt" else bin_name
    return os.path.join(_prefix(name), "node_modules", ".bin", base)


def _run_codegraph_status(node):
    """Pass `codegraph status` through; uninitialized is NOT an error (exit 0).

    Execs the .bin entry directly rather than via `node <bin>`: pnpm writes a
    #!/bin/sh shim into node_modules/.bin (npm writes a symlink to the JS entry),
    so `node <shim>` is a syntax error under pnpm workspaces. The shim carries
    its own shebang; POSIX shims and Windows .cmd both exec fine directly.
    """
    binary = _bin_path("local-codegraph", "codegraph")
    if not os.path.exists(binary):
        print("%s codegraph binary missing -- run: pixi run mcp setup" % PREFIX)
        return
    proc = subprocess.run(
        [binary, "status"],
        cwd=ac.ROOT,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
    )
    sys.stdout.write(proc.stdout)
    sys.stderr.write(proc.stderr)


def _install_pinned(node, name):
    """Run the shared isolated-prefix installer (scripts/mcp-install.mjs)."""
    print("%s installing %s at pin ..." % (PREFIX, name))
    proc = subprocess.run(
        [node, os.path.join(ac.ROOT, "scripts", "mcp-install.mjs"),
         "--from", SPECS, "--name", name, "--repair"],
        cwd=ac.ROOT,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=None,
        text=True,
    )
    if proc.stdout:
        sys.stderr.write(proc.stdout)
    return proc.returncode == 0


def _unblock(name, pkg):
    """Move stale npm temp dirs aside so npm's rename cannot hit ENOTEMPTY.

    When a version switch is interrupted, npm leaves a non-empty staging dir
    (`.<name>-<hash>`) inside the package scope; the next install tries to rename
    into that exact path and fails with ENOTEMPTY forever. The staging dirs are
    disposable, but bulk-deleting them is both slow and unnecessary -- renaming
    them out of node_modules is enough to unblock the install.
    """
    parts = pkg.split("/") if pkg.startswith("@") else [pkg]
    scope_dir = os.path.join(_prefix(name), "node_modules", parts[0])
    if not os.path.isdir(scope_dir):
        return 0
    name = parts[-1]
    stale_root = tempfile.mkdtemp(prefix="mcp-cli-stale-")
    moved = 0
    for entry in os.listdir(scope_dir):
        if not entry.startswith("." + name + "-"):
            continue
        try:
            os.rename(os.path.join(scope_dir, entry), os.path.join(stale_root, entry))
            moved += 1
        except OSError:
            continue
    return moved


def _is_pixi(spec):
    return spec.get("kind") == "pixi"


def _workspace_platforms():
    """Platforms declared by pixi.toml, or None when unavailable.

    D52 keeps the workspace linux-64 only; on macOS the native lane runs these
    scripts directly, so a pixi-only seat is unavailable rather than broken.
    """
    path = os.path.join(ac.ROOT, "pixi.toml")
    try:
        text = open(path, encoding="utf-8").read()
    except OSError:
        return None
    workspace = re.search(r"(?ms)^\[workspace\]\s*(.*?)(?=^\[|\Z)", text)
    if not workspace:
        return None
    found = re.search(r"(?m)^\s*platforms\s*=\s*\[([^\]]*)\]", workspace.group(1))
    if not found:
        return None
    return re.findall(r'"([^"]+)"', found.group(1))


def _current_platform():
    machine = platform.machine().lower()
    if sys.platform == "darwin":
        return "osx-arm64" if machine in ("arm64", "aarch64") else "osx-64"
    if sys.platform.startswith("linux"):
        return "linux-aarch64" if machine in ("aarch64", "arm64") else "linux-64"
    if sys.platform.startswith("win"):
        return "win-64"
    return sys.platform


def _pixi_env_supported(platforms=None, host=None):
    platforms = _workspace_platforms() if platforms is None else platforms
    host = _current_platform() if host is None else host
    return platforms is None or host in platforms


def _env_bin(spec):
    """Absolute path of a pixi-kind probe binary inside its (isolated) environment."""
    name = spec["probe"][0]
    if os.name == "nt":
        name += ".exe"
    return os.path.join(ac.ROOT, ".pixi", "envs", spec["pixi_env"], "bin", name)


def _pixi_version(spec):
    """Version reported by the probe binary; None when the env or the binary is absent.

    Deliberately does NOT shell out to `pixi`: nested pixi is not on PATH inside a task
    (review #18), and this helper is also reused by the gate.
    """
    binary = _env_bin(spec)
    if not os.path.exists(binary):
        return None
    try:
        proc = subprocess.run(
            [binary] + list(spec["probe"][1:]),
            cwd=ac.ROOT,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            timeout=120,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if proc.returncode != 0:
        return None
    lines = (proc.stdout or proc.stderr).strip().splitlines()
    first = lines[0].strip() if lines else ""
    # Serena prints "Serena 2.1.0-<git describe>-dirty": keep only the semver part so the
    # pin comparison is stable across re-installs (the git suffix moves every build).
    match = re.search(r"\d+\.\d+\.\d+", first)
    return match.group(0) if match else first


def cmd_setup(args):
    specs = _specs()
    node = shutil.which("node")
    needs_npm = any(not _is_pixi(spec) for spec in specs.values())
    if needs_npm and node is None:
        print("%s %s" % (PREFIX, NODE_HINT))
        return 127
    if needs_npm and shutil.which("npm") is None:
        print("%s %s" % (PREFIX, NPM_HINT))
        return 127
    failures = 0
    skipped = []
    for name, spec in specs.items():
        version = spec["version"]
        if _is_pixi(spec):
            reported = _pixi_version(spec)
            if reported is None:
                if not _pixi_env_supported():
                    print(
                        "%s %-16s - skipped (pixi env '%s' is not available on %s; workspace platforms: %s)"
                        % (
                            PREFIX,
                            name,
                            spec["pixi_env"],
                            _current_platform(),
                            ", ".join(_workspace_platforms() or []),
                        )
                    )
                    skipped.append(name)
                    continue
                print(
                    "%s %-16s ✗ env '%s' not installed -- run: pixi install -e %s"
                    % (PREFIX, name, spec["pixi_env"], spec["pixi_env"])
                )
                failures += 1
            elif not reported.startswith(version):
                print("%s %-16s pinch drift: %s vs pin %s -- run: pixi install -e %s" % (PREFIX, name, reported, version, spec["pixi_env"]))
                failures += 1
            else:
                print("%s %-16s ok (pixi %s, %s)" % (PREFIX, name, spec["pixi_env"], reported))
            continue
        pkg = spec["pkg"]
        have = _installed_version(name, pkg)
        if have == version and os.path.exists(_bin_path(name, spec["bin"])):
            print("%s %-16s ok (%s@%s)" % (PREFIX, name, pkg, version))
            continue
        if have is not None:
            print("%s %-16s drift: installed %s, pin %s -- reinstalling" % (PREFIX, name, have, version))
        unblocked = _unblock(name, pkg)
        if unblocked:
            print("%s %-16s moved %d stale staging dir(s) aside" % (PREFIX, name, unblocked))
        if not _install_pinned(node, name):
            print("%s %-16s ✗ pinned install failed" % (PREFIX, name))
            failures += 1
            continue
        after = _installed_version(name, pkg)
        if after != version or not os.path.exists(_bin_path(name, spec["bin"])):
            print("%s %-16s ✗ still not at pin (installed %s)" % (PREFIX, name, after or "-"))
            failures += 1
        else:
            print("%s %-16s ✓ ready (%s@%s)" % (PREFIX, name, pkg, version))
    if failures:
        print("%s ✗ %d server(s) not ready" % (PREFIX, failures))
        return ac.EXIT_FINDINGS
    if skipped:
        print("%s ✓ all available servers ready (%d skipped: %s)" % (PREFIX, len(skipped), ", ".join(skipped)))
    else:
        print("%s ✓ all servers ready" % PREFIX)
    return ac.EXIT_OK


def _codegraph(node, *path_args):
    """Run the pinned codegraph binary with inherited stdio (progress stays visible)."""
    binary = _bin_path("local-codegraph", "codegraph")
    if not os.path.exists(binary):
        print("%s codegraph binary missing -- run: pixi run mcp setup" % PREFIX)
        return 127
    return subprocess.run(
        [binary, *path_args],
        cwd=ac.ROOT,
        stdin=subprocess.DEVNULL,
    ).returncode


def _serena_index_all(specs):
    """Rebuild the LSP cache for every pixi-kind server; returns the failure count.

    Serena has no incremental mode: this is always a full `serena project index`.
    """
    failures = 0
    for name, spec in specs.items():
        if not _is_pixi(spec):
            continue
        binary = _env_bin(spec)
        if not os.path.exists(binary):
            if not _pixi_env_supported():
                print(
                    "%s %-16s - skipped (pixi env '%s' is not available on %s)"
                    % (PREFIX, name, spec["pixi_env"], _current_platform())
                )
                continue
            print(
                "%s %-16s ✗ env '%s' not installed -- serena index skipped (run: pixi run mcp setup)"
                % (PREFIX, name, spec["pixi_env"])
            )
            failures += 1
            continue
        print("%s %-16s rebuilding .serena/cache (serena project index) ..." % (PREFIX, name))
        try:
            proc = subprocess.run(
                [binary, "project", "index", ac.ROOT],
                cwd=ac.ROOT,
                stdin=subprocess.DEVNULL,
                capture_output=True,
                text=True,
                timeout=900,
            )
        except subprocess.TimeoutExpired:
            print("%s %-16s ✗ serena index timeout after 900s" % (PREFIX, name))
            failures += 1
            continue
        if proc.returncode != 0:
            print("%s %-16s ✗ serena index failed (exit %d)" % (PREFIX, name, proc.returncode))
            tail = (proc.stderr or proc.stdout).strip().splitlines()
            if tail:
                print("        %s" % tail[-1])
            failures += 1
            continue
        langs = sorted(os.listdir(os.path.join(ac.ROOT, ".serena", "cache"))) \
            if os.path.isdir(os.path.join(ac.ROOT, ".serena", "cache")) else []
        print("%s %-16s ✓ indexed (%s)" % (PREFIX, name, ", ".join(langs) or "empty"))
    return failures


def cmd_index(args):
    """First run initializes .codegraph; later runs rebuild it. Serena's LSP cache is rebuilt too."""
    node = shutil.which("node")
    if node is None:
        print("%s %s" % (PREFIX, NODE_HINT))
        return 127
    initialized = os.path.isdir(os.path.join(ac.ROOT, ".codegraph"))
    step = ["index"] if initialized else ["init", "-y"]
    print("%s %s .codegraph (codegraph %s)" % (PREFIX, "rebuilding" if initialized else "initializing", " ".join(step)))
    code = _codegraph(node, *step)
    if code != 0:
        print("%s ✗ codegraph %s failed (exit %d)" % (PREFIX, " ".join(step), code))
        return ac.EXIT_FINDINGS

    specs = _specs()
    failures = _serena_index_all(specs)

    print()
    print("%s index done -- scale check:" % PREFIX)
    _run_codegraph_status(node)
    if failures:
        print("%s ✗ %d non-codegraph index failure(s)" % (PREFIX, failures))
        return ac.EXIT_FINDINGS
    return ac.EXIT_OK


def cmd_sync(args):
    """Codegraph gets an incremental sync; pixi-kind servers get a full LSP-cache re-index."""
    node = shutil.which("node")
    if node is None:
        print("%s %s" % (PREFIX, NODE_HINT))
        return 127
    if not os.path.isdir(os.path.join(ac.ROOT, ".codegraph")):
        print("%s no .codegraph yet -- run: pixi run mcp index" % PREFIX)
        return ac.EXIT_FINDINGS
    code = _codegraph(node, "sync")
    if code != 0:
        print("%s ✗ codegraph sync failed (exit %d)" % (PREFIX, code))
        return ac.EXIT_FINDINGS
    specs = _specs()
    failures = _serena_index_all(specs)
    if failures:
        print("%s ✗ %d serena re-index failure(s)" % (PREFIX, failures))
        return ac.EXIT_FINDINGS
    print("%s ✓ synced" % PREFIX)
    return ac.EXIT_OK


def cmd_status(args):
    specs = _specs()
    node = shutil.which("node")
    print("%s servers declared in %s:" % (PREFIX, SPECS))
    for name, spec in specs.items():
        version = spec["version"]
        if _is_pixi(spec):
            reported = _pixi_version(spec)
            if reported is None:
                state = "missing" if _pixi_env_supported() else "unsupported"
            elif reported.startswith(version):
                state = "ok"
            else:
                state = "DRIFT"
            cache_dir = os.path.join(ac.ROOT, ".serena", "cache")
            langs = ",".join(sorted(os.listdir(cache_dir))) if os.path.isdir(cache_dir) else "empty"
            print(
                "  %-16s %-38s pin=%-8s reported=%-24s %s  cache=[%s]"
                % (name, "pixi:" + spec["pixi_env"], version, reported or "-", state, langs)
            )
            continue
        have = _installed_version(name, spec["pkg"])
        if have is None:
            state = "missing"
        elif have != version:
            state = "DRIFT"
        else:
            state = "ok"
        print(
            "  %-16s %-38s pin=%-8s installed=%-8s %s"
            % (name, spec["pkg"], version, have or "-", state)
        )
    print()
    if node is None:
        print("%s %s" % (PREFIX, NODE_HINT))
        return 127
    _run_codegraph_status(node)
    return ac.EXIT_OK


def build_parser():
    parser = argparse.ArgumentParser(
        prog="mcp",
        description="MCP lifecycle management (local stdio servers, pinned via scripts/mcp-servers.json).",
    )
    sub = parser.add_subparsers(dest="command", metavar="<subcommand>")
    setup = sub.add_parser("setup", help="install/verify every server (npm: pinned pkg; pixi: env present + version)")
    setup.set_defaults(func=cmd_setup)
    index = sub.add_parser("index", help="rebuild every index: .codegraph + Serena LSP cache (.serena/cache)")
    index.set_defaults(func=cmd_index)
    sync = sub.add_parser("sync", help="codegraph incremental sync + Serena LSP-cache re-index")
    sync.set_defaults(func=cmd_sync)
    status = sub.add_parser("status", help="show pin vs installed versions and each server's index/cache state")
    status.set_defaults(func=cmd_status)
    return parser


def main(argv=None):
    parser = build_parser()
    args = parser.parse_args(argv)
    handler = getattr(args, "func", None)
    if handler is None:
        parser.print_help(sys.stderr)
        return 2
    return handler(args)


if __name__ == "__main__":
    sys.exit(main())
