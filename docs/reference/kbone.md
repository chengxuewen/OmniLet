# Competitor profile: kbone (WeChat official)

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-21; facts, numbers and links are as of that snapshot date.
> Snapshot date: 2026-10-21. Evidence: shallow clone `wechat-miniprogram/kbone` @ **631432e** (last commit 2025-10-20 = exactly one year earlier, a **stagnation signal**) + measured `mp/main/{miniprogram-render,miniprogram-element}` packages.

## Basic information

| Item | Value |
|---|---|
| Maintainer | WeChat official (wechat-miniprogram org) |
| Positioning | **Web -> mini-program runtime adapter** (DOM/BOM shim): simulates a browser environment inside a mini-program; Vue/React/Preact/Omi code **runs unchanged** |
| Activity | Last commit 2025-10-20 (one year before the snapshot) *UNCERTAIN* maintenance state |
| License | MIT |
| Package structure | `miniprogram-render` (DOM/BOM shim core) + `miniprogram-element` (host-side render component) + a pile of webpack/vue loaders + kbone-cli/kbone-tool/kbone-ui |

## Architecture and principles (only OmniLet-relevant axes kept)

1. **Ecosystem carrier = runtime shim, not compiler**: it does not transform code, it changes the runtime environment. Framework agnosticism is its reason to exist (official templates give four sets: Vue/React/Preact/Omi); the cost is **having to fake the entire browser surface**: `miniprogram-render` measured to contain node/element classes + per-element-type adapter classes (input/select/textarea/video/a/canvas/image/**not-support** — it ships its own "not supported" placeholder class) + BOM shims (location/history/performance/worker/screen/storage/cookie/xml-http-request/navigator).
2. **Self-declared performance boundary** (README original): "kbone trades some performance loss for more complete Web-side feature support"; and gives a quantified red line — **when a page has more than about 1000 nodes and needs stable rendering, the official advice is to switch to a static template transpilation solution**. The boundary between the DOM-shim camp and the static-compilation camp is drawn by the official side itself.
3. **Fidelity for bundle size**: v-html, vue-router etc. are all kept ("no trimming or alteration of the framework's bottom layer") — the camp with the highest Web semantic completeness and the largest smoothing surface.

## Pros

- Complete Web ecosystem compatibility (routing/directives/third-party DOM libraries run directly); WeChat official backing; framework agnostic

## Cons

- Node-count ceiling admitted officially (1000+); the BOM faking surface is huge and never finished (not-support.js is an honest tombstone); one mini-program component layer per element = structural setData pressure; no commits for nearly a year

## Takeaways for OmniLet

1. **The 1000-node red line is an official precedent for D10-2's static route** (-> compile engine/tech-whitepaper evidence): Web semantic fidelity and rendering performance cannot both be maximal; kbone trades a whole-layer BOM fake for fidelity and writes the performance ceiling into its README — OmniLet choosing static compilation = choosing its opposite; this profile is the evidence of "what the other side looks like".
2. **Its thinking only applies to the Web target (A2)**: kbone's DOM-shim is "run Web inside a mini-program", while OmniLet's Web target is "run mini-program semantics in a standard browser" — opposite directions; it must not be transplanted, to prevent later slices from confusing them (-> cite this distinction when designing the compile-engine Web rule table).
3. **A competitor footnote for the negative list**: the "over-dynamic forms" blocked by dsl-spec §2 are all accepted by kbone — the cost of accepting them is its README performance statement. Every negative-list entry has this profile as a cost comparison.

## Non-adopted

- The whole runtime-shim route (D10-2 already ruled static translation); no Web-level DOM fidelity promise (the negative list guards the door).

## Sources

- kbone @ 631432e: `mp/main/miniprogram-render/src/` (DOM/BOM shim file tree + not-support.js), README performance trade-off and 1000-node original text
- OmniLet cross-reference: docs/contracts/dsl-spec.md §2 negative list; D10-2 ruling
