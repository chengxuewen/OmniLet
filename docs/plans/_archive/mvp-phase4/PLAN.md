# Phase 4 — Mobile hosts, engine matrix, channels, and workers Implementation Plan

> Status: ✅ delivered 2026-12-18 (D44 blocked/unverified items recorded) | opened 2026-12-17 | execution gate: **OPENED** by user (explicit start instruction, 2026-12-17)
> Goal: deliver Android-first mobile container embedding, the three-engine matrix, dual channels with a unified setData API, and Worker L1/L2 boundaries per D39-D44.
> Attachments: none — PLAN.md only. Program authority: `docs/plans/mvp-roadmap/PLAN.md` (rev 12, D39-D44).
> Rulings: D39 cards 1-4 (2026-12-17, all A) + D40 ABI host-to-core event dispatch supplement (2026-12-17, A) + D41 Track T Windows provider/macOS resource policies (2026-12-17, A) + D43 plan detail cards P4-D1/D2/D3 (2026-12-17, all A) + D44 Phase 4 blocked/iOS closeout rule (2026-12-17, A); prior anchors D3, D5 addendum 1/2/3, D15, D29, D30, D37, D38, D33/C4.

## Global Constraints

- All commands go through `pixi run` (D11); new aliases are created by their owning task with an existence test.
- Tracked docs are English-only (D33/C4); no circled-number glyphs (C2).
- Every task follows RED -> GREEN; a test that passes before the change is not a test of the change.
- Evidence lives under `docs/plans/mvp-roadmap/evidence/phase4/` (tracked, never gitignored, PIT-17).
- Embedding standard (D39 card 2): Android `View` + iOS `UIView` only; host `Activity`/`ViewController` carries and forwards lifecycle. Container-owned Activity/VC and Fragment wrappers are deferred thin wrappers and must not be claimed.
- C ABI v1 (D39 card 3 + D40): opaque handle, view attach/detach, open/destroy, foreground/background, event callback, and the single host-to-core `om_container_post_event(container, event_json)` for validated StructuredChannel up-events. Android JNI and iOS Objective-C++ are thin glue; no wider exports without a new ruling. Callback threading rule: callbacks may arrive on a core thread; platform glue must marshal to the platform main thread and must not re-enter `om_container_*` synchronously.
- Worker tiers (D39 card 1): L1 pure-compute worker real on all supported engines/platforms (V8 on Android, JSC on iOS, rquickjs lite); L2 vtree-diff is a contract over the existing dual channels (standard StructuredChannel JSON + HMI SharedRingBuffer binary layout) verified with test-double view consumers; HMI L2 is contract verification only, not pixel rendering; L3 (HMI engine-internal layout/text/decode background threads) is architecture-reserved, documented only, with no public API. Full HMI renderer stays post-MVP Track H.
- Channel contract (D15): patches down with monotonic `seq`, events up with `view_seq`, latest-wins coalescing, one ordered queue, unified upper-layer `setData`; semantic equality across JSON and binary envelopes is required.
- Prerequisites (D39 card 4): TL-1 `android-emulator` provider uses local official Android SDK tooling, pinned image, headless AVD, adb; Android SDK license acceptance is a human-only step recorded in `docs/plans/mvp-roadmap/evidence/phase4/android-sdk-license.txt` (never accepted by an agent). Task 4a gates on this provider; missing/blocked provider returns JSON `status: "blocked"` and non-zero exit. macOS resource is unconfirmed, so Phase 4b stays blocked/unverified and never uses a Linux-VM macOS path.
- T3-sim never ticks T4 real-device boxes; real-device sampling stays pending until actually run.
- Files stay under 800 lines; no `unwrap()` outside Rust tests; strict TypeScript; clippy `-D warnings`; no secrets in fixtures/logs; only TEST-ONLY dev keys in debug/test paths; real host builds remain debug-profile.
- R1 engine consistency: same business-API fixture on JSC/V8/rquickjs produces empty semantic diff, plus a planted-bad probe proving the gate can fail.

## Review Focus

1. **Agent or script accepting the Android SDK license, or skipping a missing emulator** - license record must be human-created and provider must fail closed with `status: "blocked"`; pinned to Task 4.1 provider tests and the no-license planted-red case.
2. **C ABI surface creep or unsafe handle/callback behavior** - header contains only v1 symbols, null/invalid handles fail closed, callbacks are marshaled once, no extra capability exports; pinned to Task 4.2 ABI/header and callback tests.
3. **Engine output drift or a green R1 with one engine missing** - missing engine returns blocked/non-zero, three-engine diff must be empty, planted-bad probe must fail; pinned to Task 4.3/Task 4.6/Task 4.7 engine-matrix tests.
4. **JSON/binary envelope semantic drift, ordering, or overflow corruption** - identical frames through StructuredChannel and SharedRingBuffer apply to the same final tree, wraparound/corruption/overflow are named errors; pinned to Task 4.4 channel tests.
5. **Fake mobile pass without a real emulator/APK/WebView/signed package** - Android E2E installs the built APK, launches the real Activity, opens a signed package, asserts DOM/state/tap/storage/lifecycle and collects logcat/screenshots; pinned to Task 4.5 scenario tests.
6. **iOS/TL-3 absence silently downgraded to manual or Linux-VM macOS** - `test-e2e-mobile --platform ios` returns blocked non-zero on Linux, no iOS checkbox is ticked without Mac evidence; pinned to Task 4.6 provider tests and Task 4.7 closeout checklist rules.

---

## Task 4.1: TL-1 Android emulator provider and license gate

**Files:**
- Create: `scripts/testlab/provisioning/android_versions.env`, `scripts/testlab/provisioning/provision_android.sh`, `scripts/testlab/provisioning/record_android_license.sh`, `scripts/testlab/provisioning/README.md`
- Create: `scripts/testlab/providers/android_emulator.py`, `scripts/testlab/scenarios/android_smoke.json`, `scripts/test_testlab_android.py`
- Scope: this task implements only the Phase 4 prerequisite `android-emulator` provider; `qemu-linux` and `linux-container` remain Track T TL-1 follow-ups outside this plan.
- Modify: `scripts/testlab/testlab.py`, `scripts/test_testlab.py` (doctor fixture updated for AVD/license requirements), `pixi.toml`/`pixi.lock` (`openjdk=17` for sdkmanager/Gradle)
- Create/Modify: `docs/modules/testlab.md`, `docs/modules/README.md`
- Evidence: `docs/plans/mvp-roadmap/evidence/phase4/android-sdk-license.txt`, `task-4.1.log`

**Interfaces:**
- Consumes: existing `testlab doctor` / `run` CLI and blocked JSON contract; `linux_host.py` provider shape (`capabilities()`, `run_scenario(scenario, root, out_dir, env, update_baselines=False)`).
- Produces:
  - Pinned `android_versions.env`: `ANDROID_CMDLINE_TOOLS_VERSION=11076708`, `ANDROID_PLATFORM=android-35`, `ANDROID_BUILD_TOOLS=35.0.0`, `ANDROID_SYSTEM_IMAGE=system-images;android-35;google_apis;x86_64`, `ANDROID_NDK_VERSION=27.2.12479018`, `ANDROID_AVD_NAME=omnilet_api35`, `GRADLE_VERSION=8.9`, `ANDROID_GRADLE_PLUGIN_VERSION=8.7.3`.
  - `provision_android.sh`: installs into `${ANDROID_SDK_ROOT:-.tools/android-sdk}` from official Google URLs, verifies the commandline-tools zip against Google's published repository manifest checksum (algorithm declared by the manifest, currently SHA-1; mismatch fails closed), installs the pinned packages and Android SDK license check; never runs license acceptance itself. Existing `ANDROID_SDK_ROOT` must match every pinned version exactly, otherwise doctor reports blocked with the mismatched versions (D43 P4-D1); no unpinned or container-only build route is accepted in Phase 4. Exits `ANDROID_SDK_LICENSE_NOT_ACCEPTED` when the human record is absent or its `licenses_sha256` does not match the current `<sdk>/licenses/` directory digest.
  - Human record `docs/plans/mvp-roadmap/evidence/phase4/android-sdk-license.txt`: `accepted_by=`, `accepted_at=`, `licenses_sha256=` (SHA256 over all files under `<sdk>/licenses/`, sorted by relative path, each path+hash included), `packages=`; written only by `record_android_license.sh` after `sdkmanager --licenses` was run by a human with `OMNILET_LICENSE_ACCEPTED_BY` set; refuses empty `accepted_by`.
  - `providers/android_emulator.py`: Task 4.1 implements capabilities `run, screenshot, device-log, reset` for the boot smoke scenario (Task 4.2 adds `build, deploy` for the demo APK); doctor blockers cover KVM, adb, emulator, AVD, and license record; boot waits for `sys.boot_completed=1`, captures provider/image identity, and tears down the emulator; blocked report `{schema_version:1,status:"blocked",provider:"android-emulator",reason:"<NAME>",blockers:[...]}` with exit code 3.
  - `android-smoke` scenario: boot headless AVD, assert boot property, take screenshot, record provider/AVD identity; no APK required.

**Steps:**
- [x] **Step 1 (RED)**: Add `scripts/test_testlab_android.py` cases: doctor reports `android-emulator` blocked without KVM/adb/emulator/AVD/license; missing or mismatched license record yields `ANDROID_SDK_LICENSE_NOT_ACCEPTED`; `provision_android.sh` refuses an auto-accept path; `testlab run --provider android-emulator --scenario android-smoke` returns blocked JSON exit 3 before provisioning.
- [x] **Step 2 (GREEN)**: Implement provisioning scripts, license recorder, provider module, doctor/run wiring, `docs/modules/testlab.md`, and `pixi run testlab doctor` / `pixi run testlab run --provider android-emulator --scenario android-smoke` behavior. Keep the provider file under 800 lines; reuse `testlab.py` report writer.
- [x] **Step 3**: Human accepts the Android SDK license (user action) and the record file is committed; run provisioning and `pixi run testlab run --provider android-emulator --scenario android-smoke --out-dir docs/plans/mvp-roadmap/evidence/phase4/android-smoke`; if the human/license/emulator prerequisite is absent, task returns blocked and Task 4a does not proceed.
- [x] **Step 4**: Run `pixi run ci-all` and record `docs/plans/mvp-roadmap/evidence/phase4/task-4.1.log`.

## Task 4.2: Shared container core, minimal C ABI v1, and Android View embedding

**Files:**
- Create: `crates/omnilet-container/src/lib.rs`; modify `crates/omnilet-container/Cargo.toml` (`[lib]` target, dependencies as needed) and `crates/omnilet-container/src/main.rs` to consume the library; expose `verify`, `permission`, `sandbox`, `state` from the library without behavior changes.
- Create: `crates/omnilet-abi/Cargo.toml`, `crates/omnilet-abi/src/lib.rs`, `crates/omnilet-abi/tests/abi_v1.rs`, `crates/omnilet-abi/cbindgen.toml`, `crates/omnilet-abi/include/omnilet.h`, `scripts/gen_abi_header.sh`, `scripts/check_abi_header.sh`; pin the CLI `cbindgen 0.29.4` (upgraded from 0.27.0 for Rust 2024 `#[unsafe(no_mangle)]` parsing) installed by `cargo install --locked cbindgen --version 0.29.4 --root .tools/cbindgen` (`.tools/` gitignored); `gen_abi_header.sh` regenerates the checked-in header, `check_abi_header.sh` fails if it differs.
- Create: `crates/omnilet-android-jni/Cargo.toml`, `crates/omnilet-android-jni/src/lib.rs` (cdylib `libomnilet_android.so`, thin JNI glue over `omnilet-abi`), `scripts/build_android_jni.sh` (pinned NDK linker + Rust android target, copies the debug `.so` into jniLibs), `scripts/testlab/scenarios/android_install_smoke.json`.
- Create: `crates/omnilet-channel/src/structured.rs` (JSON envelope used by the ABI bridge; Task 4.4 consumes it) and modify `crates/omnilet-channel/src/lib.rs`; create `crates/omnilet-abi/tests/channel_bridge.rs` for envelope roundtrip.
- Create: `mobile/android/settings.gradle.kts`, `mobile/android/build.gradle.kts`, `mobile/android/app/build.gradle.kts`, `mobile/android/app/src/main/AndroidManifest.xml`, `mobile/android/app/src/main/assets/omnilet-bridge.js` (minimal bridge hooks; full TS view runtime arrives in Task 4.4), `mobile/android/app/src/main/java/dev/omnilet/demo/{MainActivity.java,ContainerView.java,OmniLetJni.java}`.
- Modify: `scripts/testlab/providers/android_emulator.py` (add `build`/`deploy` for the demo APK), `scripts/test_testlab_android.py`; evidence `docs/plans/mvp-roadmap/evidence/phase4/task-4.2.log`.

**Interfaces:**
- Consumes: Task 4.1 provider and pinned SDK/NDK/Gradle versions; existing `verify_package` signing checks and dev-1 test key for debug packages; `omnilet-jsengine` existing rquickjs bridge (Task 4.3 swaps/extends engine backends).
- Produces:
  - Shared library `omnilet_container::{verify,permission,sandbox,state}` used by both the Linux binary and `omnilet-abi`; existing container tests still pass.
  - `crates/omnilet-channel/src/structured.rs` `StructuredChannel` JSON envelope encode/decode for `DownFrame`/`UpEvent` (validated by `om_container_post_event` and `OM_EVENT_FRAME`; exact schema/API pinned in Task 4.4).
  - C ABI v1 (header `crates/omnilet-abi/include/omnilet.h`, version constant `OMNILET_ABI_VERSION 1`):
    ```c
    typedef struct OmContainer OmContainer;
    typedef struct OmAbiConfig { uint32_t struct_size; const char* data_dir; } OmAbiConfig;
    typedef void (*OmEventCallback)(void* user_data, uint32_t kind, const char* message);
    uint32_t om_abi_version(void);
    int32_t om_container_create(const OmAbiConfig* config, OmContainer** out);
    int32_t om_container_destroy(OmContainer* container);
    int32_t om_container_attach_view(OmContainer* container, void* native_view);
    int32_t om_container_detach_view(OmContainer* container);
    int32_t om_container_open(OmContainer* container, const char* package_dir);
    int32_t om_container_foreground(OmContainer* container);
    int32_t om_container_background(OmContainer* container);
    int32_t om_container_set_event_callback(OmContainer* container, OmEventCallback callback, void* user_data);
    int32_t om_container_post_event(OmContainer* container, const char* event_json);
    ```
    Codes: `OM_OK=0`, `OM_ERR_INVALID_ARG=1`, `OM_ERR_INVALID_STATE=2`, `OM_ERR_VERIFY=3`, `OM_ERR_IO=4`, `OM_ERR_UNSUPPORTED=5`, `OM_ERR_INTERNAL=6`; events `OM_EVENT_READY=1`, `OM_EVENT_FOREGROUND=2`, `OM_EVENT_BACKGROUND=3`, `OM_EVENT_DESTROYED=4`, `OM_EVENT_ERROR=5`, `OM_EVENT_FRAME=6` (message = one StructuredChannel JSON down-frame).
    Ownership and threading: every `const char*` input is borrowed only for the call and copied by the core; `message` in the callback is borrowed until the callback returns; `data_dir` is required non-empty and must be an existing app-private directory; `native_view` and `user_data` are host-owned and never freed by the core; `struct_size` must equal `sizeof(OmAbiConfig)` for v1 (`OM_ERR_INVALID_ARG` otherwise); commands on one handle are serialized by the caller, callbacks may run on a core thread and must be marshaled by glue; a destroyed handle must never be used again.
    Host-to-core event dispatch (D40, supplement to D39 card 3): `om_container_post_event(container, event_json)` accepts one validated StructuredChannel JSON up-event, returns named ABI error codes for invalid argument/handle/JSON/schema/state, and is the only host-to-core event entry. It closes expert-panel conflict C1 without adding any other capability export.
  - Android demo host application id `dev.omnilet.demo`, minSdk 26, targetSdk 35, ABI `x86_64`; `ContainerView` (Java `FrameLayout` hosting the system `WebView` and JS bridge) is the only embedding form; `MainActivity` forwards `onStart/onResume/onPause/onStop/onDestroy`; a debug-only signed package comes from APK assets, is extracted under `data_dir`, and is verified by the shared core before opening (path traversal/symlink checks reuse the existing sandbox rules); `MainActivity` logs lifecycle markers as `OmniLetDemo I`. Debug builds enable WebView remote debugging only for E2E; release builds keep `setWebContentsDebuggingEnabled(false)`.
  - JNI exports only: `Java_dev_omnilet_demo_OmniLetJni_nativeAbiVersion`, `nativeCreate`, `nativeDestroy`, `nativeAttachView`, `nativeDetachView`, `nativeOpen`, `nativeForeground`, `nativeBackground`, `nativeSetEventCallback`, `nativePostEvent` (D40 host-to-core event bridge); Java holds a global ref as opaque view handle; JNI glue never contains verification/storage/update logic.
  - Android host implementation (Java-only, no AndroidX): `ContainerView` is a `FrameLayout` hosting the system `WebView`; `WebViewClient.shouldInterceptRequest` serves only the virtual `https://appassets.androidplatform.net/` origin from the canonical verified `packageRoot` (path-prefix traversal check, no file/content URL access); `OM_EVENT_READY` carries JSON `{"packageRoot":"<abs verified dir>","entry":"index.html"}`; `onPageFinished` injects the minimal `assets/omnilet-bridge.js`; `window.OmniLetBridge.postEvent(json)` forwards to `om_container_post_event` (D40); `OM_EVENT_FRAME` is delivered to `window.__omniletOnFrame` (full TS view-runtime wiring is Task 4.4). Core capability requests keep routing through the shared permission/sandbox lane (no bypass).
  - `android_emulator.py build` runs pinned Gradle `:app:assembleDebug` and returns the APK; `deploy` installs it via adb.

**Steps:**
- [x] **Step 1 (RED)**: Add Rust ABI tests: `om_abi_version() == 1`; null config/out/container/package fails `INVALID_ARG`; wrong `struct_size` and empty `data_dir` fail `INVALID_ARG`; path traversal/symlink package data is rejected; create -> attach -> open invalid package -> `OM_ERR_VERIFY` + `OM_EVENT_ERROR`; open signed fixture -> `OM_EVENT_READY` with packageRoot; `om_container_post_event` accepts a valid up-event and rejects malformed JSON/schema with named errors; foreground/background produce ordered events; destroy detaches and frees; callback never frees host `native_view`; header symbol test via `check_abi_header.sh` compiles a tiny C caller and rejects extra exports; Android build/existence test fails before `mobile/android` and JNI crate exist.
- [x] **Step 2 (GREEN)**: Extract the shared container core library, implement ABI v1 and JNI glue, create Gradle demo app and View host, generate/verify header, wire provider build/deploy; keep all files under 800 lines and no `unwrap()` outside tests.
- [x] **Step 3**: Run `pixi run cargo test --workspace`, `pixi run cargo clippy --workspace --all-targets -- -D warnings`, `scripts/check_abi_header.sh`, and provider build/installed smoke on the AVD; record `docs/plans/mvp-roadmap/evidence/phase4/task-4.2.log` (blocked if Task 4.1 prerequisite is absent).

## Task 4.3: Engine abstraction, Android V8 backend, and rquickjs lite demo

**Files:**
- Modify: `crates/omnilet-jsengine/src/lib.rs`, `crates/omnilet-jsengine/Cargo.toml`; create `crates/omnilet-jsengine/src/{engine.rs,rquickjs_backend.rs}`; keep existing rquickjs tests passing.
- Modify: `crates/omnilet-abi/src/lib.rs` (compile-time engine factory selection and `om_container_open` executes the verified bundle `app.js` in that engine, emitting `OM_EVENT_READY` after engine boot; channel/worker wiring follows in Task 4.4).
- Create: `crates/omnilet-jsengine-v8/Cargo.toml`, `crates/omnilet-jsengine-v8/src/lib.rs`, `crates/omnilet-jsengine-v8/tests/v8_basic.rs`; pin the `v8` crate (rusty_v8) to a version compatible with the locked pixi Rust toolchain (`pixi.toml`: `>=1.97,<1.98`; verify with `pixi run rustc --version`) and record the exact locked version in evidence.
- Create: `scripts/testlab/fixtures/engine_matrix/business_api.js`, `scripts/testlab/fixtures/engine_matrix/expected.json`, `scripts/testlab/scenarios/mobile_lite.json`.
- Modify: `crates/omnilet-abi/Cargo.toml` feature wiring (`v8` optional; Android standard default V8, lite feature rquickjs), `crates/omnilet-android-jni/Cargo.toml`, `mobile/android/app/build.gradle.kts` product flavors `standard` and `lite`, `scripts/testlab/providers/android_emulator.py` variant support; evidence `docs/plans/mvp-roadmap/evidence/phase4/task-4.3.log`.

**Interfaces:**
- Consumes: Task 4.2 shared core/ABI/JNI/host; existing storage bridge contract.
- Produces:
  - `ScriptEngine` trait:
    ```rust
    pub trait ScriptEngine: Send {
        fn eval(&mut self, script: &str) -> Result<(), JsEngineError>;
        fn eval_to_string(&mut self, script: &str) -> Result<String, JsEngineError>;
    }
    pub trait ScriptEngineFactory: Send + Sync {
        fn create(&self, storage_tx: Sender<StorageRequest>) -> Result<Box<dyn ScriptEngine>, JsEngineError>;
    }
    ```
    `RquickJsEngine`/`RquickJsFactory` wrap existing behavior; `V8Engine`/`V8Factory` provide the Android standard engine; engine factory selection is compile-time (no runtime engine switching, D5).
  - Shared fixture `business_api.js` returns canonical JSON `{"counter":2,"echo":"ok","storage":"v"}` (storage via injected `storageGet`/`storageSet` bridge); `expected.json` holds that exact canonical string.
  - Android `standard` flavor links V8; `lite` flavor links rquickjs. `mobile_lite` scenario builds/launches the lite APK and asserts the demo marker `lite-engine=ok` from a real JS evaluation; if the rquickjs Android target cannot build/run, the provider returns blocked/non-zero and records the blocker (never claims a lite demo).
  - V8 prebuilt archive absence/unsupported target returns blocked/non-zero with named reason `V8_PREBUILT_UNAVAILABLE` instead of falling back to rquickjs on the standard flavor.

**Steps:**
- [x] **Step 1 (RED)**: Add trait tests for rquickjs factory and shared fixture equality; add V8 tests/fixture that fail while the V8 backend is missing; add provider test asserting standard flavor selects V8 and lite selects rquickjs; add a planted missing-engine case returning blocked.
- [x] **Step 2 (GREEN)**: Refactor engine trait/rquickjs backend, implement V8 backend and storage bridge, wire Cargo features/flavors, add fixture/expected JSON and lite scenario; if V8 prebuilt cannot be provisioned, stop with named blocked evidence rather than claiming Android standard.
- [x] **Step 3**: Run host `pixi run cargo test -p omnilet-jsengine -p omnilet-jsengine-v8`, `pixi run rustc --version`, Android `standard` build/launch smoke on AVD, and `mobile_lite` scenario on AVD; record results and the pinned `v8` version in `docs/plans/mvp-roadmap/evidence/phase4/task-4.3.log`.

## Task 4.4: Dual channels, unified setData, and Worker L1/L2 contract

**Files:**
- Create: `crates/omnilet-channel/src/{ring.rs,set_data.rs}`; modify `crates/omnilet-channel/src/lib.rs` and `crates/omnilet-channel/src/structured.rs` (created Task 4.2); modify `crates/omnilet-patch/src/lib.rs` (add `apply_patch` helper) and add `crates/omnilet-patch/src/vtree.rs` (`diff_vtree`).
- Modify: `crates/omnilet-abi/src/lib.rs`, `crates/omnilet-android-jni/src/lib.rs`, `mobile/android/app/src/main/java/dev/omnilet/demo/ContainerView.java` (inject built view runtime, route frames/events); create `runtime/tsconfig.json`, `runtime/src/channel.ts`, `runtime/src/channel.test.ts`; modify `runtime/package.json` (add `"build": "tsc -p tsconfig.json"`, `"typescript": "5.9.3"` devDependency matching console/compiler pins, build outputs `runtime/dist/omnilet-runtime.js`); modify `mobile/android/app/build.gradle.kts` to copy the built runtime into APK assets.
- Create: `scripts/testlab/fixtures/engine_matrix/worker_l1.js` and `expected_worker.json` (`{"sum":3}`).
- Create: `crates/omnilet-worker/Cargo.toml`, `crates/omnilet-worker/src/lib.rs`, `crates/omnilet-worker/tests/worker_contract.rs`.
- Create: `docs/modules/channels-workers.md`, update `docs/modules/README.md`; evidence `docs/plans/mvp-roadmap/evidence/phase4/task-4.4.log`.

**Interfaces:**
- Consumes: `omnilet-patch` `Patch/Op`; `omnilet-channel` `DownFrame/UpEvent/Downstream/Upstream`; Task 4.3 `ScriptEngineFactory`.
- Produces:
  - `StructuredChannel` (created in Task 4.2, consumed here for semantic equality): JSON envelope encode/decode for `DownFrame`/`UpEvent` (`{"seq":u64,"patch":{"schemaVersion":1,"ops":[...]}}`, `{"viewSeq":u64,"kind":"tap|touchMove|input","target":"..."}`), named `ChannelError` for bad JSON/version/path; exact methods `encode_down(&DownFrame)->Result<String,ChannelError>`, `decode_down(&str)->Result<DownFrame,ChannelError>`, `encode_up(&UpEvent)->Result<String,ChannelError>`, `decode_up(&str)->Result<UpEvent,ChannelError>`, implementing/adapting `Downstream`/`Upstream`.
  - `SharedRingBuffer` (D43 P4-D2): fixed 64 KiB instruction-zone layout (header: `magic[4]="OMRB"`, `version u32 LE=1`, `capacity u32 LE`, `head u64 LE`, `tail u64 LE`, `seq u64 LE`, reserved to 64 bytes; frames length-prefixed with `seq u64 LE` + payload), `new(capacity_bytes) -> Result<Self, RingError>`, `push_frame(&mut self, &DownFrame) -> Result<(), RingError>`, `pop_frame(&mut self) -> Result<Option<DownFrame>, RingError>`, in-memory single-producer/single-consumer; named errors `RING_FULL`, `RING_CORRUPT`, `RING_VERSION_MISMATCH`; data zone reserved per D5 addendum 3. No runtime capacity negotiation or OS shared-memory layer in Phase 4. `diff_vtree(previous:&Value,next:&Value)->Patch` and `apply_patch(doc:&Value,patch:&Patch)->Result<Value,PatchError>` have matching semantics across both envelopes.
  - Unified `set_data<D: Downstream + ?Sized>(sink: &mut D, path: &str, value: serde_json::Value) -> Result<(), PatchError>` and `flush_frames<D: Downstream + ?Sized>(sink: &mut D) -> Vec<DownFrame>`; `runtime/src/channel.ts` exposes `setData(path,value,seq)` / `applyFrame(state,frame)` (immutable apply, schema version fail-closed, RFC6901 path checks).
  - `crates/omnilet-worker` (D43 P4-D3): `WorkerCapability { L1Compute, L2VtreeDiff }`, `create_worker(factory: Arc<dyn ScriptEngineFactory>, code: &str, capability: WorkerCapability) -> Result<WorkerHandle, WorkerError>`, `WorkerHandle::{post_message, recv_timeout, shutdown}`; L1 runs on a dedicated host thread and calls `factory.create(...)` inside that thread (engines are never sent between threads; spawn failure returns `WORKER_SPAWN_FAILED`), with a fresh engine instance/context per worker from the factory, no host storage/capability access (`WORKER_CAPABILITY_DENIED` on overreach), bounded message queue/backpressure, shutdown joins and rejects new messages, and runs `worker_l1.js` to `{"sum":3}`; no per-worker OS process isolation in Phase 4; L2 holds a read-only tree snapshot, calls `diff_vtree`, emits `Patch` through the existing dual channels, main thread remains the sole writer; L3 has no code/API and is documented as architecture-reserved. `omnilet-abi` wires the selected `ScriptEngine` to `om_container_open` (executes bundle `app.js`, injects `omnilet.setData`/`omnilet.createWorker`), sends down-frames via `OM_EVENT_FRAME`, and accepts up-events via `om_container_post_event` (D40); test-double view consumers cover HMI non-pixel mode.

**Steps:**
- [x] **Step 1 (RED)**: Add tests: JSON encode/decode roundtrip and bad-input errors; ring buffer wrap-around, ordering, corruption/overflow; semantic equality applying identical frames through both envelopes and TS `runtime` test-double consumer; `set_data` through both channel types yields same patch; L2 diff applies to identical final tree in both modes; L1 compute runs fixture with no host access and overreach returns `WORKER_CAPABILITY_DENIED`; L3 absent from exported API/header.
- [x] **Step 2 (GREEN)**: Implement channel envelopes, ring buffer, unified setData, TS runtime helper, patch apply/vtree diff, worker host contract; document channel/worker rules in `docs/modules/channels-workers.md`; keep files under 800 lines and no `unwrap()` outside tests.
- [x] **Step 3**: Run `pixi run cargo test --workspace`, `pixi run pnpm -r test`, and clippy; record evidence in `docs/plans/mvp-roadmap/evidence/phase4/task-4.4.log`.

## Task 4.5: Android emulator E2E and `test-e2e-mobile` alias

**Files:**
- Create: `scripts/testlab/scenarios/mobile_android.json`, `scripts/testlab/mobile_e2e.py`, `scripts/test_testlab_mobile.py`.
- Modify: `scripts/testlab/providers/android_emulator.py`, `scripts/testlab/testlab.py`, `pixi.toml`, `scripts/test_pixi_tasks.py`; create fixture assets flow for signed package.
- Reuse `scripts/testlab/cdp.py` over `adb forward tcp:<port> localabstract:webview_devtools_remote_<pid>` (debug-only WebView debugging) for DOM text/state/tap/storage assertions; use adb screencap/logcat for screenshots and lifecycle markers; evidence `docs/plans/mvp-roadmap/evidence/phase4/e2e/android/{report.json,logcat.txt,screenshots/}`.

**Interfaces:**
- Consumes: Task 4.1 provider/AVD; Task 4.2 APK/JNI/View host; Task 4.3 V8 standard flavor; Task 4.4 channels/worker; compiler fixture `compiler/tests/fixtures/counter` compiled/signed with dev-1 test key.
- Produces:
  - `pixi run test-e2e-mobile --platform android` -> `python3 scripts/testlab/mobile_e2e.py --platform android` -> `testlab run --provider android-emulator --scenario mobile-android`; `--platform ios` returns blocked JSON exit 3 until Task 4.6 provider/resource exists; unknown/missing platform returns blocked exit 3.
  - Scenario steps on a real headless AVD: build signed package, build/install APK, launch `dev.omnilet.demo/.MainActivity`, wait for `OM_EVENT_READY` and page text/state (`probe=0`), tap via CDP `#app button`, assert state (`probe=1`), write/read storage through the bridge and assert persistence across background/foreground, assert background/foreground/destroy lifecycle markers in logcat, and assert the Worker L1 demo marker; collect logcat and screenshots under `evidence/phase4/e2e/android/`.
  - Report JSON records provider `android-emulator`, AVD/system-image identity, APK sha256, package manifest sha256, each step pass/fail, and `status: "passed"|"failed"|"blocked"`; missing emulator/license/AVD returns blocked exit 3 and never passes.
  - T4 real-device sampling is recorded as pending (not ticked) in evidence.

**Steps:**
- [x] **Step 1 (RED)**: Add tests asserting `test-e2e-mobile` exists, android scenario fails before provider/host/alias wiring, ios/none return blocked non-zero, and a missing-adb or missing-license case returns `status: "blocked"` exit 3; add scenario assertion failures for wrong state/tap/storage/lifecycle.
- [x] **Step 2 (GREEN)**: Implement `mobile_e2e.py`, provider build/deploy/run/input/logcat/screenshot/reset, scenario and probe markers; wire `pixi.toml` aliases and planted-red existence test; keep the provider split small if it approaches 800 lines.
- [x] **Step 3**: Run `pixi run test-e2e-mobile --platform android`, `pixi run test-e2e-mobile --platform ios` (expected blocked on this host), and `pixi run ci-all`; record evidence in `docs/plans/mvp-roadmap/evidence/phase4/task-4.5.log`.

## Task 4.6: iOS embedding, JSC glue, and TL-3 apple provider (macOS-gated)

**Files:**
- Create: `mobile/ios/OmniLetDemo.xcodeproj/project.pbxproj` and `mobile/ios/OmniLetDemo/{AppDelegate.swift,ViewController.swift,ContainerView.swift,OmniLetContainer.h,OmniLetGlue.mm}`; create `crates/omnilet-jsengine-jsc/Cargo.toml`, `src/lib.rs`, `src/jsc_glue.mm`, `build.rs` implementing the D5 Objective-C++ JSC glue over the C ABI (compiled only on `target_os="macos"`; non-macOS returns `JSC_REQUIRES_MACOS` blocked), with engine-essential execute/inject/callback surface only and no duplicated container logic.
- Create: `scripts/testlab/providers/apple.py` (`apple-local`/`apple-remote` doctor/build/run/screenshot/log/reset), `scripts/testlab/scenarios/mobile_ios.json`, `scripts/test_testlab_apple.py`.
- Modify: `scripts/testlab/testlab.py`, `scripts/testlab/mobile_e2e.py`, `crates/omnilet-android-jni`-independent shared ABI wiring as needed; evidence `docs/plans/mvp-roadmap/evidence/phase4/task-4.6.log`.

**Interfaces:**
- Consumes: Task 4.2 minimal C ABI v1 and shared container core; Task 4.3 engine trait/business fixture; Task 4.4 channels/worker; Task 4.5 mobile scenario contract.
- Produces:
  - iOS demo app with `ContainerView` (`UIView` hosting `WKWebView` + JS bridge) hosted by `ViewController` (`UIViewController`), Swift/Objective-C++ glue over C ABI, JavaScriptCore engine backend implementing `ScriptEngineFactory`; same package verification/storage/lifecycle semantics as Android.
  - `apple-local` provider requires Darwin with Xcode/`simctl`; `apple-remote` requires configured SSH Mac host (`OMNILET_MAC_HOST`) and same scenario contract; on non-Darwin or unconfigured runner doctor returns `not-applicable`/`not-configured`, task returns JSON blocked non-zero, no Linux-VM macOS path.
  - `mobile-ios` scenario: build host with `xcodebuild`, boot simulator, install/launch app, open signed package, assert page text/state, tap, storage, lifecycle, capture screenshot/log; blocked on this Linux host with explicit reason.

**Steps:**
- [ ] **Step 1 (RED)**: Add provider tests: Linux doctor reports apple-local not-applicable and apple-remote not-configured; reuse Task 4.5's `test-e2e-mobile --platform ios` blocked JSON exit 3 contract without duplicating its assertions; when a Mac provider is present, scenario asserts iOS fixture output matches shared business fixture; iOS host unit/smoke test fails before files exist.
- [ ] **Step 2 (GREEN)**: Add iOS demo host, WKWebView/JSC glue over the same C ABI, apple provider and mobile-ios scenario; keep Objective-C++ glue thin and engine-essential only (D5 exception).
- [ ] **Step 3**: On a real macOS resource only: run `pixi run test-e2e-mobile --platform ios`, collect evidence, record T4 real-device sampling as pending. On this host without macOS resource: record blocked status and do not tick the D44 blocked set (B1/B2/B4/F2/R1 and iOS boxes); if blocked, continue to Task 4.7 for Android/contract evidence and explicit blocked record.

## Task 4.7: R1 engine consistency, F2 mapping, and Phase 4 closeout

**Files:**
- Create: `crates/omnilet-engine-runner/Cargo.toml`, `crates/omnilet-engine-runner/src/main.rs`, `scripts/engine_consistency.py`, `scripts/test_engine_consistency.py`; modify `crates/omnilet-jsengine`/`-v8`/`-jsc` feature wiring, `pixi.toml` (add `engine-consistency = "python3 scripts/engine_consistency.py"`), `scripts/test_pixi_tasks.py` (existence test), `docs/modules/README.md` (add mobile.md row).
- Create/Modify: `docs/modules/mobile.md` (embedding/C ABI/known limits), `crates/omnilet-container/SDD.md` (CEF-20 mobile bridge note if applicable), `docs/plans/README.md`, `.agents/memorys/status.md`, `.agents/memorys/decisions.md` only if a new ruling is required; evidence `docs/plans/mvp-roadmap/evidence/phase4/r1/`, `task-4.7.log`.

**Interfaces:**
- Consumes: Task 4.3 shared fixture/backends; Task 4.6 JSC backend/provider when available; existing permission three-tier matrix evidence: Rust unit tests in `crates/omnilet-container/src/permission.rs` (`pixi run cargo test -p omnilet-container permission`) and Phase 2 testlab permissions scenario (`pixi run testlab run --provider linux-host --scenario permissions`); `pixi run test-int` runs compiler integration tests only and does not cover permissions/R2.
- Produces:
  - `omnilet-engine-runner --engine <rquickjs|v8|jsc> --script <path>` prints the canonical JSON result; unavailable engine returns blocked/non-zero with named reason (`ENGINE_UNAVAILABLE`/`JSC_REQUIRES_MACOS`).
  - `scripts/engine_consistency.py`: runs `business_api.js` and `worker_l1.js` through every required engine and compares canonical outputs; `--planted-bad` injects a known divergent output and must exit non-zero; R1 evidence requires rquickjs + V8 + JSC all equal (full green only when Task 4.6 is verified; otherwise records JSC blocked and R1 open).
  - F2 evidence mapping: existing permission three-tier matrix (`pixi run cargo test -p omnilet-container permission` + `pixi run testlab run --provider linux-host --scenario permissions`) + Worker contract tests (`pixi run cargo test -p omnilet-worker`) + R1 green; F2 ticks only when all three are evidenced green; mobile bridge tests assert capability calls still route through the shared permission/sandbox lane (no bypass).
  - Closeout (D44): update checklist B1-B4 and F2 only for criteria fully evidenced; any iOS-dependent/unverified entry remains open with blocked note; Phase 4 may close/archive with iOS-dependent items explicitly blocked/unverified after Android/contracts/Worker/Android E2E evidence is complete, but B1/B2/B4/F2/R1 and iOS boxes stay unchecked and `accept-mvp` stays non-zero until real Mac re-verification; update roadmap/status/modules, move plan to `docs/plans/_archive/mvp-phase4/PLAN.md` only after the delivery record lists every blocked/unverified item and reason; evidence stays under `docs/plans/mvp-roadmap/evidence/phase4/` (no second move).

**Steps:**
- [x] **Step 1 (RED)**: Add engine consistency tests: three-engine diff empty on fixture; planted-bad probe exits non-zero; missing engine returns blocked; F2 test fails while Worker/R1 evidence files are absent.
- [x] **Step 2 (GREEN)**: Implement engine runner, consistency script, F2 mapping/check, module docs and checklist updates; keep all files under 800 lines.
- [x] **Step 3**: Run `pixi run ci-all`, `pixi run cargo test -p omnilet-container permission`, `pixi run testlab run --provider linux-host --scenario permissions`, `pixi run cargo test -p omnilet-worker`, engine consistency/planted-bad, `pixi run test-int` (compiler integration tests only; does not cover permission/R2 evidence), and applicable Android/iOS E2E commands; record `task-4.7.log` and closeout record with explicit verified/blocked status.

## Phase 4 Acceptance

```bash
pixi run ci-all
pixi run test-int
pixi run test-e2e-mobile --platform android
pixi run test-e2e-mobile --platform ios   # blocked non-zero on this host; macOS runner only for pass
pixi run engine-consistency               # created by Task 4.7; JSC green only on macOS
```

Exit criteria: D39 cards 1-4 each map to passing tests/evidence; Task 4a Android emulator E2E green with real APK/WebView/signed package and T4 real-device pending; TL-1 provider proven with human license record; C ABI v1 header limited to D39 surface plus D40 post_event; L1 Worker tested on available engines/platforms, L2 contract green across both envelopes, L3 doc-only; B1-B4/F2 updated only where fully evidenced; iOS explicitly verified on macOS or recorded blocked/unverified with no Linux-VM macOS claim; D44 permits archival with explicit blocked/unverified iOS items while those checkboxes stay unchecked and `accept-mvp` stays non-zero; every new alias has a planted-red proof; docs/roadmap/status synchronized.

## Expert panel review record (2026-12-17)

- **Artifact**: this PLAN.md. **Track**: sequential (host has no `team_create`); **Lineup**: 5 roles (Deep tier) — Correctness officer, Evidence officer, Contract/API officer, Security officer, Consistency-and-freshness officer. **Acceptance criteria**: D39 cards 1-4 mapped to testable tasks; every task has a fail-first test and exact interface; no fake pass/blocked contract violations; docs/gates/evidence paths consistent with the repo.
- **Independent verdicts (locked before merge)**: Correctness fail (no engine/channel/worker wiring into the ABI container; no host-to-core uplink in the ABI list); Evidence fail (license digest covered only one file; cbindgen route undecided; `engine-consistency` alias not explicitly created; self-review blank); Contract/API fail (D39 card-3 enumeration has no host-to-core event function for B3; string/timer/ownership rules and ring API pins missing); Security pass-with-conditions (debug WebView remote debugging needed a release guard; bridge/permission/sandbox trust path pinning); Consistency pass-with-conditions (create/modify paths, exact JSC crate path, vague `only if needed` steps, duplicate evidence path wording).
- **Fixes landed in the plan**: Task 4.2 now pins `cbindgen 0.29.4` regeneration/check scripts, explicit pointer/lifetime/thread rules, `OM_EVENT_READY` packageRoot + WebViewAssetLoader + debug-only remote debugging, sandbox/permission path, path-traversal tests; Task 4.1 hashes all SDK license files; Task 4.3 create/modify split corrected; Task 4.4 pins channel/ring/patch/worker APIs, adds `worker_l1.js` fixture and ABI engine/channel/worker wiring; Task 4.5 uses CDP over adb forward and exit 3 blocked contract; Task 4.6 pins `crates/omnilet-jsengine-jsc` with macOS-only guard; Task 4.7 adds explicit `engine-consistency` alias, module README update and F2 permission-lane evidence.
- **Conflict resolved**: C1 (D39 card 3 had no host-to-core event export while B3 needs WebView events) was walked one by one and ruled A as D40 (2026-12-17); the minimal `om_container_post_event` export is now in this plan. No open panel conflicts remain; execution still waits for the user to open the Phase 4 gate.

## Expert panel re-review record (2026-12-17, after D40/D41/D43)

- **Artifact**: this PLAN.md (post-D43). **Track**: sequential; **Lineup**: 5 roles (Correctness, Evidence, Contract/API, Security, Consistency-and-freshness). **Acceptance criteria**: all 3 engine/ABI/channel/worker wiring paths closed with named files; every dependency published before consumed; commands exist or are created with existence tests; honest blocked/verification semantics; docs/authority consistent.
- **Independent verdicts (locked before merge)**: Correctness fail (Task 4.2/4.4 dependency cycle: 4.2 needed StructuredChannel/runtime from 4.4 while 4.4 consumes 4.2 ABI; Task 4.4 omitted modify entries for ABI/JNI/Android host; Task 4.3 omitted ABI engine-selection wiring; provider capabilities declared before implementation); Evidence fail (Task 4.7 claimed `pixi run test-int` covers permission matrix and R2, but that task runs compiler integration tests only; closeout said move evidence to a path that is already its home; header authority stale at roadmap rev 7); Contract/API fail (Worker factory thread-creation point not pinned; runtime TS-to-WebView build/copy/injection path missing); Security pass-with-conditions (no new boundary regression; debug/diagnostic and permission/sandbox guards already pinned); Consistency fail (header stale, duplicate evidence-move wording, update vs create mismatch).
- **Fixes landed**: header updated to roadmap rev 11 / D39-D43; Task 4.1 provider capabilities narrowed to boot smoke (`run, screenshot, device-log, reset`) with build/deploy added in Task 4.2; `StructuredChannel` JSON envelope + minimal Android bridge asset moved to Task 4.2 and full TS runtime/bundle injection (`runtime/dist/omnilet-runtime.js`, Gradle asset copy, `ContainerView` injection) assigned to Task 4.4; Task 4.3 ABI engine selection/open execution pinned; Task 4.4 adds ABI/JNI/Android modification entries and worker-thread factory creation/`WORKER_SPAWN_FAILED`; Task 4.7 uses the real permission commands and keeps evidence at `docs/plans/mvp-roadmap/evidence/phase4/`.
- **Conflicts**: none. Execution gate remains closed until explicit user go. Cross-plan observation: the Phase 5 plan has the same stale `test-int` R2 assumption; fix it in the Phase 5 plan before Phase 5 execution.
- **Post-D44 re-check (2026-12-17)**: D44 is incorporated in Rulings, Task 4.7 closeout, exit criteria and roadmap rev 12; header authority updated to rev 12 / D39-D44; duplicate Task 4.4 runtime file line removed and runtime TypeScript pin/build script pinned to workspace `typescript 5.9.3`; `plans/README.md` rows refreshed. Permission commands were executed and passed (container permission tests 6/6; testlab `permissions` scenario status passed). No open conflict; no plan execution started.

## Self-review (writing-plans)

- [x] Every D39 card maps to a task: card 1 -> Tasks 4.3/4.4/4.7, card 2 -> Tasks 4.2/4.6, card 3 -> Task 4.2/4.6, card 4 -> Tasks 4.1/4.5/4.6/4.7; roadmap Phase 4 Tasks 4.0-4b covered.
- [x] Every task has a fail-first test step; verification commands are existing tasks or new aliases created by the owning task with an existence test (`test-e2e-mobile` by 4.5, `engine-consistency` by 4.7).
- [x] Produces names are consumed by later tasks (provider -> host/E2E; ABI/core -> JNI/iOS; engine trait -> worker/R1; channel/worker -> E2E/R1).
- [x] No placeholder steps; Global Constraints carry D39/D40/D5/D15/C2/C4 exact values; Review Focus lines pinned to owning tests. Expert-panel conflict C1 was resolved by D40 and reflected in the ABI block, tests and channel wiring.

## Delivery record (2026-12-18, D44)

Verified with tracked evidence under `docs/plans/mvp-roadmap/evidence/phase4/`:

- **Task 4.7 tooling**: `crates/omnilet-engine-runner` (`--engine <rquickjs|v8|jsc> --script <path>`), `scripts/engine_consistency.py` (`pixi run engine-consistency`), `scripts/test_engine_consistency.py`, and frozen F2 mapping (`scripts/f2_mapping.py`). `pixi run engine-consistency` runs rquickjs and V8 to equal expected canonical JSON on both shared fixtures; JSC returns blocked `JSC_REQUIRES_MACOS`, so the command exits 3 with `status: blocked`, `r1: open`; `--planted-bad` exits 1 with `status: fail` and a non-empty diff. Evidence: `r1/r1.json`, `r1/planted-bad.json`, `r1/engine-consistency.log`, `r1/planted-bad.log`.
- **F2 evidence map**: permission unit `cargo test -p omnilet-container permission` (6 passed), testlab `permissions` scenario (4/4 cases passed), Worker contract `cargo test -p omnilet-worker` (7 passed), and R1 (open due JSC blocked). Evidence: `f2/permissions-unit.log`, `f2/permissions/report.json`, `f2/worker.log`, `f2/mapping.json`, `r1/r1.json`; `scripts/f2_mapping.py` reports `f2: open` and exits 3.
- **Gates and regression**: `pixi run cargo test --workspace` rc=0; `pixi run cargo clippy --workspace --all-targets -- -D warnings` rc=0; `pixi run test-int` rc=0 (24 tests, compiler integration only); `pixi run test-e2e-mobile --platform android` rc=0 (21/21 steps, lite/rquickjs on AVD, APK/manifest hashes in `e2e/android/report.json`); `pixi run test-e2e-mobile --platform ios` rc=3 blocked `APPLE_PROVIDER_UNAVAILABLE`; `pixi run ci-all` 0 red / 23 check tasks.
- **Module docs**: `docs/modules/mobile.md` added and indexed in `docs/modules/README.md`; SDD CEF-20 records the mobile bridge/storage lane and engine runner status.
- **Checklist (D44)**: B3 ticked (dual channel + unified setData evidenced by Task 4.4 and Android E2E frames); B1, B2, B4, F2, R1 and all iOS checkboxes remain unchecked with blocked notes below. B0 remains open (desktop dev shell item is outside Task 4.7; not claimed). `accept-mvp` remains non-zero (Task B3 will own the alias in Phase 5).

### Blocked / unverified (D44 blocked set and related)

- **B1 (iOS + Android SDK embedding)**: Android embedding/open/foreground-background/destroy verified on AVD lite; iOS demo app is blocked (no real Mac/cloud Mac resource, Task 4.6 blocked). Checkbox stays unchecked.
- **B2 (engine matrix)**: host rquickjs + V8 parity verified; Android standard V8 is blocked `V8_PREBUILT_UNAVAILABLE` (no Android prebuilt in pinned v8 158.1.0); Android lite/rquickjs demo and E2E verified; iOS JSC is blocked. Checkbox stays unchecked.
- **B4 (Worker three-tier)**: L1/L2 contract evidence is green on available engines (Task 4.4; Android E2E worker_l1 marker); full platform matrix requires V8 Android + JSC iOS and stays blocked per D44. Checkbox stays unchecked.
- **F2**: permissions + Worker evidence green, R1 open because JSC is blocked (`JSC_REQUIRES_MACOS`); stays unchecked.
- **R1**: three-engine diff is empty for rquickjs/V8; JSC missing so full three-engine green is not claimed; planted-bad probe proves the gate bites. Open until macOS re-verification.
- **Task 4.6 / TL-3 / iOS checkboxes**: blocked `APPLE_PROVIDER_UNAVAILABLE`; no Linux-VM macOS path used; no iOS step ticked.
- **T4 real-device sampling**: pending; AVD is T3-sim reference only.
- **Android standard V8**: blocked `V8_PREBUILT_UNAVAILABLE`; requires a provisioned Android V8 prebuilt or source build before standard E2E.
- **libclang18 for lite Android build**: host `.tools/libclang` is still local/gitignored, not yet provisioned by `provision_android.sh`; missing host libclang yields blocked `RQUICKJS_ANDROID_BUILD_FAILED`.
