# OmniLet Architecture Design Baseline

> English-only since 2026-12-15 (D33); the former Chinese original lives in git history.

**v0.4 | 2026-12-30** | Revision: D66 adds §⑧ HMI renderer backend architecture (CPU reference / optional GPU accelerator / embedded profile; see `docs/modules/hmi-backend-architecture.md`). Prior revision v0.3 (2026-12-23): D51 scope update — external mini-program compilation targets retired; own runtime/Web target active; B (performance foundation) / C (industrial HMI/configuration wedge) / D (one runtime across OS and hosts) positioning. v0.2 (2026-12-14): §⑥-a/§⑥-b added (D8 trust chain + threat model, audit item A15); §⑦ Fallback / Linux-distribution / Render-base rows errata-swept (D12-add2/D16/D18). Supersedes **v0.1 | 2026-10-16**, the original baseline — Inputs: `docs/whitepaper.md` v1.1 (D51) + the predecessor project's architecture-doc methodology (`.refinfo/VisiaEngine/docs/architecture.md`)
Status: **design-goal baseline** (zero code). Every component in the diagrams is design intent, not implemented; the actual current state lives in `.agents/memorys/status.md`; decision evolution goes through `.agents/memorys/decisions.md` (D1 registered).

## Design Invariants (outrank all diagrams)

1. **JS business code is isolated from the render engine**: light-app business runs on the JS engine; rendering runs in a separate engine process/thread, so a business crash cannot take rendering down, and the GPU context does not belong to the business sandbox (same rationale as the predecessor's "the main loop belongs to the host" — resource ownership determines the crash domain).
2. **The platform-adapter layer is the only platform-API entry**: differences across runtime targets and hosts (own container, Web/H5, OS and host integration; external mini-program targets are retired by D51) are injected only through the adapter layer; business code leaks zero `#ifdef` (the business side sees one unified API).
3. **One semantic source; backends only add, never alter**: the same component/DSL semantics behave identically across all render paths (WebView/native/self-drawn); no render backend may introduce new business-visible semantics (predecessor lesson: the tuition of Unity's three mutually-exclusive pipelines).
   > Reference-base evidence (reference/ research, 2026-10-16): Hippy 3.x lands the isomorphism discipline on multiple platforms via its Driver/DOM/Renderer three-layer split with pluggable renderers (Native/Flutter/Web behind one interface) → the wry standard mode and the wgpu HMI mode should be designed as **two implementations of one Renderer interface**, with layout kept in the shared element layer; Lynx's gfx/display_list (OpType enum + serialized Reader) proves a binary instruction stream is viable as that interface's exchange format.
4. **The container SDK never hijacks the host main thread**: JS/render work inside the container runs on its own thread/process pools; the host app's main thread only receives event callbacks (the Flutter embedder ABI discipline, same shape).
5. **Offline-package signature verification is a hard boundary**: any code entering the sandbox must pass signature + integrity verification first; the failure path must fail-closed (refuse to run), never fail-open.
6. **Open Core structural isolation**: the open-source form of the core container/compile engine is separated from the commercial suites (designer/industrial suite) by module boundaries, with one-way dependency arrows.

## ① Layer Panorama

```text
┌─────────────────────────────────────────────────────────────┐
│  developer layer     unified DSL/TS · visual designer ·      │
│                      design-file import                      │
└───────────────┬─────────────────────────────────────────────┘
                │  one unified source (business sees a single API)
┌───────────────▼─────────────────────────────────────────────┐
│  compiler and packager      AST transform · conditional     │
│    compile · target adapter · subpackage/delta · signing     │
├─────────────────────────────────────────────────────────────┤
│  target outputs (D51: external mini-program targets retired) │
│   own container runtime package (primary) │ H5 / Web         │
└───────────────┬─────────────────────────────────────────────┘
                │  offline packages + signatures (own-container path)
┌───────────────▼─────────────────────────────────────────────┐
│  in-house container SDK                                      │
│  ┌──────────┐ ┌──────────┐ ┌──────────────────────────────┐ │
│  │ sandbox/ │ │ JS engine │ │ high-performance render      │ │
│  │ perms    │ │ QuickJS/V8│ │ engine                       │ │
│  │ signature│ │ /Hermes   │ │ WebGL/WebGPU · threads ·     │ │
│  │ verify   │ │           │ │ self-draw                    │ │
│  │ storage  │ │           │ │ (engine thread ≠ JS thread,  │ │
│  │ isolate  │ │           │ │  invariant ①)                │ │
│  └──────────┘ └──────────┘ └──────────────────────────────┘ │
│  offline-package mgmt · lifecycle · native bridge · embedding│
│    (View/VC/Fragment)                                        │
└───────────────┬─────────────────────────────────────────────┘
                │  ops data up / config down
┌───────────────▼─────────────────────────────────────────────┐
│  management console   app/version/canary/review/monitoring/  │
│                       analytics · CDN offline-package distro │
└─────────────────────────────────────────────────────────────┘
```

## ② Module Dependency Directions

```text
compiler and packager ──▶ target adapter (own runtime package / Web) ──▶ runtime shims
      │
      └──▶ unified component library (business API + per-platform impls) ──▶ platform difference tables

Inside the container SDK:
  host app (iOS/Android/Web)
      │  embedding interfaces (UIView/VC · View/Fragment · WebComponent)
      ▼
  container core (lifecycle/routing/multi-instance) ──▶ sandbox & permissions (signature/storage/network allowlist)
      │                                                  │
      ▼                                                  ▼
  JS-engine adapter (QuickJS/V8/Hermes pluggable)   offline-package mgmt (download/verify/delta/rollback)
      │
      ▼
  render bridge (command stream) ──▶ high-perf render engine (WebGL/WebGPU/self-draw) ──▶ native bridge (platform capabilities)

Iron rules: dependency arrows point one way, downward; the JS engine and the render engine talk only through the render-bridge command stream and hold no references to each other (invariant ①);
no module outside the platform-adapter layer may import platform-specific APIs (invariant ②).
```

## ③ Data Flow of One Light-App Launch

```text
host app starts → container core init → check updates (management console)
     │                                          │
     │                      new version: delta download → signature verify (fail-closed) → silent switch
     ▼
open light app → sandbox created (permission set injected) → JS engine loads business package → render bridge up
     │         (standard mode: the view-layer runtime rides the channel-bridge into container assets —— D15-4)
     ▼
first frame renders → page routing (stack owned by the host; the business side receives snapshots —— D15-3)
        → data-loop closure (setData→L2 diff→patch→channel→consumed on both ends; event frames batch upstream in the same queue —— D15-1/2/3)
        → native capability calls (async, batched, permission-checked) → instrumentation up
     │
     ▼
foreground/background switch or destroy → state persisted → sandbox torn down (storage isolation reclaimed)
```

Key rulings (all adjudicated; numbers back-filled):
- JS engine selection → **D5 add1 three-engine matrix** (iOS=JSC / desktop-mobile=rusty_v8 / lite=rquickjs / Hermes removed)
- Render-backend layering → **D3 dual mode** (wry standard / wgpu HMI) + **D5 add3-1 component mapping** (native tags + prefixes)
- Offline-package format and delta algorithm → **D5 add2-3 directory-level delta** + **D8-1 manifest v1** (version field) + **D8-5 failure semantics**
- Sandbox permission model → **D5 add5 three-layer model** (declaration / host policy / sensitivity grading) + **D8-3 allowlist enforcement** (single point: the native bridge)

## ④ Compilation Model (own runtime package / Web)

```text
unified source (DSL/TS + component tree)
   │
   ├─ AST parse → intermediate representation (IR)
   │     ├─ conditional compile: target markers resolve at the IR layer (never in artifacts)
   │     ├─ API leveling: unified-API calls → adapter table lookup → runtime/host implementations
   │     └─ component polymorphism: one component name → one implementation map per target
   │
   ├─ target codegen: own runtime package (Web build consumed by the container) │ H5 / Web
   │
   └─ own-container target: emits the container runtime package + offline-package format + signatures directly
```

D51 (2026-12-23) retired external mini-program targets (WeChat/Alipay/Feishu/Quick App); current compiler cleanup treats the Web/own-runtime package as the only live target.
Implementation anchor of invariant ②: target differences appear only in the **compile-time adapter layer**;
the business IR carries no target branches; runtime differences are absorbed by the runtime shims and OS/host adapters.

## ⑤ Host Embedding Model

```text
iOS:     host VC ──▶ container VC (form A) / container View (form B)
Android: host Activity ──▶ container Activity (A) / Fragment (B) / View (C)
Web:     iframe (form A) / WebComponent (form B)

Phase 4 implementation scope (D39, 2026-12-17): native-view embedding on Android (View) and iOS (UIView) is the standard form with host Activity/ViewController forwarding lifecycle; container-owned Activity/VC and Fragment wrappers are deferred thin wrappers. The host C ABI stays minimal/versioned (opaque handle, view attach/detach, open/destroy, foreground/background, event callback).

Thread contract (the Flutter embedder discipline, same shape):
  host main thread = the platform thread (the container builds no event loop of its own, never preempts)
  container work   = its own thread pools (JS execution, rendering, downloads never block the host)
  cross-thread comms = native-bridge async batched messages (backpressure-aware; the host can pause the container)
```

## ⑥ Security Boundary Diagram

```text
┌─────────────── host app trust domain ───────────────┐
│  host code · host data · native capabilities        │
│      ▲                                              │
│      │ permission check (per call) · allowlist (net)│
│ ┌────┴──────── light-app sandbox domain ────┐       │
│ │ JS engine instance (one per light app)    │       │
│ │ storage: isolated sandbox directory       │       │
│ │ code: loaded after signature verify       │       │
│ │       (fail-closed)                       │       │
│ └───────────────────┬───────────────────────┘       │
└─────────────────────┼───────────────────────────────┘
                      │ native bridge (the only channel, async batched, auditable)
                      ▼
                audit log (every sensitive operation recorded)
```

Enforcement point of invariant ⑤: signature verification is the only code entry into the sandbox domain — no bypass.

### ⑥-a Trust chain (D8, transcribed)

1. **Sandbox boundary** — signature verification is the only code entry into the sandbox domain, fail-closed (diagram above).
2. **Key lifecycle** — dual-key anchors: a production key and a standby key, both public keys pinned in the SDK. Rollover rides a special manifest type signed by the standby key, so the production key retires without an SDK release. Private keys never touch console disks (KMS/HSM sign-only): a console breach is not a key breach, and a key leak is answered by an ops rollover runbook, not an emergency SDK ship. The CA cert-chain model is rejected — it is built for many independent signers and there is one; revisit if third-party signers appear.
3. **Whitelist enforcement** — the native bridge is the single choke point (JS-layer checks are a DX courtesy, never the boundary); match granularity is the registered domain (subdomains covered, no wildcard-prefix bypass); a violation is block + audit line (app/URL/timestamp); dataChannels are **not exempt** and validate the target domain at `bind()` time.
4. **Transport security** — wss is mandatory (ws is refused at channel setup), standard CA validation is the default, certificate pinning is a host-policy layer-2 option rather than a default (rotation cost), and a subscription token is mandatory: whitelist is the reachability layer, the token is the data-access layer, and they are orthogonal.
5. **Update safety** — staging + atomic switch (a fully verified staging becomes current in one step; the first law is that the current version is always runnable); crash-loop auto-rollback after N=3 with a telemetry report; N=1 retention (multi-version is an advanced option, R3); a server-signed version-disable list as a faster kill-switch than rollback.
6. **Audit** — every sensitive operation is recorded. The line format and the bus are registered as console-slice items (O1 ops spec, O2 event schema).

> **Ruled vs landed (2026-12-14 panel)**: links 2-5 above are the D8 ruling, not a description of the binary. Today the audit line carries `kind/app/url/rule/ts` on stderr (fixed 2026-12-14); runtime signature verification still does not exist (the entry checks that `manifest.json` is present); and the network filter is armed only in the lifecycle example, never in the shipped container. These are code gaps, registered in SDD CEF-12's gap list, not doc defects.

### ⑥-b Threat model (in scope, and explicitly declined)

**Assets**: host app data and native capabilities; the sandbox's storage and code integrity; signing keys; the update channel.

**Actors**: the light-app author (untrusted code, identity trusted once signed); a network attacker on app traffic; a compromised console (must not imply key compromise). Host-process compromise is out of scope by construction — the container is embedded in the host, so the host owns the process.

**In scope**: untrusted light-app code reaching host capabilities; tampered or rolled-back packages; whitelist bypass through the bridge or a dataChannel; downgrade to a disabled version; a console breach that must not yield key material.

**Explicitly declined**: Chromium's own process sandbox (CEF-05 — it is an internal hardening option, not the product's security boundary); escaping WKWebView on iOS (D14 — structurally out of scope); the host's own supply chain.

**Ruled 2026-12-17 (D37)**: consent lifecycle and signed `appId` (cards 1-3), P2 startup-failure counting and update observation (cards 4-5), P1 package form and environment floor (cards 6-7); signed `appId` landed in Phase 2 Task 2.1. **Ruled 2026-12-17 (D38, Phase 3 pre-phase; implemented in Phase 3)**: console auth = local accounts + server-side sessions + fixed roles; console ops = single-node + `/healthz` + tested backup/restore, no HA/auto-alerting; signing custody = local sign-only service outside console with externally supplied private key and single active keyId (dual-key rollover and cloud KMS/HSM deferred); release = mandatory human review, submitter != approver, locked approved bytes; canary = device allowlist + deterministic percentage with signed disable list (user/region/A-B/auto deferred); object store/CDN = local filesystem + lightweight HTTP test double with container HTTP download; audit = append-only console table (central audit bus deferred). Evidence: `docs/plans/mvp-roadmap/evidence/phase3/`. **Not yet ruled — do not infer**: per-app resource quotas (R2), detection latency for key compromise, the version-disable list's value when the signing key itself is held by an attacker, and residual **signing-oracle authority** of a breached console (D38 card 4 constrains it to approved versions and audits it, but the threat itself is not eliminated). Also open until addressed: attacker-induced renderer crash as a **downgrade vector** (D8-5 auto-rollback steers version choice, and its detection signal is the unwired one, CEF-12/G5); cross-app cookie sharing (D13-5) as an accepted cross-app session risk.

**Mechanism anchors**: `crates/omnilet-cef/src/cage.rs` (nav/resource/popup, SDD CEF-09), `packages/rule-schema/schema/manifest.schema.json` (D8-1), and `docs/contracts/test-matrix.md` red-lines R1/R2/R3.

## ⑦ Technology Selection Status Table (D3/D5/D6 ruled, 2026-10-16 — table complete)

| Domain | Ruling | Basis |
|---|---|---|
| Container core language/toolchain | **Rust** (rustfmt/clippy discipline in force via `.agents/rules/rust/`) | D3 / tech-whitepaper §1.2 |
| Render base | **dual mode**: standard = CefBackend on Linux (D18), wry on Windows/macOS · HMI = in-house (skia-safe/vello + wgpu) | D3+D18 / tech-whitepaper §4–§5 |
| JS engine | **three-engine matrix** (D5): iOS=JSC · Android/Linux/Win/DevTools=rusty_v8 · embedded lite flavor=rquickjs · Hermes removed (the ObjC glue bridge is a declared exception) | D5 addendum / tech-whitepaper §3.2 |
| DSL→render mapping | compile-time **Display List binary instruction stream** (HMI mode; dirty-rect redraws) | D3 / tech-whitepaper §5.3 |
| Local web capability | **OSR on-demand embedding**: Linux=WPE (DMA-BUF) · Windows=WebView2 Composition | D3 / tech-whitepaper §5.4 |
| Host integration | C ABI boundary (cbindgen + opaque pointers); Qt=winId() · Flutter=PlatformView/ExternalTexture | D3 / tech-whitepaper §6 |
| Fallback | system-native first (wry on Windows/macOS); Linux standard mode **bundles CEF** as the default kernel — the external-browser "Chrome --app=" tier is removed | D3+D12-add2+D16+D18 |
| Linux distribution | standard mode = a shipped tree carrying the CEF runtime (deb/rpm dependency fields at the distribution slice) · **Flatpak demoted to an optional packaging form** (D16) · HMI mode = bare binary / lightweight AppImage | D16 / tech-whitepaper §8 |
| Authoring language | unified DSL/TS (developer-facing; compiled to own runtime package / Web) | whitepaper v1.1 (D51) |
| Compiler/package implementation | **table-driven + swappable kernel** (v1 Babel → rule-table assets → v2 SWC); target = own runtime/Web package; external mini-program targets retired by D51 (WeChat-target cleanup landed 2026-12-23) | ✅ D5 + D51 |
| Management console stack | **TS full-stack**: Node (Hono/NestJS) + React + PostgreSQL (console/ joins the monorepo; package distribution goes over CDN, not through the console) | ✅ D6 |
| Build/CI/repo layout | **Monorepo**: pnpm workspace + cargo workspace coexisting; path-filtered CI | ✅ D5 |
| Testing | **four-tier pyramid + three red-lines** (docs/contracts/test-matrix.md; T4 all-platform: Win/Linux/macOS/iOS/Android/Web) | ✅ D6 |

> The whole table is ruled (D3/D5/D6/D12–D14, all user-adjudicated). New selections always go through a new decisions.md entry; revising this table requires citing the decision number.
>
> ⚠️ **Errata sweeps 2026-12-14 (D12-add2, D16, D18)**: the Fallback, Linux distribution and Render-base rows above were rewritten to the ruled positions. The pre-errata wording (external-browser `Chrome --app=` last resort, "no bundled CEF", Flatpak as the standard-mode form, wry-Linux) came from the D3 era and survived in this table for two months after the rulings that killed it — the D12-add2 §7.1 errata was queued and never landed. Revision history holds the original text.

**Platform support matrix (D14+D16 merged edition)**:

| | Standard mode (system web rendering) | HMI self-draw mode (web-view embedding column: see dsl-spec §8) |
|---|---|---|
| Windows | WebView2 (WryBackend) ✅ | WebView2 Composition ✅ |
| macOS/iOS | WKWebView (WryBackend) ✅ | macOS = CefBackend triggered · **iOS out of scope** (Apple policy, structurally unsolvable) |
| **Linux** | **endgame = CEF (settled by D16, bypassing WebKitGTK's systemic problems); transition = MVP on 22.04+ only via Wry, switching as soon as the CefBackend slice lands, wry-Linux support retired** | WPE OSR ✅ (§5.4; the lite flavor's main embedded battleground) |

Flatpak's position (tech-whitepaper §8, v4.0.2 errata): an optional packaging form, not a support tier — in the SDK-embedding scenario the premise "require the host to change distribution form" does not hold (D16).

## ⑧ HMI rendering backend architecture (D66, 2026-12-30)

Status: design baseline adopted by D66; current runtime remains CPU raster + wgpu presentation. Living design: `docs/modules/hmi-backend-architecture.md`; staged plan: `docs/plans/hmi-backend-architecture/PLAN.md` (execution gate NOT opened).

```text
App DSL / JS -> layout (taffy) + shaping (cosmic-text) + DisplayList snapshot
                         |
        +----------------+-----------------+
        v                                  v
  CPU reference backend             optional GPU accelerator
  (default / oracle / fallback)     (feature-gated, future)
  Qt Graphics View-inspired:        QML Scene Graph-inspired:
  scene/item/boundingRect,          geometry/material batching,
  spatial index, dirty viewport     glyph/texture atlases,
  + skia-safe CPU raster            sync snapshot + render thread
        |                                  |
        +--> wgpu texture upload /         +--> wgpu surface (Vulkan/
             fullscreen present                 Metal/GL); fallback CPU
        +--> bitmap / framebuffer / ImageView / UIImageView / headless

  embedded/MCU profile (separate gate): Slint-inspired no_std tiny software
  renderer, line/full framebuffer, compiled static UI; STM32-class only after
  a concrete board/RAM/display ruling.
```

Backend rules:

- CPU reference stays compiled and selectable on every platform; no GPU/llvmpipe dependency for correctness.
- GPU is an optional accelerator behind the same DisplayList contract; probe and fallback reasons are explicit, never silent.
- Software adapters (llvmpipe/lavapipe/SwiftShader) are reported as software presentation, not hardware GPU evidence.
- Embedded Linux (no GPU) reuses the CPU pipeline with framebuffer/DRM/KMS presentation; MCU is a separate future profile, not a compile flag on the desktop engine.
- Borrow architecture patterns only; no Qt/Slint code or runtime dependency.
