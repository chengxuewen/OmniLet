# Competitor profile: mpx (Didi)

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-21; facts, numbers and links are as of that snapshot date.
> Snapshot date: 2026-10-21. Evidence: shallow clone `didi/mpx` @ **87341c50e4a4** (HEAD 2026-10-19) + direct reading of `docs-vitepress` in the repo + measured `packages/core/src` file tree. Anything marked *UNCERTAIN* must be re-verified before use.

## Basic information

| Item | Value |
|---|---|
| Maintainer | Didi (didi org) |
| Positioning | Enhanced mini-program framework in the Vue-syntax family + cross-end output (mp/Web/RN: iOS/Android/Harmony); v2.11 mainline = RN output |
| Activity | HEAD 2026-10-19 (high activity); 13-package pnpm monorepo + `legacy/` (mpvue-era leftovers) |
| License | MIT *UNCERTAIN* (LICENSE text not checked this round) |
| Core language | packages/core/src is all `.js` (not TS-based) |
| Engineering practice | **The repo ships its own `.agents/skills/` (mpx2rn) and `solutions/mpx-capability-matrix.md`** — the framework vendor writes AI-agent skill docs and uses a capability matrix as an external contract |

## Architecture and principles (only OmniLet-relevant axes kept)

1. **Reactive engine = MobX, not Vue reactivity** (`understand/runtime.md`: "introduced MobX... took over the mini-program setData data-response development framework"). **Vue-style syntax and Vue reactivity are two independent axes** — mpx is a live counter-example proving it.
2. **Dual setData optimization**: static templates compile to render functions -> dependency collection -> only dependency changes trigger, and an async queue does **at most one setData per tick**; compile time records the data paths the template uses -> runtime diffs along paths and sends only changed paths. "Template-declared data dependency list" = a direct blueprint for a table-driven compiler.
3. **Four-dimensional conditional compilation** (`cross-platform/conditional.md`): file suffix (`.ali.mpx`) / block (`src-mode`) / code (`__mpx_mode__`) / **attribute dimension (`@mode` and `|` syntax, specifically for component API end differences, e.g. button open-type: WeChat getUserInfo vs Alipay getAuthorize)**. 10 modes: wx/ali/swan/qq/tt/jd/web/ios/android/harmony.
4. **`srcMode` and `mode` separated**: output target != source dialect — one file may mix multiple host dialects, and the transform pipeline does not tangle on itself. A third answer to the "single source vs per-end dialect" debate.
5. **Optional chaining relies on compile-time lowering to WXS function calls** — an instance of expressiveness capped by the host language.
   - **Engine-trimming precedent in writing** (`guide/composition-api/reactive-api.md`): composition API reactivity "because proxy still has browser-compatibility issues, we still implement data reactivity on `Object.defineProperty` at the bottom, so compared with the API provided by Vue3 there are some trims" — first-hand precedent of cross-engine API differences disclosed in writing (a positive discipline example for D21 Card 1; verifiable with this profile's SHA).
6. **No CSS scoped**: global WXSS + `style src` de-duplicated at build time (official warning: `@import` + lang duplicates packaging and bloats); RN output narrows further to **class selectors only**.
7. **TS story = no .d.ts auto-generation**: hand-written `types.d.ts` + reverse-engineered helper API variants such as `createStoreWithThis` (officially admits "TS itself's capability limits" force runtime variants); needs TS>=4.1.3 + a dedicated VSCode plugin.
8. **A static-compilation trap**: async/await compiled by babel into a regenerator switch **breaks dead-code elimination**, so false branches of conditional compilation still get packaged — officially documented workaround (wrap await in an if block / use Promise). The trap of the static route is not the direction but the lowered artifacts beneath the AST.
9. **api-proxy unified API surface**: a huge cross-end API proxy package (base/device/network/canvas all classified) — API consistency beyond UI also converges through a proxy layer.

## Pros

- setData optimization is fully engineered with a data-flow diagram document; the attribute dimension of four-dimensional conditional compilation is unique; subpackage resource deduplication 5 rules are mature (npm into subpackages); active with production backing (Didi group)

## Cons

- MobX engine = a gap with the Vue ecosystem (hooks/computed semantics; pinia needs a separate package); no scoped relies on discipline; mixin variant files explode (~20 mixins x platform suffixes); whole-repo grep finds **no glass-easel adapter layer in code** (*UNCERTAIN* compatibility state — but it only depends on the `setData` contract, decoupled from host component-framework generations, so it is architecturally immune)

## Takeaways for OmniLet

1. **Declare the decoupling of syntax family and reactivity implementation** (-> dsl-spec/JS engine): D10 choosing Vue syntax does not bind `@vue/reactivity`; write the two axes as orthogonal decisions, and a MobX-style minimal core is a legitimate candidate for the lite flavor (rquickjs).
2. **Template-declared data dependency list moves into compile time** (-> compile engine): render-fn dependency collection + once-per-tick + path diff three-piece set directly aligns with OmniLet StructuredChannel's batch/merge strategy (same lineage as D15-2).
3. **Attribute-dimension `@mode` enters the DSL watchlist** (-> dsl-spec): OmniLet multi-end component API end differences will inevitably appear; mpx's attribute syntax is a ready-made cheapest solution; not in the first slice, leave room in the spec.
4. **srcMode/mode dual-axis concept** (-> compile engine): if native-dialect hand-writing is allowed to mix in, the transform pipeline must separate these two axes before talking rules tables.
5. **The regenerator-breaks-static-elimination trap** (-> compile engine): dead-code must be done at the IR layer **before** babel lowering (the same discipline as OmniLet invariant 2 "zero #ifdef in artifacts"; a competitor trap as evidence).
6. **Capability matrix + agent skills machine-readable** (-> engineering practice): directly aligned with the `.agents/` system.

## Non-adopted

- The mixin platform-suffix file paradigm (replaced by compile-time table-driven); do not lean on WXS fallback; do not do `WithThis` variant APIs (generate real types).

## Sources

- mpx @ 87341c50e4a4: `docs-vitepress/guide/understand/runtime.md` (MobX + dual optimization original), `guide/cross-platform/conditional.md` (four dimensions + srcMode original), `guide/basic/data-binding.md` (? lowering to WXS), `guide/basic/css.md` (no scoped warning), `guide/advance/ts.md` (WithThis admission original), `packages/api-proxy/` file tree, `.agents/skills/` + `solutions/mpx-capability-matrix.md`
- OmniLet cross-reference: docs/contracts/dsl-spec.md §5 (file overrides = same shape as its file dimension); docs/architecture.md invariant 2
