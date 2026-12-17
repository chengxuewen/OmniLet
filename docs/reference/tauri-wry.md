# Tauri + wry — Rust WebView shell and cross-platform WebView library (the Windows/macOS standard-mode building blocks)

> Profile | Snapshot: 2026-12-17 | repos: `tauri-apps/tauri` HEAD `c19b653` @ 2026-12-17 (dev); `tauri-apps/wry` HEAD `53c99f5` @ 2026-12-13 (dev) | Licenses (measured 2026-12-17): **Apache-2.0 OR MIT** for wry (Cargo.toml) and the npm API package; GitHub API reports Apache-2.0 for the tauri repo — permissive, compatible with OmniLet's Open Core boundary; retain notices.

## Profile

- **Lineage**: Tauri is a Rust-hosted desktop/mobile app toolkit built on the system WebView; wry is the separate cross-platform WebView library extracted for Tauri and reusable on its own (winit/tao window + a system WebView).
- **Governance/funding**: Tauri Programme within The Commons Conservancy; company/community ecosystem with commercial tooling around it. Active daily commits.
- **Activity/versions (measured 2026-12-17)**:
  - `tauri-apps/tauri`: 113,734 stars / 4,296 forks / 1,506 open issues; latest stable crates.io/npm `tauri` 2.13.1, `@tauri-apps/api` 2.13.0, `@tauri-apps/cli` 2.13.1; `tauri` 3.0.0-alpha.7 pre-release published 2026-12-13.
  - `tauri-apps/wry`: 5,105 stars / 629 forks / 227 open issues; latest release `wry-v0.58.2` (2026-11-26); Cargo.toml reports Rust edition 2024, rust-version 1.92.
- **Platforms**: Windows (WebView2), macOS/iOS (WKWebView), Linux (WebKitGTK), Android; README examples cover Windows, macOS, iOS, Android and Linux (X11/Wayland notes).
- **In one line**: wry is the library OmniLet's Windows/macOS standard mode should use directly; Tauri itself is the strongest reference for Rust-side IPC, capability/permission wiring, and embedder/runtime layering.

## Architecture Essentials

- **wry (the WebView layer)**:
  - Requires a running event loop and a window handle implementing `HasWindowHandle`, or a GTK container on Linux; typically paired with `tao` or `winit`.
  - Platform bindings in the workspace: Windows `webview2-com` 0.39 + Windows bindings; Apple `objc2-web-kit` (WKWebView / WKURLSchemeHandler / WKScriptMessageHandler); Linux `webkit2gtk` 3 + `soup3` + GTK.
  - Supports main-window and child webviews (`build_as_child`), custom protocols/asset serving, initialization scripts, IPC handlers, navigation handlers and downloads (API surface in the crate).
  - Linux caveat: GTK event-loop integration is required (`gtk::init`, manual iteration alongside winit/tao); X11-only by default unless built through GTK (`build_gtk` / `gtk::Fixed`).
- **Tauri runtime (the shell)**:
  - Core process in Rust + system WebView process (Tauri's process model guide describes the multi-process split and least-privilege motivation, similar in spirit to Electron's process isolation).
  - Workspace layering: `tauri` (app/runtime API), `tauri-runtime` (runtime abstraction), `tauri-runtime-wry` (wry-backed implementation), `tauri-macros`, `tauri-utils`, `tauri-build`, `tauri-codegen`; separate CLI/bundler/JS API packages.
  - IPC: "Asynchronous Message Passing" with two primitives — **Commands** (request/response `invoke`, JSON-RPC-like, governed by permissions/capabilities) and **Events** (fire-and-forget lifecycle/state messages, also permission-controlled).
  - Security model: capability/permission manifests and command scopes restrict what the frontend can invoke; brownfield and isolation patterns are documented; CSP and asset-protocol scope are part of the security guide.
  - Embedded frontend assets are served through a custom protocol (asset protocol) or a dev server in development.

## Features and Capabilities

- System-WebView rendering: small install footprint versus bundled Chromium, no own browser engine.
- Rust-first hosting, strong permission/capability model, plugin API (filesystem, HTTP, dialog, updater, etc.) and CLI/bundler toolchain.
- wry reusable standalone: embed a WebView in any Rust windowed app without adopting Tauri's whole app framework.
- Tauri v2 covers desktop and mobile; updater and signed-update tooling exist in the plugin ecosystem.
- Linux backend is WebKitGTK — the exact engine OmniLet's D16/D18 rulings retired for standard Linux mode.

## Pros

- wry is already the ruled implementation library for OmniLet's Windows/macOS standard mode (D3/D18); using it avoids inventing platform WebView bindings.
- Rust-native host side fits OmniLet's workspace, invariants and `WebViewBackend` abstraction; wry's event-loop ownership matches the "host pumps, container never hijacks the host loop" rule.
- Tauri's IPC + capability/permission design is the most directly comparable Rust precedent for OmniLet's bridge permission lane (D8-3 / D29): commands vs events, scoped capabilities, manifest-driven authorization.
- Active project with frequent releases and a broad plugin/bundler ecosystem; permissive dual license.

## Cons

- **System WebView fragmentation**: WebView2/WKWebView/WebKitGTK differ in CSS/JS/feature support and update timing; OmniLet must test per-platform rather than assume Chrome parity.
- **Linux wry is not an option for OmniLet standard mode**: WebKitGTK's systemic issues were the reason D16/D18 moved Linux to CEF; retaining wry Linux would split kernel behavior again.
- wry is a comparatively thin abstraction: OSR/compositing, raw GPU texture integration and fine-grained request interception are less exposed than CEF; HMI composition still needs platform-specific work.
- Tauri is an application toolkit, not a mini-program container: its app model, plugin API surface and permission vocabulary do not map one-to-one onto signed offline packages/capability words.
- Linux builds have GTK/X11/Wayland packaging constraints; Windows depends on WebView2 runtime availability.

## Adopts for OmniLet

1. **wry as the Windows/macOS standard-mode backend** -> implement the frozen `WebViewBackend` trait on top of wry; keep Linux on `CefBackend`.
2. **Tauri runtime abstraction split** -> mirror the `tauri-runtime` / `tauri-runtime-wry` separation in OmniLet's render/webview contracts: platform-agnostic contract crate + backend crates (`omnilet-webview` / `omnilet-cef` / future wry backend).
3. **Commands + Events IPC vocabulary** -> model the native bridge as request/response commands plus one-way events, with a single permission-checked dispatch point (D8-3).
4. **Capability/permission manifests** -> reference for the permission lane (D29): per-capability grants, plugin scopes, and declaration in the app manifest.
5. **Asset protocol + offline local scheme** -> cross-check `WebViewBackend::load_offline_dir` behavior and scheme naming (`app://`) on WebView2/WKWebView.
6. **Brownfield/isolation embedding patterns** -> reference for host-app embedding forms and isolation if a future slice needs an iframe-like sandbox boundary.

## Avoids

1. **wry on Linux standard mode** — retired by D18; do not reintroduce a WebKitGTK dependency on the Linux standard path.
2. **Adopting Tauri's app framework or plugin API wholesale** — OmniLet's product is a container SDK + compiler; Tauri's JS API names and app lifecycle are not OmniLet's.
3. **Treating system WebViews as a uniform rendering target** — verify rendering/feature deltas per platform; the compiler's browser-target assumptions cannot silently assume Chromium.
4. **Exposing an unrestricted plugin surface** — Tauri's own capability model exists precisely because raw commands are dangerous; OmniLet must keep first-use interception and signed app identity in front of dispatch.

## Sources + snapshot date

- Repos and metrics: https://github.com/tauri-apps/tauri (HEAD `c19b653`, 2026-12-17) and https://github.com/tauri-apps/wry (HEAD `53c99f5`, 2026-12-13); GitHub API measured 2026-12-17.
- wry README and Cargo.toml (platform engines, features, version 0.58.2, edition/MSRV, license): https://github.com/tauri-apps/wry
- Tauri architecture doc: https://tauri.app/concept/architecture/
- Tauri process model: https://tauri.app/concept/process-model/
- Tauri IPC (commands/events, permissions): https://tauri.app/concept/inter-process-communication/
- Registry measurements 2026-12-17: crates.io `tauri` 2.13.1 / `wry` 0.58.2; npm `@tauri-apps/api` 2.13.0 / `@tauri-apps/cli` 2.13.1.
