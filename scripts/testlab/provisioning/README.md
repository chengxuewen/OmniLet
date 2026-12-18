# Android provisioning (Phase 4 Task 4.1)

Pinned versions live in `android_versions.env`. Java 17 is supplied by the pixi
environment (`openjdk=17` in `pixi.toml`), and the provisioning/sdkmanager wrapper
scripts set `JAVA_HOME` from `.pixi/envs/default` when possible. The provisioning
and license scripts never accept Android SDK licenses automatically.

## Prerequisites (human action)

1. Run `bash scripts/testlab/provisioning/provision_android.sh` once to fetch the
   pinned Android command-line tools (checksum verified against Google's
   repository manifest (declared algorithm, SHA-1)). It stops with `ANDROID_SDK_LICENSE_NOT_ACCEPTED` until a
   human accepts the SDK licenses.
2. As a human, run the SDK's license flow interactively through the wrapper:
   `bash scripts/testlab/provisioning/sdkmanager.sh --licenses`
   (it sets `JAVA_HOME`/`PATH` from the pixi OpenJDK 17 environment; same
   `ANDROID_SDK_ROOT`, default `.tools/android-sdk`). Do not automate this step
   and do not run it from an agent session.
3. Record the human acceptance:

   ```bash
   OMNILET_LICENSE_ACCEPTED_BY="<human name>" \
     bash scripts/testlab/provisioning/record_android_license.sh
   ```

   This writes `docs/plans/mvp-roadmap/evidence/phase4/android-sdk-license.txt`
   with `accepted_by`, `accepted_at`, `licenses_sha256` (digest over all files
   under `<sdk>/licenses/`, sorted by path) and `packages`.
4. Re-run `bash scripts/testlab/provisioning/provision_android.sh` to install the
   pinned platform/build-tools/emulator/system-image/NDK packages, create the
   `omnilet_api35` AVD and install Gradle `8.9` under `.tools/`.

## Checks

- `bash scripts/testlab/provisioning/provision_android.sh --check-only` verifies
  the license record without network or installation.
- `pixi run testlab doctor` reports `android-emulator` blockers (KVM, adb,
  emulator, AVD, license record).
- `pixi run testlab run --provider android-emulator --scenario android-smoke`
  returns JSON `status: "blocked"` exit 3 until prerequisites are met, then boots
  the headless AVD and collects a screenshot.

Environment overrides: `ANDROID_SDK_ROOT` (default `<repo>/.tools/android-sdk`),
`ANDROID_AVD_HOME`, and `OMNILET_ROOT` for test fixtures (defaults to repo root).
