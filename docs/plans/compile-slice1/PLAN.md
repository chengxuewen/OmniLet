# compile-slice-1 (WeChat end-to-end thin slice) Implementation Plan

> Translation note (2026-12-15): English rendering of the Chinese record written 2026-10-21; counts, paths and decisions are as of that date.
> Status: ▶ active (machine tiers green; A1 human-review tier retired by D51).
> D51 update (2026-12-23): external mini-program targets are retired; the WeChat target and the A1 WeChat DevTools human-review tier are retired/historical (A1 repurposed to the renderer-level performance benchmark); machine-tier results remain as recorded. Do not run or tick the WeChat A1 tier under D51.
> **For agentic workers:** REQUIRED SUB-SKILL: Use parallel-subagent-delivery (recommended) or executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `compileProject()` compiles an extremely thin counter sample into a package the WeChat DevTools can open; all three machine tiers green + four gate-bite probes each red once.

**Architecture:** four-station pipeline (ingest -> IR -> table lookup/rewrite -> codegen/packaging); rule tables = pure data + 6 fixed primitives + in-table self-declared fixed points; @vue/reactivity is vendor-bundled into artifacts via the runtime shim (Component-style pages); goldens compare per-row bytes; negative-list copy is rendered from the table.

**Tech Stack:** TypeScript + Node (>=22, pixi environment), @vue/compiler-dom, @babel/core (preset-typescript), postcss, esbuild, ajv, vitest (+jsdom), miniprogram-simulate, miniprogram-compiler, pnpm workspace.

**Spec:** `docs/plans/compile-slice1/design.md` (v2; executors and reviewers both read it; this plan's tasks implicitly reference its §2 red lines, §6 acceptance, §8 reopen conditions)

## Global Constraints

- All commands go through `pixi run` (D11 single environment source); pnpm runs as `pixi run pnpm …`
- Dependencies are exactly pinned (@vue/compiler-dom upgrade = full golden re-run trigger, spec §7); `pnpm-lock.yaml` must be committed (lockfile discipline)
- File form: each page split into `index.html/ts/css/json` + `app.json`, no custom extension (D21 revision)
- Word-list discipline: non-empty intersection of `v-` and `ol:` partitions = table load throws (compiler refuses to start); missing golden volume for a row = table load throws
- Artifact normalization (golden precondition): LF, 2-space indent, fixed attribute emission order, no timestamps/absolute paths
- Diagnostic family numbers: 1xx form negative / 2xx whitelist violation / 3xx table structure / 4xx manifest·D17; error copy in Chinese
- End of each task: `pixi run pnpm -r test` green + conventional commit; unwrap discipline (allowed in tests, src forbids throw-without-Diag)
- IR-order red line: override resolution/dead-code only at the IR layer; Babel may be imported only by `codegen/js.ts` (module-boundary test in the T12 assembly probe group)

## File Structure

```
compiler/
├── package.json  vitest.config.ts  tsconfig.json          (T0)
├── src/
│   ├── types.ts          Diag / PageUnit / TableSet / GoldenRef shared types   (T2)
│   ├── tables.ts         table loading + three gates (schema/missing volume/intersection)                 (T5)
│   ├── ingest.ts         same-name pairing + override selection + ol:requires collection            (T6)
│   ├── ir.ts             template AST (@vue/compiler-dom, locked parse options) + canary volume (T7)
│   ├── rewrite.ts        table lookup visitor + 6 primitives + 2 fixed points + whitelist validation   (T8,T9)
│   ├── codegen/
│   │   ├── wxml.ts  wxss.ts  js.ts  appjson.ts  manifest.ts  dts.ts       (T10)
│   ├── vendor.ts         esbuild bundles runtime -> artifact vendor/              (T11)
│   ├── compileProject.ts five-station orchestration + full diagnostic aggregation                          (T10)
│   └── cli.ts            thin bin shell (parameters not frozen, spec §8)                  (T10)
│   └── diag.ts           Diag rendering + negative entries (copy data) + expected-text renderer  (T4)
├── rules/wechat.ts       first table (seven partitions, rows+volumes added per task)                   (T5-T10)
├── runtime/wechat/
│   ├── facade.ts  adapter.ts  vendor-entry.ts  facade words from 'omnilet'      (T11)
├── tests/
│   ├── fixtures/counter/            sample project (shared input for all goldens)      (T3)
│   ├── golden/<gNNN>/…              one volume per table row (positive = artifact file set; negative = source + expected diagnostic rendering)
│   ├── golden-harness.ts            checkRowCoverage / compareGolden / renderExpect
│   └── *.test.ts                    per-unit volumes
packages/rule-schema/
├── schema/table.schema.json          table JSON Schema                       (T2)
├── capabilities.json                 the sole capability vocabulary starting with storage               (T2)
└── NORMALIZATION.md                  normalization spec (golden byte contract)         (T2)
```

---

### Task 0: Environment, dependencies and lockfile discipline

**Files:**
- Modify: `compiler/package.json` (deps/devDeps/scripts)
- Create: `compiler/vitest.config.ts`, `compiler/tsconfig.json`, `pnpm-workspace.yaml` check
- Delete (if tracked): root `package-lock.json` (npm leftover, a conflict source in a pnpm workspace — spec §7 misc debt)

**Interfaces:**
- Produces: a runnable `pixi run pnpm -r test` (vitest all green); later tasks' `import { parse, transform } from '@vue/compiler-dom'` etc. dependencies are all in place

- [x] **Step 1: Survey the state**: `git ls-files package-lock.json` and `pixi run pnpm -v`; if package-lock.json is tracked -> `git rm package-lock.json && rm -rf node_modules` (keep the .pnpm store); commit this deletion `chore: retire npm lock in favor of pnpm workspace`
- [x] **Step 2: Connectivity probe (spec §7 prerequisite)**: `pixi run pnpm install --dir compiler` installs one new package `@vue/compiler-dom` first; record the registry/proxy route used (without `.npmrc` it goes through the system proxy — write the conclusion into a paragraph in `compiler/README.md`; mirror strategy is deferred to later slices)
- [x] **Step 3: Install all dependencies at once and pin versions**: deps = `@vue/compiler-dom @babel/core @babel/preset-typescript postcss esbuild ajv`; devDeps = `typescript vitest jsdom miniprogram-simulate miniprogram-compiler @types/node`; write exact pins from install results `pnpm list --depth=0` back into package.json
- [x] **Step 4: vitest config**: `test.environment='node'`, `testTimeout=20000` (simulate cases need jsdom, marked per-file with `// @vitest-environment jsdom`, not enabled globally)
- [x] **Step 5: Smoke**: keep `compiler/src/smoke.test.ts`; `pixi run pnpm -r test` all green; `pnpm-lock.yaml` appears
- [x] **Step 6: Commit** `chore(compiler): pin toolchain deps for slice-1 (proxy install measured, lockfile committed)`

### Task 1: simulate spike (30 minutes, settling the behavior-tier shape)

**Files:**
- Create: `/tmp/omnilet-sim-spike/` (one-off, not committed) + append a conclusion paragraph to `compiler/README.md`
- [x] **Step 1:** Hand-write a minimal Component-style WeChat page artifact (wxml+js+json, counter logic by hand)
- [x] **Step 2:** Make `simulate.load(path, dom)` pass: assert initial text `0`, then after `triggerEvent` or direct handler call the text is `1`
- [x] **Step 3:** Try the page form (`index.js = Page({...})`) the same way — record whether load truly requires the Component signature
- [x] **Step 4: Write the conclusion** (README.md: final behavior-tier shape = Component style or both allowed; jsdom-required API surface) -> commit `docs(compiler): simulate spike verdict (behavior tier shape decided by measurement)`

### Task 2: Table contract + capability vocabulary + normalization spec (rule-schema package)

**Files:**
- Create: `packages/rule-schema/schema/table.schema.json`, `packages/rule-schema/capabilities.json`, `packages/rule-schema/NORMALIZATION.md`, `packages/rule-schema/src/schema.test.ts` (extend)
- Create: `compiler/src/types.ts`

**Interfaces:**
- Produces:
  - `type Diag = { code: number; message: string; hint: string; loc?: { file: string; line: number; col: number } }` (code = 1xx-4xx family)
  - `type TableRow = { kind: string; s: string; t?: string; primitive?: 'rename'|'wrapExpr'|'splitDirective'|'keyTransform'|'valueMap'|'passthrough'|'classPrefix'|'lifecyclePassthrough'; golden: string }`
  - `loadCapabilities(): string[]` (reads capabilities.json; consumed by T5/T9/T10)
  - `assertNormalized(text: string): void` (line endings LF/no CRLF, 2-space indentation steps, no absolute-path regex `/home/|/tmp/`) — golden comparison precondition check
- [x] **Step 1:** Write the failing `schema.test.ts`: capabilities.json contains `"storage"`; table.schema.json requires every row to have `golden: string(minLength 1)` and the primitive enum = the 8 values above; `types.ts` doesn't exist yet -> TS compile failure is the red
- [x] **Step 2:** Implement schema + capabilities + types.ts to green (`pixi run pnpm -r test`)
- [x] **Step 3:** NORMALIZATION.md: LF, 2 spaces, wxml attribute order = table-order driven fixed, no timestamps/absolute paths; implement `assertNormalized` accordingly and test it (including a deliberate CRLF input that must red — self-proof)
- [x] **Step 4:** Commit `feat(rule-schema): table contract, capability vocab source, golden normalization spec`

### Task 3: counter sample fixture (shared input)

**Files:**
- Create: `compiler/tests/fixtures/counter/app.json`, `pages/index/index.{html,ts,css,json}`, `app.ts`

**Interfaces:**
- Produces: the single input baseline — **content finalized once** (all goldens derive from it; changing the sample = changing all volumes, requires R3 registration):
```
index.html:  <view v-if="ready" ol:requires="storage"><text>{{ count }}</text>
               <view v-for="(item, idx) in list" :key="idx"><text>{{ item }}</text></view>
               <button @tap="inc">+1</button></view>
index.ts:    import { reactive } from 'omnilet'
             const state = reactive({ ready: true, count: 0, list: ['a','b'] })
             export default { state, methods: { inc() { state.count++ } }, onLoad() {} }
index.css:   .box { color: #333; padding: 10rpx; }
index.json:  { "navigationBarTitleText": "counter" }
app.json:    { "pages": ["pages/index/index"] }
```
- [x] **Step 1:** Create per the table above (`{{ }}` inner expression whitelist, `:key` semantics are all already in dsl-spec v0.3)
- [x] **Step 2:** No test; commit `test(compiler): counter fixture frozen as golden input baseline`

### Task 4: Diagnostics and negative entries (copy = data)

**Files:** Create `compiler/src/diag.ts`, `compiler/src/diag.test.ts`

**Interfaces:**
- Produces: `NEGATIVE_ENTRIES: NegativeEntry[]` (**one-to-one by id** with the dsl-spec §2 table; the test hard-codes the id list and states the sync obligation = spec §2); `renderExpect(id): string` (expected copy rendered from the entry, used by T9 negative volumes); `diag(code, …)` constructor
- [x] **Step 1:** Failing test: `expect(NEGATIVE_ENTRIES.map(e=>e.id)).toEqual(['dynamic-component','func-macro','dynamic-include','iframe','model-sugar','class-obj','vfor-proto','ts-unerasurable','handler-form'])` (9 entries including 6 rows added in v0.3); `renderExpect('model-sugar')` contains "replacement" + "state"
- [x] **Step 2:** Implement the entry table (id/family/hint copied item by item from dsl-spec §2's "reason / replacement" columns)
- [x] **Step 3:** Mutation self-proof: temporarily change a hint inside the test -> `renderExpect` output changes (proves copy is table-rendered, not hard-coded in two places)
- [x] **Step 4:** Commit `feat(compiler): negative entries as data, error copy rendered from table (+mutation self-proof)`

### Task 5: Table-loading three gates (tables.ts)

**Files:** Create `compiler/src/tables.ts`, `tables.test.ts`, `compiler/rules/wechat.ts` (initial tagMap 3 rows + real golden placeholder volumes)

**Interfaces:**
- Produces: `loadTables(rulesDir, goldenRoot): TableSet` — runs in order **schema validation (ajv) -> per-row golden directory existence -> v-/ol: vocabulary intersection**; any failure `throw TableGateError`; TableSet = { tagMap[], … seven partitions }
- [x] **Step 1:** Failing tests x3: add a row whose golden points to a non-existent directory -> throw "missing volume"; ol:/v- same-name row -> throw "intersection"; illegal row (primitive not in enum) -> throw "schema"
- [x] **Step 2:** Implement the three gates + first-table tagMap three rows (view/text/button -> same-name passthrough, golden g001-g003 — volume content = **rewrite-layer outAst normalized text** (input `<text>x</text>`, output serialized rewritten AST), same shape as T8/T9, later tasks only add rows, no rewrite)
- [x] **Step 3:** Gate bite record: plant a violation probe for each of the three gates, red once each (written into tables.test.ts case names, permanent regression)
- [x] **Step 4:** Commit `feat(compiler): table loader with 3 load-time gates, each probe-proven red-once`

### Task 6: ingest (pairing / override selection / declaration collection)

**Files:** Create `compiler/src/ingest.ts`, `ingest.test.ts`

**Interfaces:**
- Produces: `ingest(root): { pages: PageUnit[], app: AppUnit }`; `PageUnit={ name, html, ts, css, json, requires: string[] }` (`index.<platform>.* > index.*` selection; requires = scan html root element `ol:requires`)
- [x] **Step 1:** Failing test: fixture dir -> 1 page 4 files paired; override `index.wechat.ts` selected when present; requires=['storage']
- [x] **Step 2:** Implement (override = pairing selection, first half of red line 1; deep resolution declared in T8's IR region)
- [x] **Step 3:** Commit

### Task 7: ir (template AST + locked options + canary)

**Files:** Create `compiler/src/ir.ts`, `ir.test.ts`

**Interfaces:**
- Produces: `buildTemplateAst(html): { ast, diagnostics }` — `@vue/compiler-dom` parse+transform (`{ whitespace:'condense', comments:false }` locked, comment explains "precondition of the AST shape"); onError -> 1xx Diag; export `AstCanary` test node summary
- [x] **Step 1:** Failing test: fixture html parses to 5-node skeleton + v-if/v-for/v-on directive nodes in place; `<view <!--x-->` comments off (comments:false); syntax error -> 1xx diagnostic not throw
- [x] **Step 2:** Implement
- [x] **Step 3:** Canary volume: serialize the node summary to `tests/canary/ast-shape.json`, compared by the test (@vue/compiler upgrade -> this volume reds = §7 trigger machine-ized)
- [x] **Step 4:** Commit

### Task 8: rewrite core (visitor + 6 primitives + whitelist validation)

**Files:** Create `compiler/src/rewrite.ts`, `rewrite.test.ts`; Modify `rules/wechat.ts` (directiveMap/eventMap/lifecycleMap/exprWhitelist/styleRules/capabilityRules rows + per-row goldens)

**Interfaces:**
- Produces: `rewrite(ast, tables): { outAst, paths: string[], diagnostics }`; primitive implementation `PRIMITIVES: Record<PrimName, fn>`; `validateExpr(node, whitelist): Diag[]` (enumerate Vue expression AST node types vs the `allow` set — `?.`/`??`/function calls not in allow -> 2xx, hint from the diag table); `:key` -> `wx:key` goes through keyTransform
- [x] **Step 1:** Write a volume per primitive one by one (worked-example appendix in test comments): `rename v-if->wx:if`; `wrapExpr` attribute granularity (`{{ ready }}` wrapped vs `wx:for` bare list); `splitDirective (item,idx) in list -> wx:for+wx:for-item+wx:for-index` (`:of`/ternary upper bound -> 2xx); `keyTransform :key->wx:key`; `valueMap @tap.stop->catchtap`; `passthrough view`; tag not in table -> reject (tagMap whitelist philosophy)
- [x] **Step 2:** Implement each primitive + `paths` collection (template reference path list — spec §4 slice 1 definition)
- [x] **Step 3:** Each table row added -> also lands `tests/golden/gNNN/` (input = fixture fragment, output = outAst serialized normalized text)
- [x] **Step 4:** Commit (can split into two: primitives+directive region / validation region)

### Task 9: rewrite wrap-up (classPrefix + events + full-table per-row golden upgrade)

**Files:** Modify `rewrite.ts` (classPrefix fixed point: template class value rewrite and wxss prefix share the **same vocabulary**); Modify `rules/wechat.ts` (@tap event rows, lifecycle passthrough, capabilityRules storage row); Create `rewrite.negative.test.ts`

**Interfaces:**
- Produces: `classPrefix(value, tables): string` (`box` -> `omnilet-box`, in-table words exempt); negative volume expected text = `renderExpect(id)` (same source as T4)
- [x] **Step 1:** Negative volumes 4+ (1xx/2xx/3xx three sections): `model:`/`:class="{a:true}"`/`v-for ternary upper bound`/`enum TS`/`@tap="a+b"` -> each hits its code family + expected-copy diff; **4xx negative volumes land with the manifest validator in T10; the 1xx-4xx full-section assertion matrix is concentrated in T12**
- [x] **Step 2:** Implement + classPrefix/event/lifecycle/capability row goldens
- [x] **Step 3:** dsl-spec §2 table <-> NEGATIVE_ENTRIES consistency test (id-list same-source assertion)
- [x] **Step 4:** Commit

### Task 10: codegen full family + compileProject + CLI + structural tier

**Files:** Create `codegen/{wxml,wxss,js,appjson,manifest,dts}.ts`, `compileProject.ts`, `cli.ts`, `codegen.test.ts`, `structure.test.ts`; Modify `rules/wechat.ts` (g001-g003 placeholder volumes -> full-chain volumes)

**Interfaces:**
- Produces: `compileProject({root,outDir,target:'wechat',mode:'dev'|'prod'}): Promise<{ok, diagnostics, artifacts}>`; `emitWxml` (attribute order = table-driven fixed + normalization assertNormalized), `emitWxss` (postcss: prefix + rpx passthrough + selector whitelist rejection 2xx), `emitJs` (babel preset-typescript **strips types only**; enum/namespace hit -> diag table row instead of babel crash), `mergeAppJson` (author passthrough + generated injection, conflict = error), `emitManifest` (`omnilet.manifest.json` sidecar, requires summary + D17 vocabulary validation 4xx), `emitDts` (facade .d.ts template string)
- [x] **Step 1:** Failing test: counter full chain -> six-file artifact snapshot (golden directory) + `structure.test.ts`: file-tree list assertion + app.json ajv validation + `miniprogram-compiler` wxml parse without error + `grep zero #ifdef` assertion + `tsc --noEmit` consumes emitDts's .d.ts
- [x] **Step 2:** Implement (Babel may live only in `js.ts` — import-scan assertion: other src files must not import @babel/*; written in codegen.test)
- [x] **Step 3:** CLI thin shell `omnilet build --dir --out` (forward + exit code); parameter table README marked "not frozen (§8 trigger)"
- [x] **Step 4:** Re-record full-chain goldens (including .js Component() wrapper form — per T1 verdict), commit `feat(compiler): end-to-end wechat build, structural tier green`

### Task 11: runtime shim + vendor bundle + behavior tier

**Files:** Create `runtime/wechat/{facade,adapter,vendor-entry}.ts`, `vendor.ts`, `behavior.test.ts` (jsdom)

**Interfaces:**
- Produces: `facade.ts` = `reactive/ref/computed/watch` (@vue/reactivity re-export + three primitives observe/write/flush wiring, **file header cites dsl-spec §10**); `adapter.ts` = Component config generation + path-list-driven setData (only dirty paths sent); `buildVendor(): {vendorJs, map}` (esbuild bundle IIFE, minify only in prod); artifact injects `require('./vendor.js')` or a global mount line (per T1 conclusion)
- [x] **Step 1:** Failing behavior volume: `compileProject(fixture)` -> `simulate.load(page path, jsdom)` -> initial `0` -> trigger inc -> assert `1`, `echoed key` — **it runs the compiled artifact itself, not a hand-placed object** (test-matrix T2 row fulfilled)
- [x] **Step 2:** Implement facade+adapter+vendor; align wxml event binding to Component method reference paths per T1 conclusion
- [x] **Step 3:** Package size record: vendor size number written into `compiler/README.md` (against the uni-app 177KB baseline, spec §7 internal evidence — no regression red line, observation value kept)
- [x] **Step 4:** Commit `feat(runtime): wechat facade shim vendored; behavior tier on compiled artifact green (jsdom)`

### Task 12: Gate assembly + docs wrap-up

**Files:** Modify `compiler/tests/gates.test.ts` (create), this plan's checkboxes, `docs/mvp-checklist.md`, `.agents/memorys/status.md`

- [x] **Step 1:** Four-probe assembly (each is a "deliberately break -> must red" regression case, made permanent): missing-volume probe / copy-mutation probe / vocabulary-intersection probe / **DCE-before-Babel probe** (put async in a dead `v-if` branch -> artifact has no regenerator, and the module-boundary assertion is already in T10)
- [x] **Step 2:** `pixi run pnpm -r test` fully green; README compile-side usage instructions (human-eye tier steps: "Open compiler/tests/out/ in Windows/Mac DevTools to verify 1; A1 tier-1 checkbox hangs on this")
- [x] **Step 3:** Docs ledger: mvp-checklist A1 row notes "tier-2 first block complete / tier-1 pending human-eye tier"; status.md phase-4 row flips done-slice1; spec header "pending final review" -> "finalized"
- [x] **Step 4:** Commit + report the pass line (with honest note: behavior tier = simulate fidelity statement != real device; human-eye tier pending)

---

## Acceptance mapping (spec §6 -> tasks)

| Tier | Tasks |
|---|---|
| Unit/golden/types T1 | T2-T9, T10 |
| Structural tier T2 | T10 |
| Behavior tier T2 | T11 |
| Human-eye tier T4 pending | T12 documented, manual action |

## Plan Self-Review record

- Coverage: spec §1-§9 each section maps to a task (§2 red lines -> T6/T8/T10/T12; §3 mechanisms -> T2/T5/T8; §4 -> T11; §5 -> T4/T9; §7 dependencies -> T0; §8 triggers -> README/T12) yes
- Placeholder scan: T3 fixture final content given in full; negative-volume id list given; the rest is skeleton + exact assertions yes (the emitDts template string content in T10 Step2 may be drafted from the facade vocabulary — the vocabulary itself is a T2/§10 frozen source)
- Type consistency: `Diag/PageUnit/TableSet/PrimName` defined in T2/T5/T7/T8/T10, later signatures refer consistently yes
