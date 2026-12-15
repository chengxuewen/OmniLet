# Competitor profile: glass-easel (WeChat official)

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-21; facts, numbers and links are as of that snapshot date.
> Snapshot date: 2026-10-21. Evidence: shallow clone `wechat-miniprogram/glass-easel` @ **574460cf10b9** (HEAD = PR #309 `feat-property-override`, merged 2026-10-20) + 48 official docs under `guide/zh_CN` in the repo + direct source reading of `glass-easel-template-compiler/src/parse/expr.rs`; corroboration from `wechat-miniprogram/computed` @ `8de89bc10a71` and an `alibaba/ice` type grep. Anything marked *UNCERTAIN* must be re-verified before use.

## Basic information

| Item | Value |
|---|---|
| Maintainer | WeChat official (wechat-miniprogram org) |
| Positioning | **Multi-backend component-framework runtime** — successor to the base-library component layer exparser (self-described "the new component-based framework for WeChat MiniProgram") |
| Activity | HEAD 2026-10-20 (advancing that day); 8-package monorepo with a unified release script |
| License | MIT |
| Key composition | Runtime TS + **template compiler in Rust** (`glass-easel-template-compiler`, includes `cbinding.rs`) + style compiler (scope-prefix injection) + host adapter + webpack plugin + shadow-sync |
| Ecosystem penetration | alibaba/ice already exposes `componentFramework: 'exparser' | 'glass-easel'` as a config option (ice `packages/miniapp-runtime/src/types.ts` L129/L507 measured) — third-party frameworks design for "two component-framework generations coexisting" |

## Architecture and principles (only OmniLet-relevant axes kept)

1. **Three-backend protocol** (biggest differentiator): Composed (easiest, preferred) / Shadow (best performance, complex protocol) / DOM-like (browser adaptation). The framework itself is decoupled from the render environment — isomorphic to OmniLet's "compile-time multi-end + runtime container" separation philosophy. Cost: async interfaces degenerate uniformly at the protocol layer into callbacks with no guaranteed call order.
2. **Expressions = a closed whitelist AST**: `parse/expr.rs`'s `Expression` is an explicit enum (ScopeRef/DataField/ToStringWithoutUndefined/LitUndefined/LitNull...); templates do not do general JS evaluation; complex logic falls back to `<wxs/>` script modules. **WeChat official itself takes the "bounded template capability + statically enumerable" route** — an official same-shape precedent for OmniLet's negative list (dsl-spec §2).
3. **Synchronous setData**: data changes and UI updates complete on the same call stack (official text); consecutive setData calls = multiple renders, batching is the user's explicit responsibility (`updateData`/`applyDataUpdates`/`groupUpdates` + advanced path APIs `replaceDataOnPath`/`spliceArrayDataOnPath`).
4. **Three-level slot performance gradient**: single slot (default, most optimized) -> `multipleSlots` (**official warning: activating disables some optimizations**) -> `dynamicSlots` (repeated slots inside a list + passing data, changes creation semantics). Slot freedom is not a switch but a performance staircase.
5. **Styles shared by default, opt-in isolation**: the opposite of Vue scoped — global leakage by default; isolation relies on build-time prefix injection + registering `styleScope`; also `extraStyleScope` (an exit for isolated + global mixing) and `inheritStyleScope`.
6. **Pluggable template engine**: `TemplateEngine -> Template -> TemplateInstance(initValues/updateValues)` three-layer interface; official examples use a custom engine to implement root-portal and JSX-render integration, honestly noting production needs its own VNode diff.

## Pros

- The **only open-source production precedent** for multi-backend protocol abstraction; the Rust template compiler proves "whitelist AST expressions" is engineering-feasible
- Synchronous semantics are reason-about-able and debuggable; advanced path setData APIs put performance initiative in framework authors' hands
- Official and active; 48 structured docs are a design manual

## Cons

- Three backends = triple implementation surface; Chinese-only docs; multi-slot loses optimizations; default style leakage is counter to the Vue ecosystem's mental model
- The dual-track split period (exparser/glass-easel coexisting) forces downstream frameworks to carry compatibility branches

## Takeaways for OmniLet

1. **Whitelist expression AST goes directly into the compile-engine design** (-> compile engine): the table-driven compiler emits an enum AST rather than a general evaluator — safe, statically analyzable, reusable across targets; arbitrary JS in templates is what the negative list blocks, and glass-easel proves the official side also rules this way.
2. **Synchronous setData + explicit batching API shape** (-> omnilet-channel / IPC contract): OmniLet's dual-thread model is the same; batching APIs (grouped updates/path replacement) are worth adding to the channel contract surface.
3. **TemplateEngine three-layer interface shape** (-> omnilet-render contract): complementary to the frozen ten-method render trait — the minimal decoupling shape between "template semantics" and "render backend" can be borrowed.
4. **Slot performance gradient must be documented** (-> dsl-spec/web-view issue): if OmniLet supports multiple slots, "single-slot default is optimal" must be written into the spec so users do not pay unknowingly.
5. **Default style sharing is feasible but must leave a mixing exit** (-> style rule table): an `extraStyleScope`-style design-system reuse exit should be reserved.

## Non-adopted

- No three-backend simultaneous landing (easy-to-use tier first, leave interfaces for performance tier); no WXS fallback (OmniLet's script layer rquickjs has no host-language constraint); default style policy follows the owned container's isolation (not WeChat platform baggage).

## Sources

- glass-easel @ 574460cf10b9: `src/backend/*_protocol.ts` (three protocols), `glass-easel-template-compiler/src/parse/expr.rs` (AST enum), `guide/zh_CN/basic/thinking.md` (synchronous setData/Shadow Tree original), `data_management/advanced_update.md`, `interaction/slot.md` (multipleSlots warning original), `styling/style_isolation.md` (default sharing original), `advanced/template_engine.md`
- computed @ 8de89bc10a71 (behavior-style computed/watch; v4.0.0 renamed base interfaces = a migration break sample)
- OmniLet cross-reference: docs/tech-whitepaper.md §3; docs/architecture.md invariant 3
