# OmniLet Whitepaper

## High-Performance Embeddable Light-App Runtime and HMI Platform

> English-only since 2026-12-15 (D33); the former Chinese original lives in git history.

**Version**: 1.1 (positioning revision, D51)
**Date**: December 2026 (v1.0.1 October 2026)
**Brand**: OmniLet

---

## Abstract

OmniLet is a high-performance, embeddable light-app runtime for devices, edge systems, automotive hosts, enterprise apps, and the Web. It lets developers write one unified DSL/TS codebase and compile it into its own signed runtime package, which runs inside the company's container SDK with hot updates, sandboxing, permissions, and an operations console. The runtime targets demanding visualization scenarios including high-performance charts, tables, animations, 3D, and industrial HMI/SCADA configuration screens.

Under D51 (2026-12-23), external mini-program platform compilation (WeChat, Alipay, Feishu, Quick App) is retired as a product target. The product focus is: **one owned runtime across devices and hosts; AI-generated or hand-written light apps run safely, controllably, and fast; industrial HMI/configuration as the first vertical wedge.**

---

## 1. Industry Background and Challenges

Mobile and embedded software face these core contradictions:

- **Long release cycles**: native app updates wait on store review or firmware release trains, and cannot respond quickly to operational or marketing changes.
- **Weak dynamism**: traditional H5 performs poorly in demanding scenarios, while native dynamic solutions face platform restrictions and fragmentation.
- **Complex visualization demands**: industrial, automotive, financial, and IoT domains need high-performance charts, 3D, and SCADA HMI, but generic WebView and mini-program platforms have hard capability and frame-rate ceilings.
- **Poor embeddability**: enterprises and device makers want to embed business modules into existing apps or panels as light apps, but lack a lightweight runtime with a unified management loop.
- **AI-era governance gap**: AI makes application code cheap to produce, which increases the need for a governed runtime that controls permissions, signatures, isolation, hot updates, and performance on constrained devices.

OmniLet is designed to resolve these contradictions.

---

## 2. OmniLet Platform Overview

OmniLet is a light-app platform of the **"one runtime + governed delivery"** shape. It consists of three major parts:

- **Compiler and packager**: compiles unified DSL/TS code into OmniLet's own runtime packages (and a Web build), with signing, subpackaging, and delta updates. External mini-program platform targets are retired by D51.
- **In-house container SDK**: embeds into host apps and devices, provides the light-app runtime, and supports hot updates, security sandboxing, native-capability bridging, and multiple render paths.
- **Management console and designer**: provides release review, canary rollout and rollback, monitoring/analytics, and visual assembly (the designer ships from Phase 2 onward; see §8 Roadmap).

**One-sentence definition**:

> OmniLet is a high-performance, embeddable light-app runtime that lets AI-generated or hand-written apps run safely and fast across devices and hosts, with industrial HMI/configuration as its first vertical wedge.

---

## 3. Core Architecture

```text
┌─────────────────────────────────────────────────────────┐
│                    Developers / Designers                │
│   unified DSL / TS / visual drag-and-drop / design import│
└─────────────────────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────┐
│              OmniLet compiler and packager               │
│   AST transform / conditional compile / target adapter / │
│   subpackaging / delta / manifest signing                │
└─────────────────────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────┐
│         own runtime package (Web build) + signature      │
└─────────────────────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────┐
│                OmniLet in-house container SDK            │
│  JS engine / render engine / native bridge / sandbox /   │
│  offline-package management / lifecycle                  │
│  ┌───────────────────────────────────────────────────┐  │
│  │  standard WebView path + HMI self-draw path         │  │
│  │  (GPU, WebGL / WebGPU, workers, dirty-rect redraw)  │  │
│  └───────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────┐
│                   OmniLet management console             │
│  app mgmt / release / canary / review / monitoring /     │
│  analytics                                               │
└─────────────────────────────────────────────────────────┘
```

**Workflow**:

1. Developers build with the unified DSL/TS, or drag pages together in the visual designer.
2. The compiler generates the own-runtime package (Web build) with an app manifest and signatures.
3. Packages upload to the management console for review and release.
4. The container SDK inside the host app or device checks for updates and delta-downloads offline packages.
5. Signatures are verified; the package loads into the sandbox.
6. Pages render, native capabilities are invoked, and instrumentation feeds monitoring.

---

## 4. Core Capabilities

### 4.1 Compilation and Packaging (own runtime target)

OmniLet compiles one codebase to the following targets:

| Target | Support level | Notes |
|---|---|---|
| In-house container | Primary | runs OmniLet light apps directly, supports hot updates and signatures |
| H5 / Web | Supported | outputs a standard Web build for browsers or WebViews; the same Web target package is consumed by the container runtime |
| External mini-program platforms (WeChat/Alipay/Feishu/Quick App) | Retired by D51 | not part of product scope or roadmap; WeChat-target code/rules/tests/deps were removed by the D51 cleanup slice (2026-12-23) |

**Compilation capabilities**:

- Unified DSL/TS with table-driven rules; the kernel is replaceable (Babel v1, SWC candidate later).
- Conditional compilation and platform API leveling for the remaining runtime targets and hosts.
- Component polymorphism: the same component maps to the own-runtime implementation and to DOM on Web.
- Subpackaging and delta updates: smaller packages, incremental updates.
- Manifest signing: every shipped byte is covered by the fail-closed verification chain.

### 4.2 In-House Container and Hot Updates

The OmniLet container SDK is the platform's core differentiator: an embeddable runtime with high-performance rendering and a managed release loop.

**Core features**:

- **JS engine**: rquickjs (lite) / V8 (standard) / JSC on supported Apple hosts, configurable per flavor.
- **Render engine**: WebView standard rendering, native rendering, hybrid rendering, self-drawn HMI rendering (Track H post-MVP; standard mode is the current implemented path).
- **Native bridge**: two-way JS↔native communication with async batched calls.
- **Security sandbox**: permission control, signature verification, storage isolation, network allowlist.
- **Offline-package management**: download, cache, verify, version switching, rollback.
- **Embedding**: iOS UIView/VC, Android View/Fragment, Web iframe/WebComponent (note: WebComponent/iframe are shell options for embedding the container into a host web page; page-component drawing is uniformly standard HTML tags + class conventions — see the architecture doc).
- **Lifecycle**: launch, foreground/background, routing, multi-instance, destruction.

**Hot-update flow**:

1. The management console releases a new offline-package version.
2. The container SDK checks for updates and delta-downloads.
3. Signature verification, decryption, unpacking.
4. Silent version switch; takes effect on next launch.
5. Supports canary release, A/B testing, forced updates, and rollback.

### 4.3 High-Performance Render Engine

The OmniLet container targets demanding visualization scenarios where generic WebView and mini-program platforms hit ceilings:

| Capability | Generic WebView / mini-program platforms | OmniLet container |
|---|---|---|
| High-performance charts | limited; large datasets stutter | native rendering path targets massive-data charts |
| Tables | virtual scrolling helps, but performance is capped | native rendering path targets smooth scrolling |
| Animation | unstable frame rate | GPU-accelerated HMI path targets stable 60/120fps |
| 3D | restricted or WebView-dependent | WebGL / WebGPU and custom shaders supported |
| SCADA HMI | essentially infeasible; needs WebView | self-draw HMI path targets industrial-grade configuration screens |
| Multithreading | no Worker support | Worker tiers supported; rendering and logic separated |
| WASM | restricted | supported within engine constraints |

**Technical highlights and current limits**:

- **GPU access**: WebGL/WebGPU and custom shaders on the HMI path; Three.js, PixiJS, Konva, and similar libraries are target ecosystem inputs.
- **Multithreaded rendering**: Workers separate rendering from logic so the UI never blocks.
- **Native render path**: optionally map UI components to native controls for the best scrolling and animation performance.
- **Real-time data channel**: WebSocket + delta updates, supporting SCADA HMI high-frequency data refresh.
- **Honesty note**: the full HMI self-draw renderer remains post-MVP Track H (D36 card 1, A); today's measured performance evidence (G2) is a V8 C-ABI logic probe without renderer/CEF, so renderer-level benchmarks are a required acceptance gate (A1, repurposed by D51) before performance positioning claims.

### 4.4 Visual Designer

For designers and operations staff: drag-and-drop page assembly.

- **Drag-and-drop assembly**: component drag, configuration, data binding, event orchestration.
- **Design-file import**: Sketch / Figma design files to code.
- **Theming**: global styles, dark mode, responsive layout.
- **Preview and release**: live preview, one-click release.
- **Code interoperability**: visual assembly and code development convert into each other.
- **Phase note**: the designer is out of MVP scope (D5 addendum 4); it ships from Phase 2 onward and is a prerequisite for the industrial HMI/configuration wedge, subject to a later ruling.

### 4.5 Security Sandbox and Permission System

- **Sandboxed execution**: light apps run in an isolated sandbox and cannot touch host-sensitive data.
- **Permission control**: grants at app, page, and API granularity.
  > ⚠️ **Errata (D29, 2026-12-14)**: "app, page and API granularity" is the product-level phrasing. The authoritative model is one **capability word** (declaration = grant = audit) with **app-level prompting**; page granularity does not exist in the model, and per-API prompting is explicitly rejected (D5-add5 layer 3). A hot update that declares a new capability prompts on its first use. This errata annotates the English definition; it does not reword it.
- **Signature verification**: offline packages are signed to prevent tampering.
- **Storage isolation**: each light app's storage is independent.
- **Network allowlist**: restricts which domains a light app may reach.
- **Audit log**: records all sensitive operations.

### 4.6 Management Console and Operations Loop

- **App management**: create, configure, version.
- **Review and release**: submit for review, human/automatic review, release.
- **Canary release**: roll out by user, device, or region.
- **A/B testing**: parallel versions with data comparison.
- **Monitoring and alerting**: launch latency, crashes, white screens, update success rate.
- **Analytics**: PV/UV, retention, conversion, page performance.
- **CDN management**: offline-package distribution, caching strategy.

---

## 5. Technical Advantages

| Advantage | Notes |
|---|---|
| **One owned runtime, many hosts** | same package model across Linux/Android/Windows/macOS/Web and Qt/Flutter C ABI hosts |
| **In-house container, hot updates** | bypasses app-store review and firmware trains; business modules update dynamically |
| **High-performance rendering path** | charts, tables, animation, 3D, industrial HMI/SCADA configuration (HMI self-draw is Track H, benchmark-gated) |
| **Embeddable** | lightweight SDK embeds into apps, devices, and panels; multiple embedding forms |
| **Designable UI** | visual designer + code development, dual mode (Phase 2) |
| **Security sandbox** | permissions, signatures, isolation, audit — protects the host |
| **Operations loop** | release, canary, monitoring, analytics in one place |
| **AI-era governance** | runtime enforces sandbox, permissions, signing, and performance for AI-generated code |
| **Open ecosystem** | component market, template market, plugin market |

---

## 6. Application Scenarios

- **Industrial IoT and equipment**: device monitoring, SCADA HMI, configuration screens, edge panels.
- **Telematics**: in-vehicle light apps, instrument/control panels.
- **Smart city**: large-screen visualization, real-time data dashboards.
- **Enterprise embedded apps**: approvals, expense reports, HR, CRM inside owned apps.
- **Finance apps**: wealth management, insurance, account opening, customer service.
- **AI-generated light apps**: apps authored by AI agents that must run inside a governed, signable runtime.

---

## 7. Comparison with Existing Solutions

| Dimension | WeChat MP | FinClip | Taro / uni-app | **OmniLet** |
|---|---|---|---|---|
| Target scope | platform-only | own container + WeChat migration | compiles to many external ends | **own runtime + Web; external mini-program targets retired (D51)** |
| Hot updates | platform-controlled | own-container hot updates | depends on platform | **own-container hot updates** |
| Embeddability | cannot embed into own apps | embeddable | DIY integration | **embeddable** |
| High-performance 3D | restricted | WebView-dependent | depends on target platform | **self-draw HMI path (Track H; standard path today)** |
| SCADA HMI | essentially infeasible | needs WebView | restricted | **self-draw HMI path (Track H)** |
| Visual design | none | FinClip Studio | limited | **drag-and-drop designer (Phase 2)** |
| Management console | WeChat console | complete | none | **complete** |
| Security sandbox | platform-provided | available | depends on platform | **in-house sandbox** |

---

## 8. Roadmap

**Phase 1: MVP (0–6 months)**

- Unified DSL/TS and compiler/package pipeline targeting the own runtime and Web.
- Container SDK (Linux/Android first; iOS blocked on real macOS resource) with base components and APIs.
- Management console basics: app management, release, monitoring.
- External mini-program targets are retired by D51; WeChat-target code cleanup landed 2026-12-23 (Web-only compiler).

**Phase 2: Performance and Vertical Expansion (6–12 months)**

- HMI self-draw renderer first slice (Track H) and renderer-level performance benchmarks against WebView/CEF/Flutter/Qt baselines.
- Visual designer Beta (required for industrial HMI/configuration).
- First vertical wedge: lightweight industrial/device/edge/automotive HMI configuration runtime/SDK with 1-2 design partners.
- Canary release, A/B testing.

**Phase 3: Ecosystem and Industry (12–24 months)**

- Component market, template market.
- SCADA HMI industrial suite.
- Multithreaded rendering, WebGPU.
- Open platform; third-party developer onboarding.

---

## 9. Summary

OmniLet is a high-performance, embeddable light-app runtime. It resolves enterprises' and device makers' pain points in dynamic delivery, hot updates, high-performance visualization, embeddability, and runtime governance for AI-generated code. Through one owned runtime and a governed delivery loop, OmniLet lets light apps run safely and fast across devices and hosts, targeting demanding scenarios including high-performance charts, tables, animation, 3D, and industrial SCADA HMI/configuration; external mini-program platform compilation is retired by D51.

**OmniLet's vision: make light apps run safely and fast everywhere, make industrial visualization within reach.**

---

*This whitepaper is based on public technology research and community practice; concrete implementation details are subject to the final product documentation.*

---

*Errata record: v1.0.1 (2026-10-16; D29 note added 2026-12-14 under §4.5) — per the user rulings in decisions.md D5 addendum 3/4: §2 designer gains a phase note (not in MVP; from Phase 2); §4.2 WebComponent embedding form gains a mechanism-clarification note. v1.1 (2026-12-23, D51) — external mini-program platform compilation targets retired; positioning revised to high-performance embeddable light-app runtime with industrial HMI/configuration as first vertical wedge; A1 repurposed to renderer-level performance benchmark; visual designer remains Phase 2 and HMI self-draw remains Track H post-MVP. D51 cleanup landed 2026-12-23 (Web-only compiler; WeChat code removed); A1 record-only benchmark recorded 2026-12-23.*
