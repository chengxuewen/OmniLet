# Unified testlab environment/cache/provider CLI Implementation Plan

> Status: delivered 2026-12-18 | opened 2026-12-18 | execution gate: **OPENED** by user (explicit start instruction, 2026-12-18)
> Goal: evolve `scripts/testlab` into the single environment, cache, provider, and scenario CLI with complete automated tests, automated acceptance, `-h` help for every command path, and a tested user manual.
> Attachments: `evidence/` (created during execution, tracked logs only). Program authority: `scripts/testlab/testlab.py` and `docs/modules/testlab.md`.
> Rulings: D45 (2026-12-18, option A), panel adjudication C1 (2026-12-18, A), D11, D36, D41, D33/C4, D24, C2.

## Global Constraints

- All commands go through `pixi run` (D11); Task 5 adds `testlab-accept` and `gate-testlab` with existence tests in `scripts/test_pixi_tasks.py`; `gate-testlab` joins the `ci` depends-on list so `ci-all` discovers it.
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
4. **Provider dispatch refactor regressing `doctor` or `run`, or acceptance not enforced by CI** - existing suites stay green; `gate-testlab` is discovered by `ci-all` with the denominator assert satisfied; pinned to existing `scripts/test_testlab.py` / `scripts/test_testlab_android.py`, Task 5 `ci-all` check, and Task 5 alias tests.
5. **User manual drifting from the real CLI** - every command path must be documented, every required manual heading present, and every relative link resolve; pinned to Task 6 RED tests and Task 6 acceptance check `manual_consistency` plus `--self-test` planted-failure checks.

---

## Task 1: Registry, provider dispatch, command tree, and `-h` help

**Files:**
- Create: `scripts/testlab/environments.json`, `scripts/testlab/registry.py`, `scripts/testlab/help_text.py`, `scripts/test_testlab_cli.py`
- Modify: `scripts/testlab/providers/__init__.py`, `scripts/testlab/testlab.py`

**Interfaces:**
- `scripts/testlab/environments.json`: `{"schema_version":1,"environments":[...]}`; initial entries:
  - `android-emulator`: `id`, `provider:"android-emulator"`, `kind:"emulator"`, `versions_ref:"scripts/testlab/provisioning/android_versions.env"`, `license:{required:true,record:"docs/plans/mvp-roadmap/evidence/phase4/android-sdk-license.txt"}`, `cache_refs:["android-sdk"]`, `provision:{kind:"script",script:"scripts/testlab/provisioning/provision_android.sh"}`, `actions:["build","deploy","run","screenshot","device-log","reset"]`.
  - `linux-host`: `id`, `provider:"linux-host"`, `kind:"host"`, `actions:["run"]`.
- `scripts/testlab/providers/__init__.py`: `IMPLEMENTED_PROVIDERS = ("linux-host", "android-emulator")`; `get_provider(name)` returns the module (`providers.linux_host` / `providers.android_emulator`) or `None`.
- `scripts/testlab/registry.py`:
  - `SCHEMA_VERSION = 1`; `class RegistryError(ValueError)`.
  - `IMPLEMENTED_PROVIDERS` imported from `providers`; `KNOWN_PROVIDERS = IMPLEMENTED_PROVIDERS` (Task 4 extends it with declared-only providers).
  - `load_registry(root=ROOT) -> dict`: reads `<root>/scripts/testlab/environments.json`; raises `RegistryError` on missing file, wrong `schema_version`, duplicate `id`, or provider not in `KNOWN_PROVIDERS`.
  - `get_environment(registry, env_id) -> dict`: raises `RegistryError("UNKNOWN_ENVIRONMENT: <id>")` when absent.
  - `list_environment_ids(registry) -> list[str]`.
- `scripts/testlab/help_text.py`: `TOP_HELP`, `COMMAND_HELP: dict[str, str]` keyed by command path (`"doctor"`, `"run"`, `"env"`, `"env list"`, `"env show"`, `"env config"`, `"env provision"`, `"cache"`, `"cache list"`, `"cache verify"`, `"cache gc"`, `"provider"`, `"provider list"`, `"provider status"`, `"provider up"`, `"provider down"`), each containing `Usage:` plus exit-code note; `help_for(path) -> str | None`.
- `scripts/testlab/testlab.py`:
  - `-h`/`--help` at any position prints help for the longest matching **registered** command path to stdout and exits 0 without requiring other arguments. Unknown leaf/subcommand exits 2 even when `-h` is present (e.g. `testlab env nope -h` exits 2 with the `-h` hint).
  - `run` looks up the environment whose `provider` field equals the `--provider` value; registry lookup replaces the hardcoded if/elif; unknown provider returns the existing blocked JSON shape with exit 3 and a reason naming the requested provider.
  - `env`/`cache`/`provider` leaf handlers not implemented in this task return JSON `{schema_version:1,status:"blocked",reason:"NOT_IMPLEMENTED",command:"<path>"}` with exit 3, except `provider list` which returns `{schema_version:1,providers:[{name,environments,actions}]}` from the registry (Task 4 moves this implementation into `provider_cmd.py`).
- `scripts/test_testlab_cli.py`: unittest module in the `scripts/test_*.py` discovery set.

- [x] **Step 1 (RED)**: Add `scripts/test_testlab_cli.py` with tests: registry load/validation (duplicate id, wrong schema, unknown provider, unknown env id); `testlab -h` and `--help` exit 0 and mention `doctor`, `run`, `env`, `cache`, `provider`; every path in `COMMAND_HELP` answers `-h` with exit 0, stdout containing `Usage:`, empty stderr; `testlab run -h` exits 0 despite missing required args; unknown command exits 2 and mentions `-h`; `testlab env nope -h` exits 2; `provider list` returns `schema_version: 1` and the registered provider names; `run --provider no-such` remains blocked exit 3 naming the provider. Run `pixi run gate-agent-tests`; expected FAIL because `registry.py`/`help_text.py` and the new tests fail to import or assertions fail.
- [x] **Step 2 (GREEN)**: Implement the files and dispatch above; update the existing `testlab.py` provider dispatch to use `registry` + `providers.get_provider` while preserving blocked JSON shape and exit 3. Run `pixi run gate-agent-tests`; expected PASS (existing `test_testlab*.py` plus the new module).
- [x] **Step 3**: Run `pixi run testlab -h`, `pixi run testlab env -h`, and `pixi run testlab provider list`; record outputs and the test run in `docs/plans/testlab-unified-cli/evidence/task-1.log`; commit.

---

## Task 2: `env` command group (list, show, config, provision)

**Files:**
- Create: `scripts/testlab/env_cmd.py`
- Modify: `scripts/testlab/testlab.py`, `scripts/testlab/help_text.py`, `scripts/test_testlab_cli.py`

**Interfaces:**
- `scripts/testlab/env_cmd.py`:
  - Reuses existing helpers from `providers.android_emulator`: `provider_state`, `check_license`, `sdk_root`, `avd_home`, `license_record_path`.
  - `env_status(entry, root=ROOT, env=None) -> dict`: `{status:"available"|"blocked", blockers:[str], reason: str|None}`. `android-emulator` delegates to `providers.android_emulator.provider_state(root=root, env=env)`; `linux-host` is available on Linux, blocked otherwise; future `qemu-kvm`/`ova` entries return blocked with `QEMU_IMAGE_NOT_PROVIDED` / `OVA_IMAGE_NOT_PROVIDED` when `OMNILET_VM_IMAGE` / `OMNILET_OVA_PATH` is unset or not an existing file, else `PROVIDER_NOT_IMPLEMENTED`.
  - `run(leaf, args, root=ROOT, env=None, runner=subprocess.run) -> tuple[int, dict]` where `leaf` is `"list"`, `"show"`, `"config"`, or `"provision"`.
  - `list` returns `{schema_version:1,environments:[{id,provider,kind,status,blockers}]}` exit 0.
  - `show <id>` returns exit 0 with `{schema_version:1,environment:{...entry,status,blockers,license,paths}}`; `license` is `null` when the entry has no `license.required`, otherwise `{record,required,accepted}` where `accepted` comes from `android_emulator.check_license(root=root, env=env)`; `paths` is `{sdk_root, avd_home, pixi_bin}` using the existing helpers (for non-Android entries Android-specific paths are `null`). Unknown id returns exit 2 `{schema_version:1,status:"error",reason:"UNKNOWN_ENVIRONMENT:<id>"}`.
  - `config <id>` returns exit 0 with `{schema_version:1,environment:<id>,effective:{sdk_root,avd_home,license_record},sources:{...}}`; `sources` values are `"env:ANDROID_SDK_ROOT"` / `"default:.tools/android-sdk"`, `"env:ANDROID_AVD_HOME"` / `"default:HOME/.android/avd"`, and `"registry:android-emulator.license.record"`; unknown id exit 2.
  - `provision <id> [--check-only]`: reads `entry["provision"]`; absent -> exit 3 `PROVISION_UNSUPPORTED`; `kind:"script"` runs `["bash", <script>, ...args]` with `cwd=root`, `env=env`, `capture_output=True`, `text=True`, `stdin=subprocess.DEVNULL`, `timeout=1800`, adding `--check-only` when requested. `rc==0` -> exit 0 `{schema_version:1,status:"ok",environment:<id>,check_only:bool,scope:"license-record-only"|"full"}`; nonzero with `ANDROID_SDK_LICENSE_NOT_ACCEPTED` in stdout+stderr -> exit 3 `{schema_version:1,status:"blocked",environment:<id>,reason:"ANDROID_SDK_LICENSE_NOT_ACCEPTED"}`; other nonzero/exception -> exit 1 `{schema_version:1,status:"failed",environment:<id>,reason:"PROVISION_FAILED"}`. Note: the current `--check-only` script path validates the license record only (provision_android.sh:53-55); `scope` must say `"license-record-only"` and help/manual must state that dependency status comes from `env show`/`doctor`.
- `scripts/testlab/help_text.py`: update `env` leaf help to list options (`--check-only`) and exit codes.

- [x] **Step 1 (RED)**: Extend `scripts/test_testlab_cli.py`: fixture registry + fake provision script records argv/stdin and returns 0; assert `--check-only` is forwarded, stdin is DEVNULL (no input), `scope` is `license-record-only`, and `--licenses` never appears; fake script printing `ANDROID_SDK_LICENSE_NOT_ACCEPTED` with rc 1 yields exit 3 and that reason; rc 2 yields exit 1 `PROVISION_FAILED`; env without provision script yields exit 3 `PROVISION_UNSUPPORTED`; `env show missing` and `env config missing` exit 2 with `UNKNOWN_ENVIRONMENT`; `env list` and `env config android-emulator` against the real registry return `schema_version: 1` and never claim `passed`; `env show linux-host` returns `license: null`. Run `pixi run gate-agent-tests`; expected FAIL (handlers still return `NOT_IMPLEMENTED`).
- [x] **Step 2 (GREEN)**: Implement `env_cmd.py`, wire the leaf handlers in `testlab.py`, update help text. Run `pixi run gate-agent-tests`; expected PASS.
- [x] **Step 3**: Run `pixi run testlab env list`, `pixi run testlab env show android-emulator`, `pixi run testlab env config android-emulator`, and `pixi run testlab env provision android-emulator --check-only`; record outputs and test run in `evidence/task-2.log`; commit.

---

## Task 3: Local cache manager (`cache list`, `cache verify`, `cache gc`)

**Files:**
- Create: `scripts/testlab/cache_cmd.py`, `scripts/testlab/cache_manifest.json`
- Modify: `scripts/testlab/testlab.py`, `scripts/testlab/help_text.py`, `scripts/test_testlab_cli.py`

**Interfaces:**
- `scripts/testlab/cache_manifest.json`: `{"schema_version":1,"entries":[{"id":"android-sdk","path":".tools/android-sdk","disposable":false,"markers":[{"path":"cmdline-tools/latest/bin/sdkmanager","sha256":"<recorded>"},{"path":"platforms/android-35/source.properties","sha256":"<recorded>"},{"path":"ndk/27.2.12479018/source.properties","sha256":"<recorded>"}]},{"id":"gradle-8.9","path":".tools/gradle-8.9","disposable":false,"markers":[{"path":"bin/gradle","sha256":"<recorded>"}]}]}`. Marker sha256 values are recorded from the current `.tools` install during Step 3 with `sha256sum`; the manifest is tracked, the payload tree is not.
- `scripts/testlab/cache_cmd.py`:
  - `class ManifestError(ValueError)`; `load_manifest(root=ROOT) -> dict` validates `schema_version == 1`, unique entry `id`, relative non-escaping entry/marker paths, marker sha256 as 64 lowercase hex chars; raises `ManifestError` otherwise. A `ManifestError` maps to CLI exit 1 with `reason:"CACHE_MANIFEST_INVALID"` from `list`, `verify`, and `gc` (adjudication 1, B).
  - `manifest_entries(root=ROOT) -> dict` resolves `referenced_by` from `environments.json` `cache_refs`.
  - `run(leaf, args, root=ROOT, env=None) -> tuple[int, dict]` for `list`, `verify`, `gc`.
  - `list [--id <id>]` -> `{schema_version:1,entries:[{id,path,exists,size_bytes,disposable,referenced_by}]}` exit 0; unknown id exit 2 `UNKNOWN_CACHE_ENTRY:<id>`.
  - `verify [--id <id>]` -> per-marker `{path,expected,actual,status:"ok"|"missing"|"mismatch"}` and entry `status`; exit 0 only when all selected entries are `ok`; any missing -> exit 1 `reason:"CACHE_ENTRY_MISSING"`; any mismatch -> exit 1 `reason:"CACHE_CHECKSUM_MISMATCH"`; unknown id exit 2. Verification is marker-level only by design (not a full-tree hash of multi-GB SDKs); output includes `"scope":"markers"`.
  - `gc [--dry-run] [--yes]` -> requires exactly one of `--dry-run` or `--yes` (neither or both -> exit 2); candidates are manifest entries whose `path` is under `.tools/cache/` and whose id is not referenced by any environment; deleting requires the resolved path to stay inside `<root>/.tools/cache/` and not be a symlink; violation returns exit 1 `CACHE_GC_PATH_REJECTED`. Output `{schema_version:1,mode:"dry-run"|"apply",would_remove,removed,reclaimed_bytes}`; dry-run never touches disk. The current manifest has no `.tools/cache/` entries; gc behavior is fixture-tested until a later slice adds cache objects.
- `scripts/testlab/testlab.py`: wire cache leaves; `scripts/testlab/help_text.py`: document flags and exit codes.

- [x] **Step 1 (RED)**: Extend `scripts/test_testlab_cli.py`: manifest validation rejects wrong schema, duplicate id, absolute/escaping paths, and non-hex sha256; temp root fixture with `environments.json`, `cache_manifest.json`, marker files; `list` reports exists/size/referenced_by; `verify` passes on matching sha256 and reports `scope: markers`, fails exit 1 `CACHE_CHECKSUM_MISMATCH` after flipping one byte, fails exit 1 `CACHE_ENTRY_MISSING` when marker removed; unknown id exit 2; `gc` with no flags or both flags exits 2; `gc --dry-run` reports candidate and leaves file on disk; `gc --yes` deletes only unreferenced `.tools/cache/` entry; manifest path `../outside` loads as exit 1 `CACHE_MANIFEST_INVALID` (no gc call), while a valid `.tools/cache/` entry whose resolved path escapes via a symlink is rejected by gc with exit 1 `CACHE_GC_PATH_REJECTED`. Run `pixi run gate-agent-tests`; expected FAIL (cache handlers still `NOT_IMPLEMENTED`).
- [x] **Step 2 (GREEN)**: Implement `cache_cmd.py`, wire handlers, update help. Run `pixi run gate-agent-tests`; expected PASS.
- [x] **Step 3**: Record marker hashes for the real `.tools` install into `scripts/testlab/cache_manifest.json` using `sha256sum`; run `pixi run testlab cache list`, `pixi run testlab cache verify`, and `pixi run testlab cache gc --dry-run`; record outputs and test run in `evidence/task-3.log`; commit.

---

## Task 4: Future `qemu-kvm`/`ova` declarations and `provider` lifecycle contract

**Files:**
- Create: `scripts/testlab/provider_cmd.py`
- Modify: `scripts/testlab/registry.py`, `scripts/testlab/environments.json`, `scripts/testlab/testlab.py`, `scripts/testlab/help_text.py`, `scripts/test_testlab_cli.py`

**Interfaces:**
- `environments.json` adds:
  - `qemu-kvm`: `provider:"qemu-kvm"`, `kind:"vm"`, `image_policy:"user-provided-only"`, `provision:null`, `actions:["up","down","status"]`, no `license`.
  - `ova`: `provider:"ova"`, `kind:"appliance-import"`, `image_policy:"user-provided-only"`, `provision:null`, `actions:["up","down","status"]`, no `license`.
- `scripts/testlab/registry.py`: adds `DECLARED_ONLY_PROVIDERS = ("qemu-kvm", "ova")`; `KNOWN_PROVIDERS = IMPLEMENTED_PROVIDERS + DECLARED_ONLY_PROVIDERS`; `load_registry` validates against `KNOWN_PROVIDERS`; `providers.get_provider` still returns `None` for declared-only names. `testlab run --provider <declared-only>` returns exit 3 blocked with `reason:"PROVIDER_NOT_IMPLEMENTED"` (adjudication 2, A), never calls a `None` module.
- `scripts/testlab/provider_cmd.py`: `run(leaf, args, root=ROOT, env=None) -> tuple[int, dict]`:
  - `list` moves the Task 1 `provider list` implementation out of `testlab.py`, preserving `{schema_version:1,providers:[{name,environments,actions}]}` and adding `image_policy` when an entry declares it; `testlab.py` delegates all provider leaves to `provider_cmd.run`.
  - `status <id>` -> `{schema_version:1,environment:<id>,status:"available"|"blocked",reason,blockers}` exit 0 for known id, exit 2 `UNKNOWN_ENVIRONMENT:<id>` otherwise; uses `env_cmd.env_status`.
  - `up <id>` / `down <id>`: unknown id exit 2; `kind` in `("vm","appliance-import")` -> exit 3 blocked with `QEMU_IMAGE_NOT_PROVIDED` / `OVA_IMAGE_NOT_PROVIDED` when the user-supplied env var points to no existing file, else `PROVIDER_NOT_IMPLEMENTED`; other kinds -> exit 3 `LIFECYCLE_NOT_APPLICABLE`. Never reads the network, never accepts URLs, never downloads.

- [x] **Step 1 (RED)**: Extend `scripts/test_testlab_cli.py`: registry accepts declared-only providers and still rejects an unknown provider; `provider list` includes `qemu-kvm` and `ova` with `image_policy: "user-provided-only"`; `env list` includes both as blocked; `env provision qemu-kvm` exits 3 `PROVISION_UNSUPPORTED`; `provider up qemu-kvm` with `OMNILET_VM_IMAGE` unset exits 3 `QEMU_IMAGE_NOT_PROVIDED`, with a temp existing file exits 3 `PROVIDER_NOT_IMPLEMENTED`; same for `ova` with `OMNILET_OVA_PATH`; `provider up android-emulator` exits 3 `LIFECYCLE_NOT_APPLICABLE`; `provider status android-emulator` exits 0 with `schema_version: 1`; `run --provider qemu-kvm --scenario android-smoke` and `run --provider ova --scenario android-smoke` exit 3 blocked `PROVIDER_NOT_IMPLEMENTED`; unknown id exits 2; static scan asserts `scripts/testlab/env_cmd.py`, `cache_cmd.py`, `provider_cmd.py`, `registry.py`, `testlab.py` contain none of `urllib.request`, `requests`, `curl `, `wget `. Run `pixi run gate-agent-tests`; expected FAIL.
- [x] **Step 2 (GREEN)**: Implement `provider_cmd.py`, extend `registry.py`, add registry entries, move the `provider list` handler out of `testlab.py`, update help text. Run `pixi run gate-agent-tests`; expected PASS.
- [x] **Step 3**: Run `pixi run testlab provider list`, `pixi run testlab provider status android-emulator`, `pixi run testlab provider up qemu-kvm`, `pixi run testlab provider up ova`; record outputs and test run in `evidence/task-4.log`; commit.

---

## Task 5: Automated acceptance suite, `testlab-accept`, and `gate-testlab`

**Files:**
- Create: `scripts/testlab_acceptance.py`, `scripts/test_testlab_acceptance.py`
- Modify: `pixi.toml`, `scripts/test_pixi_tasks.py`, `docs/governance/governance-surfaces.md`

**Interfaces:**
- `pixi.toml` tasks:
  - `testlab-accept = { cmd = "python3 scripts/testlab_acceptance.py" }`
  - `gate-testlab = { cmd = "python3 scripts/testlab_acceptance.py" }`
  - Add `"gate-testlab"` to the `ci` depends-on list; `ci-all` discovers `gate-*` automatically and its denominator assert must match.
  - Update `docs/governance/governance-surfaces.md:44` (`22 members` -> `23 members`) and any other `N members` claim in the live prose corpus; `pixi run gate-prose` must stay green.
  - `scripts/test_pixi_tasks.py` asserts both aliases exist, `testlab-accept`/`gate-testlab` point at `testlab_acceptance.py`, and `ci` includes `gate-testlab`.
- `scripts/testlab_acceptance.py`:
  - `CHECKS` registry maps each active check id to a callable with signature `check_<id>(root, env, cli_argv=None) -> tuple[bool, str]`; `cli_argv` defaults to `[sys.executable, scripts/testlab/testlab.py]` so tests and `--self-test` can inject a temporary CLI (adjudication 3, A). `run_acceptance(root=ROOT, env=None) -> dict` iterates `CHECKS` and returns `{schema_version:1,status:"passed"|"failed",checks:[{id,ok,detail}],passed,total}`; `main(argv)` supports default run and `--self-test`; `main` prints the JSON summary to stdout; exit 0 only when all active checks pass, 1 otherwise.
  - CLI invoked as subprocess `[sys.executable, scripts/testlab/testlab.py, *args]` with a child environment built per check: copy of the supplied `env` (default `os.environ`) with `OMNILET_VM_IMAGE` and `OMNILET_OVA_PATH` removed; the `android-emulator --check-only` check additionally sets `http_proxy`/`https_proxy`/`HTTP_PROXY`/`HTTPS_PROXY` to `http://127.0.0.1:9`; per-check timeout 60s.
  - Task 5 active checks: `help_all_paths` (every `COMMAND_HELP` path plus top level answers `-h` and `--help` with exit 0, stdout `Usage:`, empty stderr), `help_unknown` (unknown command exit 2 and mentions `-h`; `env nope -h` exits 2), `json_contracts` (`doctor`, `env list`, `env show android-emulator`, `env config android-emulator`, `cache list`, `provider list`, `provider status android-emulator` exit 0, valid JSON, `schema_version == 1`, required keys; env entries have status in `available|blocked`), `error_contracts` (`env show missing` and `env config missing` and `cache verify --id missing` exit 2 with reason; `cache gc` with no flags exit 2; `run` unknown provider exit 3 blocked; `run --provider qemu-kvm` and `run --provider ova` exit 3 `PROVIDER_NOT_IMPLEMENTED`; `env provision qemu-kvm` exit 3 `PROVISION_UNSUPPORTED`; `provider up qemu-kvm` and `provider up ova` with image env unset exit 3 with image-not-provided reasons; `env provision android-emulator --check-only` with offline proxy env exits 0 or 3, reason `ANDROID_SDK_LICENSE_NOT_ACCEPTED` when 3, never exits 1/2, timeout 60s), `unit_suites` (runs `sys.executable -m unittest test_testlab test_testlab_android test_testlab_cli` with `cwd=<root>/scripts`, exit 0).
  - `--self-test` calls each active `check_<id>` with temp roots/env for planted failures (missing command path, broken JSON contract, wrong exit code); CLI-driven checks receive an injected `cli_argv`, while `unit_suites` uses a temp root whose scripts directory lacks the test modules; exits 0 only when each planted defect is caught; Task 6 extends it with the manual checker.
- `scripts/test_testlab_acceptance.py`: unit tests import `testlab_acceptance` and call each `check_<id>` with a valid fixture and a planted-defect fixture; assert `run_acceptance` returns failed if a check raises.

- [x] **Step 1 (RED)**: Add `scripts/test_testlab_acceptance.py` with fixture and planted-failure tests, and add the `testlab-accept`/`gate-testlab` alias and `ci` membership tests in `scripts/test_pixi_tasks.py`; run `pixi run gate-agent-tests`; expected FAIL (module and aliases absent).
- [x] **Step 2 (GREEN)**: Implement `scripts/testlab_acceptance.py`, add the `testlab-accept`/`gate-testlab` tasks and `ci` entry, update the `22 members` claim; run `pixi run testlab-accept -- --self-test`, then `pixi run testlab-accept`; expected PASS with every active check green.
- [x] **Step 3**: Run `pixi run gate-agent-tests`, `pixi run testlab-accept`, and `pixi run ci-all`; expected 0 red across 23 check tasks including `gate-testlab`; record outputs in `evidence/task-5.log`; commit.

---

## Task 6: User manual, architecture documentation, manual acceptance checker, and closeout

**Files:**
- Create: none
- Modify: `docs/modules/testlab.md`, `docs/modules/README.md`, `scripts/testlab_acceptance.py`, `scripts/test_testlab_acceptance.py`, `docs/plans/README.md`, `docs/plans/testlab-unified-cli/PLAN.md`, `.agents/memorys/status.md`, `AGENTS.md` (generated via `agent-sync`)

**Interfaces:**
- `scripts/testlab_acceptance.py`: add `manual_consistency` checker and register it in `CHECKS`; extend `--self-test` with planted manual defects. `manual_consistency` requires:
  - required headings in `docs/modules/testlab.md`: `## Overview`, `## Architecture`, `## Command reference`, `## Examples`, `## JSON contracts`, `## Exit codes and reasons`, `## Environment lifecycle`, `## License gate`, `## Local cache`, `## Adding a provider`, `## Future providers (blocked)`, `## Troubleshooting`, `## Non-goals`;
  - every command path in `COMMAND_HELP` appears as `testlab <path>` matched on full token boundaries: the path must be followed by end of line, punctuation, or whitespace plus an option/argument, never directly by another alphabetic subcommand; parent group commands (`env`, `cache`, `provider`) require an explicit invocation such as `testlab env -h` and are not satisfied by `testlab env list` (adjudication 5, A);
  - every relative markdown link in `docs/modules/testlab.md` resolves.
- `docs/modules/testlab.md` becomes the user manual for the expanded CLI: ASCII architecture diagram (CLI -> registry -> env/cache/provider/scenario -> runtimes -> evidence), `-h` help workflow, command-by-command examples for every path in `COMMAND_HELP`, JSON schemas, exit-code table and named reasons, environment lifecycle, license gate (explicitly noting `env provision --check-only` currently validates the license record only while `env show`/`doctor` report dependency status), local cache (explicitly noting `cache verify` is marker-level only and fresh clones without `.tools` return `CACHE_ENTRY_MISSING`; `cache gc` acts only under `.tools/cache/` and currently has no real entries), provider authoring steps, future providers blocked with `user-provided-only` policy and explicit cloud-cache deferral triggers (second host/CI runner, Track T licensed image), and troubleshooting.
- `docs/modules/README.md` testlab row state updated to the unified CLI delivery.

- [x] **Step 1 (RED)**: Add `manual_consistency` to `scripts/testlab_acceptance.py` and its checker tests to `scripts/test_testlab_acceptance.py` (including the planted false-positive case where `testlab env list` alone must not satisfy `testlab env`); run `pixi run gate-agent-tests` and `pixi run testlab-accept`; expected FAIL because `docs/modules/testlab.md` lacks the new structure (only `manual_consistency` fails).
- [x] **Step 2 (GREEN)**: Write the manual and update `docs/modules/README.md`; verify every documented command against the real CLI (offline commands only); run `pixi run testlab-accept`, `pixi run gate-agent-tests`, and `pixi run ci-all`; expected all green with 0 red across 23 check tasks. Record outputs in `evidence/task-6.log`.
- [x] **Step 3 (closeout)**: Update `.agents/memorys/status.md` with the delivery state, and compress the already-delivered verbose history paragraphs in `status.md` into concise conclusions plus pointers while preserving the current phase, active rulings, blockers, and open items; do not edit `conventions.md` or rule files (adjudication 4, A). Run `pixi run agent-sync` to regenerate the `AGENTS.md` memory region (never hand-edit it), then run `pixi run gate-memory-budget` and confirm the resident total stays <= 18,000 tokens (current headroom is about 13 tokens; memory-rotate only rotates decisions/pitfalls and does not affect this metric). Move this plan to `docs/plans/_archive/testlab-unified-cli/` with `git mv`, update the `docs/plans/README.md` row to the archive link and delivered state, re-run `pixi run ci-all`, and commit.

---

## Adjudication record

Panel review dated 2026-12-18 (3 roles: Correctness, Evidence, Contract; sequential track) followed by user adjudication one by one on 2026-12-18.

| # | Decision | Ruling |
|---|---|---|
| C1 | Automated acceptance enforcement mechanism | **A** (2026-12-18): add `gate-testlab` to `pixi.toml` and the `ci` depends-on list so `ci-all` runs the acceptance suite; update the `22 members` claim to `23` |

Review findings incorporated into this revision:
- HIGH 1: `manual_consistency` ownership moved to Task 6 so Task 5 ends green and Task 6 owns the RED/GREEN manual cycle.
- HIGH 2: Task 4 now lists `scripts/testlab/registry.py` and defines `DECLARED_ONLY_PROVIDERS` / `KNOWN_PROVIDERS`.
- HIGH 3 (adjudication C1): `gate-testlab` is discovered by `ci-all`; Task 5 updates `docs/governance/governance-surfaces.md` and the alias/ci membership tests.
- HIGH 4: Task 6 closeout handles the resident token cap by trimming/moving resident instruction content and checking `gate-memory-budget`; `memory-rotate` is explicitly not the remedy.
- MEDIUM 5: acceptance child environment removes `OMNILET_VM_IMAGE`/`OMNILET_OVA_PATH`; the offline check-only check sets explicit proxy variables.
- MEDIUM 6: Task 2 names the reused `android_emulator` helpers and defines `license: null` plus exact `sources` values.
- MEDIUM 7: Task 3 adds `ManifestError` validation tests, reports `scope: markers`, and documents marker-level verification and fixture-only `gc`.
- MEDIUM 8: Task 2 provision output reports `scope: license-record-only` for `--check-only`; Task 6 manual states the same.
- LOW 9: Task 4 explicitly moves `provider list` from `testlab.py` into `provider_cmd.py`.
- LOW 10: Task 1 defines `-h` behavior for unknown subcommands and `run --provider` matching by the environment `provider` field; Task 5 defines JSON stdout for acceptance.

Re-review dated 2026-12-18 (3 roles: Correctness, Evidence, Contract; sequential track) followed by user adjudication one by one on 2026-12-18:

| # | Decision | Ruling |
|---|---|---|
| 1 | Cache manifest error classification | **B** (2026-12-18): `ManifestError` maps to exit 1 `CACHE_MANIFEST_INVALID`; `../outside` tests manifest loading; gc path guard tested via symlink escape with exit 1 `CACHE_GC_PATH_REJECTED` |
| 2 | Declared-only provider under `run` | **A** (2026-12-18): `run --provider qemu-kvm|ova` exits 3 blocked `PROVIDER_NOT_IMPLEMENTED` |
| 3 | Acceptance checker injectable interface | **A** (2026-12-18): each check is `check_<id>(root, env, cli_argv=None)` registered in `CHECKS`; self-test and unit tests inject fixtures and CLI argv |
| 4 | Resident budget closeout source | **A** (2026-12-18): compress delivered verbose history in `status.md` into conclusions plus pointers; preserve current phase, rulings, blockers, open items; do not edit conventions/rules |
| 5 | Manual command-path matching | **A** (2026-12-18): full token-boundary matching on raw Markdown; parent group commands require explicit `testlab <group> -h`; add false-positive self-test |

Re-review findings incorporated into this revision: all HIGH/MEDIUM/LOW items above are resolved by Tasks 3-6 and Task 5 interfaces.

Post-delivery code review adjudications dated 2026-12-18 (user-adjudicated one by one):

| # | Decision | Ruling |
|---|---|---|
| 1 | Future VM image path configuration placement | **B** (2026-12-18): keep the current declared-only implementation; move image env/policy into `environments.json` when the real VM/OVA lifecycle slice starts |
| 2 | Acceptance fixed reason matching | **A** (2026-12-18): `error_contracts` asserts exact fixed reasons (`UNKNOWN_ENVIRONMENT: <id>`, `UNKNOWN_CACHE_ENTRY:<id>`); only the unknown-provider message with dynamic declared list keeps contains matching |

Open items: none.

---

## Acceptance

```bash
pixi run gate-agent-tests
pixi run testlab-accept
pixi run ci-all
```

Exit criteria:
- Every command path in `COMMAND_HELP` answers `-h`/`--help` with exit 0 and is documented in `docs/modules/testlab.md`.
- `testlab-accept` passes with all active checks green, including `manual_consistency` after Task 6 and `--self-test` planted-failure proof; `gate-testlab` runs inside `pixi run ci-all`.
- Existing `doctor` and `run` contracts stay backward compatible (`scripts/test_testlab.py`, `scripts/test_testlab_android.py` green).
- License and image-policy guards are proven by tests: no auto-accept, no stdin feed, no network in env/cache/provider, no deletion outside `.tools/cache/`.
- `pixi run ci-all` reports 0 red across all 23 check tasks; evidence logs are present under `docs/plans/testlab-unified-cli/evidence/` (or the archive path after closeout).
- Cloud cache and real `qemu-kvm`/`ova` lifecycle remain explicitly blocked/deferred with named triggers; no claim of implementation.

## Self-review (writing-plans)

- [x] Every requirement maps to a task: unified CLI/help (`-h`) -> Task 1; env init/config/view -> Task 2; local cache -> Task 3; qemu/ova/KVM declarations and blocked policy -> Task 4; automated tests/acceptance pipeline (`testlab-accept` + `gate-testlab`) -> Task 5; user manual and manual-consistency check -> Task 6.
- [x] Every task has a fail-first test step with observable failing behavior; RED/GREEN steps use real commands (`pixi run gate-agent-tests`, `pixi run testlab`, `pixi run testlab-accept`, `pixi run ci-all`) and the new aliases are created by Task 5 with existence tests.
- [x] Produces names are consumed later: `registry`/`help_text`/`env_cmd.env_status` consumed by Task 4 `provider_cmd`; `COMMAND_HELP` consumed by Task 5 acceptance and Task 6 manual checks; `gate-testlab` consumed by `ci-all`.
- [x] Global Constraints carry exact values (exit codes 0/1/2/3, D41 user-provided-only, D11 pixi, D33/C4, C2, 800-line cap, stdlib-only).
- [x] Review Focus lines each have a named owning test (Task 1 help contract, Task 2 license guard, Task 3 gc path guard, Task 1-2 exit codes, Task 5 `ci-all`/alias checks, Task 6 manual consistency + self-test).
