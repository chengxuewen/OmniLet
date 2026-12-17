# React Native — Meta's native-view UI framework (the New Architecture's render/commit/mount split)

> Profile | Snapshot: 2026-12-17 | repo HEAD `535e396` @ 2026-12-17 (react/react-native, main; GitHub redirects the former facebook/react-native slug) | npm `react-native` latest 0.89.1 | License: **MIT** — permissive, compatible with OmniLet's Open Core boundary; retain the notice.

## Profile

- **Lineage**: Meta's React-based mobile framework (2015); the New Architecture redesign (Fabric renderer, TurboModules, Bridgeless mode, JSI, Hermes) replaced the legacy asynchronous bridge after years of incremental rollout.
- **Governance/funding**: Meta-led with a broad open-source community; repository now under the `react` GitHub organization (measured 2026-12-17).
- **Activity (measured 2026-12-17)**: 127,142 stars / 25,503 forks / 1,708 open issues; default branch `main`; HEAD 2026-12-17; npm latest 0.89.1.
- **Platforms**: iOS, Android, Windows, macOS via separate platform projects; web via community projects (React Native Web). Native views are platform controls, not a self-drawn renderer.
- **In one line**: the mainstream "JS/React drives platform-native views" alternative — its New Architecture splitting render/commit/mount and immutable C++ trees is the most valuable part for OmniLet's element/layout and patch layers.

## Architecture Essentials

- **New Architecture (current docs)**:
  - **Fabric renderer**: C++ shared core implementing React reconciliation/ render/commit/mount for host view trees; immutable C++ data structures (`const` correctness) make the renderer thread-safe and allow synchronous APIs.
  - **Threading model**: the renderer uses a **UI/main thread** (the only thread allowed to manipulate host views) and a **JavaScript thread** (React render phase and layout typically run here). High-priority UI events can execute the render pipeline synchronously on the UI thread, and low-priority updates can interrupt/merge with the in-progress render phase.
  - **Render / Commit / Mount** phases: render builds the React element/shadow tree; commit prepares the tree diff and layout; mount applies host-view mutations and attaches layout effects on the UI thread.
  - **Yoga** is the Flexbox layout engine behind the renderer; **Hermes** is the bundled JS engine; **JSI** allows JavaScript to call C++ directly, and **TurboModules** lazily load native modules in Bridgeless mode (no legacy bridge queue).
- **Render pipeline**: React component tree -> React Native renderer (C++) -> host view tree on the platform UI thread. Layout is computed from Flexbox-style attributes; view flattening removes redundant host views where possible.
- **Synchronous layout and effects**: the New Architecture exposes synchronous layout measurement and properly scheduled updates so `onLayout`-driven state changes avoid intermediate-frame jumps (documented motivation on the architecture landing page).
- **Native modules and codegen**: typed JS/native specs generate C++ bindings, reducing serialization/marshalling overhead versus the old JSON bridge.
- **Legacy architecture**: the old async batched bridge is the comparison baseline; current docs are written for the New Architecture rollout (available opt-in since 0.68 and progressively made default; exact default version per release should be checked in release notes).

## Features and Capabilities

- React declarative UI with platform native widgets; broad third-party ecosystem (navigation, gesture handler, reanimated, lists, networking, camera, etc.).
- Concurrent rendering with interruptible render phases, high-priority synchronous UI events, synchronous layout access, and shared C++ core across platforms.
- Hermes JS engine with bytecode precompilation, memory/startup optimizations and debugging/profiling tooling.
- Codegen/TurboModules for typed native module specs; bridging to platform native APIs.
- Optional self-drawing escape hatches via third-party libraries (e.g. React Native Skia); React Native itself remains native-control based.
- Web target via community React Native Web (not an official rendering backend).

## Pros

- Proven at scale: a mature JS-driven native UI architecture with a clearly articulated renderer split and threading rules.
- The render/commit/mount decomposition maps cleanly to OmniLet's "element tree -> layout -> patch/DisplayList -> render backend" pipeline, and its immutable-tree approach is a strong consistency/concurrency model.
- Priority-based synchronous/interruptible rendering is a concrete answer to interaction responsiveness without abandoning thread isolation (compare Lynx's main-thread script escape hatch).
- JSI/codegen shows a path from high-level JS to C++/native bindings without JSON serialization overhead; relevant to OmniLet's bridge/command stream boundary.
- Permissive MIT license, huge ecosystem and detailed architecture docs.

## Cons

- **Platform-native views, not self-drawn**: visual/behavior consistency across platforms is limited by differing native controls; OmniLet's HMI mode deliberately chose self-drawing for pixel consistency and GPU control.
- **Platform-specific implementation surface**: each platform's view manager/implementation must be built and maintained; adding a new platform is substantial work.
- **JS/framework coupling**: business code is React/JS (plus Hermes/native runtime); OmniLet's compile-time multi-end model and DSL targets are broader, and its own JS engine matrix is separately ruled.
- **Complex C++ internals**: New Architecture adds a large C++ layer, codegen toolchain and migration surface; third-party libraries must adapt to TurboModules/Fabric.
- **Layout/CSS limitations**: layout follows Yoga/Flexbox attributes rather than full CSS; web-standard styling does not carry over.
- **No web runtime**: no HTML/CSS/DOM; standard-mode H5 is a different path (WebView).

## Adopts for OmniLet

1. **Render / Commit / Mount phase split** -> align with OmniLet's patch pipeline: JS/setData produces element updates -> shared element/layout layer commits layout -> render bridge emits DisplayList/applies dirty rects. Keep phases explicit in the channel protocol.
2. **Immutable render tree + `const`-correctness discipline** -> adopt for the shared element/layout layer and patch data structures so UI/JS/render threads can share snapshots safely (architecture invariant 1).
3. **Priority-aware interruptible render + synchronous high-priority events** -> input for HMI's main-thread interaction/event handling (same problem Lynx solves with main-thread script).
4. **JSI/codegen typed native bindings** -> reference for the native bridge contract: typed schemas, generated bindings, minimized serialization across the bridge.
5. **View flattening** -> inspiration for reducing element/render-node count in HMI DisplayList/tree updates.
6. **Bridgeless migration lesson** -> plan for legacy-compat shims with a deprecation path rather than an immediate flag day when contract APIs evolve.

## Avoids

1. **Platform-native-controls-as-the-only-renderer** — OmniLet's standard/HMI dual mode already split the trade-off; do not turn HMI into a native-view abstraction per platform.
2. **A single-framework (React) DSL lock-in** — OmniLet's compiler must support the multi-end DSL family; React Native's React-only front end is not the product shape.
3. **Copying the C++ renderer/Yoga/React internals** — take the architectural split, not the code; OmniLet's Rust taffy + DisplayList path is already chosen (D3).
4. **Assuming HTML/CSS behavior** — React Native + Yoga is a different layout/style model; don't blur its semantics with the web target.

## Sources + snapshot date

- Repo, license and metrics: https://github.com/react/react-native (full_name reported by GitHub API on 2026-12-17; former facebook/react-native redirects) — HEAD `535e396` @ 2026-12-17; stars/forks measured 2026-12-17.
- npm registry latest version 0.89.1: https://registry.npmjs.org/react-native/latest measured 2026-12-17.
- Architecture overview (index of New Architecture docs): https://reactnative.dev/architecture/overview
- New Architecture landing page (motivation, synchronous layout/effects, rollout): https://reactnative.dev/architecture/landing-page
- Threading model (UI vs JS thread, immutability, interruptible render): https://reactnative.dev/architecture/threading-model
- Render/Commit/Mount and Fabric pages under https://reactnative.dev/architecture (fetched index 2026-12-17; individual Fabric pages not fully fetched this snapshot — *UNCERTAIN* on any version-specific detail not quoted above).
