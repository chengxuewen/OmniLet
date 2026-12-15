# Competitor profile: Remax (Alibaba)

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-21; facts, numbers and links are as of that snapshot date.
> Snapshot date: 2026-10-21. Evidence: shallow clone `remaxjs/remax` @ **a7b27ff** (last commit **2022-08-09 = dead for over four years**) + 20-package structure + measured babel plugin family.

## Basic information

| Item | Value |
|---|---|
| Maintainer | Alibaba (remaxjs org) — *UNCERTAIN* continuation relationship with ice (ice now supports a glass-easel option; the Remax line has no follow-up) |
| Positioning | **Real React running inside mini-programs** — self-described "you can think of Remax as React Native for mini-programs", explicitly opposed to static-compilation solutions |
| Activity | **Dead**: last commit 2022-08-09; doc site shrank with the group's front-end line, current state *UNCERTAIN* |
| License | MIT |
| Package structure | One runtime package per end: `remax-wechat` / `remax-ali` / `remax-toutiao` / `remax-one` (multi-end abstraction) / `remax-web`; babel plugin family: `turbo-render` / `lifecycle` / `host-component` / `regenerator-runtime` / `auto-css-modules`; `postcss-remax-tag` |

## Architecture and principles (only OmniLet-relevant axes kept)

1. **Carrier = React runtime + self-built reconciler mapping**: JSX uses React's mental model directly, rendering goes through the host component tree — the standard-bearer of the runtime camp.
2. **turbo-render's self-correction** (the most valuable finding): `babel-plugin-remax-turbo-render` contains `extractTemplate.ts` + `templates/` — **the pure-runtime camp actually did static template extraction too** (pre-extracting static parts of render output into templates to reduce setData volume). The slogan is "unlike static compilation", but the body moves back toward static. A sample of runtime-camp convergence toward the static camp.
3. **One runtime package per end = the runtime camp's adaptation unit**: opposed to Taro's compile-time platform plugins — it absorbs multi-end differences inside runtime packages, so each new end needs a new runtime package.

## Pros (while alive)

- Highest React semantic completeness (real React, not transpiled or trimmed); One-mode cross-end API abstraction

## Cons / death lesson

- Double runtime-layer cost (React reconciler + host setData) — exactly another implementation of the performance tax kbone admits; stopped updating in 2022, no ecosystem successor — **the React mini-program track was squeezed out by the Taro runtime camp** (two players for the same population, and the survivor did not win reputation either); static + runtime hybridization was already consensus by D10-2, with no residual pure-runtime player

## Takeaways for OmniLet

1. **Convergence-direction precedent** (-> D10-2 evidence library): the number-one representative of the pure-runtime camp eventually added static template extraction itself — "static as the body" is not OmniLet's preference but the track's autopsy conclusion. Listed alongside kbone's 1000-node red line, uni-app v3's runtime-ization being unproven on the mini-program side, and Chameleon's death as four pieces of evidence.
2. **One-runtime-package-per-end counter-example** (-> architecture.md platform adapter layer): OmniLet's rule tables are data, not packages — adding a target end = adding a table, not shipping a runtime version; the difference in adaptation units must be stated clearly.

## Non-adopted

- The whole route (runtime camp, already ruled against by D10-2); keep this profile only as directional evidence and a negative-list footnote.

## Sources

- remax @ a7b27ff: README "real React / unlike static compilation" self-description, `packages/babel-plugin-remax-turbo-render/src/extractTemplate.ts`, `packages/remax-*` platform package tree
- OmniLet cross-reference: D10-2 ruling; docs/reference/README.md frameworks lane
