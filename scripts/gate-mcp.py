#!/usr/bin/env python3
"""Pre-CI probe that every declared MCP server can at least start.

For each entry in .agents/mcp.json, run `pixi run mcp-<name>` with empty stdin
and a timeout; classify the outcome:
  green : clean start then EOF (exit 0)
  yellow: missing credential (server refuses to start without a token) -> skip,
          NOT a failure (review #19: don't let CI's absent token cause a false red)
  skip-env: a pixi-kind server whose environment is not installed -> counted separately
          and reported in the summary (never silently folded into "green")
  red   : cannot start at all (bad pin / missing binary / broken install) -> CI fails

`kind` comes from scripts/mcp-servers.json: `npm` servers are started through the pinned
launcher (as before); `pixi` servers are probed via their env binary, because nesting
`pixi run` is impossible here (review #18) and starting them would spawn language servers.

Exit: 0 if no red, 1 if any red.
"""

import json
import os
import re
import shutil
import subprocess
import sys

import agent_common as ac

probe_mod = None  # loaded below (filename has a hyphen)

PREFIX = "GATE-MCP"
CFG = os.path.join(ac.ROOT, ".agents", "mcp.json")
REGISTRY = os.path.join(ac.ROOT, "scripts", "mcp-servers.json")
TOKEN_HINT = re.compile(r"environment variable is not set|unauthorized|401|token|GITHUB_PERSONAL_ACCESS_TOKEN", re.I)
TIMEOUT = 300


def _host_path():
    """PATH as a GUI MCP host would inherit it: system dirs + ~/.local/bin, but NOT
    ~/.pixi/bin (which only our manual `export` adds). If pixi does not resolve here
    the GUI host fails -- this is the O5 regression the probe must catch."""
    pixi_dir = os.path.realpath(os.path.join(os.path.expanduser("~"), ".pixi", "bin"))
    dirs = []
    for d in os.environ.get("PATH", "").split(os.pathsep):
        if d and os.path.realpath(d) != pixi_dir:
            dirs.append(d)
    return os.pathsep.join(dirs)


def _pixi_binary(spec):
    """Absolute path of a pixi-kind server's probe binary inside its isolated env."""
    name = spec["probe"][0] + (".exe" if os.name == "nt" else "")
    return os.path.join(ac.ROOT, ".pixi", "envs", spec["pixi_env"], "bin", name)


def main():
    with open(CFG) as handle:
        servers = json.load(handle).get("mcpServers", {})
    if not servers:
        print("%s ✓ no servers declared" % PREFIX)
        return 0
    with open(REGISTRY) as handle:
        registry = json.load(handle)
    host_path = _host_path()
    env = dict(os.environ, PATH=host_path)
    red = 0
    yellow = 0
    skip_env = 0
    blocked = 0
    global probe_mod
    import importlib.util
    spec_probe = importlib.util.spec_from_file_location(
        "mcp_probe", os.path.join(ac.ROOT, "scripts", "mcp-probe.py"))
    probe_mod = importlib.util.module_from_spec(spec_probe)
    spec_probe.loader.exec_module(probe_mod)
    probe = probe_mod.probe
    # The pixi-on-GUI-PATH precondition only guards launcher-shaped targets
    # (mcp-launch.sh execs `pixi run ...`; the O5 regression). Named-shape faces
    # (opencode's with-node.sh bridge) never call pixi, so a machine without
    # ~/.pixi/bin on the inherited PATH is not drift here -- scope the check or
    # it false-reds every such environment (this repo: no enabled launcher face).
    _cfg, targets = ac.load_hosts(ac.ROOT)
    if not targets:
        print("GATE-MCP ✗ no host declarations (renamed key? expected 'hosts')")
        return ac.EXIT_GUARD
    launcher_active = any(
        t.get("enabled") and t.get("mcp_file") and t.get("mcp_launcher")
        for t in targets
    )
    if launcher_active and shutil.which("pixi", path=host_path) is None:
        print(" [ RED  ] pixi not on the GUI-inherited PATH (fix: bootstrap / O5 symlink)")
        red += 1
    for name in servers:
        spec = registry.get(name)
        if spec is None:
            print(" [ RED  ] %-14s absent from scripts/mcp-servers.json (registry drift)" % name)
            red += 1
            continue
        if spec.get("kind") == "pixi":
            # pixi-kind servers are probed via their env binary: nesting `pixi run` is not
            # possible here (review #18) and starting the server would spawn language servers.
            binary = _pixi_binary(spec)
            if not os.path.exists(binary):
                print(" [SKIPENV] %-13s env '%s' not installed (pixi install -e %s)"
                      % (name, spec["pixi_env"], spec["pixi_env"]))
                skip_env += 1
                continue
            cmd = [binary] + list(spec["probe"][1:])
            print(" [PROBE] %-14s %s" % (name, " ".join(cmd)))
            try:
                proc = subprocess.run(cmd, cwd=ac.ROOT, stdin=subprocess.DEVNULL,
                                      capture_output=True, text=True, timeout=TIMEOUT)
            except subprocess.TimeoutExpired:
                print(" [ RED  ] %-14s probe timeout after %ds" % (name, TIMEOUT))
                red += 1
                continue
            if proc.returncode == 0:
                first = (proc.stdout or proc.stderr).strip().splitlines()
                print(" [ OK   ] %-14s %s" % (name, first[0] if first else "probe ok"))
                continue
            print(" [ RED  ] %-14s probe exit=%d" % (name, proc.returncode))
            tail = (proc.stderr or proc.stdout).strip().splitlines()
            if tail:
                print("        %s" % tail[-1])
            red += 1
            continue
        # npm kind: real protocol handshake (T6.3). "Process starts" is not health:
        # a server that starts and answers nothing used to read green.
        outcome, detail = probe(name, spec)
        if outcome == probe_mod.PASS:
            print(" [ OK   ] %-14s %s" % (name, detail))
            continue
        if outcome == probe_mod.BLOCKED:
            print(" [BLOCKED] %-13s %s (not a pass; install it or keep the seat off)"
                  % (name, detail))
            blocked += 1
            continue
        if TOKEN_HINT.search(detail):
            print(" [ SKIP ] %-14s missing credential (expected in CI)" % name)
            yellow += 1
            continue
        print(" [ RED  ] %-14s %s" % (name, detail))
        red += 1
    if red:
        print("%s ✗ %d red" % (PREFIX, red))
        return 1
    print("%s ✓ (%d green, %d skipped-credential, %d skipped-env, %d environment-blocked)"
          % (PREFIX, len(servers) - yellow - skip_env - blocked, yellow, skip_env, blocked))
    return 0


if __name__ == "__main__":
    sys.exit(main())
