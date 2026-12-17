# WebF — OpenWebF's web-standard runtime on Flutter (the post-Kraken sample and a GPL warning)

> Profile | Snapshot: 2026-12-17 | source inspected: pub.dev package `webf` 0.24.27 (archive fetched 2026-12-17) + https://openwebf.com | License: **GPL-3.0-only** as declared in the package pubspec — **strong copyleft: do not copy, link, or derive OmniLet code from WebF; reference/research only**.

## Profile

- **Lineage**: independent continuation associated with OpenWebF after Alibaba's Kraken stalled in 2022; Kraken's README told Flutter 3.x users to migrate to the WebF fork (`docs/reference/kraken.md` records that abandonment lesson). OpenWebF also maintains a QuickJS fork (`openwebf/quickjs`, 161 stars), a V8 fork, a bytecode tool (`node-wbc`) and samples.
- **Governance/funding**: OpenWebF org/site, community/company-backed (funding details not verified this snapshot; *UNCERTAIN*).
- **Activity and availability (measured 2026-12-17)**:
  - pub.dev package `webf` latest 0.24.27; homepage https://openwebf.com; Dart SDK >=3.0.0 <4.0.0, Flutter >=3.27.0.
  - GitHub org `openwebf` has 11 public repos, but the `openwebf/webf` repository API returned 404 on 2026-12-17 (despite Kraken/deepwiki links pointing there); the package archive from pub.dev was inspected directly. *UNCERTAIN*: canonical source repo location/mirror.
- **Platforms**: Flutter-supported targets — Android, iOS, Windows, macOS, Linux (pubspec declares plugin classes for all five); no browser/WebView dependency.
- **In one line**: a self-contained HTML/CSS/DOM runtime rendered by Flutter widgets with a QuickJS logic engine — same "web standards + own renderer" combination OmniLet's HMI wants, but under GPL and coupled to Flutter.

## Architecture Essentials

- **Two layers (README)**:
  1. **Web standards layer**: optimized QuickJS JavaScript runtime with one persistent context per instance; W3C/WHATWG DOM implementation (element APIs, capture/bubble events, selectors, custom elements, MutationObserver); CSSOM rule parsing/cascade.
  2. **Custom rendering layer**: Flutter-based layout (Flexbox recommended, positioned and flow layouts), hardware-accelerated paint integrated into Flutter's rendering pipeline; no system WebView.
- **Rendering pipeline**: JavaScript mutates DOM -> CSS calculation -> layout -> paint -> Flutter widgets composite. Dirty nodes are tracked so only affected subtrees recalculate; DOM mutations are batched for the next frame to avoid layout thrashing (README).
- **JS-to-native communication**: README advertises direct JavaScript-to-native communication "without traditional bridge limitations" and a persistent JS context; implementation details are not verified in this snapshot (*UNCERTAIN* — confirm against source before relying on the mechanism).
- **Hybrid UI**: Flutter widgets can be embedded as HTML custom elements (hybrid UI / Cupertino components), with native gesture and Flutter plugin access from web-facing code.
- **Tooling**: Chrome DevTools integration (console/DOM/network), in-app DevTools (FPS/frame timing/memory), HMR, over-the-air bundle updates; Canvas 2D/SVG, fetch/XHR/WebSocket, storage APIs.
- **Package facts (from pubspec, 0.24.27)**: Flutter plugin (Android/iOS/macOS/Linux/Windows); dependencies include Flutter SDK, ffi, hive_ce, archive, vector_math, dio/http, flutter_svg, shelf; `license: GPL-3.0-only`.

## Features and Capabilities

- Modern ES6+ JS via QuickJS; React/Vue/Svelte/Preact/Solid/Qwik and Vite/Webpack build outputs are claimed compatible (vendor claims; not independently benchmarked here).
- DOM, CSSOM, Flexbox/positioned/flow layout, CSS variables/animations/transforms, Tailwind v3/Sass/PostCSS module claims.
- Canvas 2D, SVG, fetch, WebSocket, localStorage/sessionStorage, URL parsing, timers.
- Flutter widget embedding, Flutter plugin access from npm-style packages, native gesture detector, Cupertino UI components.
- Vendor-reported performance claims (README): production cold start < 100 ms, development 200–300 ms, 60/120 fps CSS transform animations, typical 10–30 MB JS heap, "batched DOM updates 20x cheaper than browser implementations" — **vendor claims, unverified by OmniLet measurement**.

## Pros

- Web-standard authoring (HTML/CSS/React/Vue ecosystem) on a self-drawn Flutter renderer, without shipping or depending on a system browser.
- Dirty-subtree tracking + next-frame DOM batching is a clean, directly relevant model for OmniLet's DisplayList dirty-rect/state-update pipeline.
- QuickJS aligns with OmniLet's lite-engine preference (`rquickjs`); persistent context and direct native bindings match the "no DOM/BOM leaks to business code" constraint if scoped properly.
- Hybrid Flutter-widget-as-element escape hatch and DevTools/HMR show a practical developer-experience baseline for a self-rendered runtime.
- Active continuation of the Kraken lineage; a useful post-mortem sample of avoiding a stalled single-vendor engine.

## Cons

- **GPL-3.0-only**: incompatible with copying/linking into OmniLet's permissive Open Core; even design-reading must avoid code derivation unless legal review says otherwise. This is the single biggest reason WebF is reference-only.
- **Flutter coupling**: requires Flutter >=3.27 and renders through Flutter widgets; OmniLet's HMI stack is Rust/wgpu/skia-safe, not Flutter/Dart.
- **Web-standard coverage is partial**: README lists "essential DOM APIs" and specific layout/API support, not full browser conformance; frameworks/tailwind claims need independent verification.
- **Source availability/governance uncertainty**: canonical GitHub repo 404 on snapshot day; releases visible only via pub.dev; vendor performance numbers lack an independent benchmark link.
- **No evidence of an external Rust/C++ host embed API** in the inspected package; embedding into a non-Flutter native host is not the product shape.
- Smaller ecosystem/team than Blink/WebKit/Flutter; long-term sustainability of the fork model remains to be proven.

## Adopts for OmniLet

1. **Dirty-subtree tracking + frame-batched DOM updates** -> reference for HMI element/layout invalidation and OmniLet's DisplayList/patch pipeline (combine with dirty-rect repaint from D3).
2. **Persistent QuickJS context + direct native calls without a DOM/BOM bridge** -> validates rquickjs as a viable HMI/standard logic engine and the "logic layer has no DOM/BOM" boundary.
3. **DevTools protocol/in-app performance panel** -> capability list input for OmniLet's devtools/perf instrumentation (frame timing, memory, DOM-like tree inspection).
4. **Hybrid widget-as-custom-element escape hatch** -> pattern for exposing host-native components inside the unified component model.
5. **Post-Kraken continuity lesson** -> engine choice must have an open, active upstream and an exit/migration path; verify repository activity and license before adoption.

## Avoids

1. **Any GPL code reuse or linking** — treat WebF strictly as a read-only reference; keep OmniLet's Open Core boundary clean.
2. **Adopting Flutter as the render runtime** — contradicts D3's Rust wgpu/skia-safe HMI direction and adds Dart to the stack.
3. **Trusting vendor performance/compatibility claims without measurement** — cold-start/heap/fps figures are unverified; benchmark on target hardware before citing.
4. **Assuming full browser compatibility** — define and test the supported DOM/CSS/API subset explicitly rather than inheriting "W3C-compliant" marketing language.

## Sources + snapshot date

- pub.dev package page and API (version 0.24.27, pubspec license/Flutter constraint, dependencies): https://pub.dev/packages/webf and https://pub.dev/api/packages/webf fetched 2026-12-17; package archive https://pub.dev/api/archives/webf-0.24.27.tar.gz inspected 2026-12-17 (README + pubspec).
- Official site/docs: https://openwebf.com (fetched 2026-12-17); README links https://openwebf.com/en/docs/learn-webf and developer guide.
- GitHub org activity: https://api.github.com/users/openwebf/repos measured 2026-12-17 (11 public repos; `openwebf/webf` repo API returned 404 on 2026-12-17 — *UNCERTAIN* canonical source location).
- Kraken abandonment/migration context: `docs/reference/kraken.md` (snapshot 2026-10-16) and https://github.com/openkraken/kraken.
