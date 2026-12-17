# Capacitor — Ionic/OutSystems' system-WebView app container (the mainstream wrapper-container baseline)

> Profile | Snapshot: 2026-12-17 | repo HEAD `76ab8b1` @ 2026-12-15 (ionic-team/capacitor, main) | latest release 9.2.0 @ 2026-12-11 | License: **MIT** — permissive, compatible with OmniLet's Open Core boundary; retain the notice.

## Profile

- **Lineage**: successor to Cordova-style hybrid apps from the Ionic team (Ionic now part of OutSystems, shown as "An OutSystems Company" in the docs); current docs version v9.
- **Governance/funding**: company-backed open source (Ionic/OutSystems) with a large plugin ecosystem and community plugins.
- **Activity (measured 2026-12-17)**: 17,304 stars / 1,355 forks / 135 open issues; latest npm `@capacitor/core` 9.2.0; docs specify iOS 16+, Android 8+ (Chrome WebView 60+), and modern desktop browsers.
- **Platforms**: iOS, Android, Web/PWA officially; desktop via community targets (e.g. Electron); Cordova plugin compatibility layer.
- **In one line**: the textbook "web app in a native shell" container — a clean reference for plugin bridges and bundled-web-asset workflows, and a clear illustration of everything OmniLet's container/compiler adds beyond a plain WebView wrapper.

## Architecture Essentials

- **Source-of-truth is a web app**: `capacitor.config` points at a built web directory (`webDir`); `npx cap sync` copies the web bundle into the native projects and updates native dependencies. The native shell (iOS `UIViewController`/WKWebView, Android `Activity`/system WebView) loads the bundled assets; the `server` config block carries local-scheme options (`iosScheme`/`androidScheme`) and development/live-reload settings.
- **Native bridge**: the native runtime (iOS/Android bridge objects, documented in the iOS/Android core API pages) exposes config, events (`triggerJSEvent`) and plugin invocation to JavaScript.
- **Plugin model**: plugins are usually async, Promise-based calls from JavaScript into Swift/Kotlin/Java implementations; plugins can be bundled in the app or distributed as npm packages; a web implementation can accompany a plugin; plugin methods return typed data serialized across the bridge (`CAPPluginCall` on iOS; Android bridge/plugin base classes).
- **Events**: native-to-JS notification via `triggerJSEvent` on `window`/`document` or plugin event listeners; all serialized across the JS/native boundary.
- **Web fallback**: Web/PWA is a first-class target; APIs without a native implementation can fall back to browser implementations. Cordova plugins are supported through a compatibility layer.
- **No own renderer**: rendering is entirely the system WebView's; Capacitor adds app lifecycle, config, native API access and tooling around it.

## Features and Capabilities

- Official plugin set covering camera, filesystem, preferences, network, clipboard, share, geolocation, notifications, HTTP, screen reader, etc.; large community plugin registry and Cordova compatibility.
- Cross-platform JS API with iOS Swift and Android Kotlin/Java implementations; custom native code hooks in both native projects.
- Web/PWA deployment alongside app-store builds; live-reload/dev server for development; CLI (`cap sync/run/build`) and configuration schema.
- Security guidance covers WebView configuration, CSP, and safe handling of bridge data (docs guides/security exist).
- Current docs version v9; active monthly-ish release cadence (9.2.0 on 2026-12-11).

## Pros

- Minimal native shell, familiar web toolchain, low adoption friction; works with any modern web framework.
- Mature, documented plugin/bridge ergonomics and Cordova migration story; permissive MIT license and large community.
- Clear separation between built web bundle (`webDir`) and native projects — simple mental model for packaging.
- PWA/web fallback demonstrates a useful multi-target capability matrix.

## Cons

- **System WebView only**: rendering consistency, GPU access, cold start and frame control inherit WKWebView/Android WebView limits; no self-drawn/HMI path.
- **Bridge overhead and semantics**: JSON-serialized async calls; synchronous calls are not the norm; heavy plugin traffic can bottleneck (documented bridge data types are limited compared with direct C bindings).
- **No mini-program runtime**: no offline-package signing/rollback, no capability-word permission lane, no compiler to platform-native targets; these are OmniLet's product core and would all have to be built separately.
- Runtime/WebView feature support varies by OS version; older Android WebView enforcement is a deployment concern.
- "Live update" of the web bundle is not the default app-store-compliant story; production updates typically go through native rebuilds/releases or separate paid/live-update tooling (outside core OSS).
- Plugin quality and maintenance vary across the community ecosystem.

## Adopts for OmniLet

1. **Plugin API shape (typed JS API + native plugin + optional web implementation)** -> reference for OmniLet's capability/native bridge registry and the permission-checked dispatch point (D8-3/D29).
2. **`webDir` bundle-copy workflow + local scheme config** -> compare with OmniLet's offline package unpack/serve path and `load_offline_dir`; keep the package format signed rather than a loose directory copied into the shell.
3. **Native bridge object + plugin event pattern** -> compare with OmniLet's channel protocol and `WebViewBackend::register_bridge`; keep async/batched calls for heavy traffic.
4. **Cordova compatibility layer concept** -> only as a future migration lesson if OmniLet needs third-party bridge compatibility; not a near-term requirement.
5. **PWA/web fallback capability matrix** -> useful input for the compiler's H5 target and for documenting per-platform supported APIs.

## Avoids

1. **WebView-only container scope** — OmniLet's standard mode is a WebView path, but HMI self-draw and the compiler/package/signing stack are core; do not let the architecture collapse into "Capacitor + signature".
2. **Loose web assets without package signing/rollback** — Capacitor copies a web dir into the native project; OmniLet requires signed manifests, per-file hashes and crash-loop rollback semantics (D8/D30).
3. **Unrestricted plugin surface** — Capacitor plugins are trusted native code; OmniLet must bind dispatch to a signed app identity and capability grants.
4. **Assuming one WebView behavior across OS versions** — target-version floors and feature tests are required for the standard-mode H5 runtime.
5. **Copying the full plugin catalog** — OmniLet should ship a minimal capability set and audit permissions per capability word, not mirror dozens of plugins.

## Sources + snapshot date

- Repo, README and metrics: https://github.com/ionic-team/capacitor (HEAD `76ab8b1`, 2026-12-15); GitHub API measured 2026-12-17 (17,304 stars, MIT).
- npm registry `@capacitor/core` latest 9.2.0 and license: https://registry.npmjs.org/@capacitor/core/latest measured 2026-12-17.
- Docs homepage/FAQ (v9, platform support): https://capacitorjs.com/docs and https://capacitorjs.com/docs/getting-started/faqs
- Config (`webDir`, `server` scheme settings) and workflow (`npx cap sync`): https://capacitorjs.com/docs/config and https://capacitorjs.com/docs/basics/workflow
- Core API pages (bridge config, `triggerJSEvent`, plugin calls): https://capacitorjs.com/docs/core-apis/ios and https://capacitorjs.com/docs/core-apis/android
