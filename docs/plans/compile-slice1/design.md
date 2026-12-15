# Compile-side first slice design — WeChat end-to-end thin slice (compile-slice-1)

> Translation note (2026-12-15): English rendering of the Chinese record written 2026-10-21; counts, paths and decisions are as of that date.
> Version: **v2** (2026-10-21, revised per the spec-review team's four-lane review merge; v1=358ecd5)
> Ruling dependencies: D5 / D9 / D10-1/2 / D17 / D21 + same-day revisions
> Evidence: docs/reference/dsl-design-space.md + mpx / glass-easel / kbone / remax four profiles (SHA-anchored); §9 review-source record
> Status: finalized and executed (plan T0-T12 completed 2026-10-21; closing commits 12e8c02..HEAD; human-eye tier A1 tier-1 pending)

## 1. Goals and scope

**Goal**: compile an extremely thin sample project (single-page counter: `view/text/button` + `v-if`/`v-for` (with `:key`) + one setData interaction; the root element carries a one-line `ol:requires="storage"` declaration — not called, verifying it flows into manifest) into a **WeChat mini-program package**; machine acceptance all green (§6), tick **A1 tier-2 first block** (tier-1 "A1 complete" waits for the human-eye tier measured in WeChat DevTools, recorded pending, never pretended).

**Sample location**: `compiler/tests/fixtures/counter/` (same tree is the golden positive-volume input; the human-eye tier's acceptance target).

**Artifact page form (review adopted, a compiler decision not an author decision)**: pages are generated as WeChat **Component-style pages** `Component()` (`properties` all optional, page-level members as optional extensions) — reason = the behavior-tier simulate measurement uses Component as the common shape (review measured: every load signature is Component); page code written by the author does not perceive Page/Component differences.

**Explicitly not done**:
- Web / owned-container targets (later only add `rules/web.ts` + codegen-web)
- Custom components, routing/page stack, worker, `ol:` end-difference markers (D21 Card 2 trigger slot reserved)
- Three-primitive Rust trait (omnilet-jsengine contract extension) -> lands with the lite/container runtime slice; **this slice's obligation = write the dsl-spec three-primitive section** (already landed with v0.3)
- CLI UX polish, error i18n, npm UI-component interop (D9-2 Phase 2)
- watch/incremental compile (§8 registered, triggered by the B0 shell slice; slice 1 only promises `compileProject` re-entry idempotence)

**Source form** (D21 revision): each page split into standard files (`index.html / index.ts / index.css / index.json` + `app.json`), no custom extension.

## 2. Compile pipeline (four stations)

```
[1] Input assembly   directory scan for same-name pairing; platform override resolution (index.wechat.ts > index.ts)
                ★ override "resolution" = pairing selection happens in ingest; the IR override section consumes the selection result (wording consistent with §7)
[2] Build IR         html fragment -> template AST = reuse @vue/compiler-dom parse+transform (version locked, see §7)
                ts -> TS AST; negative-list executor in place (onError wires to the 1xx diagnostic channel; parse options locked to
                {whitespace:'condense', comments:false} — a precondition of the AST shape, not a free default)
[3] Rule-table rewrite  AST passes through the table-lookup visitor (§3)
[4] Codegen + packaging  AST->wxml (fixed attribute emission order); TS->JS = type stripping only (the Babel replacement seam is here);
                css->wxss (prefix + selector validation); **generate the @omnilet/runtime facade's .d.ts** (§6 type-tier input);
                **vendor bundle**: facade shim + @vue/reactivity compiled into the artifact at compile time (WeChat npm requires DevTools
                build-npm, which Linux does not have — runtime dependencies must have zero build-npm dependency);
                app.json merge rule: author file passthrough, compiler-generated fields (pages[], component registration) injected, conflict = error;
                capability summary lands in **package-root sidecar `omnilet.manifest.json`** (WeChat ignores unknown files,
                owned container/audit consumes it — landing point named, golden-able)
```

**Engineering red line** (ordering guarantee of invariant "zero #ifdef"): override resolution/dead-code elimination happens at the IR layer, before any Babel lowering. **Slice 1 executable form**: module-boundary test (Babel importable only by `codegen/`) + negative volume: an async function inside a dead `v-if` branch -> assert the artifact has no regenerator helper code (slice 1 only strips types and does not transpile async; this volume guards future lowering regressions).

## 3. Rule tables and fixed primitives (review-revised)

**Honest structural naming**: 7 partitions = **4 mapping partitions** (tagMap / directiveMap / eventMap / lifecycleMap — IR in, IR out) + **3 validation partitions** (exprWhitelist / styleRules / capabilityRules — no mapping, whitelist decisions).

**Primitive list** (each primitive appendix carries one minimal worked example: input AST + table row + output, semantics pinned before compile; fixed rows self-declare primitive column in the table):

| Primitive | Revision |
|---|---|
| rename / valueMap | valueMap is parameterized rename — merged wording; `@tap.stop`->`catchtap` goes through valueMap (one line, one word) |
| wrapExpr | **pinned to attribute granularity** (declarative mix of interpolated/directive-attribute wrapping vs bare-list attribute passthrough) |
| splitDirective | limited to v-for-class parameter splitting; **`:of` iteration protocol and ternary upper bound rejected by negative volumes** (do not invent `splitDirective.v-for2`) |
| keyTransform | **new**: `:key`->`wx:key` (a real slice-1 need, g007 carries key) |
| passthrough | kept |
| ~~drop~~ | **deleted** (zero consumers in slice 1, YAGNI) |
| In-table fixed points | classPrefix style rewrite, lifecycle vocabulary passthrough, one row each — partitions can self-declare fixed points, honestly declared rather than pretending six words cover everything |

**Whitelist philosophy**: tagMap fully enumerated (`view/text/button` identity rows also written, "not in table = does not exist"); lifecycleMap = WeChat standard lifecycle words passthrough, off-table errors. **Template class-value rewriting and wxss prefix share one source** (classPrefix fixed point handles the template side, the style partition handles the css side — one consistency test across both sides).

**Golden mechanism (from slogan to executable)**:
- each row's `golden` id -> **table-load-time existence check** (unresolvable id = compiler refuses to start; plant a missing-volume probe red once to prove the gate bites)
- positive volume = **full four-station mini-integration** (input 1 source file, output artifact byte comparison; slice 1 uses the full chain, no narrow single-station volume)
- normalization spec (lands in rule-schema docs): LF, 2-space indent, attribute order = fixed emission order, no timestamps/absolute paths
- negative-volume expected text = **rendered from the table at test time** (executable form of copy single-source; with a mutation probe that must red)
- **tier attribution moves to T1** (test-matrix T1 row 13 explicitly says "compiler golden-file lives at this tier"; mvp-checklist F1 same anchor); deliberate golden churn goes through **R3 allowlist registration** (existing test-matrix R3 mechanism)
- three-target artifact snapshot comparison = T2 semantics, only exists from the Web/container slices onward; this slice does not pretend it

## 4. Reactive facade and socket (contract-attribution naming)

- **Facade contract = dsl-spec §1 vocabulary** (reactive/ref/computed/watch from 'omnilet'); `@omnilet/runtime/<flavor>/facade/` is the per-end implementation directory — **the WeChat shim (this slice's runtime/ blocks) is the facade's first implementation**, the container rquickjs facade is the second (D15-4 runtime = container asset, no third mechanism invented).
- The three primitives (observe registration / write mark-dirty / turn notification) definitions are already written in dsl-spec v0.3 §10; the Rust trait lands in the lite slice (§1 not-done list).
- ~~"Per-tier API trim table written, out-of-bounds compile-time error"~~ -> corrected: **slice 1 has only the standard tier, no trim table to produce** — what compile-time errors is the negative list (cross-tier static forms); the trim table is a lite-slice obligation (§8 registered).
- Data-path list definition (slice-1 writable scope) = **template reference paths** (obtained by parse); computed dependency-closure transitive reduction is not done (later slices).

## 5. Error handling (added wording)

The four principles are unchanged (copy from docs / all compile-time diagnostics / three kinds of fault with three kinds of reporting / copy has volumes). Added wording:
- **Error code families in place**: `model:` -> 2xx (whitelist violation, dsl-spec §2 v0.3 row added); handler not an identifier, `:of`/ternary upper bound, TS non-erasable syntax (enum/namespace/parameter properties), modifier not `.stop` -> each to its 1xx/2xx family (§2 negative-table rows added in sync with slice goldens)
- **iframe in slice 1 takes the conservative version**: error + replacement hint (auto-translation + warning is dsl-spec §2's target behavior, implemented from the Web slice — the first auto-fallback warning does not slip silently into the thin slice)
- warning landing point named: stderr line + build-return `diagnostics[]` field (assertion anchor)
- "engine crash -> pitfalls record" = a **manual process** annotation, not counted in machine coverage
- error language Chinese + error-code i18n hook unchanged

## 6. Testing and acceptance (reordered)

| Tier | Content | Tier |
|---|---|---|
| Unit | Unit tests for each of the five compile-pipeline blocks (ingest/ir/rules/codegen/index; rule-schema covered by the schema validation gate, not counted in the five) | T1 |
| Golden | Positive per-row volumes + negative copy volumes (covers **>=1 per 1xx/2xx/3xx/4xx section**, replacing the ">=4" count) | T1 |
| Structural tier | Artifact shape: file tree + app.json validation (ajv) + **wxml syntax lint (`miniprogram-compiler` official package, simulate's existing dependency promoted to explicit)** + **zero-#ifdef grep gate** | T2 (test-matrix v1.1 row added, D9 S-4 debt repaid) |
| Behavior tier | miniprogram-simulate (jsdom explicit dependency): counter **Component shape** click -> assert; **fidelity statement**: verifies "rule-table translation correct + shim drives Component updates", != page-level packaging/real base-library behavior | T2 (same as above) |
| Type tier | The generated facade .d.ts is consumed by `tsc --noEmit` | T1 |
| Human-eye tier | Manual once in WeChat DevTools | **T4 manual sign-off, moved out of the auto-pass line**; A1 tier-1 hangs on this tier |

**Auto-pass line**: unit+golden+structural+behavior+type all green, and gate-bite probes (missing-volume probe / copy-mutation probe / intersection probe) each red at least once and recorded. **First task = simulate page-shape 30-minute spike** (measure the load page-file signature; the Component-style artifact is already the fallback, the spike settles the behavior tier's final shape).

## 7. Blocks, dependencies and environment

| Unit | Owns |
|---|---|
| compiler/ingest | pairing, override selection |
| compiler/ir | AST host + table-lookup visitor (@vue/compiler-dom **version locked** + AST-shape canary volume + compiler-dom upgrade = full golden re-run trigger; "thin IR in-house" recorded as "fallback if the Vue dependency bites") |
| compiler/rules/wechat.ts | first table (§3 partitions) |
| compiler/codegen | wxml/wxss/js/json/.d.ts + type stripping |
| compiler/src/index.ts | `compileProject()` orchestration + thin bin shell |
| **compiler/runtime/wechat/** | **facade shim (bundled into artifacts): Component adapter + path-list-driven setData + @vue/reactivity wiring** |
| packages/rule-schema | table JSON Schema + **`capabilities.json` single vocabulary source** (compiler validates ol:requires, container bridge registers, manifest audits — all three read it; "one word, three uses" landed) + golden normalization spec doc |

**Dependency list (new installs, npm side via system proxy, mirror strategy undecided -> the plan includes a `pnpm install` connectivity probe as a prerequisite task)**: @vue/compiler-dom, @babel/core (+preset-typescript or sucrase, pick one via spike), postcss, esbuild (vendor bundling, `allowBuilds` already present), miniprogram-simulate + jsdom (dev), miniprogram-compiler, vitest config adds jsdom env, tsconfig; pnpm-lock.yaml committed (lockfile discipline). Misc debt: root package-lock.json currently coexists with pnpm-workspace; the slice plan's first step clarifies its fate.

## 8. Reopen-condition register

| Item | Trigger |
|---|---|
| v-/ol: mixing | explicit need in a major-version refactor (user addendum 2026-10-21) |
| Attribute-dimension end differences | file-copy drift cost > syntax cost |
| CLI parameter freeze | after the pipeline settles (slice 2+) |
| lite signal set + Rust three-primitive trait | lite flavor slice starts |
| Facade trim table | when the lite tier is implemented (§4 correction item) |
| Thin IR in-house | @vue/compiler dependency bites (canary/upgrade cost out of control) |
| watch/incremental compile | B0 dev-shell slice (slice 1 promises only re-entry idempotence) |
| iframe auto-fallback | Web slice (§5 conservative version -> target version) |

**Analogy wording correction**: rule-table shape inherits D5-3 (same shape as MDN-BCD); "fixed primitive set" = **this spec's design promise** (preset-env is an illustrative analogy, not a cited source).

## 9. Review revision record (v1->v2 sources)

Four-lane team review (spec-review, 2026-10-21; three lanes kept discipline with zero changes, compiler-tech-audit violated the "read-only" order by producing docs/reference/uniapp-compiler-internals.md — verified as high-quality source-level evidence (two-branch SHA permalinks), kept in the repo and fed back to correct this library's uni-app precedent misstatement, see below): compiler-tech-audit (HIGH 5/MED 7/LOW 6), testability-audit (false green 7 + undecidable 3 + measured 6 items + dependency-upgrade finding), consistency-audit (F1-F10), scope-risk-audit (HIGH 2 + further research 5 + LOW group). v2 adopted all the above HIGH + scoring fixes item by item; cross-lane overlapping hits (golden tier, model: no source, ol: landing, human-eye tier off the pass line, three primitives missing) had the highest confidence. **External measurement backing**: @vue/compiler parse/transform dual signature, simulate Component shape, miniprogram-compiler existence (review lanes ran them); *UNCERTAIN* unresolved: `?.`/`??` WeChat expression support (excluded from the whitelist, reclaimed after measurement).

**Precedent correction (review feedback)**: the v1-era statement in dsl-design-space.md that "uni-app v3 abandoned pure static for runtime" was corrected by the source-level deep read of the internals doc to "both generations are static translation + diff runtime; the real boundary = seven long-tail capability classes (scoped slot/DOM query/filters...) forcing a 177KB runtime fork" — the negative list's founding rationale was upgraded from "prevent going down the v3 old road" to "actively cut the long tail to buy zero-engine-tax artifacts".
