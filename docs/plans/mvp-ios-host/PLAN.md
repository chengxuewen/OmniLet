# MVP iOS Host, JSC Glue, and TL-3 Apple Provider Implementation Plan

> Status: ▶ active | opened 2026-12-24 | execution gate: **OPENED** by user (explicit start instruction, 2026-12-24) | Tasks 0-7 delivered and Task 8 evidence/docs landed on macOS 2026-12-24; Linux `pixi run ci-all` and `release-gate --evidence` re-verification pending before archive.
> Goal: unblock MVP acceptance entries B1/B2/B4 by embedding omnilet-abi in an iOS demo host with Apple JavaScriptCore on a real MacBook simulator, wiring the `apple-local` TL-3 provider and `mobile-ios` scenario, and letting the release gate accept validated cross-host suite evidence.
> Attachments: none — PLAN.md only. Program authority: `docs/plans/mvp-roadmap/PLAN.md`; original task authority: archived `mvp-phase4` Task 4.6 and `mvp-long-range` Task C2, reopened as a new round by D52.
> Rulings: D52 cards 1-5 (2026-12-24, user-adjudicated one by one, all A); D53 follow-up cards 1-4 (2026-12-24, user-adjudicated one by one, all A); D54 re-review cards 1-2 (2026-12-24, user-adjudicated one by one, all A); anchors D3, D11, D28, D33/C4, D39 card 3, D40, D41 T2, D44, D49, D50.
> Panel review: 2026-12-24, 5-role sequential Deep review; 12 findings (1 CRITICAL / 4 HIGH / 4 MEDIUM / 3 LOW); fixes folded in and four follow-up cards adjudicated as D53; targeted re-review closed 12/12 with two residual cards adjudicated as D54.

## Baseline (2026-12-24)

- Host MacBook: x86_64 macOS, Xcode 26.5 (17F42), iPhoneSimulator SDK 26.5, available iOS 18.0/18.1/18.3 simulator runtimes, `cargo`/`rustc` 1.96.1 with only `x86_64-apple-darwin`, node 26.0.0, pnpm 11.24.0, system python3 3.8.19 (use a 3.10+ interpreter for repo scripts), no `node_modules`, no `.pixi`.
- Repo: clean tree at `212f62f`; `pixi.toml:6` declares `platforms = ["linux-64"]` only; `MobileE2e --platform ios` returns blocked `APPLE_PROVIDER_UNAVAILABLE` (`scripts/testlab/mobile_e2e.py:86-89`).
- Open MVP entries: A1 record-only pass, B1/B2/B4 blocked by iOS only; `accept-mvp` and `release-gate` return 3.

## Global Constraints

- All tracked docs and code comments are English-only (D33/C4); no circled-number glyphs (C2).
- Mac execution lane uses native host commands (D52 card 1): do not add `osx-64` to `pixi.toml`; Linux gates remain `pixi run ...`; Mac commands are plain `cargo`, `pnpm`, `python3`, `xcodebuild`, `xcrun simctl`.
- C ABI v1 in `crates/omnilet-abi/include/omnilet.h` stays frozen at ten exports (D39 card 3, D40); iOS glue is a thin platform layer like `omnilet-android-jni`.
- B2 Objective-C glue interpretation (D52 card 2): the Rust JSC C-API backend linked against Apple `JavaScriptCore.framework` plus a thin Objective-C++ host bridge counts as the iOS "OC glue bridge".
- iOS automation (D52 card 3): XCUITest performs real tap/home/activate/teardown interactions; an app-side debug-only probe reads WKWebView state and writes markers. Test hooks must not exist in release builds.
- Evidence tier (D52 card 4): iOS Simulator results recorded under `apple-local` count for B1/B2/B4; label them as simulator/T3-sim evidence; T4 real-device sampling stays pending/unverified in `docs/governance/known-risk-register.md`.
- Release gate cross-host evidence (D52 card 5; D53 card 1): local `fail` is never overridden; a local `blocked` suite may become pass only from a tracked evidence record whose suite name, exact command, passing exit status, `report_sha256`, and `run_commit` validate; the `--evidence` file itself must resolve inside the repo root and be git-tracked; `git status --porcelain` must show no changes outside `docs/` and `.agents/`; `run_commit` must equal HEAD or be an ancestor with committed changes limited to `docs/` and `.agents/` paths; absent/mismatched/invalid evidence leaves the suite blocked (rc 3).
- Task 4.6 verification equivalence (D52 card 1): the archived Task 4.6 command `pixi run test-e2e-mobile --platform ios` is satisfied on macOS by the native equivalent `python3 scripts/testlab/mobile_e2e.py --platform ios`; Task 8 records this equivalence in `docs/modules/mobile.md` and the roadmap.
- Files stay under 800 lines; evidence stays tracked under `docs/plans/mvp-roadmap/evidence/` (PIT-17); no secrets or hardcoded user paths.
- Every task follows RED -> GREEN; a check that already passes on the unmodified tree is not a test of the change.

## Review Focus

- A package path escaping the extracted root through the WKWebView custom scheme URL is requested: expect 403/404 and no file read; pinned in Task 4 (`PackageSchemeHandlerTests.testTraversalDenied`).
- An old, untracked, or code-changed Mac result is used to satisfy a Linux-blocked iOS suite: expect still blocked; pinned in Task 7 (`testExternalEvidenceRejectedWhenCodeChangedSinceRunCommit`, `testExternalEvidenceRejectsUntrackedEvidence`, `testExternalEvidenceRejectsDirtyCode`).
- The iOS app silently runs a non-JSC engine while still looking green: expect READY/report to carry `engine = "jsc"`; pinned in Task 3 (`iOSGlueTest.testReadyReportsJscEngine`) and Task 6 (`report.engine == "jsc"`).
- Storage bridge bypasses the shared permission/sandbox lane or fails persistence across background/foreground: expect fail-closed denial and persisted value through ABI storage; pinned in Task 3 and Task 6 E2E assertions.
- Debug probe or test-only toolbar/teardown leaks into a release build, or simulator evidence is described as real-device: expect compile/build flag exclusion and explicit T3-sim/T4-pending labels; pinned in Task 5 (`scripts/check_ios_release_hygiene.sh` -> `IOS_RELEASE_HYGIENE_FAILED`) and Task 8 evidence notes.

---

### Task 0: Mac lane prerequisites (no tracked code)

**Files:** none.

- [x] Confirm tools and install missing prerequisites:

```bash
rustup target add x86_64-apple-ios
pnpm install
python3 --version   # must be >= 3.10; otherwise install/use a 3.10+ interpreter
xcodebuild -version && xcrun simctl list runtimes
```

- [x] Confirm the selected simulator exists (`xcrun simctl list devices available` shows e.g. `iPhone 16` on iOS 18.3). No `pixi.toml` or `pixi.lock` change.

---

### Task 1: Apple JavaScriptCore backend and macOS engine runner

**Files:**
- Modify: `crates/omnilet-jsengine-jsc/src/lib.rs`
- Modify: `crates/omnilet-engine-runner/src/main.rs`
- Test: existing `crates/omnilet-jsengine-jsc/tests/engine.rs`

**Interfaces:**
- Consumes: `JscFactory`, `omnilet_jsengine::{ScriptEngineFactory, StorageRequest}`.
- Produces: `omnilet-jsengine-jsc` compiles and links on `target_vendor = "apple"` through `JavaScriptCore.framework`; `omnilet-engine-runner --engine jsc` available on Linux and macOS.

- [x] **Step 1: Confirm RED on macOS**

Run: `cargo test -p omnilet-jsengine-jsc`
Expected: link failure referencing `javascriptcoregtk-4.0` (the current unconditional link attribute).

- [x] **Step 2: Apply target-conditional linking in `crates/omnilet-jsengine-jsc/src/lib.rs`**

Replace the unconditional `#[link(name = "javascriptcoregtk-4.0")]` on the extern block with:
`#[cfg_attr(target_os = "linux", link(name = "javascriptcoregtk-4.0"))]`
`#[cfg_attr(target_vendor = "apple", link(name = "JavaScriptCore", kind = "framework"))]`
Keep `build.rs` Linux-only symlink setup as is (it already returns early for non-Linux).

- [x] **Step 3: Enable engine-runner JSC on macOS**

In `crates/omnilet-engine-runner/src/main.rs`, change the JSC cfg gate from `target_os = "linux"` to `any(target_os = "linux", target_os = "macos")`; leave the fallback error string `JSC_REQUIRES_MACOS` unchanged for other targets.

- [x] **Step 4: Verify GREEN on macOS**

Run: `cargo test -p omnilet-jsengine-jsc` -> 2 tests pass.
Run: `cargo run -p omnilet-engine-runner -- --engine jsc --script scripts/testlab/fixtures/engine_matrix/business_api.js` -> canonical JSON matching `crates/omnilet-engine-runner/tests/` fixture expectation, exit 0.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-jsengine-jsc/src/lib.rs crates/omnilet-engine-runner/src/main.rs
git commit -m "feat(jsengine): link JavaScriptCore framework on Apple targets"
```

---

### Task 2: `jsc` engine feature in `omnilet-abi`

**Files:**
- Modify: `crates/omnilet-abi/Cargo.toml`
- Modify: `crates/omnilet-abi/src/lib.rs`
- Test: create `crates/omnilet-abi/tests/jsc_engine.rs`

**Interfaces:**
- Consumes: `omnilet_jsengine_jsc::JscFactory` from Task 1.
- Produces: feature `jsc = ["dep:omnilet-jsengine-jsc"]`, mutually exclusive with `v8` and `lite`; `ENGINE_NAME = "jsc"`; `om_container_open` READY message carries `"engine": "jsc"`.

- [x] **Step 1: Write failing test**

Create `crates/omnilet-abi/tests/jsc_engine.rs` gated with `#[cfg(feature = "jsc")]`: copy the minimal package-writing and event-capture helper functions into this test file (do not export them from `abi_v1.rs`); test `jsc_engine_ready_reports_jsc` creates a container with a temp data dir, sets a callback collecting `(kind, message)`, attaches a non-null view pointer, opens a valid signed package, asserts `OM_OK` and that the READY message JSON contains `"engine":"jsc"`.

- [x] **Step 2: Run RED**

Run: `cargo test -p omnilet-abi --no-default-features --features jsc`
Expected: unknown feature `jsc` or missing `omnilet_jsengine_jsc`.

- [x] **Step 3: Implement feature and factory branch**

Add optional dependency `omnilet-jsengine-jsc`; add feature `jsc`; update the compile-error guard to require exactly one of `v8`, `lite`, `jsc`; set `ENGINE_NAME = "jsc"` under `all(feature = "jsc", not(any(feature = "v8", feature = "lite")))`; return `Arc::new(omnilet_jsengine_jsc::JscFactory::new())` from `engine_factory` under the same cfg.

- [x] **Step 4: Verify GREEN and cross-compile**

Run: `cargo test -p omnilet-abi --no-default-features --features jsc` -> all tests pass, including the new jsc test.
Run: `cargo build -p omnilet-abi --no-default-features --features jsc --target x86_64-apple-ios` -> exit 0.
Run: `cargo test -p omnilet-abi` (default v8) -> unchanged pass.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-abi/Cargo.toml crates/omnilet-abi/src/lib.rs crates/omnilet-abi/tests/jsc_engine.rs
git commit -m "feat(abi): add jsc engine feature for iOS hosts"
```

---

### Task 3: Thin iOS glue static library over `omnilet-abi`

**Files:**
- Create: `crates/omnilet-ios-glue/Cargo.toml` (library name `omnilet_ios_glue`, `crate-type = ["staticlib", "rlib"]`)
- Create: `crates/omnilet-ios-glue/src/lib.rs`
- Create: `crates/omnilet-ios-glue/include/omnilet_ios.h`
- Test: create `crates/omnilet-ios-glue/tests/glue.rs`

**Interfaces:**
- Consumes: `omnilet_abi` C ABI exports and public Rust helpers `mobile_storage_get` / `mobile_storage_set` (same pattern as `crates/omnilet-android-jni`).
- Produces (C header, internal glue symbols, not part of `omnilet.h`):
  - `typedef void (*omnilet_ios_event_cb)(void *user_data, uint32_t kind, const char *message);`
  - `void *omnilet_ios_create(const char *data_dir, omnilet_ios_event_cb cb, void *user_data);`
  - `int32_t omnilet_ios_open(void *handle, const char *package_dir);`
  - `int32_t omnilet_ios_attach_view(void *handle, void *native_view);`
  - `int32_t omnilet_ios_foreground(void *handle);`
  - `int32_t omnilet_ios_background(void *handle);`
  - `int32_t omnilet_ios_post_event(void *handle, const char *event_json);`
  - `int32_t omnilet_ios_storage_set(void *handle, const char *key, const char *value);`
  - `char *omnilet_ios_storage_get(void *handle, const char *key);`
  - `void omnilet_ios_free_string(char *value);`
  - `int32_t omnilet_ios_destroy(void *handle);`
- Dependency: `omnilet-abi = { path = "../omnilet-abi", version = "0.1.0", default-features = false }`; Cargo.toml carries workspace package fields and `[lints] workspace = true` (mirror `crates/omnilet-jsengine-jsc/Cargo.toml`). Feature: default `standard = ["omnilet-abi/v8"]`, `jsc = ["omnilet-abi/jsc"]`; iOS builds use `--no-default-features --features jsc` so `omnilet-abi` never enables default `v8` alongside `jsc`.
- Boundary: `crates/omnilet-abi/include/omnilet.h` stays byte-identical (ten exports); the glue header exports only `omnilet_ios_*` internal platform symbols and adds no capabilities beyond lifecycle, event dispatch, and storage forwarding.

- [x] **Step 1: Write failing test**

In `crates/omnilet-ios-glue/tests/glue.rs`, reuse the signed-package helper pattern from `crates/omnilet-abi/tests/abi_v1.rs`; test `test_ready_reports_jsc_engine_and_lifecycle_events` creates a handle with a temp data dir, attaches a dangling non-null pointer, opens the valid package, asserts a READY event message contains `"engine":"jsc"`, then foreground/background/destroy emit kinds 2/3/4.
Test `test_storage_round_trip_and_permission_fail_closed`: `omnilet_ios_storage_set` then `omnilet_ios_storage_get` returns the stored value for a package that declares storage capability; a package without the capability returns null/denied error (copy the fail-closed fixture shape from existing mobile storage tests).

- [x] **Step 2: Run RED**

Run: `cargo test -p omnilet-ios-glue --no-default-features --features jsc`
Expected: package not found / unresolved crate.

- [x] **Step 3: Implement the glue crate**

Each export validates null handles/pointers and forwards to `omnilet_abi` functions; storage functions forward to `omnilet_abi::mobile_storage_get/set` and free strings with `CString::from_raw`; callback is stored per handle like `JniHandle` in `crates/omnilet-android-jni/src/lib.rs`.

- [x] **Step 4: Verify GREEN and static library**

Run: `cargo test -p omnilet-ios-glue --no-default-features --features jsc` -> all pass.
Run: `cargo build -p omnilet-ios-glue --no-default-features --features jsc --target x86_64-apple-ios --release` -> exit 0, `target/x86_64-apple-ios/release/libomnilet_ios_glue.a` exists and `nm -gU target/x86_64-apple-ios/release/libomnilet_ios_glue.a | grep omnilet_ios_storage_get` finds the symbol.
Run: `git diff --exit-code -- crates/omnilet-abi/include/omnilet.h` -> exit 0 (frozen ABI header unchanged); `nm -gU target/x86_64-apple-ios/release/libomnilet_ios_glue.a | grep -E ' T (om_|omnilet_ios_)'` lists only the ten `om_*` ABI exports plus `omnilet_ios_*` glue symbols.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-ios-glue
git commit -m "feat(ios): add thin static-library glue over omnilet-abi"
```

---

### Task 4: iOS demo host app with WKWebView container and resources

**Files:**
- Create: `scripts/build_ios_host.sh` (builds glue staticlib for simulator, builds runtime JS, stages signed package, invokes `xcodebuild`)
- Create: `mobile/ios/OmniLetDemo.xcodeproj/project.pbxproj`
- Create: `mobile/ios/OmniLetDemo.xcodeproj/xcshareddata/xcschemes/OmniLetDemo.xcscheme`
- Create: `mobile/ios/OmniLetDemo/AppDelegate.swift`
- Create: `mobile/ios/OmniLetDemo/ContainerViewController.swift`
- Create: `mobile/ios/OmniLetDemo/ContainerView.swift`
- Create: `mobile/ios/OmniLetDemo/OmniLetBridge.h` and `OmniLetBridge.mm`
- Create: `mobile/ios/OmniLetDemo/PackageSchemeHandler.swift`
- Create: `mobile/ios/OmniLetDemo/Info.plist`
- Create: `mobile/ios/OmniLetDemo/Resources/omnilet-bridge.js` (mirrors `mobile/android/app/src/main/assets/omnilet-bridge.js` with `window.webkit.messageHandlers.omniletBridge` transport; exposes `window.OmniLetBridge.storageGet/storageSet` and `postEvent`)
- Test: create `mobile/ios/OmniLetDemoTests/OmniLetBridgeTests.swift` and `PackageSchemeHandlerTests.swift`

**Interfaces:**
- Consumes: Task 3 C header `omnilet_ios.h`; `runtime/dist/omnilet-runtime.js`; behavior parity with `mobile/android/app/src/main/java/dev/omnilet/demo/ContainerView.java` and `MainActivity.java`.
- Produces:
  - `OmniLetBridge` Objective-C++ thin wrapper over `omnilet_ios_*` whose event callback dispatches to the main queue.
  - Virtual origin `omnilet://appassets/<entry>` served by `PackageSchemeHandler` from the extracted package root with canonical-path traversal denial, MIME mapping, and 403/404 responses.
  - Lifecycle mapping: app active -> `omnilet_ios_foreground`, `sceneDidEnterBackground`/`didEnterBackground` -> `omnilet_ios_background`, scene disconnect/terminate -> `omnilet_ios_destroy`; READY loads the entry URL; FRAME dispatches `window.__omniletOnFrame(<json>)` after page load, queueing frames before ready. Every ABI event callback (when `OMNILET_E2E=1` in debug) appends a structured line to the E2E events file (Task 5) instead of relying on NSLog.
  - `build_ios_host.sh --configuration debug|release --device-udid <UDID> --package-dir <dir>` exits nonzero on build failure; it builds `libomnilet_ios_glue.a`, `pnpm --dir runtime build`, stages the signed package at `<App bundle>/Resources/package`, and invokes `xcodebuild -destination "platform=iOS Simulator,id=<UDID>"`. At launch the App copies bundled `package` to `<Application Support>/package` and creates the ABI data dir `<Application Support>/data`; debug builds include E2E hooks, release builds compile them out (`#if DEBUG`).

- [x] **Step 1: Write failing Swift unit tests**

`OmniLetBridgeTests.testAbiVersionIsOne` asserts `OmniLetBridge.abiVersion() == 1`; `testCreateRejectsMissingDataDir` asserts create returns nil with error; `PackageSchemeHandlerTests.testTraversalDenied` resolves `omnilet://appassets/../secret.txt` and `/..%2fsecret.txt` to 403/404 and does not read a file placed outside the root; `testValidAssetServedWithMime` returns 200 and `text/html` for `index.html`.

- [x] **Step 2: Run RED**

Run: `xcodebuild test -project mobile/ios/OmniLetDemo.xcodeproj -scheme OmniLetDemo -destination 'platform=iOS Simulator,name=iPhone 16,OS=18.3' -only-testing:OmniLetDemoTests`
Expected: project/build missing (no app target yet).

- [x] **Step 3: Implement the host apps, project, and build script**

Keep files under 800 lines; `build_ios_host.sh` must use `set -euo pipefail`, choose the installed x86_64-apple-ios target for Intel simulator, run `pnpm --dir runtime build`, build or accept a staged package directory, copy `runtime/dist/omnilet-runtime.js` and `omnilet-bridge.js` into the bundle, and fail with named messages (`IOS_GLUE_BUILD_FAILED`, `RUNTIME_BUILD_FAILED`, `XCODEBUILD_FAILED`). The E2E probe file/hooks are Task 5; this task only wires lifecycle + scheme + bridge + event logs.

- [x] **Step 4: Verify GREEN on the simulator**

Run: `bash scripts/build_ios_host.sh --configuration debug --device-udid <UDID> --package-dir <signed-package-dir>` (use an available simulator UDID from `xcrun simctl list devices available`).
Run: `xcodebuild test -project mobile/ios/OmniLetDemo.xcodeproj -scheme OmniLetDemo -destination 'platform=iOS Simulator,id=<UDID>' -only-testing:OmniLetDemoTests` -> all 4 tests pass.
Release probe exclusion is verified by `scripts/check_ios_release_hygiene.sh` in Task 5.

- [x] **Step 5: Commit**

```bash
git add scripts/build_ios_host.sh mobile/ios
git commit -m "feat(ios): add WKWebView demo host embedding omnilet-abi"
```

---

### Task 5: Debug-only E2E toolbar/probe, events file, and XCUITest scenario

**Files:**
- Modify: `mobile/ios/OmniLetDemo/ContainerView.swift` (probe/toolbar gated by `#if DEBUG` and launch environment `OMNILET_E2E=1`)
- Modify: `mobile/ios/OmniLetDemo/AppDelegate.swift` (hosts the debug-only E2E toolbar)
- Create: `mobile/ios/OmniLetDemoUITests/OmniLetE2ETests.swift`
- Create: `scripts/check_ios_release_hygiene.sh`
- Modify: `mobile/ios/OmniLetDemo.xcodeproj/project.pbxproj` and scheme (UI test target `OmniLetDemoUITests`)
- Modify: `mobile/ios/OmniLetDemo/Info.plist` if URL scheme registration is needed

**Interfaces:**
- Consumes: Task 4 app target, `PAGE_STATE_JS` assertion shape from `scripts/testlab/mobile_e2e.py:33-40`; Task 4 bundled package at `<Application Support>/package` and data dir `<Application Support>/data`.
- Produces:
  - Events file: when Debug and `OMNILET_E2E=1`, the App truncates and appends JSONL lines to `<app data container>/Library/Application Support/omnilet-e2e/events.jsonl`; line types are `{"type":"event","kind":<n>,"message":"<abi event msg>"}`, `{"type":"state","phase":"initial|tapped|final","state":{...page state JSON...},"engine":"jsc"}`, `{"type":"worker",...}`, `{"type":"storage","op":"set|get","key":"<k>","value":"<v>|null"}`, `{"type":"lifecycle","marker":"foreground|background|destroyed"}`. The page state JSON has the same fields as `PAGE_STATE_JS` (`url`, `ready`, `texts`, `hasButton`, `state`, `bridge`, `unifiedRuntime`) plus `buttonRect` (`{x,y,width,height}` from `document.querySelector('#app button').getBoundingClientRect()`) and `url` uses the scenario `expect.origin` (`omnilet://appassets`). No NSLog is required as evidence source.
  - Debug-only toolbar visible only when `#if DEBUG` and `OMNILET_E2E=1`: four visible buttons with accessibilityIdentifiers `omnilet-e2e-probe`, `omnilet-e2e-storage-write`, `omnilet-e2e-storage-read`, `omnilet-e2e-destroy`. `probe` evaluates the page state JS and records a `state` line; `storage-write` and `storage-read` use `callAsyncJavaScript` with `await window.OmniLetBridge.storageSet('probe','persist')` / `await window.OmniLetBridge.storageGet('probe')`, recording the resolved value (or an error) in a `storage` line; `storage-read` must resolve to `"persist"` or fail with `IOS_E2E_ASSERTION_FAILED`; `destroy` calls `omnilet_ios_destroy` and records the destroyed lifecycle marker.
  - `OmniLetE2ETests.testFullScenario`: launches with `OMNILET_E2E=1`, taps `app.webViews.buttons["+1"]` first; if that element is absent, falls back to a coordinate tap computed from the probe state's `buttonRect` converted to window coordinates, taps the toolbar buttons in order probe -> storage-write -> storage-read, presses Home (`XCUIDevice.shared.press(.home)`) then activates app, taps probe again, taps destroy; asserts events file content produced with initial texts `["0","a","b"]`, tapped `["1","a","b"]`, `engine == "jsc"`, worker sum `3`, storage `persist`, lifecycle kinds `2,3,4`.
  - `scripts/check_ios_release_hygiene.sh --device-udid <UDID> --package-dir <dir>`: builds the release configuration via `build_ios_host.sh` and runs `strings` on the release binary; fails with `IOS_RELEASE_HYGIENE_FAILED` if any of `OMNILET_E2E`, `omnilet-e2e-probe`, `omnilet-e2e-storage-write`, `omnilet-e2e-storage-read`, `omnilet-e2e-destroy` appears.

- [x] **Step 0: Add failing assertions for the two residual cards**

Add to the Task 5 test target: `testStorageReadRecordsResolvedValue` (events file contains a `storage` line with `"value":"persist"` after `callAsyncJavaScript` awaits the bridge Promise; failure reports `IOS_E2E_ASSERTION_FAILED`), and `testStateIncludesButtonRect` (state line includes numeric `buttonRect` with width/height > 0). Run the Task 5 XCTest and expect RED.

- [x] **Step 1: Write failing UI test**

Add `OmniLetE2ETests.swift` with the scenario above; run XCTest and expect RED because the toolbar/probe/events file do not exist.

- [x] **Step 2: Run RED**

Run: `xcodebuild test -project mobile/ios/OmniLetDemo.xcodeproj -scheme OmniLetDemo -destination 'platform=iOS Simulator,id=<UDID>' -only-testing:OmniLetDemoUITests/OmniLetE2ETests`
Expected: failure at missing `omnilet-e2e-probe` element / missing events file.

- [x] **Step 3: Implement toolbar buttons, probe actions, events file, and UI test target**

All hooks live inside `#if DEBUG` and activate only when `ProcessInfo.processInfo.environment["OMNILET_E2E"] == "1"`; create the `Library/Application Support/omnilet-e2e` directory on launch; truncate the events file at launch; use a serial queue for appending lines. Keep JS bridge methods aligned with `mobile/android/app/src/main/assets/omnilet-bridge.js`.

- [x] **Step 4: Verify GREEN and release hygiene**

Run the same `xcodebuild test ... -only-testing:OmniLetDemoUITests/OmniLetE2ETests` -> test passes; verify `Library/Application Support/omnilet-e2e/events.jsonl` exists after the run and contains expected state/storage/lifecycle lines.
Run: `bash scripts/check_ios_release_hygiene.sh --device-udid <UDID> --package-dir <dir>` -> exit 0.
Run: screenshot check with `xcrun simctl io <UDID> screenshot <file>` -> file created.

- [x] **Step 5: Commit**

```bash
git add mobile/ios scripts/check_ios_release_hygiene.sh
git commit -m "test(ios): add XCUITest scenario, debug toolbar, and events file"
```

---

### Task 6: `apple-local` TL-3 provider, `mobile-ios` scenario, and mobile E2E wiring

**Files:**
- Create: `scripts/testlab/providers/apple_local.py`
- Create: `scripts/testlab/scenarios/mobile-ios.json`
- Modify: `scripts/testlab/environments.json` (add `apple-local` environment id/provider `apple-local`, kind `simulator`, actions)
- Modify: `scripts/testlab/providers/__init__.py` (`IMPLEMENTED_PROVIDERS` includes `apple-local`; `get_provider` branch)
- Modify: `scripts/testlab/testlab.py` (`env` apple-local state uses provider `provider_state`)
- Modify: `scripts/testlab/mobile_e2e.py` (`--platform ios` on Darwin delegates to `testlab.py run --provider apple-local --scenario mobile-ios`; non-Darwin/missing Xcode still returns blocked `APPLE_PROVIDER_UNAVAILABLE` exit 3; parameterize origin check and `mobile` marker in `build_signed_package` from scenario)
- Test: modify `scripts/test_testlab_mobile.py`, `scripts/test_testlab.py`, `scripts/test_testlab_acceptance.py`

**Interfaces:**
- Consumes: Task 4 build script `bash scripts/build_ios_host.sh --configuration <cfg> --device-udid <UDID> --package-dir <dir>`; Task 5 UI test target and events file `<app data container>/Library/Application Support/omnilet-e2e/events.jsonl`; `mobile_e2e` helpers `build_signed_package`, `assert_initial_state`, `assert_tapped_state`, `assert_worker_marker`, `assert_engine_storage_marker`, `assert_lifecycle`.
- Produces:
  - `capabilities()`: platform `ios`, modes `["simulator"]`, actions `["build","deploy","run","input","screenshot","device-log","reset"]`, provider_kind `"xcode-simulator"`.
  - `provider_state(root, env)`: returns `{"status":"available"|"blocked","reason":...,"detail":...,"device_udid":...,"runtime":...}`; available only on Darwin with `xcodebuild`, `xcrun simctl`, and an available iPhone simulator matching the scenario preference; when the requested device/runtime is absent or ambiguous, return blocked with named reason `APPLE_SIMULATOR_MISSING` (not `available`); other blockers use `APPLE_PROVIDER_UNAVAILABLE`.
  - `device_log(udid, data_container)` reads the events JSONL and renders Android-compatible marker text lines (`event kind=<n> msg=<message>`) so `mobile_e2e.assert_lifecycle` / `assert_worker_marker` parse the same markers.
  - `run_scenario(scenario, root, out_dir, env, update_baselines)` returns `(report, code)` with report fields mirroring Android: `schema_version`, `status`, `provider: "apple-local"`, `platform: "ios"`, `engine: "jsc"`, `device_udid`, `runtime`, `xcode_version`, `steps` list using the same step names where applicable (`fixture_package`, `build_ios`, `boot`, `install`, `launch`, `probe=0`, `probe=1`, `worker_l1`, `engine_storage_bridge`, `storage_write_read`, `lifecycle_background`, `lifecycle_foreground`, `storage_persisted`, `lifecycle_destroyed`, `lifecycle_markers`), `screenshots` collected with `xcrun simctl io <UDID> screenshot <path>`, `t4_real_device: "pending"`.
  - `mobile-ios.json`: `name: "mobile-ios"`, `provider: "apple-local"`, `kind: "mobile-e2e"`, `device: "iPhone 16"`, `runtime: "iOS-18-3"`, `flavor: "standard"`, `engine: "jsc"`, `fixture: {"source": "compiler/tests/fixtures/counter", "target": "web", "mode": "dev", "appId": "dev.omnilet.counter", "packageVersion": "0.1.0", "mobile": "ios", "workerFixture": "scripts/testlab/fixtures/engine_matrix/worker_l1.js"}`, `expect: {"origin": "omnilet://appassets", "initial_texts": ["0","a","b"], "tapped_texts": ["1","a","b"], "storage_key": "probe", "storage_value": "persist"}`, `evidence_dir: "docs/plans/mvp-roadmap/evidence/phase4/e2e/ios"`.
  - `assert_initial_state(state, expect)`: unchanged signature; reads `expect["origin"]` (default `https://appassets.androidplatform.net`) instead of hardcoding the Android origin.
  - `build_signed_package` writes `mobile` marker from `fixture.get("mobile", "android")`.
  - `mobile_e2e.py --platform ios`: on available apple provider prints the delegate/provider report and propagates exit code 0; on non-Darwin or missing tooling prints blocked JSON `{status:"blocked", platform:"ios", reason:"APPLE_PROVIDER_UNAVAILABLE"}` exit 3.

- [x] **Step 1: Write failing unit tests**

Add tests: `test_mobile_e2e_ios_delegates_when_provider_available` (mock `provider_state` available and assert subprocess command includes `run --provider apple-local --scenario mobile-ios`), `test_mobile_e2e_ios_blocked_without_apple_tooling` (existing blocked contract preserved), `test_apple_local_provider_state_blocked_on_non_darwin` and `available_with_darwin_tools`, `test_apple_local_provider_state_blocks_missing_simulator` (`APPLE_SIMULATOR_MISSING`), `test_mobile_ios_scenario_registered` (environments/scenarios/registry load with provider `apple-local`), `test_report_contains_t4_pending_and_engine_jsc` (fixture report shape), `test_origin_parameterized_for_ios` (`assert_initial_state` accepts scenario `expect.origin`), and `test_device_log_renders_android_marker_text` (events JSONL -> `event kind=* msg=*` lines).

- [x] **Step 2: Run RED**

Run: `(cd scripts && python3 -m unittest test_testlab_mobile test_testlab test_testlab_acceptance -q)` -> new tests fail.

- [x] **Step 3: Implement provider, scenario, and wiring**

`apple_local.py` calls `bash scripts/build_ios_host.sh --configuration debug --device-udid <UDID> --package-dir <pkg>` after `build_signed_package`; boots/installs via `xcrun simctl boot/install`; runs `xcodebuild test` with `-destination "platform=iOS Simulator,id=<UDID>"`; locates the data container via `xcrun simctl get_app_container <UDID> dev.omnilet.demo data`, reads `Library/Application Support/omnilet-e2e/events.jsonl`, converts markers for the shared assertions, collects screenshots; fails closed with named reasons (`APPLE_PROVIDER_UNAVAILABLE`, `APPLE_SIMULATOR_MISSING`, `IOS_BUILD_FAILED`, `IOS_E2E_FAILED`, `IOS_E2E_ASSERTION_FAILED`, `IOS_EVENTS_FILE_MISSING`). `apple_local.py` must never claim real-device verification and always records `t4_real_device: "pending"`.

- [x] **Step 4: Verify GREEN on Mac and Linux contracts**

Run on macOS: `python3 scripts/testlab/mobile_e2e.py --platform ios` -> exit 0, `report.json` written under `docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/` with `engine: "jsc"`, all required steps ok, screenshots present, `t4_real_device: "pending"`.
Run: `(cd scripts && python3 -m unittest test_testlab_mobile test_testlab test_testlab_acceptance -q)` -> all pass.
Run simulated non-Darwin path in unit tests -> blocked JSON exit 3 preserved.

- [x] **Step 5: Commit**

```bash
git add scripts/testlab scripts/test_testlab_mobile.py scripts/test_testlab.py scripts/test_testlab_acceptance.py
git commit -m "feat(testlab): add apple-local provider and mobile-ios scenario"
```

---

### Task 7: Fail-closed cross-host release-gate evidence

**Files:**
- Modify: `scripts/release_gate.py`
- Modify: `scripts/test_release_gate.py`
- Modify: `docs/plans/mvp-phase5/PLAN.md` only if needed for suite contract wording (do not rewrite history; add a line pointing to D52 card 5)

**Interfaces:**
- Consumes: existing `SUITES`, `run_suite`, `_envelope`, output payload `{status, exit_code, results}`; CLI `--root`.
- Produces:
  - New optional CLI argument `--evidence <path>` (default none; default behavior unchanged).
  - Evidence JSON schema:
    ```json
    {
      "schema_version": 1,
      "run_commit": "<40-hex git commit>",
      "results": [
        {
          "name": "test-e2e-mobile --platform ios",
          "command": "python3 scripts/testlab/mobile_e2e.py --platform ios",
          "status": "pass",
          "exit_code": 0,
          "report": "docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json",
          "report_sha256": "<sha256 of report bytes>"
        }
      ]
    }
    ```
  - Validation rules: local envelope status `fail` is never overridden; local `pass` is never downgraded; for a local `blocked` envelope, adopt external `pass` only when:
    1. the `--evidence` path resolves inside the repo root, exists as a file, and is tracked by git (`git -C <root> ls-files --error-unmatch -- <relpath>` exits 0);
    2. `git -C <root> status --porcelain` has no changed or untracked paths outside `docs/` and `.agents/`;
    3. record `name` and exact `command` match, `schema_version == 1`, `status == "pass"`, `exit_code == 0`;
    4. `run_commit` is a valid commit that equals HEAD or is an ancestor of HEAD with committed `git diff --name-only <run_commit> HEAD` paths all starting with `docs/` or `.agents/`;
    5. `report` is a relative path inside root, exists and is a file, `report_sha256` matches the file bytes, and the report JSON parses with `status` in `("passed","pass")`.
    On adoption set envelope `status="pass"`, `exit_code=0`, `reason="EXTERNAL_EVIDENCE:<record path>"`; otherwise keep the local blocked envelope (or set reason `EXTERNAL_EVIDENCE_INVALID` / `EXTERNAL_EVIDENCE_DIRTY_WORKTREE` when the file, schema, tracking, or worktree check fails; missing `run_commit` match uses `EXTERNAL_EVIDENCE_STALE`). Never exit 0 while any suite is not pass.

- [x] **Step 1: Write failing tests**

In `scripts/test_release_gate.py` add tests with a temporary git repo (init, local user.name/email, commit): `test_external_evidence_adopts_blocked_ios_suite_and_exits_zero` (local all pass except iOS blocked, committed tracked external record matching HEAD command/report hash -> pass), `test_external_evidence_rejected_when_code_changed_since_run_commit` (after commit record, change `crates/example.rs` and commit -> stays blocked rc3), `test_external_evidence_adopts_after_docs_only_change` (change and commit a docs file -> adopted), `test_external_evidence_rejects_untracked_evidence_file` (record file not committed -> blocked), `test_external_evidence_rejects_evidence_path_outside_root`, `test_external_evidence_rejects_dirty_code` (unstaged/untracked change outside `docs/` and `.agents/` -> blocked), `test_external_evidence_allows_dirty_docs` (dirty docs path only -> adopted), `test_local_fail_never_overridden_by_external_pass` (suite fails locally + external pass -> rc1 fail), `test_external_evidence_rejects_name_command_hash_mismatch`, `test_external_evidence_rejects_missing_or_traversal_report`, `test_external_evidence_invalid_schema_leaves_blocked`, `test_default_without_evidence_unchanged`.

- [x] **Step 2: Run RED**

Run: `(cd scripts && python3 -m unittest test_release_gate -q)` -> new tests fail on unknown `--evidence` argument.

- [x] **Step 3: Implement validation and CLI wiring**

Use `subprocess` calls `git -C <root> rev-parse HEAD`, `git merge-base --is-ancestor`, `git diff --name-only`, `git ls-files --error-unmatch`, and `git status --porcelain`; fail safely if git is unavailable (keep blocked with `EXTERNAL_EVIDENCE_INVALID`). Do not allow external records to affect tests where `--evidence` is omitted.

- [x] **Step 4: Verify GREEN**

Run: `(cd scripts && python3 -m unittest test_release_gate -q)` -> all tests pass (including existing blocked-contract tests unchanged).

- [x] **Step 5: Commit**

```bash
git add scripts/release_gate.py scripts/test_release_gate.py
git commit -m "feat(release-gate): accept validated cross-host suite evidence"
```

---

### Task 8: Produce evidence, update acceptance surfaces, and close out

**Files:**
- Create: `docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json` (+ screenshots) generated by Task 6 run
- Create: `docs/plans/mvp-roadmap/evidence/phase5/release-gate/apple-ios-suite.json`
- Modify: `docs/acceptance/mvp-evidence.json` (B1/B2/B4 -> `pass` with iOS evidence paths added and notes recording iOS Simulator/T3-sim evidence, T4 pending)
- Modify: `docs/acceptance/mvp-checklist.md` (tick B1/B2/B4 boxes with evidence references)
- Modify: `docs/modules/mobile.md`, `docs/governance/known-risk-register.md`, `docs/plans/mvp-roadmap/PLAN.md`, `docs/plans/mvp-long-range/PLAN.md` (record Task 4.6/C2 delivered; T4 remains pending)
- Modify: `docs/plans/README.md`, `.agents/memorys/status.md`, `.agents/memorys/decisions.md` only if a new closeout decision is needed (D52 already records the rulings)

**Interfaces:**
- Consumes: Task 1-7 artifacts; report from `python3 scripts/testlab/mobile_e2e.py --platform ios`; Linux suite results.
- Produces: tracked evidence with provenance (provider `apple-local`, simulator UDID, runtime version, Xcode version, commit); release-gate record binding the Mac iOS run to `run_commit`; updated 21-entry manifest where all entries are `pass`.

- [ ] **Step 1: Produce macOS evidence from a clean tree**

On the Mac (host commands, D52 card 1): commit code first (Task 6 final commit), confirm `git status --porcelain` is clean, note `run_commit=$(git rev-parse HEAD)`, then run `python3 scripts/testlab/mobile_e2e.py --platform ios` and confirm report/screenshots under `docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/`. Write `apple-ios-suite.json` with `run_commit` set to that code commit, exact suite name/command from `release_gate.py` (`test-e2e-mobile --platform ios` / `python3 scripts/testlab/mobile_e2e.py --platform ios`), report path, and `report_sha256` computed with `shasum -a 256 docs/plans/mvp-roadmap/evidence/phase4/e2e/ios/report.json` (macOS has no GNU `sha256sum`).

- [ ] **Step 2: Update manifest and docs**

Set B1/B2/B4 status `pass`; add evidence paths; notes must state iOS Simulator evidence (`apple-local`, T3-sim) and `T4 real-device sampling remains pending/unverified`; tick checklist boxes; update `docs/modules/mobile.md` (including the Task 4.6 command equivalence per D52 card 1), risk register, roadmap, and status. Keep all docs English-only. Commit the evidence report, evidence record, manifest, checklist, and docs in one docs-only commit so the evidence file is git-tracked and the worktree is clean before running the Linux gate.

- [ ] **Step 3: Run the gates**

Mac: `cargo test -p omnilet-jsengine-jsc`, `cargo test -p omnilet-ios-glue --no-default-features --features jsc`, `bash scripts/check_ios_release_hygiene.sh --device-udid <UDID> --package-dir <dir>`, `(cd scripts && python3 -m unittest test_testlab_mobile test_testlab test_testlab_acceptance test_release_gate -q)`, `python3 scripts/testlab/mobile_e2e.py --platform ios`, `python3 scripts/accept_mvp.py` if python >=3.10 is available.
Linux (after the docs-only commit, clean worktree): `pixi run accept-mvp` -> pass; `pixi run ci-all` -> 23/23 checks green; `pixi run release-gate --evidence docs/plans/mvp-roadmap/evidence/phase5/release-gate/apple-ios-suite.json` -> exit 0, `status: "pass"` with iOS suite satisfied by `EXTERNAL_EVIDENCE:` and all other suites local pass.

- [ ] **Step 4: Closeout and archive**

Update `docs/plans/README.md` (mvp-ios-host delivered row; mvp-phase5 closed), `git mv` delivered plans to `docs/plans/_archive/` per D28, update `docs/plans/mvp-long-range/PLAN.md` status lines and `.agents/memorys/status.md`; after archiving run `pixi run accept-mvp` and `pixi run release-gate --evidence docs/plans/mvp-roadmap/evidence/phase5/release-gate/apple-ios-suite.json` again only if archive submission remains a docs-only commit; verify `git status` clean after commit.

- [ ] **Step 5: Commit**

```bash
git add docs/acceptance docs/plans docs/modules docs/governance .agents/memorys
git commit -m "docs(acceptance): record iOS simulator evidence and close MVP round"
```

## Adjudication record

| # | Decision | Ruling | Key note |
|---|---|---|---|
| 1 | macOS execution lane | A | Native Mac commands; no `osx-64` in `pixi.toml` (D52 card 1) |
| 2 | JSC Objective-C glue meaning | A | Rust JSC C-API backend + `JavaScriptCore.framework` link + thin Objective-C++ host bridge (D52 card 2) |
| 3 | iOS automation driver | A | XCUITest real interactions + debug-only in-app probe (D52 card 3) |
| 4 | Simulator evidence vs T4 | A | Simulator green clears B1/B2/B4; T4 real-device stays pending (D52 card 4) |
| 5 | Cross-host release gate | A | Fail-closed external suite evidence with commit/command/report-hash validation (D52 card 5) |
| 6 | External evidence binding strength | A | `--evidence` must be git-tracked inside repo root; dirty code outside `docs/`/`.agents/` rejects evidence (D53 card 1) |
| 7 | iOS build-script wiring contract | A | Single `build_ios_host.sh --device-udid --package-dir` entry owns destination/package/data paths (D53 card 2) |
| 8 | E2E probe/storage/destroy trigger | A | Debug-only visible toolbar with fixed accessibilityIdentifiers, driven by XCUITest real taps (D53 card 3) |
| 9 | E2E evidence collection | A | App writes structured `events.jsonl` in its data container; provider reads after test; screenshots via `simctl io` (D53 card 4) |
| 10 | Async storage bridge wait | A | Use `callAsyncJavaScript` with `await` for `OmniLetBridge.storageSet`/`storageGet`; record resolved value or error (D54 card 1) |
| 11 | Button tap fallback data | A | Probe state adds `buttonRect`; XCUITest prefers accessible `webViews.buttons["+1"]`, falls back to coordinate tap from `buttonRect` (D54 card 2) |

Open items: none deferred; T4 real-device sampling remains a separate acceptance record (not part of the 21 checklist ids).
