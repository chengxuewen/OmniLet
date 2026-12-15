# Hippy — Tencent's cross-end framework (native-rendering first + the layered textbook of a pluggable render layer)

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-16; facts, numbers and links are as of that snapshot date.
> Profile | Snapshot: 2026-10-16 | repo HEAD `b0a8f67` @ **2026-09-09** (Tencent/Hippy master, active) | License: **Apache-2.0**

## Profile

- **Lineage**: open-sourced Tencent internal framework (used by QQ Music, Tencent Video etc.), open-sourced 2019; 3.0 (Hippy3) was a major refactor into Driver/DOM/Renderer three-layer decoupling.
- **Governance/funding**: company-led; README states backing from the Tencent TDS front-end team (framework.tds.qq.com); continuous releases (active CHANGELOG in the repo).
- **Platforms**: iOS / Android / **HarmonyOS / ohos** (modules/ohos) / Web isomorphism; the Voltron renderer covers the Flutter scenario.
- **In one line**: rather than a competitor, it is the most complete open-source precedent for OmniLet container's "pluggable render layer" design — the same DOM layer connected to three renderers (Native/Voltron/Web).

## Architecture Essentials

- **3.0 three-layer decoupling** (docs/README.md original):
  - **Driver layer**: render-command encapsulation for any DSL (official hippy-react / hippy-vue / hippy-vue-next); officially supports "extending to any other DSL".
  - **DOM layer**: DOM management + layout core reused across renderers (C++, including the **Taitank** Flexbox layout engine, `dom/include/dom/taitank_layout_node.h`).
  - **Renderer layer** (three pluggable choices): **Native** (Android/iOS/ohos native view tree) / **Voltron** (Flutter rendering) / **Web** (WebView isomorphic fallback).
- **JS engine**: multi-engine adaptation — iOS JavaScriptCore / Android V8 or X5-kernel JS / optional in-house **HippyJs** (docs/feature/feature3.0/js-engine.md "JS engine switching"); the footstone module provides an engine-independent common base.
- **Thread model**: an independent JS-engine thread + native UI thread; commands go directly through binding ("Excellent performance with JS engine binding communication"); no dual-thread logic/render separation — one layer less isolation than Lynx/OmniLet; under a single-thread model it trades direct binding calls for performance.
- **Performance self-evidence**: docs-side ListView smoothness + memory-curve comparison charts (against competitors), Web standard Performance API full-chain instrumentation (ten anchors from hippyNativeInitStart to hippyFirstFrameEnd) — the performance-measurement protocol itself is worth copying.
- **Infrastructure**: VFS (modules/vfs, offline-resource/hot-update base), image-decoder-adapter, custom-font, render-node-snapshot (screenshot/snapshot).

## Strengths

- Driver/DOM/Renderer three-layer decoupling: both a new DSL and a new renderer are plugin slots — exactly the fractal structure OmniLet needs for "multi-end compilation §4 + dual-mode rendering".
- Native rendering first: each end uses system native controls, performance and platform consistency are good, package size small (no bundled engine).
- Complete engineering support: VFS, performance instrumentation protocol, screenshot snapshots, devtools — the "peripherals" checklist for a container platform can be compared directly.
- Alive for 7+ years, still active, real production at scale across multiple ends (Tencent's high traffic).

## Weaknesses

- The body is still C++/platform-native code (mixed Gradle/CocoaPods/CMake build); the Rust world cannot directly reuse it.
- Not dual-threaded: logic and render commands are driven on the same thread; a long JS task blocks the render command stream — Hippy chose direct performance calls over isolation, risky in HMI high-contention scenarios.
- The Native renderer route = one renderer implementation per end (three copies: android/ios/ohos); multi-end consistency is weaker than self-drawing; this is exactly complementary to OmniLet's dual-mode trade-off ("self-drawing guarantees pixel consistency + wry guarantees lightness").
- Web isomorphism is a fallback slot, not a first-class citizen.

## Adopts for OmniLet

1. **A formal interface for a pluggable render layer**: define a Renderer trait (corresponding to Hippy's Native/Voltron/Web three implementation slots) — OmniLet's wry standard mode and wgpu HMI mode should be two implementations of the same Renderer interface, not two code paths. This is the most direct input of this round's research to OmniLet's architecture.
2. **Taitank layout engine reference**: the Rust-world counterpart is taffy (already chosen by D3); Taitank proves a render-independent layout kernel can be shared by three renderers — layout must sink into the DOM/element layer, not into the renderer.
3. **Performance API instrumentation protocol**: the ten startup anchors (nativeInit -> jsEngineInit -> bundleEval -> runApplication -> firstFrame) can be copied into the container SDK's performance instrumentation; hot update and first-screen optimization both need this chain.
4. **VFS module**: virtualizing offline-package resources as an independent module (modules/vfs) — corresponds to our "offline package management and network request interception" (tech-whitepaper §4.2); its interface shape is a reference.
5. **render-node-snapshot**: render-tree snapshot capability for screenshots/screen recording/debugging — a must for industrial HMI scenarios; add to the container SDK capability list.

## Avoids

1. Maintaining three copies of one native renderer per end (android/ios/ohos each one) — we converge the implementation count with the self-draw/WebView dual mode.
2. Direct same-thread logic-to-render calls — keep dual-thread isolation (tech-whitepaper §3), and use a Lynx-style main-thread script for responsiveness rather than removing isolation.
3. Treating Web isomorphism as the only fallback (Hippy Web renderer depth is limited) — our degradation chain is system-native -> external browser (tech-whitepaper §7).

## Sources

- https://github.com/Tencent/Hippy HEAD `b0a8f67` @ 2026-09-09 (README, docs/README.md 3.0 architecture, dom/, renderer/{native,voltron,tdf}, modules/{footstone,vfs}, docs/feature/feature3.0/*)
- Hippy official site: https://doc.openhippy.com/
- Taitank layout engine: https://github.com/Tencent/taitank
