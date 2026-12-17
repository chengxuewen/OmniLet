# CEF — Chromium Embedded Framework (the Linux standard-mode kernel OmniLet already depends on)

> Profile | Snapshot: 2026-12-17 | repo HEAD `0b90c4d` @ 2026-12-16 (chromiumembedded/cef, master) | License: **BSD-3-Clause** (the LICENSE.txt text is the three-clause BSD form; GitHub API reports `NOASSERTION` only because the file uses a custom header) — permissive, compatible with OmniLet's Open Core boundary; binary redistribution must retain the notice.

## Profile

- **Lineage**: founded by Marshall Greenblatt in 2008 as a thin, stable embedding API over Google Chromium, aimed at third-party applications rather than Chrome itself. CEF3 is built on Chromium's multi-process Content API.
- **Governance/funding**: maintained by the chromiumembedded project; current infrastructure includes sponsored binary builds (CEF Automated Builds); the README claims "over 100 million installed instances" (project claim, not independently measured here).
- **Activity (measured 2026-12-17)**: 4,951 stars / 700 forks / 214 open issues; HEAD 2026-12-16; binary releases track Chromium's train closely.
- **Platforms**: Windows, macOS, Linux; 32/64-bit builds (the automated index also carries platform variants).
- **In one line**: the bundled-Chromium option OmniLet picked for Linux standard mode (D16/D18) — maximum web compatibility at the cost of a CEF runtime tree and a Chromium-bound update cadence.

## Architecture Essentials

- **Multi-process (CEF3)**: a browser process hosts the host-facing API (`CefApp`, `CefClient`, `CefBrowser`, `CefFrame`); renderer processes execute Blink/V8 and JavaScript; GPU and utility processes follow Chromium's Content model. Entry point is either a single executable or a separate sub-process executable.
- **Message loop integration**: the host embeds CEF's message loop into its own pump (or uses external message-pump mode); this maps directly onto OmniLet's host-owned pump contract (invariant 4).
- **Off-screen rendering (OSR)**: `CefRenderHandler` (view-rect/root-screen-rect hooks and paint callbacks) lets the host receive frames instead of a native browser window; useful when the host owns composition or does its own drawing.
- **Offline resources and interception**: `CefSchemeHandlerFactory` / request handlers cover custom schemes and request interception; this is the mechanism behind loading an unpacked offline package from disk instead of the network.
- **JS bridge surfaces**: V8 extensions/handlers and the generic message router provide async/sync JavaScript-to-native bindings.
- **Lifecycle and runtime config**: `CefSettings` controls cache, subprocess path, logging, locales and command-line switches; `CefLifeSpanHandler` owns browser creation/closing.
- **Distribution**: binary distributions ship prebuilt `libcef` and supporting files per platform and release branch.

## Features and Capabilities

- Full Chromium HTML5/CSS/JS, DevTools remote-debugging protocol, WebGL/3D, media stack, printing/PDF hooks.
- OSR/windowless rendering, custom schemes, request interception/filtering, asynchronous JS bindings and message router.
- Multi-language bindings exist (C#/CefSharp, Java/CEF, Go, Python, Delphi); Rust integrates directly through `cef-rs` bindings (the route `crates/omnilet-cef` uses).
- Same-day measured release artifacts (CEF Stable `156.0.35+gee5e2fa+chromium-156.0.8078.149`, 2026-12-14):
  - linux64 standard `.tar.xz` 513.0 MB; linux64 minimal 250.3 MB
  - windows64 standard 276.8 MB; minimal 136.3 MB
  - macosx64 standard 274.2 MB; minimal 111.9 MB

## Pros

- Mature, battle-tested Chromium embedder; consistent rendering engine across Linux/Windows/macOS instead of relying on each system WebView.
- Fine-grained host control: OSR, custom schemes, navigation/request policy and JS bindings are first-class APIs.
- Security fixes arrive as Chromium CVEs are addressed in new release branches; the update path is explicit.
- Matches OmniLet's Linux standard-mode ruling (D16/D18); Windows/macOS can keep the small system-WebView path while Linux ships this runtime.

## Cons

- **Large deliverable**: the compressed Linux standard archive is ~513 MB and the runtime tree must be installed/updated alongside the host app; packaging/distribution (deb/rpm, dependency fields) is a real slice, not a detail.
- **Update burden**: CEF tracks Chromium branches; the host must keep up with security releases rather than owning a slow-moving fork.
- **C++ API/ABI complexity**: `cef-rs` is a binding over a large C++ surface; subprocess entry-point rules and multi-process shutdown are error-prone (already captured in OmniLet's CEF slice findings).
- **OSR is not free**: paint callbacks, damage/repaint policy, input routing and frame pacing become host responsibilities.
- Not a lightweight HMI renderer: no path to bypass DOM/CSS layout and browser overhead; HMI still needs the separate self-drawn mode.

## Adopts for OmniLet

1. **CEF as the Linux standard-mode backend** -> keep the existing `CefBackend` direction (`crates/omnilet-cef`), and treat Chromium-branch tracking + CEF updates as a first-class release task.
2. **Offline scheme/request interception** -> `crates/omnilet-cef`'s serving path for signed offline packages (`app://`-style local serving) and the `cage.rs` navigation/resource policy.
3. **Host-owned message pump** -> reinforces `WebViewBackend::pump_drive` / `pump_timeout` extension slots and architecture invariant 4.
4. **OSR API shape** -> reference for the planned local-WebView-in-HMI composition (if that path is pursued); verify rendering API details against the vendored CEF headers before use (project rule #22).
5. **Security update discipline** -> a documented CEF/Chromium version-pin policy and a release checklist item; the CVE bulletins are the upstream signal CEF itself points to.

## Avoids

1. **Relying on a full Chromium UI/browser shell** (tabs, URL bar, profile sync) — OmniLet only needs the embedded runtime and offline package serving.
2. **Treating Chromium's own sandbox as the product security boundary** — architecture §6-b explicitly declines that; OmniLet's boundary is the manifest/signing/permission model.
3. **Shipping CEF without a pinned version and update path** — an unpinned kernel turns into a CVE backlog; pin + update slice is mandatory.
4. **Using CEF on Windows/macOS where the system WebView path (wry) is ruled** — avoid duplicating the kernel there unless a future measurement justifies it.

## Sources + snapshot date

- Repository README + LICENSE.txt: https://github.com/chromiumembedded/cef (HEAD `0b90c4d`, 2026-12-16); GitHub API repo metrics measured 2026-12-17.
- CEF General Usage (architecture, processes, OSR, message loop, request handling, message router): https://chromiumembedded.github.io/cef/general_usage
- CEF project page (doc index, sandbox/update docs): https://chromiumembedded.github.io/cef/
- CEF Automated Builds index (stable version and archive sizes): https://cef-builds.spotifycdn.com/index.json measured 2026-12-17; downloads page https://cef-builds.spotifycdn.com/index.html
- OmniLet internal context: `docs/architecture.md` §⑦ and `crates/omnilet-container/SDD.md` (CEF-01..14).
