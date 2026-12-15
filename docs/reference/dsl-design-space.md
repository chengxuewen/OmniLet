# Mini-program DSL and compile-architecture design space (cross-profile synthesis)

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-21; facts, numbers and links are as of that snapshot date.
> Snapshot date: 2026-10-21. This document is a **cross-profile synthesis** (axis x occupants x measured consequences), not a 12th profile: detailed evidence is in the individual profiles (wechat-miniprogram / taro / uniapp / mpx / glass-easel / kbone / remax / chameleon / quickapp / lynx / hippy / finclip). Evidence form = shallow-clone source reading (SHA in each profile) first, existing profile summaries second; anything marked *UNCERTAIN* should be re-verified before use.
> Purpose: give the "OmniLet compile-engine first slice" a per-axis precedent-backed position, and list separately the points that **truly need a new ruling**.

## In one line

In the mini-program cross-end market only two ways of life remain — **rewrite the code ahead of time (static compilation)** and **fake the environment (runtime shim)**; the autopsy samples (Chameleon, Remax, kbone stagnation) all point to one sentence: **syntax can be borrowed, the engine must be held in-house, and dynamism needs a ceiling**. Below, nine axes lay out the evidence one by one.

## Axis 1 — Ecosystem carrier (meta-axis: where your differentiated code lives)

| Option | Where the difference lives | Representatives (measured evidence) |
|---|---|---|
| A Compiler | Difference lives in the **transform pipeline**; output is target-native code | uni-app's two-generation static-translation half (the runtime diff package is counted separately, see axis 5 / internals doc), the compilation half of Taro 3's compile+runtime hybrid |
| B Runtime shim | Difference lives in a **faked browser/framework environment** | kbone (a whole DOM/BOM fake + `not-support.js`), Remax (real React + reconciler mapping) |
| C Component-framework layer | Difference lives in the **host base library**; the framework is just a DSL skin on top | glass-easel (three-backend protocol, an official infrastructure slot) |
| D Invented language | Difference lives in **brand-new syntax** | Chameleon CML (archived, death sample) |

**Measured consequences**: the B camp's ceiling is written into kbone's own README (about 1000 nodes; officially advises switching to static transpilation beyond that), and before dying Remax was already using a babel plugin for static template extraction (`extractTemplate.ts`) to converge back toward A; the D camp died from lack of ecosystem adoption; the C camp is a platform-owner patent (only WeChat official can afford it).

**OmniLet position**: A (already ruled: D10-2 static translation, artifacts fully resolved at compile time). This document's new addition = the **precedent set**, to be thrown at anyone who reopens "runtime is more flexible" via axis 1's consequence row.

## Axis 2 — Instruction syntax family

| Option | Representatives | Consequences |
|---|---|---|
| A Vue family (v-if/v-for + {{}}) | uni-app, mpx | Largest population; translation volume manageable (one-to-one mapping enumerable — D10-1's wording) |
| B WXML verbatim (wx:if/wx:for) | glass-easel, native | Zero learning cost for the WeChat population; Vue population switches mental model |
| C JSX | Taro, Remax | Highest expressiveness, but template -> WXML becomes a runtime/semi-runtime problem (Taro's recursive-template burden, Remax's death) |
| D Invented syntax | Chameleon CML, QuickApp dialect | CML is dead; QuickApp is alive but carried by vendor-alliance administrative push, not market choice |

**Key independent finding (must remember)**: mpx implements Vue-style syntax with **MobX** rather than Vue reactivity — **axis 2 and axis 3 are orthogonal**. "Chose Vue syntax" does not equal "must use @vue/reactivity", and vice versa.

**OmniLet position**: A (D10-1 already ruled). The React population is served by "logic layer is pure TS" (D10-1's wording); the template layer does not do JSX.

## Axis 3 — Reactivity engine

| Option | Representatives | Consequences |
|---|---|---|
| A @vue/reactivity | uni-app (v2/v3) | Best Vue-ecosystem compatibility; but engine size/semantic completeness is a hidden tax (both uni-app generations bundle the runtime into the mini-program package, measured 177KB/5410 lines — see axis 5 and uniapp-compiler-internals.md) |
| B MobX | mpx | Small kernel, predictable; has gaps with Vue computed/watch/hooks semantics (mpx compensates with a separate pinia package) |
| C Signal-style in-house | (no mainstream precedent; Solid/signal ecosystem in general front-end) | Naturally fits the "one setData per tick" model (dependency list known at compile time) |
| D No self-build, use host setData directly | Native WeChat | Thinnest but no expressiveness; developer experience falls off a cliff |

**OmniLet position**: ⚠️ **Unruled point 1**. D10 said "@vue/reactivity" without decoupling it from axis 2 at the time; the mpx precedent + the lite flavor (rquickjs, <50ms metric) being sensitive to engine size -> **whether the first slice makes reactivity a replaceable layer (standard = vue reactivity, lite = minimal signal set) needs to be decided**. Recommendation: set the rule "replaceable layer, standard tier ships @vue/reactivity first", writing the choice as two implementations behind one interface, one page of cost.

## Axis 4 — Expression language and template capability ceiling

| Option | Representatives | Consequences |
|---|---|---|
| A Whitelist AST enumeration (templates do no general evaluation) | glass-easel (`parse/expr.rs` Expression enum evidence) | Official-level backing: statically analyzable, reusable across backends; complex logic spills into the script layer |
| B Host-script-subset fallback (WXS layer) | Native WXML, mpx (? lowering to WXS evidence) | Raises an extra little language; OmniLet has no host constraint, carrying it = self-binding |
| C General JS expressions in templates | Taro/Remax (JSX family) | The ceiling is kbone's line "trade performance loss for features" |

**OmniLet position**: A + negative list (dsl-spec §2 already has the form-level list). **New addition**: write "template expressions = whitelist operation enumeration" into the spec (currently an implicit assumption; glass-easel gives an official same-shape precedent). ⚠️ **To be added to the dsl-spec §2 revision** (when the first slice lands).

## Axis 5 — Data-binding direction and setData strategy

| Option | Representatives | Consequences (original evidence) |
|---|---|---|
| A Synchronous setData + explicit user batching | glass-easel ("completes immediately on the same call stack") | Reasonable/debuggable; batching responsibility is on the user |
| B Once-per-tick auto queue + path diff | mpx (render-fn dependency collection + path list, original in runtime.md) | Best user experience; the framework must obtain the compile-time list of "which paths the template reads" |
| C Runtime vdom diff to setData | Taro3 / uni-app (both generations are "static translation to WXML + diff runtime"; source-level correction in uniapp-compiler-internals.md §0) | Structurally larger setData volume; weak on long lists (community consensus) — **exactly the current form of the Taro route D10-2 explicitly rejected** |

**Key precedent (the heaviest evidence in this document, corrected by source-level deep reading)**: uni-app's **Vue2 and Vue3 lines are both "static template translation to WXML + data-diff runtime"** (v2 uses `vue-template-compiler` modules hooks; v3 uses the `MiniProgramCompilerOptions` parameter table + nodeTransforms; both generations of mini-program packages carry a 5,410-line/177KB Vue runtime-core fork — see uniapp-compiler-internals.md §0/§3). **The real "pure-static cannot express" boundary is a long-tail capability list** (scoped slot / virtual-node merging / lazy mounting / DOM query / expression filter / component v-show / mount timing) — each long-tail item pushes you to carry a runtime. **OmniLet's stance is therefore clearer: not "uni-app gave up static", but "our negative list actively cuts those 7 long-tail categories in exchange for static artifacts with zero runtime fork"** — the cost is bounded expressiveness (whitelist philosophy), the benefit is artifacts with no engine tax. glass-easel (official, alive) stands on the same side.

**OmniLet position**: B (auto queue + path diff, same shape as mpx, isomorphic to dual-thread invariant 4); the batching API shape references glass-easel (reserve an explicit escape hatch like `groupUpdates`).

## Axis 6 — Component model (slots/props/events)

| Evidence | Key points |
|---|---|
| glass-easel | Three-level slot with a **performance gradient** (multipleSlots officially warns "disables some optimizations" — original text exists); component isolation = Shadow Tree + props/events two channels |
| mpx | Vue-style props/events/mixin/provide-inject; mixin platform-suffix variants = file explosion (measured ~20 mixins x suffixes) |
| WeChat native | Attributes + events + selectComponent query hatch (isolation can be breached, historical baggage) |

**OmniLet position**: props/events two channels (same shape as glass-easel; the component expression of invariant 3 "one semantics"); **the first slice does only a single default slot** (gradient evidence backs "multi-slot is a performance decision, not a switch"; dynamic slots are explicitly a roadmap slot); mixin/provide-inject do not enter container semantics (Vue features stay in the logic layer, not in the rule table — preventing a repeat of mpx's file explosion).

## Axis 7 — Style isolation

| Option | Representatives | Consequences |
|---|---|---|
| A Global by default + opt-in prefixed scope + mixing exit | glass-easel (the `styleScope`/`extraStyleScope` trio evidence) | WeChat-ecosystem mental model (global WXSS); leakage risk on the user |
| B Isolated by default (build-time hash class names) | Vue scoped / uni-app component styles | Good isolation but cross-component style reuse needs `:deep`-style patches |
| C No mechanism, pure convention | mpx (official warning about @import bloat evidence) | Thinnest; relies on discipline |

**OmniLet's existing ruling**: D5 add3-1 = `omnilet-` prefix convention (compiler adds automatically, business writes none). This document's increment = **must also reserve a glass-easel-style "isolation + global mixing" exit** (the dead-end of design-system/component-library reuse), placed in the style rule-table schema, not a runtime feature.

## Axis 8 — Multi-end adaptation strategy (which dimension conditional compilation lives in)

| Dimension | Representatives | State |
|---|---|---|
| File suffix (page-name.wechat.ts) | **OmniLet already ruled D9 routing** (dsl-spec §5) | Same shape as mpx's file dimension: yes |
| Comment preprocessing (#ifdef) | uni-app | **Explicitly forbidden by invariant 2** (artifacts have zero #ifdef) — note: D10 rejected "runtime-switchable engine"; #ifdef is forbidden at the architecture-invariant layer |
| Attribute dimension (`@mode`/`\|`) | mpx only | ⚠️ **Pending ruling point 2** (next section) |
| Runtime mode variable (`__mpx_mode__`) | mpx | OmniLet's equivalent = compile-time injected constant (not runtime decision — the semantic difference must be stated) |
| srcMode != mode (dialect/target two axes) | mpx original | Not needed for the first slice (no "mixed multi-end dialect" scenario); **leave a DSL extension footnote** |

**Static-route trap (must enter the pitfall/rule-table design)**: mpx proves **after babel lowers async/await into a regenerator switch, dead-code elimination fails and the false branch still enters the package**. OmniLet's dead-code elimination (including file-level override resolution) must happen at the **IR layer before lowering** — the engineering guarantee of invariant 2 "zero #ifdef in artifacts" is not just a placement issue but an **ordering issue** (IR before lowering). Put this into the compile-engine design doc's "traps and defenses" section.

## Axis 9 — Type engineering

| Evidence | Key points |
|---|---|
| mpx | No .d.ts auto-generation -> hand-written types.d.ts + `WithThis` variant APIs (officially admits TS expressiveness is insufficient, forcing runtime API variants) |
| glass-easel | Ships the `glass-easel-miniprogram-typescript` package + webpack `.glass-easel-component` virtual module redirection (TS is a first-class toolchain, not a patch) |
| dsl-spec §6 | Already ruled "types are generated artifacts" (table -> WXML/JS/.d.ts) — **OmniLet's position is above both**: table-driven + generated .d.ts is the antidote to mpx's `WithThis`-style patches |

**OmniLet position**: §6 ruling unchanged (table = single source of truth, typings are generated artifacts). First-slice acceptance = the generated .d.ts can be consumed by tsc (one golden test suffices; very low cost, right placeholder).

## OmniLet design-conclusion summary (per-axis position table)

| Axis | Position | Backing precedent | New decision? |
|---|---|---|---|
| 1 Carrier | Compiler (static) | D10-2 + glass-easel same side + Remax/kbone autopsy | No |
| 2 Syntax | Vue family | D10-1 | No |
| 3 Reactivity engine | ⚠️ Replaceable layer (standard = vue reactivity, lite = ?) | mpx MobX orthogonality evidence | **Yes — ruling point 1** |
| 4 Expressions | Whitelist enumeration + negative list | glass-easel expr.rs | spec addition (not a ruling) |
| 5 setData | Per-tick queue + path diff | mpx same shape + dual-thread 4 | No |
| 6 Components | props/events two channels, single slot first | glass-easel gradient warning | No |
| 7 Styles | omnilet- prefix + reserved mixing exit | glass-easel trio | No (schema slot) |
| 8 Conditional adaptation | File dimension ruled; attribute dimension unruled | mpx @mode / srcMode-mode dual axes | **Yes — ruling point 2 (may be deferred)** |
| 9 Types | Table -> .d.ts generation | D9 §6 + mpx counter-example | No |

## Ruling convergence status (2026-10-21)

This document's two pending ruling points and five form questions have all converged in **D21 + same-day revision** (see .agents/memorys/decisions.md): engine socket = yes / attribute-dimension end differences = keep a trigger, do not implement / file form = standard file splitting, no custom extension (this document once recommended `.omnilet`, later overturned by user review).

## Direct input for the first slice

1. First rule-table columns = axis 5's "template data dependency list" format first (render-fn declared paths are a shape mpx already validated, not an in-house gamble)
2. IR-layer dead-code elimination before any Babel lowering (axis 8 trap defense)
3. Negative-list executor = compile-time reject + replacement hint (the lesson from both Chameleon and kbone: accepting everything = performance autopsy, inventing a full language = ecosystem autopsy; the negative list is the concrete guardrail on the middle path)
4. One `.d.ts` golden test enters T1 (holds the "types are generated artifacts" slot)
5. Ruling point 1 (replaceable reactivity layer) must be decided before design presentation; ruling point 2 (attribute-dimension conditional compilation) may stay as an open spec section and does not block the slice

## Sources (directly cited by this document)

- mpx @ 87341c50e4a4 (MobX/dual optimization/four-dimensional conditional compilation/regenerator trap/WithThis) — see mpx.md
- glass-easel @ 574460cf10b9 (expr.rs AST/three backends/synchronous setData/slot gradient/style trio) — see glass-easel.md
- kbone @ 631432e (DOM/BOM shim tree/1000-node red-line original) — see kbone.md
- remax @ a7b27ff (turbo-render static extraction counter-evidence) — see remax.md
- uni-app v2/v3 @ local clones uni-v2/uni-v3 (`mpvue-template-compiler`, `uni-mp-vue/src/dom/` — main-thread measured); deep-reading corrections in uniapp-compiler-internals.md (spec-review team source-level output, dual-branch SHA c29c15de9430/e3251e663e37 permalinks pinned)
- Taro / native WeChat / Chameleon / QuickApp / Lynx: cite existing profiles (taro.md / wechat-miniprogram.md / chameleon.md / quickapp.md / lynx.md)
