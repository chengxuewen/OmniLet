# Kraken — Alibaba's Flutter-based W3C self-rendering engine (lesson sample: a stalled upstream)

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-16; facts, numbers and links are as of that snapshot date.
> Profile | Snapshot: 2026-10-16 | repo HEAD `2f4f971` @ **2022-07-27** (openkraken/kraken master, no longer evolving) | License: **Apache-2.0**

## Profile

- **Lineage**: Alibaba Taoxi technology open-source (active 2020-2022), "bringing W3C standards to Flutter" — implements an HTML/CSS subset + DOM APIs on top of Flutter through a C++ bridge.
- **Governance/funding**: has a formal GOVERNANCE.md (Core Collaborators + TSC, two-approve landing rule) — governance docs were complete but did not prevent upstream abandonment.
- **Platforms**: iOS/Android (Flutter base); macOS/Linux official CLI runnable.
- **⚠️ Survival state**: the official README header states — **Flutter 3.x+ users should migrate to the community fork [WebF](https://github.com/openwebf/webf)**. Last upstream commit 2022-07; bugs are fixed only by the community fork. This is the only "abandonment sample" among the three lanes, and its lesson value is no lower than its technical value.

## Architecture Essentials

- **Three-layer structure**: Dart side (widget/rendering/scheduler) + **C++ bridge** (DOM/CSS/events, compiled as `libkraken_bridge`) + JS polyfill (bridge/polyfill, running in the JS engine to implement BOM-level APIs).
- **JS engine = QuickJS** (bridge/page.h directly `#include <quickjs/quickjs.h>`) — also in the QuickJS family, but bound through its own jsc wrapper layer, without PrimJS-style bytecode optimization.
- **Render path**: JS builds the DOM -> bridge computes style -> converts into a Flutter RenderObject/widget tree -> Flutter (Skia/Impeller) rasterizes. **The self-drawing belongs to Flutter; Kraken only does the DOM semantic layer** — a different layer from OmniLet HMI mode (which produces its own draw commands).
- **W3C compatibility ambition**: supports real HTML tags like `<div>`/`<img>` + DOM APIs (getElementById/createElement...) — the opposite of OmniLet's "logic layer has no DOM" ruling; the compatibility layer cost is its burden.
- **Embedding model**: embedded in a Flutter app as a Flutter Widget (`Kraken(widget)`); a non-Flutter host must bring its own Flutter engine — host coupling is the opposite direction from OmniLet's C ABI embedding.

## Strengths

- The C++ bridge decouples DOM/CSS/events from Dart UI: JS logic changes need no Dart-layer recompilation, and the dynamism boundary is drawn clearly.
- W3C standard compatibility makes Web code nearly zero-change to migrate; smallest front-end mental-model burden.
- Layout/gestures/scrolling reuse mature Flutter implementations; fast start.

## Weaknesses

- **Upstream is dead (2022-07)**; Flutter 3.x adaptation relies on the WebF fork to carry on — a live lesson about depending on one company's will.
- It must stuff in a whole Flutter engine to render: package size/memory carry Flutter's full cost, and the host must be Flutter.
- The DOM compatibility layer is deep (polyfill + bridge + Dart implement semantics in three places), a huge maintenance surface — one of the direct reasons for abandonment.
- Performance ceiling is limited by the "QuickJS -> bridge -> Dart -> Flutter" cross-language chain; event/scroll paths are long.

## Adopts for OmniLet

1. **Bridge dynamism boundary**: converge the boundary between the "hot-updatable JS world" and the "native render world" into one C ABI bridge, keeping the bridge surface small and stable — isomorphic to our C ABI host boundary (D3); Kraken's `dart_methods.cc` method table is a negative example of bridge design (too many, too mixed methods); we should learn its "layering", not its "table size".
2. **The degree of W3C compatibility**: Kraken proves DOM-level compatibility is unsustainable; OmniLet's no-DOM ruling (D3) is supported by this counter-evidence — record this counter-example to prevent future wobbling.
3. **GOVERNANCE two-approve rule**: a multi-maintainer landing process worth copying into future container-kernel collaboration rules.

## Avoids

1. Building self-drawing on top of Flutter/any secondary UI stack — host scope gets locked to the secondary stack (ours: wry standard mode + wgpu self-drawing direct output, D3).
2. A DOM-API-level compatibility goal — compatibility surface is debt; OmniLet explicitly does not do it (logic layer has no DOM).
3. Depending on a single upstream project with no fork contingency — selection must verify project activity and fork ecosystem (Kraken -> WebF is the precedent).

## Sources

- https://github.com/openkraken/kraken HEAD `2f4f971` @ 2022-07-27 (README migration notice, bridge/page.h QuickJS include, GOVERNANCE.md)
- Official recommended fork: https://github.com/openwebf/webf
- https://openkraken.com/ (fetch on 2026-10-16 returned empty content — the site is also offline, corroborating abandonment)
