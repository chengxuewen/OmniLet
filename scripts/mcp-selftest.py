#!/usr/bin/env python3
"""MCP selftest: the nine acceptance items, including negative proofs (T6.4).

Positive legs prove the seat answers. Negative legs prove the probe can *fail* —
a probe that only ever passes is the false-green family this program exists to
remove. Every negative leg runs against a stub launcher in a temp dir, so nothing
here touches the real seats.

Items:
  1. initialize answers with serverInfo            (codegraph)
  2. tools/list is non-empty                       (codegraph)
  3. tools/call answers with content               (codegraph)
  4. unknown registry name -> fail
  5. launcher whose binary is absent -> environment-blocked (not pass)
  6. launcher that exits immediately -> fail
  7. launcher that stays up but answers nothing -> fail (timeout)
  8. a disabled seat is reported as `disabled`, never as pass
  9. registry entries without an enabled seat are still parseable/pinned

usage: python3 scripts/mcp-selftest.py [--seat local-codegraph]
exit: 0 all items pass, 1 any item fails
"""

import argparse
import json
import os
import stat
import sys
import tempfile

import agent_common as ac
import importlib.util

spec = importlib.util.spec_from_file_location("mcp_probe", os.path.join(ac.ROOT, "scripts", "mcp-probe.py"))
probe_mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(probe_mod)


def enabled_seats():
    path = os.path.join(ac.ROOT, ".agents", "mcp.json")
    with open(path, encoding="utf-8") as handle:
        return json.load(handle).get("mcpServers", {})


def write_stub(directory, name, body, executable=True):
    path = os.path.join(directory, name)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(body)
    if executable:
        os.chmod(path, os.stat(path).st_mode | stat.S_IEXEC)
    return path


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--seat", default="local-codegraph")
    args = parser.parse_args(argv[1:])

    items = []

    def record(label, ok, detail):
        items.append((label, ok, detail))
        print(" [%s] %-46s %s" % ("PASS" if ok else "FAIL", label, detail))

    outcome, detail = probe_mod.probe(args.seat)
    record("1 initialize + serverInfo", outcome == probe_mod.PASS, detail)
    record("2 tools/list non-empty", outcome == probe_mod.PASS and "tools" in detail, detail)
    record("3 tools/call returns content", outcome == probe_mod.PASS and "content block" in detail, detail)

    tmp = tempfile.mkdtemp(prefix="mcp-selftest-")
    try:
        outcome, detail = probe_mod.probe("no-such-server", {})
        record("4 unknown registry entry -> fail", outcome == probe_mod.FAIL, detail)

        missing = os.path.join(tmp, "absent-binary")
        outcome, detail = probe_mod.probe("stub-missing", {"kind": "npm", "launcher": missing})
        record("5 absent launcher -> environment-blocked", outcome == probe_mod.BLOCKED, detail)

        dying = write_stub(tmp, "dies.sh", "#!/bin/sh\nexit 3\n")
        outcome, detail = probe_mod.probe("stub-dies", {"kind": "npm", "launcher": dying})
        record("6 launcher exits immediately -> fail", outcome == probe_mod.FAIL, detail)

        silent = write_stub(tmp, "silent.sh", "#!/bin/sh\nsleep 30\n")
        outcome, detail = probe_mod.probe("stub-silent", {"kind": "npm", "launcher": silent},
                                          allow_call=False)
        record("7 silent launcher -> fail (timeout)", outcome == probe_mod.FAIL, detail)

        seats = enabled_seats()
        disabled = [s for s, v in seats.items() if not v.get("enabled", True)]
        record("8 disabled seats reported, not passed", all(
            probe_mod.probe(s)[0] != probe_mod.PASS for s in disabled) if disabled else True,
            "%d disabled seat(s): %s" % (len(disabled), ", ".join(disabled) or "none"))

        reg = probe_mod.registry()
        unpinned = [n for n, s in reg.items() if s.get("kind") == "npm" and not s.get("version")]
        record("9 every npm registry entry is pinned", not unpinned,
               "unpinned: %s" % (unpinned or "none"))
    finally:
        for name in os.listdir(tmp):
            os.unlink(os.path.join(tmp, name))
        os.rmdir(tmp)

    failed = [label for label, ok, _ in items if not ok]
    if failed:
        print("MCP-SELFTEST ✗ %d/%d item(s) failed" % (len(failed), len(items)))
        return 1
    print("MCP-SELFTEST ✓ %d/%d items" % (len(items), len(items)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
