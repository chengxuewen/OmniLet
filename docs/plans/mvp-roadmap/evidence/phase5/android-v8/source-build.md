# Android standard V8 source build evidence (2026-12-18)

**Target**: `x86_64-linux-android`, Android standard flavor (`omnilet-abi/v8`, V8 158.1.0)
**Host**: Ubuntu 20.04 x86_64 Linux, Rust 1.97.1, NDK 27.2.12479018 (host build; V8 GN fetch used NDK r26c), Chromium clang LLVM 24 (`llvmorg-24-init-14453-ge063be79`), Chromium rust-libclang 24.
**Authorization**: user chose local V8 source build on 2026-12-18 after D44 left Android standard V8 blocked by `V8_PREBUILT_UNAVAILABLE`.

## Build command (from repo root)

```bash
CARGO_BUILD_JOBS=6 NUM_JOBS=6 V8_FROM_SOURCE=1 \
GN=/tmp/opencode/v8-tools/gn/gn \
NINJA=/tmp/opencode/v8-tools/ninja/ninja \
LIBCLANG_PATH=<cargo-registry-v8-158.1.0>/third_party/llvm-libclang/lib \
./scripts/build_android_jni.sh --flavor standard
```

Result: `rc=0`, `android-jni-built: .../libomnilet_android.so (standard)`.

## Produced artifacts

- V8 static archive: `target/x86_64-linux-android/debug/gn_out/obj/librusty_v8.a` (446MB, 4084 object files).
- JNI library: `mobile/android/app/src/main/jniLibs/x86_64/libomnilet_android.so`
  - size `202580672` bytes; sha256 `1a29f78cf7f54255fb776b9e43c80cf8ef9eea6019b451d1259e0fbce72d484d`
  - NEEDED: `libc.so`, `libm.so`, `libdl.so`, `liblog.so` (no `libc++_shared.so` needed)
- APK (standard debug): `mobile/android/app/build/outputs/apk/standard/debug/app-standard-debug.apk`
  - sha256 `9e50e4d0cb467db1546ab0478b08945842eac6f381aed7d9f639176f3226f892`

## Local build workarounds required for v8 158.1.0 source on Android

The published v8 158.1.0 crate excludes several files GN/ICU/Rust need for a source cross-build. These workarounds live in the local Cargo registry cache and `target/` (not tracked); a fresh clone needs them reapplied until automated.

1. `tools/ninja_gn_binaries.py` uses `http.client.HTTPSConnection` directly and hangs behind the host proxy; downloaded GN/NINJA from Chrome Infra CIPD with curl through the proxy and passed `GN`/`NINJA` env vars.
2. System `.tools/libclang` is LLVM 18; v8 bindgen requires Clang 21.1+. Fetched the crate's pinned `third_party/llvm-libclang` LLVM 24 package via `tools/rust_toolchain.py third_party/llvm-libclang` and set `LIBCLANG_PATH` to its `lib/`.
3. Added `android_ndk_version = "r26c"` to the registry copy's `v8/build_overrides/build.gni` (V8 158 Chromium build config expects a gclient-defined variable not present in standalone V8).
4. Created minimal placeholder files for Cargo-excluded `build/android/pylib/**` pydeps/data referenced by `v8/tools/BUILD.gn` during GN gen.
5. Symlinked `third_party/android_toolchain/ndk -> ../android_ndk` (V8 158's Chromium build config points to the CIPD path, while build.rs downloads to `third_party/android_ndk`).
6. Fetched ICU data excluded by the crate from the pinned Chromium ICU commit `2a51536dfb3b448bdf3dae70c782ea2879c90904`:
   - `third_party/icu/android/icudtl.dat` sha256 `278e1e022a8b9370de99e2bff2bb8d61bfaaaa54122ec782cf6ccd9ac463f0d4`
   - `third_party/icu/common/icudtl.dat` sha256 `e1ed8f674bb8449731b79cae956042da59f9ecbd37c8d3f86586a22b4836e5b2`
7. Restored Cargo-excluded `v8/tools/` from the V8 tag matching `v8-version.h` (15.8.62.23):
   - `v8-tools-upstream.tar.gz` sha256 `06a9cefeaa7e0f27a5320670b8de0ce7761733deb282bb7f2508c23f5d05c079`
8. Restored Cargo-excluded `third_party/rust/chromium_crates_io/vendor/` (332 crates, 241MB) from Chromium `third_party/rust` commit `12f0fa4c0128c109163f306262e5ec3c364c4bd8` (V8 DEPS):
   - vendor tar sha256 `3d1f94cba788ac914506a54ba7ca8d5ce941a964058cdda0b19b9d785b2a1835`
9. Extracted Chromium clang Android runtime library (`clang-android-runtime-library-llvmorg-24-init-14453-ge063be79-1.tar.xz`, sha256 `dd03492cad72f223d7743c2f4af39c405f5bac7f7f342de09697a45b7108ce4e`) into `target/x86_64-linux-android/debug/clang/lib/clang/24/lib/linux/` for `libclang_rt.builtins-x86_64-android.a`.
10. 12-way compilation OOM-killed `pipeline.o` (code 137); rebuilt with `CARGO_BUILD_JOBS=6`/`NUM_JOBS=6`.

## Tracked script fixes

`scripts/build_android_jni.sh`:
- Standard flavor bindgen now passes NDK resource headers with `-isystem` after V8's libc++ include paths instead of `-I` (which shadowed libc++'s `<stddef.h>`); lite flavor keeps its original `-I` behavior.
- Standard flavor failure classification now maps to `V8_PREBUILT_UNAVAILABLE` only on a real prebuilt-fetch failure, not any failure containing `rusty_v8`.

## Android standard AVD E2E

See `docs/plans/mvp-roadmap/evidence/phase5/android-v8/standard/report.json`:

- Scenario: `mobile-android-standard` (`scripts/testlab/scenarios/mobile_android_standard.json`, flavor `standard`)
- Result: status `passed`, engine `v8`, flavor `standard`, 21/21 steps ok, markers all true, APK sha256 `9e50e4d0...f892`, manifest sha256 `8d4cbfa7...54`.
- Logcat `event kind=1` reports `"engine":"v8"`; screenshots and logcat are in the same directory.

## Limits

- Android standard V8 is verified on the `omnilet_api35` x86_64 AVD (T3-sim), not a real device; T4 remains pending.
- Source-build workarounds are not yet automated in a checked-in provisioning script; the tracked script handles flavor bindgen/error mapping only.
- iOS JSC/Objective-C glue and platform evidence remain blocked under D44; B1/B2/B4 stay unchecked.
