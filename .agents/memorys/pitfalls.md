# OmniLet Pitfalls

> Append-only. New entries take the next number (PIT-{n}), five-part form (Symptom / Root cause / Solution / Verification).
> This store starts empty: the predecessor's 30+ pitfalls (wgpu/naga/rendering-specific) are archived at `.refinfo/VisiaEngine/.agents/memorys/pitfalls.md`. Project-agnostic tooling lessons survive as rules in `.agents/rules/common/edit-safety.md` — check there (and grep the archive) before re-learning an old lesson.

## Format example

## PIT-{n}: Title (date)

- **Symptom**: [what was observed]
- **Root cause**: [why it happened]
- **Solution**: [the correct approach]
- **Verification**: [check command / how to prove it fixed]
- **Forbidden**: [the anti-pattern to never repeat]

<!-- Real entries append below. -->

> Entries PIT-1..PIT-2 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-18 (threshold 40000 chars). Ids are unchanged and citations still resolve.

> Entries PIT-3..PIT-4 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-18 (threshold 40000 chars). Ids are unchanged and citations still resolve.

> Entries PIT-5..PIT-5 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-18 (threshold 40000 chars). Ids are unchanged and citations still resolve.

> Entries PIT-6..PIT-12 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-24 (housekeeping rotation; configured limit 40000 chars). Ids are unchanged and citations still resolve.

> Entries PIT-13..PIT-13 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-28 (threshold 40000 chars). Ids are unchanged and citations still resolve.

> Entries PIT-14..PIT-14 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-28 (threshold 40000 chars). Ids are unchanged and citations still resolve.

> Entries PIT-15..PIT-30 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-30 (threshold 40000 chars). Ids are unchanged and citations still resolve.

## PIT-31: GNOME composite overlay returned by XQueryPointer is absent from XQueryTree (2026-12-27, Track H D8 Task 4)
- **Symptom**: on fixed `DISPLAY=:0` (GNOME/mutter), `XQueryPointer(root)` returned child window `0x5e` at the smoke target even when the smoke frame was topmost, and `XQueryTree(root)` did not list `0x5e`, so a strict root-child-vs-window-or-ancestor guard failed every run.
- **Root cause**: the compositor's Composite Overlay Window is an override-redirect full-screen window parented to root but omitted from the XQueryTree child list; XQueryPointer still reports it as the root child at the pointer.
- **Solution**: accept an untracked XQueryPointer child only when `XGetWindowAttributes` proves viewable + override-redirect + size >= root size, then scan `XQueryTree(root)` from topmost to bottommost to verify the topmost normal window under the target is the smoke window or an ancestor; abort on any normal occluder.
- **Verification**: fixed-X11 `window_smoke` exit 0 with eight lines, guard passed three consecutive runs; normal occluder path still aborts with `guard=topmost ...`.
- **Forbidden**: silently skipping an arbitrary untracked/override-redirect child without still checking the topmost normal root-tree window.
## PIT-32: Exiting the XTEST smoke on final key press leaves the synthetic key held (2026-12-27, Track H D8 Task 4)
- **Symptom**: after a successful fixed-X11 run, the next run failed with `timeout waiting for input` and showed repeated `Key { key: Some(Enter), repeat: true }` events; runs alternated pass/fail.
- **Root cause**: the smoke exited immediately when the final Enter press updated state, before the helper's 40 ms delayed release was sent; Return stayed pressed on the shared X server and the next fake press produced repeat-filtered events.
- **Solution**: helper sends `HostSmokeEvent::Completed` only after the final key release + event delay; main waits for `Completed` before printing the eighth line and exiting.
- **Verification**: three consecutive fixed-X11 `window_smoke` runs exit 0 with the exact eight lines and no stray repeat events.
- **Forbidden**: treating key-press-derived state completion as proof the whole XTEST press/release sequence landed on a shared X server.
## PIT-33: Keyboard-only D8 smoke is intercepted when real ibus engine is active (2026-12-27, Track H D9 Task 4)
- **Symptom**: running `window_smoke` through `run_fixed_x11_ime.sh` timed out in the D8 host stage (`host_input timeout waiting for input`) before printing `HOST_INPUT_SMOKE`; the same example passed without `XMODIFIERS=@im=ibus`.
- **Root cause**: `HostStage` applied the adapter's `SetImeAllowed(true)` action when an input focused; with the wrapper's active `libpinyin` engine, winit enabled XIM and the injected `a`,`b`,`c`,`d` keys entered IME preedit instead of the logical editor.
- **Solution**: keep the D8 `HostStage` keyboard smoke deterministic by leaving window IME disabled there (adapter action computation is unchanged); `ImeStage` owns applying `SetImeAllowed`/`SetImeCursorArea` for the real IME proof.
- **Verification**: fixed-X11 wrapper `window_smoke` exit 0 with unchanged eight-line prefix + ninth `IME_SMOKE`; direct run still prints the exact D8 eight lines; `pixi run cargo test -p omnilet-hmi-host` 78 passed.
- **Forbidden**: enabling window IME in a keyboard-only stage while running under an active `XMODIFIERS=@im=ibus` engine.
## PIT-34: XTEST motion to the pointer's current coordinates emits no CursorMoved (2026-12-27, Track H D9 Task 4)
- **Symptom**: the D9 `ImeStage` click produced `PointerTap { x: 0.0, y: 0.0 }`, missed the first input, and timed out waiting for IME preedit.
- **Root cause**: the D8 helper left the real pointer on the same first-input center; `XWarpPointer`/`XTestFakeMotionEvent` to the identical position generated no motion event, so the fresh `WinitInputState` cursor stayed at its initial (0,0).
- **Solution**: in `x11_inject::run_ime_sequence`, move the pointer one pixel off-target, flush/sleep, then move to the target and run the existing pointer/target/focus guards before clicking.
- **Verification**: three consecutive fixed-X11 wrapper `window_smoke` runs exit 0 with nine lines and one `IME_CANDIDATE`; evidence in `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`.
- **Forbidden**: assuming an XTEST synthetic motion to the pointer's current location always produces `CursorMoved` before a click.
## PIT-35: ibus engine switch rc is not a success signal and pixi python shadows Pillow (2026-12-27, Track H D9 Task 0/1)
- **Symptom**: `ibus engine libpinyin` exited 1 while the active engine became `libpinyin`; `python3` under `pixi run` lacked Pillow while the caller's system `python3` imported it.
- **Root cause**: this fixed desktop's ibus CLI returns 1 despite a successful engine change, and the pixi environment precedence shadows the Pillow-capable interpreter for child processes.
- **Solution**: the wrapper logs the switch rc, verifies the active engine via `ibus engine` with bounded retries, and exports the caller's Pillow-capable interpreter as `OMNILET_IME_PYTHON` for probe/smoke diff subprocesses; restore still verifies the old engine.
- **Verification**: `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/task0-probe.log` baseline/restart exit 0 with engine restored; wrapper smoke emits one `IME_CANDIDATE` line and restores `xkb:us::eng`.
- **Forbidden**: treating `ibus engine <name>` rc or an unverified `python3` lookup inside the pixi environment as success without checking active engine and `import PIL`.

## PIT-36: rustfmt invoked on lib.rs recursively formats sibling module files (2026-12-27, Track H D11 Task 0)
- **Symptom**: `pixi run rustfmt --edition 2024 <keymap.rs> crates/omnilet-hmi-host/src/lib.rs <test.rs>` left eight unrelated `hmi-host/src/*.rs` files modified with formatting-only diffs.
- **Root cause**: rustfmt follows `mod` declarations from `lib.rs` and reformats discovered child modules even when only lib.rs was named on the command line.
- **Solution**: format individual leaf files only, or pass `--config skip_children=true` when touching a module root; never run workspace-wide `cargo fmt`.
- **Verification**: after formatting a touched file, `git status --short` lists only the intended files; revert unrelated formatting with `git checkout HEAD -- <paths>`.
- **Forbidden**: naming `lib.rs`/`mod.rs` in a multi-file rustfmt invocation without `skip_children=true` and assuming only listed files change.

## PIT-37: CEF session D-Bus probes trigger a GNOME shell pointer grab that blocks XTEST clicks (2026-12-28, HMI gallery Task 6)
- **Symptom**: after switching to Web mode (or after headless CEF `--check`), synthetic XTEST clicks stopped reaching the gallery window and `XGrabPointer` returned AlreadyGrabbed; pressing Escape released the grab. The same failure also hit CEF OSR lifecycle examples on the fixed-X11 desktop.
- **Root cause**: Chromium/CEF connects to the session D-Bus (`DBUS_SESSION_BUS_ADDRESS`) during pump even under Ozone headless; on this GNOME Shell desktop that triggers a mutter guard-window pointer grab that persists after the CEF process exits.
- **Solution**: `scripts/run_gallery.sh` unsets `DBUS_SESSION_BUS_ADDRESS` for the gallery process (offline OSR needs no desktop session bus), and `xtest_smoke.rs` uses the XTEST pointer device (`XTestFakeDeviceButtonEvent` on the `Virtual core XTEST pointer`) plus live `XTranslateCoordinates` client-to-root mapping with focus/topmost/button-release guards.
- **Verification**: `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 60 bash scripts/run_fixed_x11_gallery.sh --smoke` three repeats rc=0 with exact `GALLERY_WINDOW_SMOKE ... input=xtest`; `XGrabPointer` probe stays 0 before and after the run.
- **Forbidden**: running CEF OSR on a shared GNOME fixed-X11 desktop without isolating the session bus, or assuming XTEST core button events still reach winit while a mutter grab is active.

## PIT-38: First CEF OSR paint can be a uniform black frame before page content renders (2026-12-28, HMI gallery Web mode)
- **Symptom**: clicking `Web` in the interactive gallery showed a black body under the web top bar; screenshots/check/smoke still passed because they waited for offline assets and later frames, or captured frames after clicks.
- **Root cause**: `WebView::load` accepted the first non-null OSR frame (CEF can emit an initial uniform black/transparent paint before the page paints); interactive redraw displayed that frame and then repainted with content.
- **Solution**: `web_view.rs` rejects uniform black/transparent frames via `frame_has_content` and waits for a content frame plus the gallery's four offline assets before switching visible mode; blank frames never replace the cached content frame.
- **Verification**: unit test `rejects_uniform_black_and_accepts_two_tone_content`; interactive Web click first-frame dump has page content (`#eef2ff` body sample); fixed-X11 `--check` and `--smoke` still exit 0 with exact lines.
- **Forbidden**: treating the first CEF OSR paint callback as proof the page content is rendered, or letting uniform startup frames enter the interactive composer.

## PIT-39: Web/Native visual mismatch from browser defaults and border layout (2026-12-28, gallery parity)
- **Symptom**: gallery Web mode boxes were shifted/scaled vs Native (body equal pixels 63.65%; `box-a` 264x112 vs 240x88; body shifted +8px).
- **Root cause**: browser `body` margin 8px, content-box vs HMI border-box sizing, default button/input styles/text alignment, and `border` consuming content space in CSS border-box while HMI draws it inside width/height.
- **Solution**: web shell reset (margin 0, border-box, overflow hidden, Noto Sans CJK SC font, unstyled left-aligned controls) plus CSS emitter mapping `border` shorthand to inset box-shadow; gate `gate-gallery-parity` compares all 7 sections' native/web boxes and styles in real Chromium (144 nodes).
- **Verification**: `pixi run gate-gallery-parity` -> `GALLERY_PARITY ok sections=7 nodes=144`; planted red without reset fails `layout.rect[0]: native=0 web=8`; Playwright gallery geometry test green; web screenshots body equal 98.61%.
- **Forbidden**: authoring Web/Native parity from a single-target screenshot or assuming browser defaults match the HMI layout contract.

## PIT-40: Structural box parity missed padded text placement (2026-12-28)
- **Symptom**: Native/Web node boxes and colors matched, but HMI button labels sat at the box top-left while Web labels were inset by CSS padding (user screenshots showed "HMI Gallery"/"Layout" misaligned).
- **Root cause**: HMI static/dynamic DrawTextV3 drew on the full node rect ignoring `padding`, while Web text renders inside the padding content box; parity dump did not compare text rects and the 95% pixel threshold tolerated the small shifted-text delta.
- **Solution**: inset HMI DrawTextV3 rects by node padding in `compiler/src/codegen/hmi-layout.ts` and `crates/omnilet-hmi-render/src/dynamic.rs`; make Web controls inherit line-height 1.3; emit and compare `text_rect` (<=1px) in `gate-gallery-parity`.
- **Verification**: planted red -> `text_rect[0]: native=16 web=26`; green -> `GALLERY_PARITY ok sections=7 nodes=144 pixel_min=98.42%`; button text bbox identical `(27,122,70,136)` both targets.
- **Forbidden**: trusting element bounding boxes/styles alone as text-layout parity proof; padded text must be checked at the content-box rect and pixel frame.

## PIT-41: macOS winit+CEF OSR reentrancy/input lag (2026-12-29)
- **Cause/fix**: NSApp pump under winit guard, no schedule hook, per-tick conversion; fixed by async create, CFRunLoopTimer pump, BrowserProcessHandler hook, paint-gen redraw.
- **Verify**: `--smoke` 3x rc=0. **Forbidden**: pump in winit callbacks; per-tick conversion.

## PIT-42: macOS Metal double-sRGB colors (2026-12-29)
- **Cause/fix**: sRGB bytes in `Rgba8Unorm` into `Bgra8UnormSrgb` double-encode (`#1f2937` -> `(100,111,126)`); fixed with non-sRGB target view/pipeline in `render_target_format()`.
- **Verify**: host lib test; live check; acceptance. **Forbidden**: raw sRGB into sRGB target.

## PIT-43: Android skia prebuilt needs NDK r27 libc++; rquickjs iOS bindings absent (2026-12-29)
- **Symptom**: with NDK 25.1.8937393 an Android `.so` linking `omnilet-hmi-render` fails at dlopen with missing `_ZTVNSt6__ndk118basic_stringstream...`; `omnilet-hmi-host --target x86_64-apple-ios` fails on missing `rquickjs-sys/src/bindings/x86_64-apple-ios.rs`.
- **Root cause**: skia-prebuilt 0.159.0 was built with clang 18/NDK r27 libc++ ABI; `rquickjs-sys` ships no iOS bindings by default.
- **Solution**: link HMI Android builds with NDK r27 (`27.2.12479018`) while keeping NDK 25 for default non-hmi builds; for bindgen, prepend NDK clang to `PATH` so bindgen include detection matches the target sysroot (Xcode clang resource headers break sysroot C headers). For iOS, inject `ScriptEngineFactory` (JSC already builds) instead of forcing rquickjs.
- **Verification**: Android JNI lite+hmi build rc=0 and emulator Native frame 8-16ms; default lite no-hmi build rc=0; `omnilet-jsengine-jsc --target x86_64-apple-ios` rc=0.
- **Forbidden**: mixing NDK 25 libc++ with skia-prebuilt libskia.a; assuming rquickjs compiles for iOS without bindgen.

## PIT-44: cfg-gating a public module can break existing examples; switch UI must fail closed (2026-12-29)
- **Symptom**: after gating `omnilet-hmi-host::x11_clipboard` with `not(target_os="macos")`, `cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings` failed on `examples/support/input_followup_stage.rs:15` (unresolved import); Android `switchMode(true)` hid the WebView before checking `nativeHmiCreate`, leaving an empty NativeView when the JNI `hmi` feature or script was missing.
- **Root cause**: public module visibility changed without sweeping examples; UI mode toggle updated visibility before validating session/frame creation.
- **Solution**: gate `x11_clipboard` only with `feature = "desktop"`; in `switchMode` create session, replay section and render first frame before toggling visibility, else stay on Web with an alert.
- **Verification**: `cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings` rc=0; `cargo check -p omnilet-android-jni --target x86_64-linux-android --no-default-features --features lite,hmi` rc=0; Native switch evidence.
- **Forbidden**: hiding a working view before the replacement view has a valid first frame; cfg-gating a public module without compiling `--all-targets`.

## PIT-45: Responsive HMI hidden nodes must stay in the session tree; ImageView must upscale on high-DPI (2026-12-29)
- **Symptom**: hiding the HMI menu via `display: none` pruned its section buttons from the rendered tree, so `nativeHmiTapSection` could not find `selectText` and shell taps stopped changing sections; on a 2x density tablet the Native frame appeared at half size centered inside the content area.
- **Root cause**: generated JS skipped hidden nodes entirely before Rust parsing; Android `ImageView.ScaleType.CENTER_INSIDE` never enlarges a bitmap whose intrinsic pixel size is smaller than the view.
- **Solution**: keep hidden nodes in the dynamic tree (`display: "none"` parsed as `hidden`), skip them in layout/emit only, and let `find_tap_uid` still find their tap methods; use `FIT_CENTER` on Android and `.scaleAspectFit` on iOS with logical CSS-px viewports resized on rotation.
- **Verification**: Android phone/tablet regression passes (Native section tap diff, rotation state, Web return `abc` preserved); iOS `testGalleryNativeSwitchAndStateRetention` passes with portrait/landscape screenshots.
- **Forbidden**: pruning hidden nodes before the session tree; using `CENTER_INSIDE` for scaled-up HMI frames on density > 1.

## PIT-46: Native input needs pointer_tap + hidden IME control; adjustPan/resize pitfalls (2026-12-29)
- **Symptom**: tapping a Native HMI input did nothing; wiring a hidden `EditText` with default window soft-input mode caused the whole shell to pan or resize (tablet viewport collapsed to 960x161).
- **Root cause**: `DynamicSession::tap_at` ignores input nodes; mobile bridges had no input/IME API; hidden input at the screen edge triggers Android adjustPan/adjustResize.
- **Solution**: expose `pointer_tap`/input value/caret/insert/backspace/confirm/blur; use hidden `EditText`/`UITextField` forwarding text, set `android:windowSoftInputMode="adjustNothing"` so keyboard overlays without panning/resizing the HMI frame; dismiss on blur via `DynamicSession::blur_input`.
- **Verification**: Android phone/tablet regression 17/17 (Native keyboard shown, text updates frame, dismissed on blur); iOS `testGalleryNativeInput` passes with `Echo: input=abc` screenshot.
- **Forbidden**: routing input taps through `tap_at`; leaving Android soft input at default pan/resize with a hidden input at the edge.

## PIT-47: iOS Simulator suppresses the software keyboard while Connect Hardware Keyboard is on (2026-12-29)
- **Symptom**: Native input focused and accepted `abc`, but no on-screen keyboard appeared on the iOS Simulator; Android showed it.
- **Root cause**: Simulator per-device preference `ConnectHardwareKeyboard=true` makes iOS suppress the software keyboard; our app only has public `becomeFirstResponder()` (iOS has no force-software-keyboard API). The simulator menu checkmark also stayed on while only the global defaults key was changed.
- **Solution**: quit Simulator, set both global and `DevicePreferences/<UDID>/ConnectHardwareKeyboard` to false in `~/Library/Preferences/com.apple.iphonesimulator.plist` (or toggle I/O > Keyboard > Connect Hardware Keyboard off), restart Simulator/device. Verified by XCUITest screenshot showing the system keyboard.
- **Verification**: `xcrun simctl` screenshot during `testGalleryNativeInput` shows the keyboard; `xcrun simctl spawn ... defaults read com.apple.keyboard.preferences` / plist check; menu mark cleared after device reboot.
- **Forbidden**: assuming iOS app code can force the software keyboard while a hardware keyboard is attached; only Android `InputMethodManager.showSoftInput` can request it explicitly.

## PIT-48: WKWebView package HTML must carry viewport meta before layout (2026-12-29)
- **Symptom**: after skipping injected component CSS for the gallery on iOS, Web mode appeared zoomed/clipped; Android Web was correct.
- **Root cause**: Android injected `<meta name="viewport">` into the served HTML; iOS only injected it via a document-start JS user script, which WKWebView did not apply before first layout, leaving the 980px layout viewport so the `@media (max-width: 899px)` shared rules did not trigger.
- **Solution**: inject viewport meta in `PackageSchemeHandler` HTML responses (and keep the user-script fallback); shared CSS media rules now apply on both platforms.
- **Verification**: `evidence/ios-web-layout.png` shows full mobile layout matching Native; `OmniLetGalleryUITests` Web test passes.
- **Forbidden**: relying on late JS DOM injection for the viewport meta when initial layout is CSS media-query driven.

## PIT-49: iOS WKWebView auto-zooms on focusing an input smaller than 16px (2026-12-29)
- **Symptom**: tapping the Input field in iOS Web mode zoomed the page (controls got larger/clipped) and after dismissing the keyboard the zoom stayed; Native mode did not zoom.
- **Root cause**: WebKit auto-zooms the scroll view when a focused editable has computed `font-size` below 16px. The shared mobile CSS had `.field { font-size: 14px }` (and 12px in the short-height breakpoint). Native input renders its own text and never triggers WebKit focus zoom.
- **Solution**: keep focused editable fields at 16px in the mobile breakpoints (`.field { font-size: 16px }`; short-height height 32px to stay compact). Do not disable zoom with `maximum-scale=1` (hurts accessibility and does not restore zoom).
- **Verification**: `OmniLetGalleryUITests/testGalleryMobileWebInputFocusDoesNotZoom` passes; screenshots `evidence/ios-web-input-focused.png` and `evidence/ios-web-input-restored.png` show unchanged field frames and restored layout after dismiss.
- **Forbidden**: setting input font-size below 16px on mobile Web without an explicit zoom-suppression story.

## PIT-50: Served package HTML without UTF-8 charset renders CJK mojibake on WKWebView (2026-12-29)
- **Symptom**: iOS Web Text section rendered `涓囧簲鐢荤...` instead of `万应画廊`; Native and Android Web were correct.
- **Root cause**: compiled `index.html` had no `<meta charset="utf-8">`, and the iOS `WKURLSchemeHandler` served `Content-Type: text/html` without a charset parameter. Android's `WebResourceResponse` explicitly passed `"utf-8"`, masking the missing HTML declaration.
- **Solution**: emit `<meta charset="utf-8">` in the compiler web shell (`compiler/src/codegen/html.ts`) and append `; charset=utf-8` to text/js/css/json responses in `PackageSchemeHandler`.
- **Verification**: `OmniLetGalleryUITests/testGalleryWebChineseTextRenders` passes; screenshot `evidence/ios-web-text-charset.png` shows `万应画廊` matching Native.
- **Forbidden**: serving compiled web packages without an explicit UTF-8 charset in the HTML head and response headers.

## PIT-51: macOS CEF layout dump misreads stale eval results as action failure (2026-12-29)
- **Symptom**: `gallery_parity.py` failed with `GALLERY_ERROR parity CEF eval timeout` at the `input-focused` state although the page and CEF probe worked.
- **Root cause**: `cef_eval` sends scripts repeatedly for wait/ready/tree evaluations; a delayed response from a previous send could arrive during a single-shot action evaluation. The loop treated any non-matching payload as failure and returned immediately.
- **Solution**: ignore non-matching eval payloads and keep pumping until the matching payload arrives or the deadline expires (`crates/omnilet-gallery/src/layout_dump.rs`).
- **Verification**: `python3 scripts/gallery_parity.py` passes with both `wkwebview` and `cef` engines over 7 sections and 10 states (`GALLERY_PARITY ok`).
- **Forbidden**: treating a single unmatched `cefQuery` payload as a fatal single-shot eval failure while earlier async evals may still respond.

## PIT-52: Android aapt silently omits asset directories starting with underscore (2026-12-30)
- **Symptom**: the shared web font route worked on macOS/iOS but Android Web got `FileNotFoundException: __omnilet-fonts/NotoSansCJKsc-Regular.otf`; the generated asset file existed in `build/generated`, yet `unzip -l app.apk` showed no `.otf`.
- **Root cause**: aapt/AGP asset packaging ignores filenames/directories beginning with `_` (hidden/resource-name rules), so `__omnilet-fonts/` never entered the APK.
- **Solution**: use `omnilet-fonts/` (no leading underscore) in the compiler `@font-face` URL, runtime virtual routes, iOS resource folder, and Android staged assets.
- **Verification**: `unzip -l app-lite-debug.apk | grep .otf` shows `assets/omnilet-fonts/NotoSansCJKsc-Regular.otf`; in WebView `document.fonts.check('16px "OmniLet Sans"') === true` and face status `loaded`.
- **Forbidden**: naming bundled asset directories with a leading `_` or `.` on Android.

## PIT-53: WebKit touch-action: manipulation does not reliably stop WKWebView double-tap zoom (2026-12-30)
- **Symptom**: after D61 added `touch-action: manipulation` to html/body/buttons/inputs in shared CSS, manual iOS WKWebView double-tapping Add item still zoomed/clipped the page.
- **Root cause**: touch-action support in WebKit/WKWebView does not reliably suppress the WKWebView double-tap zoom gesture (WebKit bug 149854 discussion reports parser support without double-tap effect), and the D61 test used XCUITest `doubleTap()` which did not reproduce the native gesture.
- **Solution**: lock zoom at the iOS shell boundary: viewport meta `maximum-scale=1, user-scalable=no` (replacing existing meta), explicit `ignoresViewportScaleLimits = false`, disable `scrollView.pinchGestureRecognizer`, clamp min/max zoom scale to 1 and disable internal double-tap UITapGestureRecognizers on load/finish; keep touch-action for fast tap.
- **Verification**: pinch test `testGalleryWebZoomGesturesDoNotZoom` failed before fix (button frame 0 vs 16 after pinch) and passes after; `PackageSchemeHandlerTests.testViewportMetaDisablesZoomAndReplacesExisting`; full acceptance `pixi run test-ios-gallery-zoom`.
- **Forbidden**: relying on CSS touch-action alone to stop WKWebView double-tap zoom; relying only on XCUITest `doubleTap()` as zoom proof (pinch test is the red-capable gesture proof).

## PIT-54: Whole-region innerHTML replace breaks input focus switch across blur-driven microtask (2026-12-30)
- **Symptom**: iOS/Android Web tapping first input opened keyboard; tapping second input lost focus and dismissed keyboard, unlike Native; tapping a control repeated the same failure after D61/D63 rounds.
- **Root cause**: `dom-adapter.ts` rewritten the whole region via `host.innerHTML` whenever reactive state changed; gallery focus/blur handlers mutated state, and a blur-triggered microtask flushed before the second input received focus, replacing the input DOM nodes and dropping focus/keyboard. Old JSDOM tests focused inputs synchronously after tick and did not model mobile focus ordering.
- **Solution**: incremental keyed DOM morph (`patchChildren`/`patchNode`) reusing existing input elements by `data-key`/`data-omnilet-input-key`, patching attrs/text/children in place, preserving value/selection; restore focus/selection only for keyed moves; keep innerHTML fallback for fake docs without DOM APIs.
- **Verification**: compiler test `keeps input node identity when blur-driven state flush happens before second focus` (red before fix) → green; iOS `testGalleryWebInputFocusSwitchKeepsKeyboard` (red before fix) → green; Android `mobile_gallery_web_regression.py` 20/20 including second focus/keyboard/text (red before fix); compiler 33 files/281 tests.
- **Forbidden**: replacing focused input DOM nodes via `innerHTML` during a focus transition; relying on programmatic `.focus()` after destroying/recreating nodes to preserve mobile keyboard.

## PIT-55: iOS WebKit default tap highlight flashes gray on tapped inputs (2026-12-30)
- **Symptom**: tapping an input in iOS Web Gallery briefly flashed a gray overlay over the field before focus settled; Android Web and Native did not.
- **Root cause**: WebKit's default `-webkit-tap-highlight-color` (semi-transparent gray) paints a transient tap highlight on interactive elements; the shared CSS reset cleared `outline`, `appearance` and `background` but not the tap highlight color.
- **Solution**: add `-webkit-tap-highlight-color: transparent;` to the shared `html, body, button, input, a, [role="button"]` rule in `compiler/src/codegen/html.ts` and mirror it in the iOS legacy injected CSS (`ContainerView.swift`). Keep existing border/background/outline reset; no JS workaround.
- **Verification**: compiler `html.test.ts` asserts the generated base CSS contains the rule; golden HTML/manifest refreshed; compiler 33 files/281 tests; iOS full gallery acceptance `pixi run test-ios-gallery-zoom` (9 UI + 7 unit tests); Android regression 20/20; mac parity gate green.
- **Forbidden**: relying only on `outline:none`/`appearance:none` to suppress iOS tap highlight; fixing this only in Gallery CSS instead of the shared base reset.

## PIT-56: Host shell and page CSS owning independent responsive breakpoints produced duplicate navigation on tablet landscape (2026-12-30)
- **Symptom**: iPad landscape showed two navigation columns: the host shell sidebar plus Gallery's own `.menu`; portrait and phone layouts looked different from desktop.
- **Root cause**: iOS/Android host shells chose tablet/phone layout from their own dp/pt thresholds (600/500; 164pt sidebar), while Gallery CSS independently switched at `max-width: 899px` and hid `.menu` only below 899. On iPad landscape the shell left a 916px content viewport (>899), so the page rendered its desktop menu too; a second issue was `.menu { display: none }` on standalone H5 relying on the demo shell.
- **Solution**: adopted D65 (A+D): app owns one adaptive navigation (compact top tabs / medium rail / expanded sidebar); host shells keep only the top app bar and full-width surface; breakpoints and dimensions come from `packages/rule-schema/layout-tokens.json` and are checked across CSS/HMI/iOS/Android.
- **Verification**: `python3 scripts/gen_layout_tokens.py --check`; compiler 281 tests; iPad real `scripts/test_ios_gallery_zoom.sh` 9 UI + 7 unit green; Android real `mobile_gallery_web_regression.py` 20/20; `python3 scripts/gallery_parity.py` ok.
- **Forbidden**: letting host shell and page CSS each define navigation ownership or breakpoints independently; hiding a page's only navigation below a breakpoint in anticipation of a demo shell.

## PIT-57: Some Android 11/MTK devices suppress the WebView sandboxed renderer process on cold start (2026-12-30)
- **Symptom**: on DW_M81 (Android 11, WebView 90.0.4430.210) the WebView stayed blank in Web mode; CDP `/json` listed the page URL, but `Runtime.evaluate` timed out; logcat showed `ActivityManager: bringUpServiceLocked, suppress to start service!` and `cr_ChildProcessConn: Fallback to ... SandboxedProcessService1` repeatedly.
- **Root cause**: the device ROM's ActivityManager suppresses the isolated WebView renderer service during cold start (even after deferring `loadUrl` until window focus/resume); `new WebView`/renderer startup never completes and the app process itself stays healthy. This is device/OS behavior, not gallery JS.
- **Solution**: for this test device use the device-side WebView multiprocess setting: `adb shell cmd webviewupdate disable-multiprocess` (restore with `enable-multiprocess`). Keep the app code clean; do not add timing hacks such as post-delayed loadUrl. Re-test Web/Native gallery flows after toggling.
- **Verification**: `adb -s <serial> shell cmd webviewupdate disable-multiprocess`; expect logcat `page started`/`page finished` and `servePackage` responses, `mobile_gallery_web_regression.py --serial <serial>` 20/20; on real Android WebView page renders and input/rotation/Native all pass.
- **Forbidden**: treating a blank WebView on such a device as an app rendering bug; leaving `disable-multiprocess` on without recording the restore command.

## PIT-58: iOS real-device build/launch requires the full trust + signing + keychain + device-trust chain (2026-12-30)
- **Symptom**: `xcrun devicectl list devices` first showed `unavailable` / `pairingState=unsupported`; later build failed `Signing for OmniLetDemo requires a development team`; `xcodebuild` hung at codesign until a macOS keychain dialog was approved; install succeeded but launch failed `profile has not been explicitly trusted by the user`; an auto-locked iPad makes `xcodebuild test` hang on `Unlock xuewen的iPad to Continue`.
- **Root cause**: physical iOS needs Developer Mode + USB Trust, an Xcode Apple ID Team with automatic signing and provisioning, macOS keychain consent for the Apple Development private key, device-side trust of the developer app, and an unlocked screen during XCUITest. macOS needs no vendor driver; Xcode 26.5 `devicectl` is sufficient.
- **Solution**: unlock/Trust -> enable Developer Mode -> Xcode Settings > Accounts add Apple ID -> select the same Team for `OmniLetDemo`, `OmniLetDemoTests`, `OmniLetDemoUITests` -> approve the `codesign` keychain dialog (Always Allow) -> on device Settings > General > VPN & Device Management trust the Apple Development app -> keep the device unlocked/awake; use Team ID `DEVELOPMENT_TEAM=...` and real UDID for `xcodebuild`.
- **Verification**: `xcrun devicectl list devices` shows `connected`; `xcrun devicectl device info details --device <id>` shows `developerModeStatus: enabled`, `pairingState: paired`, `tunnelState: connected`, `ddiServicesAvailable: true`; `security find-identity -v -p codesigning` lists Apple Development; `OMNILET_IOS_DEVICE=1 OMNILET_IOS_UDID=<udid> DEVELOPMENT_TEAM=<team> bash scripts/test_ios_gallery_zoom.sh` passes.
- **Forbidden**: asking for or printing Apple ID passwords/2FA codes; adding osx-64 to `pixi.toml` for this; claiming real-device pass from simulator green.

## PIT-59: iOS 26 real WebView exposes DOM buttons to XCUITest and makes label queries ambiguous (2026-12-30)
- **Symptom**: iPad real UI tests failed `Failed to tap "Input" Button: Multiple matching elements found` because `app.buttons["Input"]` matched both the host shell button and the WebView DOM menu button; after switching to page-owned navigation, native HMI tests also needed responsive coordinate targets and tests failed when a previous test left the device landscape.
- **Root cause**: real iOS WebView accessibility exposes HTML `<button>` labels alongside native controls; host shell and page both had labels like `Input`/`Text`; fixed `0.296` screen coordinates only fit one device/layout; orientation is device-global state.
- **Solution**: give host controls stable accessibility identifiers (`shell-Native`, `shell-Web`, `shell-More`) and `hmi-view` for native surface; test Web navigation via `webView.buttons[label]` (wait for heading `Gallery section: <lower>` after tap); test Native navigation via `hmi-view` normalized coordinates computed from the compact/medium/expanded token geometry; set `XCUIDevice.shared.orientation = .portrait` in `setUp`.
- **Verification**: real iPad `testGalleryMobileWebRegression`, `testGalleryNativeSwitchAndStateRetention`, `testGalleryNativeInput`, `testGalleryWebZoomGesturesDoNotZoom` pass in `TEST SUCCEEDED`; Android uses CDP rects + HMI coordinates and passes 20/20.
- **Forbidden**: querying `app.buttons["Input"]` without a unique identifier when WebView content can expose the same label; relying on a hard-coded screen coordinate or previous-test orientation.

## PIT-60: Android arm64 JNI build needs spaced bindgen flags and pipefail-safe version lookup (2026-12-30)
- **Symptom**: adding `--abi arm64-v8a` failed in two ways: rquickjs bindgen received target triple `aarch64-unknown-linux-android26-I/.../include` (invalid version), and building on macOS exited 56 from `curl` while resolving the Rust channel date under `set -euo pipefail`.
- **Root cause**: shell conditional expansion `${VAR:+ -I$VAR}` needs a literal leading space before `-I`; `curl | awk '/date/ {print; exit}'` closes the pipe early and `pipefail` turns curl's SIGPIPE into rc 56.
- **Solution**: add the space in `scripts/build_android_jni.sh` for both `-I` and `-isystem` branches; make `awk` consume the whole channel TOML and print in `END`; install/provide the `aarch64-linux-android` Rust std target and use the NDK `aarch64-linux-android26-clang` linker.
- **Verification**: `bash scripts/build_android_jni.sh --flavor lite --with-hmi --abi arm64-v8a` succeeds and emits `jniLibs/arm64-v8a/libomnilet_android.so`; Gradle `-PomniletAbi=arm64-v8a` builds the APK and real-device regression 20/20.
- **Forbidden**: substituting sed for the script fixes; removing `pipefail` to hide the curl error.

## PIT-61: linux-64 pixi workspace makes `./omnilet.sh mcp ...` fail on macOS (2026-12-30)
- **Symptom**: `./omnilet.sh mcp setup` on macOS died in pixi with `unsupported-platform` (`osx-64` not in `platforms = ["linux-64"]`); after adding `osx-64` it failed lock/solver (`Lock-file version 7` newer than local pixi 0.67.2, postgresql `__osx >=13.3`).
- **Root cause**: D52 keeps the pixi workspace linux-64 only and uses native host tooling on macOS, but only the `gallery` tasks had a Darwin bypass in `omnilet.sh`; `mcp`/`agents` still passed through `pixi run`. `mcp-cli.py` also counted pixi-only seats (local-serena) as mandatory failures even when the workspace does not support the host platform.
- **Solution**: `omnilet.sh` routes `mcp`/`mcp-setup`/`mcp-status` and `agents`/`agent-sync` directly to `python3` on Darwin; `mcp-cli.py` reads `[workspace].platforms` and marks a missing pixi env as skipped/unsupported when the host platform is not in the workspace list (Linux behavior unchanged: still a failure). Do not add `osx-64` to `pixi.toml` (D52).
- **Verification**: `./omnilet.sh mcp setup` exits 0 and reports `local-serena - skipped (...)`, npm seats `ok`; `scripts/test_entry_contract.py` (Darwin fake-uname routing) and `scripts/test_mcp_gate.py` (platform support mapping) pass; `bash -n omnilet.sh`.
- **Forbidden**: adding `osx-64` to `pixi.toml` to make macOS commands work; treating a platform-unsupported pixi-only seat as an install failure on that host.
