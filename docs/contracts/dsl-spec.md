# OmniLet DSL Specification (v0.3)

> English-only since 2026-12-15 (D33); the former Chinese original lives in git history.

> **Status**: skeleton (G3, landed at scaffold; content grows with the A1–A4 slices).
> **D51 scope note (2026-12-23)**: external mini-program platforms are retired as targets and the WeChat compiler target was removed by the D51 cleanup slice. The DSL keeps its Vue-like directives and inherited aliases/rpx/overrides as author-syntax compatibility; they are not a promised WeChat output.
> **Ecosystem stance** (D9-2 ruling): **the MVP ships its own core component set (covering 80% of page scenarios); npm UI-component interop = Phase 2; pure-JS logic npm packages work from day one.**
> **Negative-list format** (Lynx CSS-subset precedent): explicitly stating what is NOT supported is worth more engineering than enumerating what is — every restricted form gets a replacement.

## 1. Source Layout and Word List (D21 + same-day re-ruling 2026-10-21)

**File layout: standard files per page/component; no bespoke extension** (the original `.omnilet` single-file + `.vue`-compat proposal was overturned on user re-review: the hidden tax of a bespoke extension = a team dedicated to IDE plugins; the cautionary precedents are .ux's pain and .cml's demise; the positive precedent is Taro riding .tsx into the whole world's tooling — and WeChat-native already splits files).

```
pages/index/
  index.html    template (bare fragment, no <template> wrapper)
  index.ts      logic (pure TS; D5: TS is the substance, DSL is the sugar)
  index.css     styles (subset: §3; rpx: §4)
  index.json    per-page config (nav title, etc.)
app.json        page registry + manifest capability declarations (D17 words)
```

**Word list** (2a mixed-borrowing ruling: borrow what can be borrowed, coin what cannot):
- Directives = the Vue family `v-if` / `v-for` (D10-1 landing; the template parser reuses @vue/compiler outright — free); interpolation `{{ }}`.
- Expressions = allowlisted operation enumeration (glass-easel's same-shape philosophy): data reads/operators/literals yes, **function calls no** — derived logic goes through script-layer computed. `?.` / `??` excluded for now (WeChat expression support *UNCERTAIN*, revisit after measuring).
- Events = `@tap="inc"` as the primary word + `bindtap` as the inherited alias (author-syntax compatibility; no external WeChat output).
- The `ol:` extension namespace accepts only concepts "no other platform has a word for" (capability declaration `ol:requires="storage"`, future per-end markers — D21 Card 2 reserved). **Anti-ugly discipline**: `ol:` and `v-` word lists never intersect; `ol:` does not invade the base-directive domain; a non-empty intersection = CI red.

**Data flow** (2c, written down): one-way — logic-layer state changes → the compile-time path manifest drives one setData per tick; the template has no two-way sugar (`model:` is on the negative list) and no selectComponent-style node access.

**Reactive facade** (D21 Card 1 socket): the word list is fixed as `reactive/ref/computed/watch` (imported from 'omnilet'); the engine implementation swaps in per the flavor compile matrix (standard = @vue/reactivity, lite = minimal signal set, later slices); **every tier's API-removal table must be written down and out-of-scope use fails at compile time — no silent amputation**.

**Lifecycle** (3' ruling): the current names stay — `onLoad/onShow/onHide/onUnload` + app-level `onLaunch/onShow/onHide` (inherited naming; author-syntax compatibility) — positional matches for the dual-thread semantics; Vue words (onMounted) do not fit.

## 2. Negative List (not supported, stated explicitly)

| Id | Unsupported form | Why | Replacement |
|------|------|------|---------|
| `dynamic-component` | Runtime-composed component names (`<{{ tagName }}>`) | static compilation (D10-2) cannot enumerate them | conditional branches `<view v-if>` fully enumerated |
| `func-macro` | Functional sub-component macros (calling a function that returns a template, inside a template) | breaks static translatability | component props + slot |
| `dynamic-include` | Cross-file dynamic include | same | explicit component import |
| `iframe` | `<iframe>` tag | the two render paths cannot align its semantics (standard = iframe / HMI = OSR instance — a behavior-difference leak) | `<web-view src>` (D13-1; auto-translate + warn is the target behavior from the Web slice on; compiler slice 1 = conservative error) |
| `model-sugar` | `model:` two-way sugar | one-way data flow (2c ruling; the dual-thread world has no write-back sync channel) | logic-layer state one-way assignment + computed; input echo via event handlers |
| `class-obj` | `:class` / `:style` object/array syntax | full-Vue fidelity requires runtime reduction (uni-app's two-generation backpack and its 177KB runtime fork is the long-tail evidence) | ternary-built strings, or static class + script-layer class-name switching |
| `vfor-proto` | v-for destructuring triples / `:of` iteration protocol | no WeChat wx:for counterpart; outside the statically-enumerable domain | `(item, index)` pairs; shape the data in the script layer first |
| `ts-unerasurable` | Non-erasable TS syntax (enum/namespace/parameter properties) | the type-stripping kernel (erasableSyntaxOnly discipline) does not compile them; degrading would produce runtime code, breaking "logic-layer pure TS is the truth" | const object literals / top-level functions |
| `handler-form` | Non-identifier handlers (inline expressions / member-access chains) | the event table is statically extracted | named methods; complex logic goes into the method body |

**Machine contract** (D24): the `Id` column is the anchor `compiler/src/diag.test.ts` uses to pin this
row set and order against `NEGATIVE_ENTRIES` — ids are language-neutral, so translating this table can
never break the check. The Why / Replacement columns are English *descriptions*; the Chinese copy the
compiler actually prints to DSL authors lives in `compiler/src/diag.ts` and is authored there (it is
product output, not documentation prose).

(The extension process is frozen from v1: a new negative-list entry = a dsl-spec revision (new id + row)
+ a row in `NEGATIVE_ENTRIES` (next code in its family) + golden tests updated in the same change.)

## 3. Style Subset

- WXSS selector subset: class/tag selectors and a restricted pseudo-class set (details enumerated into the style rule table as compiler slices land — routed per D9 S-3)
- Style isolation: the `omnilet-` prefix convention (D5 add3-1; the compiler adds prefixes automatically; hand-written business code stays prefix-free)

### 3.1 HMI target subset (Track H D2/D4/D5/D7, 2026-12-25)

The `hmi` compiler target emits `pages/<page>/index.hmi.bin` DisplayList v3
binaries (v2 remains supported for decode and legacy non-text lists) for
static-only pages, and `pages/<page>/index.hmi.js` plus the normalized tree
render function for dynamic pages; a page never emits both. It reuses the web
rule tables and fails closed with target-specific diagnostics 215-219.

- Template (static pages): static tags (`view`/`text`/`button`) and static
  attributes only (`class`, `ol:requires`).
- Template (dynamic pages, D5/D7): text interpolation `{{ <expr> }}`,
  `v-if` on elements, `v-for` (`item in expr` or `(item, index) in expr`) with
  a mandatory explicit `:key` using the existing `:key` vocabulary,
  `@tap`/`bindtap` bare page method names, and the D7 childless single-line
  `<input>` control. `<input>` allows static `class`, `ol:requires`, optional
  `value`/`placeholder` (literal or `{{ expr }}` segments, no trimming, empty
  dynamic placeholder omitted), requires one bare `@input`/`bindinput`, and
  allows optional bare `@confirm`/`bindconfirm`, `@focus`/`bindfocus`, and
  `@blur`/`bindblur`; `@*` and `bind*` aliases are accepted on both Web and
  HMI targets (including existing `bindtap`). Input event handlers receive one
  plain object `{ type, value }` with type `input`/`confirm`/`focus`/`blur`
  and current text value; `@tap` remains zero-argument. Same-element `v-if` +
  `v-for`, keyless/malformed `:key`, `:key` without `v-for`, malformed
  `v-for`, `:class`/`:style`/`v-show`/`v-model`/`v-else`/`v-else-if`,
  components/slots/`<template>`, event modifiers, inline handler expressions,
  other events, `click`/`catch*` attributes, input child content, `@tap` on
  input, duplicate input event bindings, and unsupported input attrs/forms are
  rejected with 215. Runtime loop keys that are undefined/empty/duplicate fail
  closed.
- Dynamic tree nodes: `{ uid, role: "box"|"text"|"button"|"input", style: {
  width, height, flexDirection, padding, gap, fill?, stroke?, strokeWidth?,
  textColor?, fontSize? }, text?, tap?, input?, children }`; `uid` is the
  template element pre-order id plus `/` + percent-encoded (`%`, `/`, `:`)
  loop key segments. Role `"input"` requires childless leaf fields
  `input: { value, placeholder?, input, confirm?, focus?, blur? }` with bare
  handler names, value 0..=1024 UTF-8 bytes/no NUL, placeholder 1..=1024
  bytes/no NUL when present, and maps to DisplayList node role box; inputs,
  caret, and preedit compose existing DisplayList v3 ops (no v4/new ops).
- CSS selectors: simple `tag`, `.class`, or `tag.class` only, prefixed through
  the shared `omnilet-` class policy; source order with class overriding tag;
  complex selectors are rejected.
- CSS values: colors only `#rgb`/`#rrggbb` (normalized lowercase `#rrggbb`);
  `border` only `<int>px solid <hex>` or `border-width` + `border-color` with
  width in `1..=min(width, height)`; `font-size` positive integer px in 1..=128; lengths
  integer px/rpx (1rpx = 0.5px at the 375px viewport). Supported declarations:
  `display: flex`, `flex-direction`, `width`, `height`, `padding`, `gap`,
  `background-color`, `color`, `font-size`, `border`, `border-width`,
  `border-color`.
- Layout: integer-pixel fixed-box flex row/column, non-overflowing; every
  non-root element needs explicit positive integer `width`/`height`; root
  defaults to the 375 x 667 viewport. Dynamic layout emits DisplayList v3 with
  one `PushNode`/`HitRegion` per node (ids `1..n`) and `DrawTextV3` default font.
- Text: 1..=1024 bytes of UTF-8 without NUL, emitted as DisplayList v3
  `DrawTextV3` (tag 9) with the bundled default font id `default`; the v2 5x7
  bitmap fallback remains for legacy `DrawText` ops.

Target-specific diagnostics (outside the §2 negative table):

| Code | Meaning |
|---|---|
| 215 | unsupported dynamic directive/interpolation/event/attribute, input form, or out-of-subset dynamic form on the HMI target |
| 216 | selector, declaration, attribute, tag, or value outside the static subset |
| 217 | non-root element missing explicit width/height |
| 218 | text not 1..=1024 UTF-8 bytes without NUL |
| 219 | fractional px/rpx, non-positive size, overflow, or invalid stroke width |

D5 HMI runtime facade API-removal table (a lite-tier facade; out-of-scope use
fails explicitly, never silently mutates state):

| Unsupported facade API/option | D5 behavior |
|---|---|
| `watchEffect`, shallow/readonly variants, extra facade words | absent (`undefined`; calling throws) |
| extra arguments to `reactive`/`ref`/`computed`/`createPage` | throws explicit argument-count error |
| `computed` options or non-function getter; `watch` deep/immediate/scheduler options or non-function source/callback | throws explicit error |
| `reactive` on a primitive or non-object/array | throws explicit error |
| module access outside `omnilet-hmi-runtime.js`, DOM/BOM globals, bridge capability expansion | absent / `require` throws |
| writing `computed.value` | throws read-only error |

## 4. Units and Measures

- rpx semantics: aligned with WeChat (proportional to the 750-design-draft width) — conversion rules live in the style rule table (same duty as postcss-pxtransform; Taro precedent)
- Web-target conversion = **px as the fixed base (1rpx = 0.5px @375px viewport, hard-coded)** (D22 Card 3, 2026-10-26; vw/rem keep a re-open trigger: a new ruling when a genuine multi-screen adaptation fixture demand appears)

## 5. File-Level Platform Overrides (D9 routing)

Convention: `filename.<platform>.<suffix>` overrides the same-named file (e.g. `index.web.ts` overrides `index.ts`; same for html/css/json). **Zero `#ifdef` in artifacts** (invariant ②) — the override happens at the compile-time file-resolution layer, and in the IR stage **before** Babel lowering (D21 engineering red-line: dead-code elimination precedes lowering; the mpx regenerator pitfall is the cautionary tale).

## 6. Types as Generated Artifacts (D9 adopted)

The component/API definition table = the single source of truth; `.d.ts` is one of the table's codegen targets (table → WXML/JS/d.ts). The API-typings release form (a standalone @omnilet/api-typings package vs compiler output) is ruled with the console/release slice (GAP-6).

## 7. Compatibility Matrix (placeholder)

The @omnilet/runtime shim ↔ container-SDK-version compatibility matrix (GAP-5) — golden tests are the matrix's rows, landing with the T2 consistency harness.

## 7.5 Routing and the Page Stack (D15-3)

`omnilet.navigateTo/...` hands a note to the **host-owned stack steward**: the page stack, back gesture, system back key, and old-page memory reclamation all execute on the native side; the business logic layer receives a navigation snapshot to stay in sync (it does not manage its own stack, no double bookkeeping).

## 8. The web-view Component (nested web pages; D13 five-card ruling summary)

- **Single entry**: nested external web pages only via `<web-view src>` (iframe is on the §2 negative list).
- **Security cage by default** (can be closed, never opened): scripts/same-origin data = on; popups = denied by default (the bridge asks the host for approval; child windows it opens are still inside the cage); top-level navigation = locked to business domains.
- **Eligibility**: `src` business domains require **ownership verification** (verification file/DNS, aligned with the WeChat model; managed in the console; phase detailed with the console design).
- **JSSDK seven-piece set** (the H5 side's only voice): navigateTo / navigateBack / switchTab / reLaunch / redirectTo / postMessage / getEnv; the container injects the bootstrap channel, the SDK script ships as a static asset; postMessage batches on four occasions (back/destroy/share/copy-link) and sends in one go.
- **Data boundary**: the light app's own data = isolated (invariant ⑤); third-party-site cookies = shared across light apps per Web standards (Android platform reality + business correctness, D13-5).
- **Platform×mode matrix (D14 final)**: standard mode = all platforms (=iframe mapping). HMI-mode web-view: Linux = ✅ WPE OSR (§5.4) · Windows = ✅ WebView2 Composition · **macOS = triggered (CefBackend / CEF windowless, D14)** · **iOS = out of scope (the platform matrix has no iOS HMI — not a defect, not "unsupported"; D14 / Apple policy fact)** · Android = a path exists (draw-canvas); commitment lands with the mobile-HMI slice design.


## 9. Capability-Bus Naming (D17: the number is the permission)

- Registration format: `omnilet.<capability>.<method>` (a non-conforming name is rejected at registration).
- **One word, three uses**: the capability segment = the manifest permission-declaration word = the authorization-decision word = the audit-log word. Zero mapping tables.
- **Granularity (2026-12-14, D29)**: the authorization unit is the **capability word** — not a page, not an API call. Declaration, grant and audit all use that one word (D17). The user prompt is raised at **app granularity**: one prompt per app per capability, never per call (D5-add5 layer 3 — prompt fatigue is itself a security incident). "Page granularity" has no counterpart in this model and must not be introduced; the whitepaper's product-level phrase "app, page and API" carries an errata note to that effect.
- **A hot update that adds a capability (2026-12-14, D29) — CONTRACT, NOT LANDED BEHAVIOUR**: a signed manifest may declare a capability the installed version did not have. The update applies — it is **not** held back — and the new capability is **never silently inherited** — whether a prompt is raised follows D5-add5's sensitivity layers (low-sensitivity = grant on declaration, enterprise host = auto-grant, high-sensitivity = prompt at app granularity, once). Until that prompt is granted the call is refused (fail-closed at the capability boundary). A capability arriving through an unsigned or unverifiable declaration is refused outright (D8: signature is the only code entry).
  **Implementation status (2026-12-14 panel, superseded 2026-12-17)**: the panel recorded none of this wired — dispatch looked the method up by name with no grant, declaration or app-identity check. **Landed 2026-12-17 (Phase 2 Task 2.1, D37 cards 1-3)**: manifest v1 requires a signed `appId`; the single bridge dispatch guard consults declared capabilities and sticky per-(appId, capability) grants; low-sensitivity words grant silently and audit; higher sensitivity calls the host decision callback (default deny, no built-in dialog); grants and JSONL audit live under the per-app state root.
- **Phase 2 rulings (D37, 2026-12-17)**: manifest v1 requires a signed `appId`; grants are sticky per (appId, capability word) across update, rollback, and remove-then-re-add; a capability word's semantic expansion requires a new word; MVP implements a host decision callback only, with no built-in dialog and the exclusion list unchanged. Implementation is still pending until the Phase 2 tasks land.
- The business-facing shape aligns with `chrome.<api>.<method>`; the wx.* compatibility surface is a separate product-strategy topic (not yet ruled).
- **First landed word**: `storage` (`omnilet.storage.get/set`, registered on the T7 bridge; dispatch/receive paths measured live; the JS-visible leg landed with D20 ruling A (`6f18578`) — see SDD CEF-07/CEF-10).

## 10. The Reactive Socket (three primitives; D21 Card 1 interface, written down)

The socket is defined by three primitives; the §1 facade word list is built on them, with engine implementations swapping in per flavor:

| Primitive | Duty |
|---|---|
| observe (read registration) | when the template/render reads a data path, register "who is reading this path" |
| write (dirty marking) | when state is written, mark dirty and query the reader list |
| flush (turn notification) | at turn end hand the dirty paths to the scheduler in one go (the compile-time path manifest drives setData / DisplayList submission) |

- Standard tier = @vue/reactivity implementing the three primitives (effect/scheduler mapping); lite tier = the minimal signal set (later slices); the container-side Rust three-primitive trait (omnilet-jsengine) lands with the lite/runtime slices — compile-slice-1 §1 does not register it.
- Each tier's API-removal table is written down when that tier is implemented; out-of-scope use fails at compile time (mpx's defineProperty removal table is the positive textbook; evidence anchor: mpx.md).

## 11. H5 Publish Layout (D60 card 1 A)

Standalone H5 publish output is produced by `scripts/package_h5.sh <project-dir> <out-dir> [compiler args...]`. The wrapper runs the web target into `<out-dir>` and stages every bundled font under `<out-dir>/omnilet-fonts/<filename>` (same bytes as the runtime `omnilet-fonts/` virtual assets). The font directory is a shared publish-root sibling of the package, not an entry in `manifest.json` and therefore not covered by the package signature; platform runtimes continue to serve the same files virtually without counting a package served hit.
