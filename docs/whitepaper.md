# OmniLet (万应) Whitepaper

## Multi-End Light-App Container Platform

> **Translation note**: this file is the English rendering of the Chinese original
> `docs/whitepaper.zh.md` (v1.0.1, verbatim user text per D2). The Chinese original is
> authoritative: in any discrepancy, the original rules and this translation yields.
> The user reviews this translation chapter by chapter (D2 addendum, batch 5).

**Version**: 1.0.1 (errata edition)
**Date**: October 2026
**Brand**: OmniLet (万应)

---

## Abstract

OmniLet (万应) is a light-app container platform built for multi-end release and runtime. It lets developers write one codebase on a unified tech stack and compile-release it to external mini-program platforms such as WeChat, Alipay, Feishu, and Quick App; at the same time, its in-house container SDK gives the company's own apps the ability to run light apps — hot-updatable, embeddable, UI-designable — with support for demanding visualization scenarios including high-performance charts, tables, animations, 3D, and SCADA HMI.

OmniLet's core value: **develop once, release to many ends; own container, dynamic updates; high-performance rendering, industrial-grade visualization.**

---

## 1. Industry Background and Challenges

Mobile internet has entered the stock-era: apps grow more complex and business iteration keeps accelerating. Enterprises face these core contradictions:

- **Long release cycles**: every native app update must pass app-store review, and cannot respond quickly to marketing campaigns or operational strategy changes.
- **High multi-end cost**: WeChat, Alipay, Feishu, and Quick App are independent platforms; one business needs several codebases, and maintenance cost is very high.
- **Weak dynamism**: traditional H5 performs poorly, and native dynamic solutions (e.g. React Native) have hot updates restricted by the platforms.
- **Complex visualization demands**: industrial, financial, and IoT domains need high-performance charts, 3D, and SCADA HMI, but mini-program platforms are limited.
- **Poor embeddability**: enterprises want to embed business modules into existing apps as light apps, but lack a unified container and management system.

OmniLet is designed precisely to resolve these contradictions.

---

## 2. OmniLet Platform Overview

OmniLet is a light-app platform of the **"compile-time multi-end + runtime container"** shape. It consists of three major parts:

- **Multi-end compilation engine**: compiles unified DSL/TS code into mini-program packages for WeChat, Alipay, Feishu, Quick App, and other platforms.
- **In-house container SDK**: embeds into the company's own apps, provides the light-app runtime, and supports hot updates, security sandboxing, and native-capability bridging.
- **Management console and designer**: provides operational capabilities such as visual assembly, release review, canary rollout and rollback, and monitoring/analytics (the designer ships from Phase 2 onward; see §8 Roadmap).

**One-sentence definition**:

> OmniLet lets an enterprise cover every mini-program platform with one codebase, gives its own apps FinClip-grade light-app runtime capability, and supports industrial-grade high-performance visualization.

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
│                OmniLet multi-end compile engine          │
│   AST transform / conditional compile / per-platform     │
│   injection / subpackaging / delta                       │
└─────────────────────────────────────────────────────────┘
                            │
        ┌───────────────────┼───────────────────┐
        ▼                   ▼                   ▼
┌───────────────┐   ┌───────────────┐   ┌───────────────┐
│  WeChat MP    │   │  Alipay MP    │   │  Feishu MP    │
└───────────────┘   └───────────────┘   └───────────────┘
        │                   │                   │
        └───────────────────┼───────────────────┘
                            ▼
┌─────────────────────────────────────────────────────────┐
│                OmniLet in-house container SDK            │
│  JS engine / render engine / native bridge / sandbox /   │
│  offline-package management                              │
│  ┌───────────────────────────────────────────────────┐  │
│  │  high-perf render engine: WebGL / WebGPU / threads │  │
│  │  / native rendering                                │  │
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
2. The multi-end compile engine generates each platform's code package.
3. Packages upload to the management console for review and release.
4. The container SDK inside the company's own apps checks for updates and delta-downloads offline packages.
5. Signatures are verified; the package loads into the sandbox.
6. Pages render, native capabilities are invoked, and instrumentation feeds monitoring.

---

## 4. Core Capabilities

### 4.1 Multi-End Compilation and Release

OmniLet compiles one codebase to the following target platforms:

| Platform | Support level | Notes |
|---|---|---|
| WeChat Mini Program | ✅ Full | WeChat is the baseline syntax; compatible with WXML/WXSS/JS |
| Alipay Mini Program | ✅ Full | auto-converts payment, login, and custom-component differences |
| Feishu Mini Program | ✅ Full | auto-replaces Feishu login, payment, messaging, and other APIs |
| Quick App | ✅ Supported | handles syntax differences, outputs `.rpk` packages |
| In-house container | ✅ Native | runs OmniLet light apps directly, supports hot updates |
| H5 / Web | ✅ Supported | outputs a Web build for browsers or WebViews |

**Compilation capabilities**:

- Conditional compilation: platform differences handled via `#ifdef`-style directives.
- Platform API leveling: one unified API facade; platform-native calls underneath.
- Component polymorphism: the same component renders to different implementations per platform.
- Subpackaging and delta updates: smaller packages, incremental updates.

### 4.2 In-House Container and Hot Updates

The OmniLet container SDK is the platform's core differentiator, benchmarked against FinClip but adding multi-end compilation and high-performance rendering.

**Core features**:

- **JS engine**: QuickJS / V8 / Hermes, configurable.
- **Render engine**: WebView rendering, native rendering, hybrid rendering, self-drawn rendering.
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

The OmniLet in-house container ships with a high-performance render engine that breaks through the capability limits of WeChat/Alipay/Feishu-class platforms.

| Capability | External platforms (WeChat/Alipay/Feishu) | OmniLet in-house container |
|---|---|---|
| High-performance charts | limited; large datasets stutter | native high performance, massive data supported |
| Tables | virtual scrolling helps, but performance is capped | native rendering, smooth scrolling |
| Animation | no native rAF, unstable frame rate | full GPU acceleration, silky smooth |
| 3D | incomplete WebGL, poor performance | full WebGL / WebGPU, custom shaders supported |
| SCADA HMI | essentially infeasible; needs WebView | fully feasible; industrial-grade configuration screens |
| Multithreading | no Worker support | Web Worker supported; rendering and logic separated |
| WASM | restricted | fully supported |

**Technical highlights**:

- **Full WebGL/WebGPU**: direct GPU access; Three.js, PixiJS, Konva, and other graphics libraries supported.
- **Multithreaded rendering**: Workers separate rendering from logic so the UI never blocks.
- **Native render path**: optionally map UI components to native controls for the best scrolling and animation performance.
- **Real-time data channel**: WebSocket + delta updates, supporting SCADA HMI high-frequency data refresh.

### 4.4 Visual Designer

For designers and operations staff: drag-and-drop page assembly.

- **Drag-and-drop assembly**: component drag, configuration, data binding, event orchestration.
- **Design-file import**: Sketch / Figma design files to code.
- **Theming**: global styles, dark mode, responsive layout.
- **Preview and release**: live preview, one-click release.
- **Code interoperability**: visual assembly and code development convert into each other.

### 4.5 Security Sandbox and Permission System

- **Sandboxed execution**: light apps run in an isolated sandbox and cannot touch host-sensitive data.
- **Permission control**: grants at app, page, and API granularity.
  > ⚠️ **Errata (D29, 2026-12-14)**: "app, page and API granularity" is the product-level phrasing. The authoritative model is one **capability word** (declaration = grant = audit) with **app-level prompting**; page granularity does not exist in the model, and per-API prompting is explicitly rejected (D5-add5 layer 3). A hot update that declares a new capability prompts on its first use. The `.zh.md` original is unchanged — this note annotates the English rendering, it does not reword the definition.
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
| **Develop once, release to many ends** | covers WeChat, Alipay, Feishu, Quick App, in-house container, H5 |
| **In-house container, hot updates** | bypasses app-store review; business modules update dynamically |
| **High-performance rendering** | charts, tables, animation, 3D, SCADA HMI |
| **Embeddable** | lightweight SDK embeds into any app; multiple embedding forms |
| **Designable UI** | visual designer + code development, dual mode |
| **Security sandbox** | permissions, signatures, isolation, audit — protects the host |
| **Operations loop** | release, canary, monitoring, analytics in one place |
| **Open ecosystem** | component market, template market, plugin market |

---

## 6. Application Scenarios

- **Super-app embedded business**: e-commerce, membership, campaigns, customer service.
- **Enterprise office apps**: approvals, expense reports, HR, CRM.
- **Finance apps**: wealth management, insurance, account opening, customer service.
- **Industrial IoT**: device monitoring, SCADA HMI, configuration screens.
- **Telematics**: in-vehicle light apps, control panels.
- **Smart city**: large-screen visualization, real-time data dashboards.
- **Third-party developer ecosystem**: open platform, external developer onboarding.

---

## 7. Comparison with Existing Solutions

| Dimension | WeChat MP | FinClip | Taro / uni-app | **OmniLet** |
|---|---|---|---|---|
| Multi-end release | WeChat only | own container + WeChat migration | compiles to many ends | **compiles to many ends + own container** |
| Hot updates | platform-controlled | ✅ own-container hot updates | depends on platform | ✅ own-container hot updates |
| Embeddability | cannot embed into own apps | ✅ embeddable | DIY integration | ✅ embeddable |
| High-performance 3D | restricted | WebView-dependent | depends on target platform | ✅ in-house high-performance engine |
| SCADA HMI | essentially infeasible | needs WebView | restricted | ✅ native support |
| Visual design | none | FinClip Studio | limited | ✅ drag-and-drop designer |
| Management console | WeChat console | ✅ complete | none | ✅ complete |
| Security sandbox | platform-provided | ✅ | depends on platform | ✅ in-house sandbox |

---

## 8. Roadmap

**Phase 1: MVP (0–6 months)**

- Unified DSL and compile engine; WeChat and in-house container support.
- Container SDK (iOS/Android) with base components and APIs.
- Management console basics: app management, release, monitoring.

**Phase 2: Multi-End Expansion (6–12 months)**

- Alipay, Feishu, Quick App support.
- Visual designer Beta.
- High-performance render engine (WebGL 2.0).
- Canary release, A/B testing.

**Phase 3: Ecosystem and Industry (12–24 months)**

- Component market, template market.
- SCADA HMI industrial suite.
- Multithreaded rendering, WebGPU.
- Open platform; third-party developer onboarding.

---

## 9. Summary

OmniLet (万应) is a light-app container platform built for multi-end release and runtime. It resolves enterprises' core pain points in multi-end development, hot updates, high-performance visualization, and embeddability. Through the dual-core architecture of "compile-time multi-end + runtime container", OmniLet both releases one codebase to external platforms such as WeChat, Alipay, Feishu, and Quick App, and gives the company's own apps the ability to run light apps — supporting demanding scenarios including high-performance charts, tables, animation, 3D, and SCADA HMI.

**OmniLet's vision: make light apps ubiquitous, make multi-end development unrepeated, make high-performance visualization within reach.**

---

*This whitepaper is based on public technology research and community practice; concrete implementation details are subject to the final product documentation.*

---

*Errata record: v1.0.1 (2026-10-16; D29 note added 2026-12-14 under §4.5) — per the user rulings in decisions.md D5 addendum 3/4: §2 designer gains a phase note (not in MVP; from Phase 2); §4.2 WebComponent embedding form gains a mechanism-clarification note. Zero change to promised scope.*
