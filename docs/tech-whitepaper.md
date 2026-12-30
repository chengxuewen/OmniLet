# Technical Whitepaper: Cross-Platform Lightweight Mini-Program Engine and HMI Render Architecture

> English-only since 2026-12-15 (D33); the former Chinese original lives in git history.

> **D51 product-scope note (2026-12-23)**: external mini-program compilation targets are retired; OmniLet focuses on its own high-performance embeddable runtime and industrial HMI/configuration. The engine/container architecture below (Rust dual-mode, JSC/V8/rquickjs matrix, self-draw HMI) remains the technical baseline; references to mini-program platforms and "multi-end" wording are background/competitor context, not product promises.

**Document version**: V4.0.2 (errata: §3.2/§9/§10 engine matrix and metric split aligned, 2026-10-16 doc-audit; D51 scope note 2026-12-23; D66 renderer backend architecture note 2026-12-30)
**Audience**: system architects, client-side engineers, HMI/IVI developers, technical decision makers
**Core tech stack**: Rust, WRY, Skia/WGPU, QuickJS/V8, WebView2/WebKitGTK/WPE

---

## Abstract

As enterprise digital transformation deepens and intelligent-cockpit (HMI) and industrial-control scenarios explode, "dynamic business" and "super apps" have become mainstream trends. Container technology represented by FinClip and WeChat Mini Programs achieves dynamic code delivery, but traditional solutions are mostly built on C++, Java, or Electron, and face engineering pain points: high memory footprint, many security vulnerabilities, poor cross-platform consistency, bloated package size, and uncontrollable frame rates in high-performance HMI scenarios.

This whitepaper presents a **new-generation cross-platform lightweight mini-program engine and hybrid render architecture built on Rust**. The architecture has dual-mode operation:
1. **Standard mode**: built on `wry`, driving the OS-native browser engine — for regular desktop and mobile apps.
2. **HMI extreme-performance mode**: fully removes the global browser dependency, adopting the hybrid architecture of "in-house GPU render engine + on-demand local WebView", meeting automotive-grade/industrial-grade millisecond-startup and absolutely smooth requirements.

This whitepaper systematically dissects the underlying principles, cross-framework integration (Qt/Flutter) strategies, the missing-engine fallback chain, and Linux-ecosystem distribution — end-to-end authoritative technical guidance for building an enterprise-grade SDK.

---

## Chapter 1: Introduction and Technical Background

### 1.1 Industry Status and Challenges

Embedding Web views inside apps for dynamic UI updates has become the norm. But traditional integration routes have significant defects:
*   **Electron / CEF route**: bundles a full Chromium kernel; +150MB per app, extremely high memory — unfit for lightweight SDK embedding or resource-constrained HMI devices.
*   **Pure native GUI route**: no dynamic-update capability; every UI change requires recompiling and shipping.
*   **FinClip-class mini-program containers**: solve dynamism, but their cores are closed-source and heavily bound to specific-platform WebViews — hard to deep-customize or performance-tune with Rust.

### 1.2 Why Rust?

Rust offers **memory safety (no GC pauses)**, **fearless concurrency**, and **excellent C ABI compatibility**. A mini-program SDK built in Rust embeds seamlessly — as a static or dynamic library — into existing C++ (Qt), Dart (Flutter), or pure-Rust host apps, without dragging in a heavy runtime.

---

## Chapter 2: Core Concept — Does the SDK Use a Browser Engine?

**Conclusion: yes, but by scenario it splits into two schools: "global dependency" and "local on-demand".**

### 2.1 The Browser Engine's Role in the SDK

FinClip and WeChat alike rely on browser engines for rendering. But in the mini-program architecture the browser engine is stripped of its traditional "web browsing" nature, reduced to a pure layout-and-paint pipeline:
1.  **DOM/BOM amputation**: to stop malicious mini programs from over-privileged access, the SDK must block the standard APIs that touch the DOM directly, such as `window.document`.
2.  **Resource localization**: the engine no longer loads HTML/CSS from the public internet; an interceptor reads the dynamically-delivered `.zip` offline packages from the local sandbox cache.
3.  **Dual-engine separation**: the render layer uses the system WebView (Blink/WebKit); the logic layer uses an independent JS engine (V8/QuickJS); the two talk over IPC.

### 2.2 School Comparison Matrix

| Trait | Traditional web page | Electron / CEF | FinClip / MP SDK | Rust WRY (standard mode) | Rust HMI (extreme mode) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Render kernel** | browser's own | bundled Chromium | system WebView / X5 | system WebView (`wry`) | in-house GPU engine (Skia/WGPU) |
| **JS execution** | main-thread shared | Node.js + V8 | independent JSCore / V8 | independent QuickJS / V8 | independent QuickJS / V8 |
| **Package size delta** | 0 | ~150MB+ | ~20MB | **~5MB** | **~10MB** |
| **Security** | low | medium | high (sandbox) | **very high (Rust memory safety)** | **very high (physical isolation)** |
| **Fit** | web pages | heavy desktop software | cross-end dynamism | lightweight cross-end apps | vehicle HMI / industrial panels |

---

## Chapter 3: Core System Architecture (Dual-Thread Model)

Regardless of the render base, the design uses the classic **dual-thread/multi-process model**, keeping UI rendering and business logic absolutely isolated.

### 3.1 Architecture Panorama

```text
┌───────────────────────────── Host Application ─────────────────────────────┐
│                                                                             │
│   ┌──────────────────────────────────────────────────────────────────┐     │
│   │                mini-program engine SDK (Rust core)                │     │
│   │                                                                   │     │
│   │  [Render Thread] ◄══════ IPC (JSON-RPC / RingBuffer) ══════►     │     │
│   │       │                                          [Logic Thread]   │     │
│   │   ┌───┴────────────────────┐                        ┌───┴────┐    │     │
│   │   │ render backend (swappable) │                   │QuickJS │    │     │
│   │   │ A: WRY (WebView)       │                        │(logic) │    │     │
│   │   │ B: Skia/WGPU (in-house)│                        │        │    │     │
│   │   │ C: local off-screen WV │                        │        │    │     │
│   │   └───┬────────────────────┘                        └───┬────┘    │     │
│   │       │                                                   │         │     │
│   │  ┌────┴──────────────────────────────────────────────────┴────┐    │     │
│   │  │                Native Bridge (Rust FFI)                     │    │     │
│   │  │  - custom protocol interception                             │    │     │
│   │  │  - hardware API mapping (camera, FS, Bluetooth, CAN bus)    │    │     │
│   │  │  - lifecycle management (onLoad, onShow)                    │    │     │
│   │  └─────────────────────────────────────────────────────────────┘    │     │
│   └───────────────────────────────────────────────────────────────────┘     │
└─────────────────────────────────────────────────────────────────────────────┘
```

### 3.2 Core Modules

1.  **Logic layer**: the JS engine is selected by the **flavor matrix** (D5 ruling; see architecture.md §⑦): iOS = JavaScriptCore (system-provided, ObjC glue bridge); Android/Linux/Windows = V8 (rusty_v8, determinism + JIT ceiling); embedded/lightweight lite flavor = rquickjs. Hermes is removed (React Native ecosystem-specific). This environment has no `window` and no `document` — only a clean ECMAScript environment plus the SDK-injected global APIs.
2.  **IPC bridge**: when the logic layer updates the UI (e.g. `setData()`), it sends the diffed JSON/patch data to the render layer over IPC; when it needs a native capability, it sends the request to the Rust host, which performs the native operation and calls back.

---

## Chapter 4: Render Mode One — Standard Lightweight Mode (WRY-based)

For regular desktop and mobile apps: minimal package size and fast adoption.

### 4.1 Technology Choices

*   **Render base**: the `wry` crate. It bundles no browser; it drives each OS's native WebView (Windows: WebView2, macOS: WKWebView, Linux: WebKitGTK).
*   **Responsibility**: parse the mini-program framework's HTML/CSS output, run CSS animations, composite layers, and present to screen.

> ⚠️ **errata (D16+D18, 2026-12-14)**: the Linux column of the bullet above no longer applies — Linux standard mode runs the **CEF kernel** (bundled `libcef.so`), and wry-Linux support is retired; Windows and macOS keep wry. §4.2 onward (offline package, request interception) holds for both backends.

### 4.2 Offline-Package Management and Request Interception

The core mini-program experience is "instant open". Using `wry`'s custom-protocol feature, requests redirect into the locally unpacked filesystem:
```rust
use wry::WebViewBuilder;

let webview = WebViewBuilder::new()
    .with_custom_protocol("app".into(), move |request| {
        let path = parse_local_zip_path(request.uri());
        let content = std::fs::read(path).unwrap_or_default();
        http::Response::builder().body(content.into()).unwrap()
    })
    .build(&window)?;
```

### 4.3 Standard Mode's Limits

Depending on the system WebView, in HMI-grade or extremely performance-sensitive scenarios you face slow cold start (500ms+), high memory baseline (50MB+), and no direct low-level GPU access. Hence Chapter 5's HMI mode.

---

## Chapter 5: Render Mode Two — HMI Extreme-Performance Mode (De-Browsered, In-House Engine)

In IVI (in-vehicle infotainment) or industrial-control scenarios, pursuing maximum performance and draw quality means abandoning the WebView as the global render base entirely.

### 5.1 Why HMI Must Be De-Browsered

*   **Render pipeline overhead**: the HTML→DOM→CSSOM→Layout→Paint chain is too heavy for the dashboard's "display on gear engagement" millisecond requirement.
*   **Uncontrollable frame rate**: JS GC and browser main-thread blocking easily cause frame drops.
*   **Restricted GPU access**: no efficient integration of 3D vehicle models or realtime shaders.

### 5.2 In-House Draw-Engine Stack (Rust Ecosystem)

No browser means we handle text shaping, vector drawing, and GPU submission ourselves. The Rust ecosystem has mature building blocks:

| Component | Recommended crate / solution | Role |
| :--- | :--- | :--- |
| **2D render backend** | `skia-safe` (preferred) or `vello` | replaces the browser's Blink/Skia layer; emits draw calls directly |
| **GPU abstraction** | `wgpu` | cross-platform safe GPU API over Vulkan/Metal/OpenGL ES |
| **Layout** | `taffy` | Flexbox-layout subset, replacing the CSS layout engine |
| **Text shaping** | `rustybuzz` + `cosmic-text` | replaces the browser's HarfBuzz; glyph shaping and multilingual line breaking |
| **Image decoding** | `image` or hardware decode APIs | decode images into GPU textures |

**Renderer backend architecture (D66, 2026-12-30)**: the CPU reference backend is `skia-safe` CPU raster with Qt Graphics View-inspired scene/item/spatial-index/dirty-viewport semantics, retained as default, determinism oracle and no-GPU fallback. An optional GPU accelerator follows Qt Quick Scene Graph-inspired geometry/material batching, texture/glyph atlases and render-thread snapshots on `wgpu`; it is probed and feature-gated, with explicit observable fallback to CPU (software adapters such as llvmpipe are not treated as hardware GPU evidence). Embedded Linux (no GPU) reuses the CPU pipeline with framebuffer/DRM/KMS presentation; an MCU profile (Slint-inspired `no_std` tiny software renderer, line/full framebuffer, compiled static UI) is a separate future profile, not a compile flag on this engine. See `docs/modules/hmi-backend-architecture.md` and `docs/plans/hmi-backend-architecture/PLAN.md`.

### 5.3 Mapping Mini-Program DSL to Native Rendering

Developers keep writing Vue-like syntax, but at packaging time the compiler emits no HTML — it emits a **custom binary render instruction stream (Display List)**.
*   The **logic layer (QuickJS)** runs business code and produces state changes.
*   Patch data is pushed to the **render layer (Rust)** through shared memory.
*   The render layer updates scene/index state and triggers damage-clipped CPU rasterization (and, when the optional GPU accelerator is enabled and probed, GPU redraws) of dirty rectangles only — load drops dramatically.

### 5.4 Local WebView Component (On-Demand Picture-in-Picture)

Giving up the global browser does not give up Web entirely: loading third-party H5 campaign pages or rich-text protocols still needs it. The strategy is **off-screen rendering (OSR)**:

1.  **Linux (WPE WebKit)**: strongly prefer the embedded-oriented WPE WebKit over standard WebKitGTK. WPE natively renders into EGLImage or DMA-BUF, feeding the in-house engine directly as GPU textures.
2.  **Windows (WebView2 Composition)**: host visuals via `ICoreWebView2CompositionController`, converting D3D surfaces into texture IDs the in-house engine understands.
3.  **Event pass-through**: the in-house engine captures touches; hit-testing inside a `<web-view>` region serializes coordinates over IPC and replays a click inside the local WebView's JS environment.

---

## Chapter 6: Cross-Framework Integration (Qt / Flutter)

Few projects write the whole host app in Rust from scratch; the Rust SDK usually embeds into existing C++ (Qt) or Dart (Flutter) projects.

### 6.1 Common Ground: the C ABI Boundary

Rust cannot expose rich structs directly to other languages; it exports flattened C-style APIs via `#[no_mangle] pub extern "C"`, with `cbindgen` generating the `.h` headers. The core currency is **opaque pointers** and **native window handles**.

### 6.2 Integrating into Qt (C++)

*   **Approach**: create a `QWidget` container, force Qt to give it a native window (`winId()`), extract the underlying `HWND` (Windows) / `NSView*` (macOS) / `Window` (X11), and pass it to the Rust SDK's `sdk_create(handle)`.
*   **Difficult parts**: macOS needs an Objective-C++ bridge to obtain the Cocoa view; on window resize, `resizeEvent` notifies Rust to resize the WebView or in-house render viewport.
*   **Build**: link the Rust-built `.so`/`.dll` through a CMake `IMPORTED` target.

### 6.3 Integrating into Flutter (Dart)

Flutter has its own draw engine (Skia/Impeller) and uses no native controls — harder than Qt.

*   **Option A: Platform View (officially recommended)**: register the Rust-created native window handle as a Platform View inside the widget tree. Watch for focus stealing and DPI misalignment on Windows.
*   **Option B: Texture off-screen rendering (for HMI mode)**: with Chapter 5's in-house engine, render into a pixel buffer and feed it to the Dart side via Flutter's `ExternalTexture` — perfect UI fusion.
*   **Option C: separate always-on-top window (compromise)**: skip embedding; pop a top-level native window. Nearly zero development cost, but the UI is disjointed.

### 6.4 Cross-Language IPC and Two-Way Communication

*   **Rust → host**: Rust defines C-style callback function pointers (EventCallback) that the host passes in at init. Note: if Rust fires the callback on a secondary thread, the C++/Dart side must marshal back to the main thread (e.g. Qt's `QMetaObject::invokeMethod`).
*   **Host → Rust**: the host calls Rust's exported `extern "C"` command functions directly.

---

## Chapter 7: Cross-Platform Compatibility and the Fallback Chain

Standard mode's `wry` depends on the OS-native WebView; a target machine missing the engine is a production reality. The design is a multi-level fallback chain.

### 7.1 Engine Detection and Repair Matrix

| OS | Preferred engine | Missing risk | Auto-repair (bootstrapper) | Last-resort fallback |
| :--- | :--- | :--- | :--- | :--- |
| **macOS/iOS** | WKWebView | 0% | none needed (OS-kernel-level component) | none |
| **Windows** | WebView2 | medium (Win7/8 or unpatched) | silently download and run Microsoft's official `WebView2 Bootstrapper` | find a local Edge/Chrome and launch an external browser window with `--app=URL`, talking over WebSocket |
| **Linux** | WebKitGTK 4.1 | high (old distros / minimal installs) | no silent install like Windows; depends on the package manager | prompt the user to install dependencies, or degrade to local-server + external browser mode |

> ⚠️ **errata (D16+D18, 2026-12-14)**: the Linux row of this matrix is superseded — the Linux standard-mode engine is the **bundled CEF kernel**, whose runtime dependency closure is listed in `crates/omnilet-container/SDD.md` CEF-04; the "degrade to external browser" fallback is removed on every platform (D12-add2). The Windows row's `--app=URL` last resort is likewise removed; the Bootstrapper tier stands.

### 7.2 Why Not Bundle CEF as the Fallback?

CEF would guarantee 100% render consistency everywhere with its own engine, but its 200MB+ footprint betrays the "lightweight SDK" design intent, and `cef-rs`'s multi-process model is very complex to integrate. The strategy stands: **system-native first, external browser as the last resort**.

> ⚠️ **errata (D16+D18, 2026-12-14)**: this section is superseded for Linux. WebKitGTK's systemic fragmentation (missing dev headers on minimal installs, distro-version divergence, the glibc 2.34 wall on the conda-forge route) outweighed the footprint argument, so Linux standard mode **does bundle CEF** and the external-browser tier is gone (D12-add2). Windows/macOS keep the system-native-first strategy unchanged.

---

## Chapter 8: Linux Ecosystem Analysis and Packaging

Distributing an app that depends on `libwebkit2gtk-4.1-0` on Linux is a recognized industry pain.

### 8.1 Version-Fragmentation Predicament

*   `libwebkit2gtk-4.1` (libsoup3-based) ships by default only on **Ubuntu 22.04+** and newer distros.
*   Ubuntu 16.04 / 18.04 / 20.04 provide only the old `4.0` API (libsoup2), out of standard support. Forcing a build/run on old systems causes serious ABI conflicts and segfaults.

### 8.2 Distribution Options and Decision

| Format | Mechanism | WebKitGTK support | Verdict |
| :--- | :--- | :--- | :--- |
| **Bare binary (.bin)** | runs directly against host system libraries | 🔴 terrible (breaks on old systems) | ❌ not recommended |
| **AppImage** | SquashFS self-extracting image, grabs all `.so` files | 🟡 marginal (multi-process web process tends to white-screen; balloons to 300MB+) | ⚠️ use with caution |
| **Flatpak** | sandboxed, depends on the GNOME Platform runtime | 🟢 **perfect** (runtime ships a fully-configured WebKitGTK 4.1, ignoring the host glibc) | ✅ **strongly recommended** |
| **Native packages (.deb/.rpm)** | declares deps; apt/yum pulls them | 🟢 good (idiomatic Linux) | ✅ recommended with CI |

**Architecture decision**: for standard mode (WebKitGTK-dependent), **Flatpak is the only elegant engineering answer**.

> ⚠️ **v4.0.2 errata (D16, 2026-10-19)**: that judgment applies to standalone desktop-app distribution; the premise does not hold for OmniLet's **embedded SDK** scenario (a host will not change its distribution form for one child control). The Linux standard-mode endgame becomes the **CEF default kernel** (bypassing WebKitGTK's systemic fragmentation), with Flatpak demoted to an optional packaging form. The HMI-mode conclusions below are unchanged. Flatpak shifts the burden of maintaining the large WebKit dependency tree to the GNOME community, keeping the SDK's own package in the few-MB range. For HMI mode (in-house engine), freed from the WebKitGTK dependency, distribution can be a bare binary or a lightweight AppImage.

---

## Chapter 9: Expected Performance Metrics

Versus traditional Electron or heavy-CEF solutions, the Rust-based architecture delivers these breakthroughs:

> **Metrics split by flavor** (D5 add1-② ruling + 2026-10-16 doc-audit correction): lite = the rquickjs embedded/HMI flavor; standard = the V8/JSC desktop-mobile default flavor (including the HMI wry mode). The standard column's Linux x86_64 V8 baseline numbers are measured and locked (mvp-checklist G2, D47; no renderer/CEF, no V8 snapshot tuning, JSC/iOS not measured under D44); the lite column's numbers are ruled commitments.

| Metric | lite (rquickjs) | standard (V8/JSC) | Electron / CEF |
| :--- | :--- | :--- | :--- |
| **Cold start** | **< 50ms** | **6.319ms** measured baseline (Linux x86_64 V8 C-ABI probe, D47; pre-snapshot) | > 1500ms |
| **Memory baseline** | **< 15MB** | **17.223MB** measured peak RSS (Linux x86_64 V8 C-ABI probe, D47) | > 150MB |
| **SDK binary size** | **< 5MB** | **48.0MiB** (50,312,032B) measured stripped V8 probe delta vs minimal stub (D47) | > 150MB |

> **Standard baseline measurement note (D47, 2026-12-18)**: fixed Linux x86_64 host, rustc 1.97.1, release stripped C-ABI probe over omnilet-abi v8 only, fixed counter web/dev fixture, 2 warmup + 10 measured runs, GNU `time %M` wait4 child peak RSS; logic `firstFrameMs` 6.315ms is spawn-to-first `OM_EVENT_FRAME` (setData), not rendered paint. Evidence: `docs/plans/mvp-roadmap/evidence/phase5/perf/g2-standard.json`; raw samples and gaps there. G2 records measured baseline numbers only (no new pass/fail thresholds); JSC/iOS remains blocked under D44.
| **IPC latency** | **< 0.5ms (shared memory)** | < 2ms | > 5ms |
| **Frame-rate stability** | **rock-steady 60/120 FPS** | depends on system WebView / self-draw mode | GC-prone frame drops |

---

## Chapter 10: Summary and Selection Guide

Building a FinClip-class cross-platform mini-program engine is, in essence, building a restricted, dynamically-loadable sandboxed environment. By business scenario, the whitepaper's final decision tree:

```text
Requirement assessment: what is your core scenario?
 ├── Regular desktop/mobile app: small size + cross-end dynamism
 │    ├── render base      ──► [standard mode] (wry + system WebView)
 │    ├── JS engine        ──► flavor matrix (standard = V8/JSC · embedded lite = rquickjs, D5)
 │    ├── host integration ──► Qt(winId) / Flutter(Platform View)
 │    ├── fallback chain   ──► Win: Bootstrapper; Linux: bundled CEF kernel (D18), no --app= tier
 │    └── Linux distro     ──► shipped tree with the CEF runtime; Flatpak optional (D16)
 │
 └── Vehicle HMI / industrial panel: extreme performance + GPU control
      ├── render base      ──► [HMI mode] (Skia/WGPU in-house scene graph)
      ├── layout/text      ──► taffy + rustybuzz (no DOM/CSS)
      ├── web needs        ──► local on-demand instances (WPE OSR off-screen texture)
      ├── host integration ──► Flutter (ExternalTexture) or Qt (OpenGL interop)
      └── core advantage   ──► zero browser baggage; Kanzi/Qt-grade native performance
```

The unified architecture described here exploits Rust's safety and the modern graphics stack. Whether empowering existing Qt/Flutter business as a lightweight SDK, or rebuilding the render pipeline as an HMI base, it provides a solid, flexible, future-proof technical foundation.
