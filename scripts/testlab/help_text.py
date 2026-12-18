"""Help text for every testlab command path."""

EXIT_NOTE = "Exit codes: 0 ok, 1 failed, 2 usage or unknown command/id, 3 blocked."

TOP_HELP = """Usage: testlab <command> [options]

Commands:
  doctor [--require-ready]      Host capability matrix.
  run --provider <name> --scenario <name|path> [--out-dir <dir>] [--update-baselines]
  env list|show|config|provision   Environment registry and provisioning.
  cache list|verify|gc         Local cache manifest operations.
  provider list|status|up|down Provider lifecycle operations.

Use 'testlab <command> -h' for command details.
""" + EXIT_NOTE + "\n"

COMMAND_HELP = {
    "doctor": """Usage: testlab doctor [--require-ready]

Print the host capability matrix as JSON. --require-ready exits 1 when blockers exist.
""" + EXIT_NOTE + "\n",
    "run": """Usage: testlab run --provider <name> --scenario <name|path> [--out-dir <dir>] [--update-baselines]

Run one scenario through the named provider and print the JSON report.
""" + EXIT_NOTE + "\n",
    "env": """Usage: testlab env <subcommand> [options]

Subcommands: list, show <id>, config <id>, provision <id> [--check-only].
""" + EXIT_NOTE + "\n",
    "env list": """Usage: testlab env list

List registered environments with status and blockers.
""" + EXIT_NOTE + "\n",
    "env show": """Usage: testlab env show <id>

Show one environment's entry, status, license state, and paths.
""" + EXIT_NOTE + "\n",
    "env config": """Usage: testlab env config <id>

Show effective configuration values and their sources.
""" + EXIT_NOTE + "\n",
    "env provision": """Usage: testlab env provision <id> [--check-only]

Run the environment's provisioning script. --check-only validates the license record
only without installs; use `env show` or `doctor` for dependency status.
Exit codes: 0 ok, 1 failed, 2 usage or unknown command/id, 3 blocked.
""",
    "cache": """Usage: testlab cache <subcommand> [options]

Subcommands: list, verify, gc.
""" + EXIT_NOTE + "\n",
    "cache list": """Usage: testlab cache list [--id <id>]

List cache manifest entries with existence, size, and references.
""" + EXIT_NOTE + "\n",
    "cache verify": """Usage: testlab cache verify [--id <id>]

Verify marker checksums for selected cache entries.
""" + EXIT_NOTE + "\n",
    "cache gc": """Usage: testlab cache gc [--dry-run] [--yes]

Remove unreferenced cache entries under .tools/cache; requires exactly one of --dry-run or --yes.
""" + EXIT_NOTE + "\n",
    "provider": """Usage: testlab provider <subcommand> [options]

Subcommands: list, status <id>, up <id>, down <id>.
""" + EXIT_NOTE + "\n",
    "provider list": """Usage: testlab provider list

List providers declared by the environment registry.
""" + EXIT_NOTE + "\n",
    "provider status": """Usage: testlab provider status <id>

Show provider status for one environment.
""" + EXIT_NOTE + "\n",
    "provider up": """Usage: testlab provider up <id>

Start a provider environment when supported. Future VM/appliance providers require
OMNILET_VM_IMAGE or OMNILET_OVA_PATH and stay blocked (PROVIDER_NOT_IMPLEMENTED).
""" + EXIT_NOTE + "\n",
    "provider down": """Usage: testlab provider down <id>

Stop a provider environment when supported. Future VM/appliance providers require
OMNILET_VM_IMAGE or OMNILET_OVA_PATH and stay blocked (PROVIDER_NOT_IMPLEMENTED).
""" + EXIT_NOTE + "\n",
}


def help_for(path):
    return COMMAND_HELP.get(path)
