# Unified testlab environment/cache/provider CLI Implementation Plan

> Status: planned | opened 2026-12-18 | execution gate: **NOT opened** - nothing below runs until the user says go.
> Goal: evolve `scripts/testlab` into the single environment, cache, provider, and scenario CLI with complete automated tests, automated acceptance, `-h` help for every command path, and a tested user manual.
> Attachments: `evidence/` (created during execution, tracked logs only). Program authority: `scripts/testlab/testlab.py` and `docs/modules/testlab.md`.
> Rulings: D45 (2026-12-18, option A), D11, D36, D41, D33/C4, D24, C2.

## Global Constraints

- All commands go through `pixi run` (D11); the new `testlab-accept` alias is added by Task 5 with an existence test in `scripts/test_pixi_tasks.py`.
- Tracked docs, CLI output, and help text are English-only (D33/C4); no circled-number glyphs (C2).
- Python stdlib only in `scripts/testlab/`; no new runtime or test dependencies.
- Backward compatibility: existing `testlab doctor [--require-ready]` and `testlab run --provider <p> --scenario <s> [--out-dir <dir>] [--update-baselines]` keep their CLI arguments, JSON fields, and exit codes (`0` ok, `1` failed, `2` usage, `3` blocked).
- Exit code contract for every command: `0` success, `1` failed or verification mismatch, `2` usage or unknown command/id, `3` blocked (missing prerequisite, license not accepted, user-provided image absent, provider not implemented).
- License gate: the tool never accepts licenses, never runs `sdkmanager --licenses`, never pipes `yes`, and never feeds stdin to a provisioning subprocess. A license record is only checked, never created by the CLI.
- Image policy (D41): `qemu-kvm` and `ova` entries are `user-provided-only`; the tool never downloads VM images and never calls the network in `env`, `cache`, or `provider` commands. Their lifecycle stays blocked (`PROVIDER_NOT_IMPLEMENTED`) in this round.
- Files stay under 800 lines; no network, emulator, or AVD is required by unit tests or by `testlab-accept` (fixtures and injectable runners only).
- Evidence logs live under `docs/plans/testlab-unified-cli/evidence/` (tracked, never gitignored, PIT-17); logs are English and contain no secrets or license contents.

## Review Focus

1. **Help missing, stale, or failing on a command path** - every path in `COMMAND_HELP` must answer `-h`/`--help` on stdout with exit 0 without requiring other arguments; pinned to Task 1 help-contract tests and Task 5 acceptance check `help_all_paths`.
2. **CLI accepting a license or deleting outside the cache root** - `env provision` must never invoke `--licenses` or feed stdin; `cache gc --yes` must reject paths outside `.tools/cache/` or symlink escapes; pinned to Task 2 license-guard tests and Task 3 gc path-guard tests.
3. **Unknown command/env/cache id or checksum mismatch returning success** - must exit 2/1/3 with a named `reason`, never print a pass; pinned to Task 2/3 contract tests and Task 5 acceptance check `error_contracts`.
4. **Provider dispatch refactor regressing `doctor` or `run`** - existing suites stay green after moving from if/elif to registry lookup; pinned to existing `scripts/test_testlab.py` and `scripts/test_testlab_android.py` run by `gate-agent-tests` and Task 5 acceptance check `unit_suites`.
5. **User manual drifting from the real CLI** - every command path must be documented, every required manual heading present, and every relative link resolve; pinned to Task 6 RED tests and Task 5 acceptance check `manual_consistency` plus `--self-test` planted-failure checks.

---

## Task 1: Registry, provider dispatch, command tree, and `-h` help

**Files:**
- Create: `scripts/testlab/environments.json`, `scripts/testlab/registry.py`, `scripts/testlab/help_text.py`, `scripts/test_testlab_cli.py`
- Modify: `scripts/testlab/providers/__init__.py`, `scripts/testlab/testlab.py`

**Interfaces:**
- `scripts/testlab/environments.json`: `{"schema_version":1,"environments":[...]}`; initial entries:
  - `android-emulator`: `id`, `provider:"android-emulator"`, `kind:"emulator"`, `versions_ref:"scripts/testlab/provisioning/android_versions.env"`, `license:{required:true,record:"docs/plans/mvp-roadmap/evidence/phase4/android-sdk-license.txt"}`, `cache_refs:["android-sdk"]`, `provision:{kind:"script",script:"scripts/testlab/provisioning/provision_android.sh"}`, `actions:["build","deploy","run","screenshot","device-log","reset"]`.
  - `linux-host`: `id`, `provider:"linux-host"`, `kind:"host"`, `actions:["run"]`.
- `scripts/testlab/registry.py`:
  - `SCHEMA_VERSION = 1`; `class RegistryError(ValueError)`.
  - `load_registry(root=ROOT) -> dict`: reads `<root>/scripts/testlab/environments.json`; raises `RegistryError` on missing file, wrong `schema_version`, duplicate `id`, or unknown `provider`.
  - `get_environment(registry, env_id) -> dict`: raises `RegistryError("UNKNOWN_ENVIRONMENT: <id>")` when absent.
  - `list_environment_ids(registry) -> list[str]`.
- `scripts/testlab/providers/__init__.py`: `PROVIDER_NAMES = ("linux-host", "android-emulator")`; `get_provider(name)` returns the module (`providers.linux_host` / `providers.android_emulator`) or `None`. `testlab.py` dispatches `run` through the environment/provider registry instead of the hardcoded if/elif; unknown provider returns the same blocked JSON with exit 3.
- `scripts/testlab/help_text.py`: `TOP_HELP`, `COMMAND_HELP: dict[str, str]` keyed by command path (`"doctor"`, `"run"`, `"env"`, `"env list"`, `"env show"`, `"env config"`, `"env provision"`, `"cache"`, `"cache list"`, `"cache verify"`, `"cache gc"`, `"provider"`, `"provider list"`, `"provider status"`, `"provider up"`, `"provider down"`), each containing `Usage:` plus exit-code note; `help_for(path) -> str | None`.
- `scripts/testlab/testlab.py`: `-h`/`--help` at any position prints the help for the longest matching command path to stdout and exits 0 without requiring other arguments; unknown command/subcommand prints a short error plus `use -h` hint to stderr and exits 2. `env`/`cache`/`provider` leaf handlers not implemented in this task return JSON `{schema_version:1,status:"blocked",reason:"NOT_IMPLEMENTED",command:"<path>"}` with exit 3, except `provider list` which returns `{schema_version:1,providers:[{name,environments,actions}]}` from the registry.
- `scripts/test_testlab_cli.py`: unittest module in the `scripts/test_*.py` discovery set.

- [ ] **Step 1 (RED)**: Add `scripts/test_testlab_cli.py` with tests: registry load/validation (duplicate id, wrong schema, unknown provider, unknown env id); `testlab -h` and `--help` exit 0 and mention `doctor`, `run`, `env`, `cache`, `provider`; every path in `COMMAND_HELP` answers `-h` with exit 0, stdout containing `Usage:`, empty stderr; `testlab run -h` exits 0 despite missing required args; unknown command exits 2 and mentions `-h`; `provider list` returns `schema_version: 1` and the registered provider names. Run `pixi run gate-agent-tests`; expected FAIL because `registry.py`/`help_text.py` and the new tests fail to import or assertions fail.
- [ ] **Step 2 (GREEN)**: Implement the files and dispatch above; update the existing `testlab.py` provider dispatch to use `registry.get_environment` + `providers.get_provider` while preserving blocked JSON shape and exit 3. Run `pixi run gate-agent-tests`; expected PASS (existing `test_testlab*.py` plus the new module).
- [ ] **Step 3**: Run `pixi run testlab -h`, `pixi run testlab env -h`, and `pixi run testlab provider list`; record outputs and the test run in `docs/plans/testlab-unified-cli/evidence/task-1.log`; commit.

---

## Task 2: `env` command group (list, show, config, provision)

**Files:**
- Create: `scripts/testlab/env_cmd.py`
- Modify: `scripts/testlab/testlab.py`, `scripts/testlab/help_text.py`, `scripts/test_testlab_cli.py`, `scripts/testlab/environments.json`

**Interfaces:**
- `scripts/testlab/env_cmd.py`:
  - `env_status(entry, root=ROOT, env=None) -> dict`: `{status:"available"|"blocked", blockers:[str], reason: str|None}`. `android-emulator` delegates to `providers.android_emulator.provider_state(root=root, env=env)`; `linux-host` is available on Linux, blocked otherwise; future `qemu-kvm`/`ova` entries return blocked with `QEMU_IMAGE_NOT_PROVIDED` / `OVA_IMAGE_NOT_PROVIDED` when `OMNILET_VM_IMAGE` / `OMNILET_OVA_PATH` is unset or not an existing file, else `PROVIDER_NOT_IMPLEMENTED`.
  - `run(leaf, args, root=ROOT, env=None, runner=subprocess.run) -> tuple[int, dict]` where `leaf` is `"list"`, `"show"`, `"config"`, or `"provision"`.
  - `list` returns `{schema_version:1,environments:[{id,provider,kind,status,blockers}]}` exit 0; `show <id>` returns `{schema_version:1,environment:{...entry,status,blockers,license:{record,required,accepted}},paths:{sdk_root,avd_home,pixi_bin}}` exit 0; unknown id returns exit 2 `{schema_version:1,status:"error",reason:"UNKNOWN_ENVIRONMENT:<id>"}`.
  - `config <id>` returns `{schema_version:1,environment:<id>,effective:{sdk_root,avd_home,license_record},sources:{sdk_root:"env:ANDROID_SDK_ROOT"|"default",...}}` exit 0.
  - `provision <id> [--check-only]`: reads `entry["provision"]`; absent -> exit 3 `PROVISION_UNSUPPORTED`; `kind:"script"` runs `["bash", <script>, ...args]` with `cwd=root`, `env=env`, `capture_output=True`, `text=True`, `stdin=subprocess.DEVNULL`, `timeout=1800`, adding `--check-only` when requested. `rc==0` -> exit 0 `{schema_version:1,status:"ok",environment:<id>,check_only:bool}`; nonzero with `ANDROID_SDK_LICENSE_NOT_ACCEPTED` in stdout+stderr -> exit 3 `{schema_version:1,status:"blocked",environment:<id>,reason:"ANDROID_SDK_LICENSE_NOT_ACCEPTED"}`; other nonzero/exception -> exit 1 `{schema_version:1,status:"failed",environment:<id>,reason:"PROVISION_FAILED"}`. Never passes `--licenses`, never pipes input, never writes the license record.
- `scripts/testlab/help_text.py`: update `env` leaf help to list options (`--check-only`) and exit codes.

- [ ] **Step 1 (RED)**: Extend `scripts/test_testlab_cli.py`: fixture registry + fake provision script records argv/stdin and returns 0; assert `--check-only` is forwarded, stdin is not a pipe with input, and `--licenses` never appears; fake script printing `ANDROID_SDK_LICENSE_NOT_ACCEPTED` with rc 1 yields exit 3 and that reason; rc 2 yields exit 1 `PROVISION_FAILED`; env without provision script yields exit 3 `PROVISION_UNSUPPORTED`; `env show missing` and `env config missing` exit 2 with `UNKNOWN_ENVIRONMENT`; `env list` and `env config android-emulator` against the real registry return `schema_version: 1` and never claim `passed`. Run `pixi run gate-agent-tests`; expected FAIL (handlers still return `NOT_IMPLEMENTED`).
- [ ] **Step 2 (GREEN)**: Implement `env_cmd.py`, wire the leaf handlers in `testlab.py`, update help text. Run `pixi run gate-agent-tests`; expected PASS.
- [ ] **Step 3**: Run `pixi run testlab env list`, `pixi run testlab env show android-emulator`, `pixi run testlab env config android-emulator`, and `pixi run testlab env provision android-emulator --check-only`; record outputs and test run in `evidence/task-2.log`; commit.

---

## Task 3: Local cache manager (`cache list`, `cache verify`, `cache gc`)

**Files:**
- Create: `scripts/testlab/cache_cmd.py`, `scripts/testlab/cache_manifest.json`
- Modify: `scripts/testlab/testlab.py`, `scripts/testlab/help_text.py`, `scripts/test_testlab_cli.py`

**Interfaces:**
- `scripts/testlab/cache_manifest.json`: `{"schema_version":1,"entries":[{"id":"android-sdk","path":".tools/android-sdk","disposable":false,"markers":[{"path":"cmdline-tools/latest/bin/sdkmanager","sha256":"<recorded>"},{"path":"platforms/android-35/source.properties","sha256":"<recorded>"},{"path":"ndk/27.2.12479018/source.properties","sha256":"<recorded>"}]},{"id":"gradle-8.9","path":".tools/gradle-8.9","disposable":false,"markers":[{"path":"bin/gradle","sha256":"<recorded>"}]}]}`. Marker sha256 values are recorded from the current `.tools` install during Step 3 with `sha256sum`; the manifest is tracked, the payload tree is not.
- `scripts/testlab/cache_cmd.py`:
  - `run(leaf, args, root=ROOT, env=None) -> tuple[int, dict]` for `list`, `verify`, `gc`.
  - `load_manifest(root=ROOT) -> dict`; `manifest_entries(root=ROOT) -> dict` resolving `referenced_by` from `environments.json` `cache_refs`.
  - `list [--id <id>]` -> `{schema_version:1,entries:[{id,path,exists,size_bytes,disposable,referenced_by}]}` exit 0; unknown id exit 2 `UNKNOWN_CACHE_ENTRY:<id>`.
  - `verify [--id <id>]` -> per-marker `{path,expected,actual,status:"ok"|"missing"|"mismatch"}` and entry `status`; exit 0 only when all selected entries are `ok`; any missing -> exit 1 with `reason:"CACHE_ENTRY_MISSING"`; any mismatch -> exit 1 with `reason:"CACHE_CHECKSUM_MISMATCH"`; unknown id exit 2.
  - `gc [--dry-run] [--yes]` -> requires exactly one of `--dry-run` or `--yes` (neither or both -> exit 2); candidates are manifest entries whose `path` is under `.tools/cache/` and whose id is not referenced by any environment; deleting requires the resolved path to stay inside `<root>/.tools/cache/` and not be a symlink; violation returns exit 1 `CACHE_GC_PATH_REJECTED`. Output `{schema_version:1,mode:"dry-run"|"apply",would_remove,removed,reclaimed_bytes}`; dry-run never touches disk.
- `scripts/testlab/testlab.py`: wire cache leaves; `scripts/testlab/help_text.py`: document flags and exit codes.

- [ ] **Step 1 (RED)**: Extend `scripts/test_testlab_cli.py`: temp root fixture with `environments.json`, `cache_manifest.json`, marker files; `list` reports exists/size/referenced_by; `verify` passes on matching sha256, fails exit 1 `CACHE_CHECKSUM_MISMATCH` after flipping one byte, fails exit 1 `CACHE_ENTRY_MISSING` when marker removed; unknown id exit 2; `gc` with no flags or both flags exits 2; `gc --dry-run` reports candidate and leaves file on disk; `gc --yes` deletes only unreferenced `.tools/cache/` entry; manifest path `../outside` or symlink escaping `.tools/cache/` is rejected exit 1 `CACHE_GC_PATH_REJECTED`. Run `pixi run gate-agent-tests`; expected FAIL (cache handlers still `NOT_IMPLEMENTED`).
- [ ] **Step 2 (GREEN)**: Implement `cache_cmd.py`, wire handlers, update help. Run `pixi run gate-agent-tests`; expected PASS.
- [ ] **Step 3**: Record marker hashes for the real `.tools` install into `scripts/testlab/cache_manifest.json` using `sha256sum`; run `pixi run testlab cache list`, `pixi run testlab cache verify`, and `pixi run testlab cache gc --dry-run`; record outputs and test run in `evidence/task-3.log`; commit.

---

## Task 4: Future `qemu-kvm`/`ova` declarations and `provider` lifecycle contract

**Files:**
- Create: `scripts/testlab/provider_cmd.py`
- Modify: `scripts/testlab/environments.json`, `scripts/testlab/testlab.py`, `scripts/testlab/help_text.py`, `scripts/test_testlab_cli.py`

**Interfaces:**
- `environments.json` adds:
  - `qemu-kvm`: `provider:"qemu-kvm"`, `kind:"vm"`, `image_policy:"user-provided-only"`, `provision:null`, `actions:["up","down","status"]`, no `license`.
  - `ova`: `provider:"ova"`, `kind:"appliance-import"`, `image_policy:"user-provided-only"`, `provision:null`, `actions:["up","down","status"]`.
  - `registry.py` accepts these provider names as declared providers (provider modules are absent until a later ruling; declared-only entries are valid registry entries).
- `scripts/testlab/provider_cmd.py`: `run(leaf, args, root=ROOT, env=None) -> tuple[int, dict]`:
  - `list` -> `{schema_version:1,providers:[{name,kind,environments,actions,image_policy}]}` exit 0.
  - `status <id>` -> `{schema_version:1,environment:<id>,status:"available"|"blocked",reason,blockers}` exit 0 for known id, exit 2 `UNKNOWN_ENVIRONMENT:<id>` otherwise; uses `env_cmd.env_status`.
  - `up <id>` / `down <id>`: unknown id exit 2; `kind` in `("vm","appliance-import")` -> exit 3 blocked with `QEMU_IMAGE_NOT_PROVIDED` / `OVA_IMAGE_NOT_PROVIDED` when the user-supplied env var points to no existing file, else `PROVIDER_NOT_IMPLEMENTED`; other kinds -> exit 3 `LIFECYCLE_NOT_APPLICABLE`. Never reads the network, never accepts URLs, never downloads.

- [ ] **Step 1 (RED)**: Extend `scripts/test_testlab_cli.py`: `provider list` includes `qemu-kvm` and `ova` with `image_policy: "user-provided-only"`; `env list` includes both as blocked; `env provision qemu-kvm` exits 3 `PROVISION_UNSUPPORTED`; `provider up qemu-kvm` with `OMNILET_VM_IMAGE` unset exits 3 `QEMU_IMAGE_NOT_PROVIDED`, with a temp existing file exits 3 `PROVIDER_NOT_IMPLEMENTED`; same for `ova` with `OMNILET_OVA_PATH`; `provider up android-emulator` exits 3 `LIFECYCLE_NOT_APPLICABLE`; `provider status android-emulator` exits 0 with `schema_version: 1`; unknown id exits 2; static scan asserts `scripts/testlab/env_cmd.py`, `cache_cmd.py`, `provider_cmd.py`, `registry.py`, `testlab.py` contain none of `urllib.request`, `requests`, `curl `, `wget `. Run `pixi run gate-agent-tests`; expected FAIL.
- [ ] **Step 2 (GREEN)**: Implement `provider_cmd.py`, add registry entries, wire handlers, update help text. Run `pixi run gate-agent-tests`; expected PASS.
- [ ] **Step 3**: Run `pixi run testlab provider list`, `pixi run testlab provider status android-emulator`, `pixi run testlab provider up qemu-kvm`, `pixi run testlab provider up ova`; record outputs and test run in `evidence/task-4.log`; commit.

---

## Task 5: Automated acceptance suite and `testlab-accept` alias

**Files:**
- Create: `scripts/testlab_acceptance.py`, `scripts/test_testlab_acceptance.py`
- Modify: `pixi.toml`, `scripts/test_pixi_tasks.py`

**Interfaces:**
- `pixi.toml` task: `testlab-accept = { cmd = "python3 scripts/testlab_acceptance.py" }`; `scripts/test_pixi_tasks.py` asserts the alias exists and its command contains `testlab_acceptance.py`.
- `scripts/testlab_acceptance.py`:
  - `run_acceptance(root=ROOT, env=None) -> dict` returns `{schema_version:1,status:"passed"|"failed",checks:[{id,ok,detail}],passed,total}`; `main(argv)` supports default run and `--self-test`; exit 0 only when all checks pass, 1 otherwise.
  - CLI invoked as subprocess `[sys.executable, scripts/testlab/testlab.py, *args]` with inherited env; no network; timeout per check 60s.
  - Checks: `help_all_paths` (every `COMMAND_HELP` path plus top level answers `-h` and `--help` with exit 0, stdout `Usage:`, empty stderr), `help_unknown` (unknown command exit 2 and mentions `-h`), `json_contracts` (`doctor`, `env list`, `env show android-emulator`, `env config android-emulator`, `cache list`, `provider list`, `provider status android-emulator` exit 0, valid JSON, `schema_version == 1`, required keys; env entries have status in `available|blocked`), `error_contracts` (`env show missing` and `env config missing` and `cache verify --id missing` exit 2 with reason; `cache gc` with no flags exit 2; `run` unknown provider exit 3 blocked; `env provision qemu-kvm` exit 3 `PROVISION_UNSUPPORTED`; `provider up qemu-kvm` and `provider up ova` with image env unset exit 3 with image-not-provided reasons; `env provision android-emulator --check-only` with proxy env pointing to `127.0.0.1:9` exits 0 or 3 and never 1/2, timeout 60s), `unit_suites` (runs `sys.executable -m unittest test_testlab test_testlab_android test_testlab_cli` with `cwd=<root>/scripts`, exit 0), `manual_consistency` (required headings and every command path documented; relative markdown links in `docs/modules/testlab.md` resolve).
  - `--self-test` exercises the manual/help checkers against temp planted failures (missing command path, broken link) and exits 0 only when each planted defect is caught.
- `scripts/test_testlab_acceptance.py`: unit tests import `testlab_acceptance` and assert each checker accepts a valid fixture and rejects a planted defect; assert `run_acceptance` returns failed if a check raises.

- [ ] **Step 1 (RED)**: Add `scripts/test_testlab_acceptance.py` with fixture and planted-failure tests, and add the `testlab-accept` alias test in `scripts/test_pixi_tasks.py`; run `pixi run gate-agent-tests`; expected FAIL (module and alias absent).
- [ ] **Step 2 (GREEN)**: Implement `scripts/testlab_acceptance.py`, add the `pixi.toml` task; run `pixi run testlab-accept -- --self-test`, then `pixi run testlab-accept`; expected PASS with every check green. Note: `manual_consistency` may stay red until Task 6 updates the manual; Task 5 records the current red/green state honestly and Task 6 closes `manual_consistency`.
- [ ] **Step 3**: Run `pixi run gate-agent-tests`, `pixi run testlab-accept`, and `pixi run ci-all`; record outputs in `evidence/task-5.log`; commit.

---

## Task 6: User manual, architecture documentation, and closeout

**Files:**
- Modify: `docs/modules/testlab.md`, `docs/modules/README.md`, `scripts/test_testlab_acceptance.py` (manual requirement tests), `docs/plans/README.md`, `docs/plans/testlab-unified-cli/PLAN.md`, `.agents/memorys/status.md`

**Interfaces:**
- `docs/modules/testlab.md` becomes the user manual for the expanded CLI; required headings (checked by acceptance): `## Overview`, `## Architecture`, `## Command reference`, `## Examples`, `## JSON contracts`, `## Exit codes and reasons`, `## Environment lifecycle`, `## License gate`, `## Local cache`, `## Adding a provider`, `## Future providers (blocked)`, `## Troubleshooting`, `## Non-goals`. It includes an ASCII architecture diagram (CLI -> registry -> env/cache/provider/scenario -> runtimes -> evidence), the `-h` help workflow, command-by-command examples for every path in `COMMAND_HELP`, JSON schemas, exit-code table, the human-license workflow, cache verify/gc safety, provider authoring steps, and explicit blocked status for `qemu-kvm`/`ova` and cloud cache (deferred triggers: second host/CI runner, Track T licensed image).
- `docs/modules/README.md` testlab row state updated to the unified CLI delivery.
- `scripts/test_testlab_acceptance.py`: tests require the headings above and every command path documented before GREEN.

- [ ] **Step 1 (RED)**: Extend `scripts/test_testlab_acceptance.py` with manual requirements (headings, every `COMMAND_HELP` path present as `testlab <path>`, links resolve); run `pixi run gate-agent-tests`; expected FAIL because `docs/modules/testlab.md` lacks the new structure.
- [ ] **Step 2 (GREEN)**: Write the manual and update `docs/modules/README.md`; verify every documented command against the real CLI (offline commands only); run `pixi run testlab-accept`, `pixi run gate-agent-tests`, and `pixi run ci-all`; expected all green. Record outputs in `evidence/task-6.log`.
- [ ] **Step 3 (closeout)**: Update `.agents/memorys/status.md` with the delivery state while staying within the 18,000-token resident cap (run `pixi run memory-rotate` dry-run first and apply only if needed); move this plan to `docs/plans/_archive/testlab-unified-cli/` with `git mv`, update the `docs/plans/README.md` row to the archive link and delivered state, re-run `pixi run ci-all`, and commit.

---

## Acceptance

```bash
pixi run gate-agent-tests
pixi run testlab-accept
pixi run ci-all
```

Exit criteria:
- Every command path in `COMMAND_HELP` answers `-h`/`--help` with exit 0 and is documented in `docs/modules/testlab.md`.
- `testlab-accept` passes with all checks green, including `--self-test` planted-failure proof and `manual_consistency`.
- Existing `doctor` and `run` contracts stay backward compatible (`scripts/test_testlab.py`, `scripts/test_testlab_android.py` green).
- License and image-policy guards are proven by tests: no auto-accept, no stdin feed, no network in env/cache/provider, no deletion outside `.tools/cache/`.
- `pixi run ci-all` reports 0 red across all check tasks; evidence logs are present under `docs/plans/testlab-unified-cli/evidence/` (or the archive path after closeout).
- Cloud cache and real `qemu-kvm`/`ova` lifecycle remain explicitly blocked/deferred with named triggers; no claim of implementation.

## Self-review (writing-plans)

- [x] Every requirement maps to a task: unified CLI/help (`-h`) -> Task 1; env init/config/view -> Task 2; local cache -> Task 3; qemu/ova/KVM declarations and blocked policy -> Task 4; automated tests/acceptance -> Tasks 1-5; user manual/docs -> Task 6.
- [x] Every task has a fail-first test step with observable failing behavior; RED/GREEN steps use real commands (`pixi run gate-agent-tests`, `pixi run testlab`, `pixi run testlab-accept`) and `testlab-accept` is created by Task 5 with an existence test.
- [x] Produces names are consumed later: `registry`/`help_text`/`env_cmd.env_status` consumed by Task 4 `provider_cmd`; `COMMAND_HELP` consumed by Task 5 acceptance and Task 6 manual checks; `testlab-accept` consumed by Task 6/closeout.
- [x] Global Constraints carry exact values (exit codes 0/1/2/3, D41 user-provided-only, D11 pixi, D33/C4, C2, 800-line cap, stdlib-only).
- [x] Review Focus lines each have a named owning test (Task 1 help contract, Task 2 license guard, Task 3 gc path guard, Task 1-2 exit codes, Task 5 unit_suites, Task 5/6 manual consistency + self-test).
