# OmniLet reference-project library

> **Translation note**: this file is the English rendering of the Chinese original
> `docs/reference/README.zh.md` (index snapshot 2026-10-16). The Chinese original
> is authoritative: in any discrepancy, the original rules and this translation
> yields. The 17 profile files indexed here are dated research snapshots and stay
> in Chinese under the language gate's HISTORICAL exemption (batch-5.3 ruling):
> they are research records, not living docs. Reviewed per file as part of
> batch-5 migration (card 5.3).

**Data snapshot date: 2026-10-16** (GitHub stars/activity measured same-day; qualitative descriptions verified same-day on the research line; anything marked *UNCERTAIN* must be re-verified before use).
Purpose: the design-evidence baseline for the container SDK / multi-end compilation engine / sandbox / self-drawn rendering (aligned with the D3 engine-stack ruling + the D4 pending compile-side stack). **Each file keeps only the parts "useful to OmniLet" — this is not an encyclopedia.**

## Index

### Host platforms (compile targets OmniLet must emit correct artifacts for) — lane: superapp-hosts

| document | subject | one sentence | relevance |
|------|------|--------|:-----:|
| [wechat-miniprogram.md](wechat-miniprogram.md) | WeChat Mini Program | baseline target platform: dual-thread model + Skyline renderer evolution + the largest ecosystem | ★★★ |
| [alipay-miniprogram.md](alipay-miniprogram.md) | Alipay Mini Program | second target: open-capability differences (pay/login) + render stack | ★★☆ |
| [baidu-miniprogram.md](baidu-miniprogram.md) | Baidu Smart Mini Program | alliance-type host: search-traffic distribution model reference | ★☆☆ |

### Direct benchmarks (commercial & standard baselines) — lane: benchmark

| document | subject | one sentence | relevance |
|------|------|--------|:-----:|
| [finclip.md](finclip.md) | FinClip | **top benchmark**: named baseline in the whitepaper; commercial-model + architecture reference for an in-house container SDK | ★★★ |
| [quickapp.md](quickapp.md) | Quick App Alliance | standardized protocol design reference: vendor adapter layer + .rpk package format | ★★☆ |

### Cross-platform compilation frameworks (multi-end compile-engine competitor set; D4 compile-stack evidence) — lane: frameworks

| document | subject | one sentence | relevance |
|------|------|--------|:-----:|
| [uniapp.md](uniapp.md) | DCloud uni-app / uni-app x | largest cross-platform framework: the conditional-compilation paradigm + uts compiling to Kotlin/Swift (closest to the in-house container goal) | ★★★ |
| [uniapp-compiler-internals.md](uniapp-compiler-internals.md) | uni-app compiler internals (source level) | Vue3/Vue2 compile chain + platform rule-table locations + setData diff runtime scale + conditional compilation + style pipeline; corrects the "Vue2 static / Vue3 runtime" misstatement | ★★★ |
| [taro.md](taro.md) | JD Taro 3.x/4.x | React-family cross-platform: a hybrid compile-time + runtime smoothing architecture | ★★★ |
| [chameleon.md](chameleon.md) | Didi Chameleon | **archived (measured: updates stopped 2023-01)**: the death-lesson sample of a purely proprietary DSL with no ecosystem | ★☆☆ |
| [mpx.md](mpx.md) | Didi mpx | case file of Vue syntax + a **MobX** engine: setData dual optimization / four-dimensional conditional compilation / regenerator pitfalls | ★★★ |
| [glass-easel.md](glass-easel.md) | WeChat official component framework | exparser successor: three-backend protocol + **Rust template compiler whitelist AST** + the synchronous setData precedent | ★★★ |
| [kbone.md](kbone.md) | WeChat official adapter | the DOM/BOM shim school self-reports the **1000-node red line** — official counter-evidence against the D10-2 static route | ★★☆ |
| [remax.md](remax.md) | Alibaba Remax | the React runtime school, **dead four years**: turbo-render static extraction = a converged corpse drifting toward the static school | ★☆☆ |
| [uniapp-compiler-internals.md](uniapp-compiler-internals.md) | DCloud uni-app compiler internals | uni-app source-level map: both generations are static translation + diff runtime; the real boundary of abandoning pure static = the long-tail capability list; the measured cost of a 177KB runtime fork | ★★★ |
| [dsl-design-space.md](dsl-design-space.md) | cross-review synthesis | nine axes × occupants × measured consequences + the OmniLet per-axis stance table (compile-slice design input) | ★★★ |

### Self-rendering engines (architecture isomorphs of the in-house container's self-drawn mode) — lane: engines

| document | subject | one sentence | relevance |
|------|------|--------|:-----:|
| [lynx.md](lynx.md) | ByteDance Lynx | **strongest isomorphic reference**: dual-thread + main-thread script + binary DisplayList (core is C++; do not imitate its Flutter base Clay) | ★★★ |
| [kraken.md](kraken.md) | Alibaba Kraken | **abandonment-lesson sample**: upstream stalled 2022-07, officially pointing to the WebF fork; counter-evidence for the no-DOM ruling | ★★☆ |
| [hippy.md](hippy.md) | Tencent Hippy | **pluggable-render-layer precedent**: Driver/DOM/Renderer three layers, one DOM core attached to three renderers (Native/Flutter/Web) | ★★☆ |

## Writing discipline (inherited from the predecessor project's discipline)

Template for new files: ① project profile ② architecture & principles (only what relates to OmniLet) ③ features & capabilities ④ pros & cons ⑤ points borrowable by OmniLet (must map to an OmniLet module: container SDK / compile engine / sandbox / JS engine / render engine) ⑥ points not to borrow / to avoid ⑦ sources + snapshot date.

Numbers must be measured same-day; the license's impact on the Open Core boundary is marked in **bold**.

## Relation to the design docs

- Engine stack ruled (D3: Rust dual-mode) → the self-rendering-engine group + FinClip are the current highest-value references
- Compile-side stack undecided (D4) → the **compilation-principles chapters** of the cross-platform-framework group are direct evidence for D4
- Architecture invariants: docs/architecture.md; benchmark relations: docs/whitepaper.md §7
