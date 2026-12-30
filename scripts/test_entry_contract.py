"""omnilet.sh entry contract: pass-through, exit codes, missing pixi, TMPDIR fallback.

Uses an empty temporary HOME and a restricted PATH so the host's real pixi cannot
leak into the missing-pixi branch. Invokes the script by absolute path from a
different working directory.
"""
import os
import shutil
import stat
import subprocess
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
OMNILET = os.path.join(ROOT, "omnilet.sh")


def write_exec(path, text):
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)
    os.chmod(path, os.stat(path).st_mode | stat.S_IEXEC)


class EntryContractTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="entry-contract-")
        self.home = os.path.join(self.tmp, "home")
        self.bin = os.path.join(self.tmp, "bin")
        self.cwd = os.path.join(self.tmp, "elsewhere")
        for path in (self.home, self.bin, self.cwd):
            os.makedirs(path)
        for tool in ("dirname", "mkdir"):
            found = shutil.which(tool)
            if found:
                os.symlink(found, os.path.join(self.bin, tool))

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def env(self, extra=None):
        env = {
            "HOME": self.home,
            "PATH": self.bin,
            "LANG": "C.UTF-8",
        }
        if extra:
            env.update(extra)
        return env

    def test_missing_pixi_exits_127_with_message(self):
        proc = subprocess.run(
            [OMNILET, "test"],
            cwd=self.cwd, env=self.env(), capture_output=True, text=True,
        )
        output = proc.stdout + proc.stderr
        self.assertEqual(proc.returncode, 127, output)
        self.assertIn("pixi not found", output)

    def test_help_prints_front_door_cli_without_pixi(self):
        for flag in ("-h", "--help"):
            proc = subprocess.run(
                [OMNILET, flag],
                cwd=self.cwd, env=self.env(), capture_output=True, text=True,
            )
            output = proc.stdout + proc.stderr
            self.assertEqual(proc.returncode, 0, output)
            self.assertIn("Usage:", output)
            self.assertIn("./omnilet.sh gallery", output)
            self.assertIn("--list-backends", output)
            self.assertIn("--smoke", output)
            self.assertIn("Gallery task aliases:", output)

    def test_arguments_pass_through_and_exit_code_propagates(self):
        log = os.path.join(self.tmp, "argv.log")
        write_exec(os.path.join(self.bin, "pixi"),
                   '#!/bin/bash\nprintf \'%s\\n\' "$@" > "$FAKE_PIXI_LOG"\n'
                   'exit "${FAKE_PIXI_EXIT:-0}"\n')
        args = ["task", "arg with spaces", "--flag"]
        proc = subprocess.run(
            [OMNILET] + args,
            cwd=self.cwd,
            env=self.env({"FAKE_PIXI_LOG": log, "FAKE_PIXI_EXIT": "42"}),
            capture_output=True, text=True,
        )
        self.assertEqual(proc.returncode, 42, proc.stdout + proc.stderr)
        with open(log, encoding="utf-8") as handle:
            self.assertEqual(handle.read().splitlines(), ["run"] + args)

    def test_darwin_mcp_setup_runs_script_without_pixi(self):
        log = os.path.join(self.tmp, "python-argv.log")
        write_exec(os.path.join(self.bin, "uname"),
                   '#!/bin/sh\nif [ "$1" = "-s" ]; then echo Darwin; exit 0; fi\n'
                   'exec /usr/bin/uname "$@"\n')
        write_exec(os.path.join(self.bin, "python3"),
                   '#!/bin/bash\nprintf \'%s\\n\' "$@" > "$FAKE_PYTHON_LOG"\n')
        proc = subprocess.run(
            [OMNILET, "mcp", "setup"],
            cwd=self.cwd,
            env=self.env({"FAKE_PYTHON_LOG": log}),
            capture_output=True, text=True,
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        with open(log, encoding="utf-8") as handle:
            self.assertEqual(handle.read().splitlines(), ["scripts/mcp-cli.py", "setup"])

    def test_tmpdir_fallback_when_tmp_unwritable(self):
        if os.access("/tmp", os.W_OK):
            self.skipTest("documented skip: /tmp is writable on this host; "
                          "cannot make /tmp read-only portably")
        log = os.path.join(self.tmp, "tmpdir.log")
        write_exec(os.path.join(self.bin, "pixi"),
                   '#!/bin/bash\nprintf \'%s\\n\' "$TMPDIR" > "$FAKE_PIXI_LOG"\n')
        proc = subprocess.run(
            [OMNILET, "test"],
            cwd=self.cwd, env=self.env({"FAKE_PIXI_LOG": log}),
            capture_output=True, text=True,
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        with open(log, encoding="utf-8") as handle:
            self.assertTrue(handle.read().strip().endswith("build/tmp"))


if __name__ == "__main__":
    unittest.main()
