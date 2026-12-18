# testlab — unified environment, cache, provider, and scenario CLI

`scripts/testlab/` is the shared CLI for platform environments, local cache
checks, provider lifecycle contracts, and scenario execution. It uses the Python
standard library only, emits JSON on stdout, and fails closed when a prerequisite
or license is missing.

## Overview

The tool has three layers:

- Environment registry and provisioning (`env`): pinned environment entries,
  host status, effective configuration, and human-gated provisioning.
- Local cache management (`cache`): marker checksum verification and safe cleanup
  for entries under `.tools/cache/`.
- Provider and scenario execution (`provider`, `run`): declared providers, blocked
  lifecycle contracts for future VM/appliance providers, and the existing scenario
  runner with JSON evidence reports.

The CLI keeps the existing `doctor` and `run` contracts backward compatible. New
commands follow one exit-code contract: `0` success, `1` failed or verification
mismatch, `2` usage or unknown command/id, `3` blocked.

## Architecture

```text
                 +------------------------------------------+
                 |  pixi run testlab ... / omnilet.sh       |
                 +--------------------+---------------------+
                                      |
                                      v
                 +--------------------+---------------------+
                 |  testlab.py: command tree, -h help,      |
                 |  registry lookup, JSON output            |
                 +------+----------------+------------------+
                        |                |
        +---------------+                +------------------+
        v                                  v                  v
+---------------+                  +-------------+    +-------------------+
| env_cmd.py    |                  | cache_cmd.py|    | provider_cmd.py   |
| registry.py   |                  | manifest    |    | lifecycle contract|
| license gate  |                  | markers/gc  |    | blocked VM/OVA    |
+-------+-------+                  +------+------+    +---------+---------+
        |                                 |                     |
        v                                 v                     v
+---------------+                  +-------------+    +-------------------+
| environments. |                  | cache_      |    | qemu-kvm / ova    |
| json          |                  | manifest.   |    | declared only     |
| providers/    |                  | json        |    | (user-provided)   |
+---------------+                  +------+------+    +-------------------+
                                           |
                                           v
                               +-----------------------+
                               | .tools/ local cache   |
                               | (gitignored payload)  |
                               +-----------------------+

Scenario path: testlab run --provider <name> --scenario <scenario>
  -> registry provider lookup -> provider adapter -> evidence out-dir/report.json
```

Core entry: [testlab.py](../../scripts/testlab/testlab.py). Key files: `scripts/testlab/testlab.py`, `scripts/testlab/registry.py`,
`scripts/testlab/help_text.py`, `scripts/testlab/env_cmd.py`,
`scripts/testlab/cache_cmd.py`, `scripts/testlab/provider_cmd.py`,
`scripts/testlab/environments.json`, and `scripts/testlab/cache_manifest.json`.

## Command reference

Every command path answers `-h` and `--help` on stdout with exit code 0. Use the
help output as the authoritative option list; examples below show the accepted
forms.

`testlab env -h` covers the environment group; `testlab cache -h` covers the cache
group; `testlab provider -h` covers the provider group. Top-level help lists all
commands:

```bash
pixi run testlab -h
pixi run testlab doctor
pixi run testlab doctor --require-ready
pixi run testlab env -h
pixi run testlab env list
pixi run testlab env show android-emulator
pixi run testlab env config android-emulator
pixi run testlab env provision android-emulator --check-only
pixi run testlab cache -h
pixi run testlab cache list
pixi run testlab cache verify
pixi run testlab cache gc --dry-run
pixi run testlab provider -h
pixi run testlab provider list
pixi run testlab provider status android-emulator
pixi run testlab provider up qemu-kvm
pixi run testlab provider down qemu-kvm
pixi run testlab run --provider android-emulator --scenario android-install-smoke
```

Help behavior: `-h`/`--help` at any position prints help for the matching
registered command path and exits 0 without requiring other arguments. Unknown
commands or subcommands exit 2 and include the `-h` hint, even when `-h` is
present (for example `testlab env nope -h` exits 2).

## Examples

Environment inspection:

```bash
pixi run testlab env list
pixi run testlab env show android-emulator
pixi run testlab env config android-emulator
```

Provisioning and license workflow:

```bash
# The script downloads pinned command-line tools before the human license gate,
# then installs SDK/NDK/Gradle packages only after license acceptance.
pixi run testlab env provision android-emulator

# A human accepts the Android SDK licenses interactively (never done by testlab).
bash scripts/testlab/provisioning/sdkmanager.sh --licenses
OMNILET_LICENSE_ACCEPTED_BY="<name>" \
  bash scripts/testlab/provisioning/record_android_license.sh

# Offline check: validates the license record only.
pixi run testlab env provision android-emulator --check-only
```

Cache maintenance:

```bash
pixi run testlab cache list
pixi run testlab cache verify
pixi run testlab cache gc --dry-run
```

Future VM/appliance providers (blocked in this round):

```bash
pixi run testlab provider list
pixi run testlab provider status android-emulator
pixi run testlab provider up qemu-kvm
pixi run testlab provider down qemu-kvm
```

Scenario execution remains unchanged:

```bash
pixi run testlab doctor
pixi run testlab run --provider linux-host --scenario container-smoke
pixi run testlab run --provider android-emulator --scenario android-smoke
```

## JSON contracts

All commands print one JSON object on stdout with `schema_version: 1`. Representative
shapes:

```json
{"schema_version": 1, "environments": [{"id": "android-emulator", "provider": "android-emulator", "kind": "emulator", "status": "blocked", "blockers": []}]}
```

```json
{"schema_version": 1, "environment": "android-emulator", "effective": {"sdk_root": "...", "avd_home": "...", "license_record": "..."}, "sources": {"sdk_root": "env:ANDROID_SDK_ROOT", "avd_home": "default:HOME/.android/avd", "license_record": "registry:android-emulator.license.record"}}
```

```json
{"schema_version": 1, "entries": [{"id": "android-sdk", "path": ".tools/android-sdk", "exists": true, "size_bytes": 0, "disposable": false, "referenced_by": ["android-emulator"]}]}
```

```json
{"schema_version": 1, "status": "ok", "scope": "markers", "entries": [{"id": "android-sdk", "status": "ok", "markers": [{"path": "cmdline-tools/latest/bin/sdkmanager", "expected": "...", "actual": "...", "status": "ok"}]}]}
```

```json
{"schema_version": 1, "providers": [{"name": "qemu-kvm", "environments": ["qemu-kvm"], "actions": ["up", "down", "status"], "image_policy": "user-provided-only"}]}
```

Blocked and error responses always include a named `reason`; for example a missing
license record returns `ANDROID_SDK_LICENSE_NOT_ACCEPTED` with exit 3, and a
corrupt cache manifest returns `CACHE_MANIFEST_INVALID` with exit 1.

## Exit codes and reasons

| Exit | Meaning | Examples |
|---|---|---|
| 0 | Success | help, `env list`, `cache verify` ok, scenario passed |
| 1 | Failed or verification mismatch | `PROVISION_FAILED`, `CACHE_ENTRY_MISSING`, `CACHE_CHECKSUM_MISMATCH`, `CACHE_MANIFEST_INVALID`, `CACHE_GC_PATH_REJECTED`, `CACHE_GC_FAILED` |
| 2 | Usage error or unknown command/id | unknown subcommand, `UNKNOWN_ENVIRONMENT: <id>`, `UNKNOWN_CACHE_ENTRY:<id>` |
| 3 | Blocked | `ANDROID_SDK_LICENSE_NOT_ACCEPTED`, `PROVISION_UNSUPPORTED`, `PROVIDER_NOT_IMPLEMENTED`, `QEMU_IMAGE_NOT_PROVIDED`, `OVA_IMAGE_NOT_PROVIDED`, `LIFECYCLE_NOT_APPLICABLE` |

`run --provider <declared-only>` returns exit 3 with `PROVIDER_NOT_IMPLEMENTED`;
an unknown provider keeps the blocked JSON shape and names the requested provider.

## Environment lifecycle

Environment entries live in `scripts/testlab/environments.json` and are validated by
`scripts/testlab/registry.py`: schema version, unique ids, and known providers.
`android-emulator` and `linux-host` are implemented providers; `qemu-kvm` and `ova`
are declared-only entries.

`env list` and `env show <id>` reuse provider status helpers and never report a
blocked environment as passed. `env config <id>` reports effective path values and
where each value came from (environment variable or default/registry). Provisioning
delegates to the environment's pinned script with `stdin=DEVNULL`; no interactive
input is possible from the CLI.

## License gate

The tool never accepts licenses, never invokes `sdkmanager --licenses`, and never
pipes input to a provisioning subprocess. Android provisioning uses the existing
human workflow in `scripts/testlab/provisioning/provision_android.sh` and the
record created by `scripts/testlab/provisioning/record_android_license.sh`; the
tracked evidence record lives at
`docs/plans/mvp-roadmap/evidence/phase4/android-sdk-license.txt`.

`testlab env provision android-emulator --check-only` validates the license record
only and reports `scope: license-record-only`; use `testlab env show
android-emulator` or `testlab doctor` to inspect dependency readiness.

## Local cache

`scripts/testlab/cache_manifest.json` records tracked marker paths and SHA-256
values for local tool trees under `.tools/`. The payload trees are gitignored and
host-local.

- `cache list` reports existence, byte size, disposable flag, and referencing
  environments.
- `cache verify` is marker-level verification only (not a full-tree hash of
  multi-GB SDKs); its JSON includes `scope: markers`. A fresh clone without
  `.tools/` returns exit 1 `CACHE_ENTRY_MISSING`.
- `cache gc` requires exactly one of `--dry-run` or `--yes`; it only considers
  unreachable entries whose path is under `.tools/cache/`, refuses symlink escapes
  with exit 1 `CACHE_GC_PATH_REJECTED`, and currently has no real entries in the
  shipped manifest (fixture-tested until a later cache-object slice).

## Adding a provider

1. Add or extend a provider module under `scripts/testlab/providers/` implementing
   the scenario entry point used by `run`.
2. Register the provider name in `scripts/testlab/providers/__init__.py` and add an
   environment entry in `scripts/testlab/environments.json` with versions, actions,
   license requirements (if any), and cache references.
3. Add a scenario JSON in `scripts/testlab/scenarios/` and unit tests covering
   blocked, failed, and pass paths.
4. Update help text and this manual; `scripts/testlab_acceptance.py` checks help,
   JSON contracts, error contracts, and manual consistency.

## Future providers (blocked)

`qemu-kvm` and `ova` are declared with `image_policy: "user-provided-only"` per
D41. `provider up`/`provider down` return exit 3 blocked:

- `QEMU_IMAGE_NOT_PROVIDED` / `OVA_IMAGE_NOT_PROVIDED` when `OMNILET_VM_IMAGE` or
  `OMNILET_OVA_PATH` is unset or not an existing file;
- `PROVIDER_NOT_IMPLEMENTED` when a user-provided file exists (lifecycle remains
  deferred).

Cloud cache remains deferred; re-open when a second host or CI runner needs shared
artifacts or Track T supplies a licensed Windows image. The Python CLI modules
(`env_cmd.py`, `cache_cmd.py`, `provider_cmd.py`) make no network calls; full
`env provision` delegates to `provision_android.sh`, which downloads pinned
toolchains and assets, while `--check-only` is offline.

## Troubleshooting

- `env provision` exits 3 with `ANDROID_SDK_LICENSE_NOT_ACCEPTED`: accept licenses
  interactively and record them with `record_android_license.sh` before retrying.
- `cache verify` exits 1 with `CACHE_ENTRY_MISSING`: the host has no `.tools` tree
  or a marker file was removed; run `env provision` or restore the toolchain.
- `cache verify` exits 1 with `CACHE_CHECKSUM_MISMATCH`: a marker file changed;
  inspect the listed expected/actual digests before re-provisioning.
- `cache gc --yes` exits 1 with `CACHE_GC_PATH_REJECTED`: a candidate path is a
  symlink or resolves outside `.tools/cache/`; remove it manually only after
  verifying its target.
- Unknown command or id: exit 2 names the problem; run the matching `-h` help path
  and check `scripts/testlab/environments.json`.

## Non-goals

- No license auto-acceptance and no image auto-download.
- No cloud cache implementation in this round.
- No real `qemu-kvm` or `ova` lifecycle beyond the blocked contract.
- No new runtime or test dependencies; no replacement for `pixi` or the
  `omnilet.sh`/`omnilet.bat` front doors.
