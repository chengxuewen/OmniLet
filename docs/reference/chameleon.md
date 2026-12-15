# Competitor profile: Chameleon (Didi) — an archived lesson case

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-16; facts, numbers and links are as of that snapshot date.
> Data verification date: 2026-10-16 (GitHub API measurement). **The repository is archived (measured archived: true); last push 2023-01-07.** The value of this profile is the lesson, not a threat.

## Basic information

| Item | Value |
|---|---|
| Maintainer | Didi (didi / chameleon-team) |
| Positioning | Cross-end framework with an in-house DSL (CML): "one codebase runs on multiple ends; what one end sees is what all ends see" |
| Repository | github.com/didi/chameleon |
| Stars | 8,940 (measured 2026-10-16) |
| Activity | **Last push 2023-01-07, archived**; 277 open issues left unattended; npm measured: chameleon-tool latest stable 1.0.8 (2020-11-13), followed only by a 2.0.0-alpha.1 (2020-12-24) |
| License | Apache-2.0 |
| Status | **Dead project** (community fact: no one took over maintenance; the author did not label it in the README, but the archive action makes it explicit) |

## Platform matrix (README measured)

web, WeChat/Alipay/Baidu/QQ/ByteDance mini-programs, QuickApp, Android/iOS (weex native rendering, chameleon-sdk-android/ios).

## Architecture and compilation principles

- **Development language**: **in-house DSL (CML)** — a Vue-like component format (.cml file: template/script/style three sections), not reusing an existing framework syntax.
- **Core idea**: **polymorphic protocol** — the component/API layer defines cross-end standard interfaces, each end provides implementations; "high multi-end consistency" is the target while keeping polymorphic extension points for per-end differences.
- **Compilation pipeline**: an in-house compiler compiles CML to each end's artifacts; the native end uses weex (a NativeScript-era product, Vue 2 ecosystem).
- **Vision vs Taro/uni-app**: not satisfied with a "compatibility layer"; it tried to **redefine a standard** (CML is the multi-end standard) so developers never perceive end differences.

## Why it died (core lesson)

1. **In-house DSL ecosystem cold-start failure**: it required developers to learn a private syntax yet could not inherit Vue/React's existing ecosystem and mental model; meanwhile uni-app (Vue syntax) and Taro (React syntax) attracted all incremental users with "zero learning cost".
2. **The polymorphic protocol is double-edged**: protocol coverage can never keep up with expanding end differences (ByteDance/Kuaishou/HarmonyOS appeared one after another); protocol maintenance cost > adaptation benefit; new-end support stalled.
3. **Parent company strategy shift**: after 2021 Didi's ride-hailing main business contracted; the cross-end framework was non-core, and the project died once team investment vanished.
4. **weex foundation aged**: the native end was bound to weex, while weex itself was marginalized by React Native/Flutter; when the foundation dies, the upper layer dies.

## Takeaways / impact for OmniLet (D4 + product double warning)

1. **Biggest warning — the ecosystem fate of an OmniLet DSL**: OmniLet's unified DSL resembles CML structurally (custom syntax + cross-end standard). Chameleon proves **a purely in-house DSL with no existing ecosystem will die**; OmniLet's avoidance path is the whitepaper's "unified DSL/TS" — the **TS subset** strategy (developers use standard TS; the DSL only constrains the view layer); it must hold the boundary "TS is the body, DSL is sugar" and not slide toward a "CML-style brand-new language".
2. **Polymorphic protocol vs IR resolution**: Chameleon's runtime polymorphic protocol (each end implements separately) and OmniLet architecture.md §4's compile-time IR resolution (#ifdef does not remain in artifacts) are two solutions to the same problem; Chameleon's death proves **runtime protocol maintenance cost is higher than compile-time resolution** — when D4 chooses an AST/IR pipeline, "differences end at compile time" is a direction validated by a competitor's death.
3. **Foundation-dependency risk**: Chameleon bound weex and died. OmniLet's container engine choice (D3: in-house Rust, no weex-like dependency) is immune to this risk; but the mini-program output side still depends on each platform's runtime, and platform strategy changes (e.g. a WeChat API generation break) remain a continuing risk; the adapter layer must keep each platform independently maintainable.
4. **Lesson fed into the D4 test matrix**: if D4 chooses an in-house AST pipeline, it must answer Chameleon's question — "what capability does an in-house compiler buy that the ecosystem cannot?" (OmniLet's answer: the Display List binary instruction stream cannot be given by a general-purpose compiler, see tech-whitepaper §5.3; if this answer holds, in-house is justified; otherwise reuse Babel/SWC.)
5. **Usable legacy (Apache-2.0)**: its polymorphic-protocol interface taxonomy (component/API/lifecycle three kinds of differences) has documentary reference value for OmniLet's adapter-layer interface list; the code itself (Vue2/weex era) has no reuse value.

## Sources

- GitHub API: didi/chameleon (stars/pushed_at/archived=true/license; measured 2026-10-16)
- README (platform matrix, polymorphic-protocol description; fetched 2026-10-16)
- cml.js.org (doc site; many pages 404, consistent with the project's dead state)
- OmniLet internal cross-reference: docs/whitepaper.md §7, docs/architecture.md §4, docs/tech-whitepaper.md §5.3
