# Mobile Native HMI spike (2026-12-29)

**Status**: ✅ delivered (spike go for Android lite; iOS runtime needs Phase 2 factory work)
**Scope**: Option A spike from the mobile-native discussion; Option C Web Input/keyboard + rotation regression.

## Go / no-go results

| Criterion | Result | Evidence |
|---|---|---|
| `omnilet-hmi-render` compiles for `x86_64-linux-android` | PASS (1m30s clean, skia prebuilt + taffy + cosmic-text) | `evidence/android-hmi-render-build.log` |
| Render a gallery HMI frame on Android | PASS: `1024x712`, `2,916,352` bytes RGBA, frame render 8-16 ms (debug, emulator) | `evidence/android-native.log` |
| JNI + ImageView displays frame and responds to a section tap | PASS: `nativeHmiCreate/Render/TapSection` behind optional `hmi` feature; shell section tap and direct ImageView touch (`hmiTap frame=89.6,176.8 hit=1`) both re-render a new frame | `evidence/android-native-layout.png`, `android-native-text.png`, `android-native-buttons.png`, `android-native.log` |
| `cargo build --target x86_64-apple-ios` skia/render feasibility | PASS: `omnilet-hmi-render` builds for `x86_64-apple-ios` (1m23s); `omnilet-jsengine-jsc` builds for iOS | `evidence/ios-hmi-render-build.log`, `evidence/ios-jsengine-jsc-build.log` |
| iOS HMI runtime feasibility | BLOCKED as-is: `omnilet-hmi-host --no-default-features --target x86_64-apple-ios` fails in `rquickjs-sys` (no bundled `x86_64-apple-ios` bindings); Phase 2 must inject a `ScriptEngineFactory` instead of hardcoding `RQuickJsFactory` and use the existing JSC backend on iOS | `evidence/ios-hmi-host-build.log` |

Additional measurements: Android JNI library `176 MB` debug (`libomnilet_android.so`), lite debug APK `204 MB` (debug, unstripped); Android JNI hmi build 1m06s; APK assemble 35s. iOS Native UI is not wired (iOS Native button remains disabled placeholder).

## What landed

- `crates/omnilet-hmi-host`: desktop-only deps/modules gated behind default feature `desktop`; pure session/editor/input/runtime/ime/keymap/clipboard compile with `default-features = false` for mobile.
- `crates/omnilet-android-jni`: optional `hmi` feature adds `nativeHmiCreate/Destroy/Width/Height/Render/Tap/TapSection`; default lite/standard builds keep no-op stubs and stay free of skia.
- `mobile/android`: optional `-PomniletHmiDir` asset staging; `ContainerView` toggles Native/Web only when `hmi` script assets exist, maps ImageView touches to frame coordinates, and logs frame timing.
- Build requirement for the `hmi` feature: Android NDK r27 (`27.2.12479018`) linker (skia prebuilt libc++ ABI); NDK `25.1.8937393` still builds the default non-hmi JNI.

## Option C mobile Web regression

- Android: `scripts/testlab/mobile_gallery_web_regression.py` (Input section tap, soft keyboard shown, text echo, keyboard dismiss, landscape 640x214 WebView layout with all 7 nav buttons, state `abc` preserved across rotation) → PASS, report at `evidence/android-web-regression/report.json`.
- iOS Simulator (iPhone 16 Pro iOS 18): `OmniLetE2ETests.testGalleryMobileWebRegression` (Input text `abc`, keyboard appears, landscape + portrait rotation, state preserved) → PASS, log at `evidence/ios-web-regression.log`.
- iOS Native button remains disabled placeholder showing pending info (no fake functionality).

## Residual notes

- Gallery HMI layout is still fixed `1024x712`; on a 320x640 phone it letterboxes small — responsive HMI layout is Phase 2 scope.
- Direct HMI menu touch updates the HMI session but not the native shell selected pill; Phase 2 state-preservation work will unify selection state.
- Build/verify commands (manual, macOS): Android hmi JNI uses `cargo build --target x86_64-linux-android -p omnilet-android-jni --no-default-features --features lite,hmi` with NDK r27 linker; APK uses Gradle `:app:assembleLiteDebug -PomniletPackageDir=build/gallery/web -PomniletHmiDir=build/gallery/hmi`.
