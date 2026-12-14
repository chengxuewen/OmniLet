#!/usr/bin/env python3
"""MCP handshake probe: does the server actually *answer*?

"Process started" is not health. The D24-class failure is a server that starts and
then answers nothing, or answers an empty payload — both looked green under the old
start-probe. This module drives the real protocol:

    initialize -> notifications/initialized -> tools/list -> tools/call (one tool)

and asserts that each response carries a real payload (a tool list with at least one
tool; a result with non-empty content).

Outcomes (mutually exclusive, printed by the caller):
    pass               the protocol answered with a payload
    fail               transport broke, an error response, empty payload, or timeout
    environment-blocked the launcher itself is absent (binary/env missing) — NOT a pass

Stdlib only, Python 3.8 compatible.

usage (standalone, for a smoke test):
    python3 scripts/mcp-probe.py --name local-codegraph
exit: 0 pass, 1 fail, 2 environment-blocked
"""

import argparse
import json
import os
import select
import shutil
import subprocess
import sys
import time

import agent_common as ac

PASS, FAIL, BLOCKED = "pass", "fail", "environment-blocked"
INIT_TIMEOUT = 60.0
CALL_TIMEOUT = 120.0


def registry():
    with open(os.path.join(ac.ROOT, "scripts", "mcp-servers.json"), encoding="utf-8") as handle:
        return json.load(handle)


def launch_command(name, spec):
    """How to start the server: the pinned npm launcher (no unpinned install path)."""
    if spec.get("launcher"):
        # explicit launcher (selftest stubs; a host may pin its own path)
        launcher = spec["launcher"]
        return [launcher] if os.path.sep in launcher else launcher.split()
    if spec.get("kind") == "npm":
        return ["node", "scripts/mcp-serve.mjs", "--from", "scripts/mcp-servers.json", "--name", name]
    if spec.get("kind") == "pixi":
        binary = os.path.join(ac.ROOT, ".pixi", "envs", spec["pixi_env"], "bin", spec["probe"][0])
        return [binary] + list(spec.get("args") or spec["probe"][1:])
    if spec.get("kind") == "pypi":
        return ["bash", "scripts/serena-launch.sh"]
    return None


def _send(proc, message):
    proc.stdin.write((json.dumps(message) + "\n").encode())
    proc.stdin.flush()


def _read_message(proc, deadline):
    """Read one JSON-RPC message from stdout before `deadline` (epoch seconds)."""
    buf = b""
    while True:
        remaining = deadline - time.time()
        if remaining <= 0:
            return None
        ready, _, _ = select.select([proc.stdout], [], [], remaining)
        if not ready:
            return None
        chunk = proc.stdout.readline()
        if not chunk:
            return None
        buf += chunk
        try:
            return json.loads(buf.decode())
        except ValueError:
            continue  # banner/log line before the JSON; keep reading


def probe(name, spec=None, allow_call=True):
    """Run the handshake. Returns (outcome, detail)."""
    spec = spec or registry().get(name)
    if spec is None:
        return FAIL, "absent from scripts/mcp-servers.json (registry drift)"
    cmd = launch_command(name, spec)
    if cmd is None:
        return FAIL, "unknown kind %r" % spec.get("kind")
    binary = cmd[0]
    if os.path.sep in binary and not os.path.exists(os.path.join(ac.ROOT, binary) if not os.path.isabs(binary) else binary):
        return BLOCKED, "launcher absent: %s" % binary
    if os.path.sep not in binary and shutil.which(binary) is None:
        return BLOCKED, "%s not on PATH" % binary

    proc = subprocess.Popen(cmd, cwd=ac.ROOT, stdin=subprocess.PIPE,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        _send(proc, {"jsonrpc": "2.0", "id": 1, "method": "initialize",
                     "params": {"protocolVersion": "2024-11-05",
                                "capabilities": {},
                                "clientInfo": {"name": "omnilet-probe", "version": "1"}}})
        reply = _read_message(proc, time.time() + INIT_TIMEOUT)
        if reply is None:
            return FAIL, "no initialize response within %.0fs" % INIT_TIMEOUT
        if "error" in reply:
            return FAIL, "initialize error: %s" % reply["error"]
        server = (reply.get("result") or {}).get("serverInfo") or {}
        _send(proc, {"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}})
        _send(proc, {"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})
        reply = _read_message(proc, time.time() + INIT_TIMEOUT)
        if reply is None:
            return FAIL, "no tools/list response within %.0fs" % INIT_TIMEOUT
        tools = ((reply.get("result") or {}).get("tools")) or []
        if not tools:
            return FAIL, "tools/list returned an empty payload"
        if not allow_call:
            return PASS, "initialize + tools/list (%d tools, %s)" % (
                len(tools), server.get("name", "unnamed"))

        # call one cheap, read-only tool: prefer an "explore"/"search"-shaped one
        choice = None
        for tool in tools:
            tname = tool.get("name", "")
            if any(word in tname.lower() for word in ("explore", "search", "find")):
                choice = tool
                break
        choice = choice or tools[0]
        arguments = {}
        schema = (choice.get("inputSchema") or {}).get("properties") or {}
        for key in ("query", "pattern", "path", "symbol"):
            if key in schema:
                arguments[key] = "." if key == "path" else "main"
                break
        _send(proc, {"jsonrpc": "2.0", "id": 3, "method": "tools/call",
                     "params": {"name": choice.get("name"), "arguments": arguments}})
        reply = _read_message(proc, time.time() + CALL_TIMEOUT)
        if reply is None:
            return FAIL, "no tools/call response within %.0fs" % CALL_TIMEOUT
        result = reply.get("result") or {}
        content = result.get("content") or []
        if reply.get("error") or not content:
            return FAIL, "tools/call returned no content (%s)" % (
                reply.get("error") or "empty content")
        return PASS, "%d tools; %s answered with %d content block(s)" % (
            len(tools), choice.get("name"), len(content))
    finally:
        try:
            proc.stdin.close()
        except OSError:
            pass
        try:
            proc.terminate()
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.kill()


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--name", default="local-codegraph")
    parser.add_argument("--no-call", action="store_true", help="stop after tools/list")
    args = parser.parse_args(argv[1:])
    outcome, detail = probe(args.name, allow_call=not args.no_call)
    print("MCP-PROBE %-16s %-20s %s" % (args.name, outcome, detail))
    return {"pass": 0, "fail": 1, "environment-blocked": 2}[outcome]


if __name__ == "__main__":
    sys.exit(main(sys.argv))
