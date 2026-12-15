# uni-app compiler internals (source-level map)

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-21; facts, numbers and links are as of that snapshot date.
> This document is a companion deep-dive to [uniapp.md](uniapp.md): uniapp.md is the competitor profile (externally observable), while this document is a **source-level internal map** (package/file/line-number evidence).
> Use: design evidence for the OmniLet compile side (D5 track: table-driven compiler + swappable kernel) — rule-table schema and the "static translation boundary".

**Data snapshot date: 2026-10-21** (measured by `git clone` + file-by-file reading, not second-hand retelling)

## Prerequisite: repository layout trap (check the branch before trusting any *UNCERTAIN*)

`dcloudio/uni-app`'s `main` branch **is no longer the cross-end framework source**; it is the uni-app X demo repo (`package.json` name = `uni-app-x`, `src/` is `.uvue`/UTS app code, only 2 package.json files). Vue2/Vue3 compiler code lives on separate branches:

| Branch | HEAD SHA | Contents |
|---|---|---|
| `uni-app-vue3-dev` | `c29c15de9430d45f8bb64155a7f821eea11ead5a` | Vue3 + Vite + uni-app X compile stack — **the main evidence for this document** |
| `uni-app-vue2-dev` | `e3251e663e37c0f0ce0ea78c775b5727d15bb20c` | Vue2 + webpack compile stack |
| `main` | `cc29a4a70b17ec9139430adbaa261637dac9edc0` | uni-app X demo (`src/`, no `packages/`) |

**Permalink base**: `https://github.com/dcloudio/uni-app/blob/<SHA above>/packages/<path>#L<start>-L<end>`

## 0. Conclusion first (correcting a common misstatement)

1. uni-app's **Vue2 and Vue3 mini-program paths are both "static template translation to WXML + data-diff runtime"**. Neither path is Taro-style runtime vdom.
2. Therefore the saying "Vue2 static / Vue3 runtime" **does not hold at the source level**. The real differences are IR depth (Vue2 has one extra Babel second compilation) and the expression form of platform rules (Vue2 injects through `vue-template-compiler`'s `modules` hooks; Vue3 uses the `MiniProgramCompilerOptions` parameter table + `nodeTransforms`).
3. **The real boundary of "abandoning pure static translation" is a batch of capabilities that cannot be expressed statically**: scoped slots / virtual-node merging / lazy mounting / DOM queries / expression filters / component v-show / component mount timing. See the §3 table.
4. Cost: **each mini-program package bundles a 5,410-line / 177 KB Vue 3.4.21 runtime-core fork** (`uni-mp-vue/lib/vue.runtime.esm.js`).
5. Rule tables **are not purely declarative**: they are a hybrid of "scalar/boolean/table + function hooks". See §2.

---

## 1. Template compilation chain: who parses SFCs, what IR, where WXML comes from

### 1.1 Vue3 chain (uni-app-vue3-dev)

The compiler is a **partial fork** of `@vue/compiler-core`: it reuses only the parser and AST node types; the transform driver and JS codegen are fully rewritten, and a second WXML codegen is added.

**Dependency self-evidence** (`packages/uni-mp-compiler/package.json`):
`dependencies` = `@babel/generator`, `@babel/parser`, `@babel/types`, `@vue/compiler-core`, `@vue/compiler-dom`, `@vue/shared`, `@dcloudio/uni-cli-shared`, `@dcloudio/uni-shared`, `estree-walker`; only `devDependencies` has `@vue/compiler-sfc`. **It does not depend on `@vue/compiler-sfc`** -> it is not an SFC compiler, only a template compiler.

**Full chain**:

```
.vue / .nvue / .uvue
 │
 ├─ @vitejs/plugin-vue
 │    vueOptions.compiler       ←── see below
 │    vueOptions.template.compilerOptions.miniProgram ←── see below
 │
 └─ @dcloudio/uni-mp-compiler
      parse(template, opts)  / compile(template, opts)
        └─ baseParse(template, {parseMode:'html'})     ← the only reused Vue part
      baseCompile()
        ├─ getBaseTransformPreset()   ← transform order hard-coded, not a table
        ├─ transform()                ← rewritten transform driver
        ├─ generate()                 ← output 1: JS render function code
        └─ genTemplate()              ← output 2: WXML string
             └─ options.miniProgram.emitFile({type:'asset', source})
                  │
                  └─ uni-mp-vite catches into in-memory cache → emitFile(*.wxml) at generateBundle
```

**Key line-number evidence**:

| Fact | Location |
|---|---|
| `parse()` / `compile()` entry, internally calls `baseParse(template, extend({}, parserOptions, options))` | `uni-mp-compiler/src/index.ts#L29-L43` |
| `baseCompile()` body | `uni-mp-compiler/src/compile.ts#L68-L167` |
| Transform order **hard-coded in the function**, comment says "order is important" | `uni-mp-compiler/src/compile.ts#L35-L66` |
| `emitFile({type:'asset', fileName, source: context.code})` emits WXML | `uni-mp-compiler/src/template/codegen.ts#L131` |
| `uni-mp-vite` side `emitFile` receiver (writes into `templateFilesCache`) | `uni-mp-vite/src/plugin/template.ts#L69-L88` |
| `generateBundle` stage flushes the cache into `*.wxml` assets | `uni-mp-vite/src/plugin/index.ts#L256-L263` |

**Who injects the compiler into the SFC parser** (the anchor of the whole chain):

- `uni-mp-vite/src/plugin/uni/index.ts#L17`: `import * as compiler from '@dcloudio/uni-mp-compiler'`
- `uni-mp-vite/src/plugin/uni/index.ts#L40`: `compiler: compiler as TemplateCompiler` — cast and handed to `@vitejs/plugin-vue`
- `uni-mp-vite/src/plugin/uni/index.ts#L41-L53`: `compilerOptions: { miniProgram: extend({}, miniProgram, { component: ... }), ...compilerOptions, nodeTransforms: [...] }`
- `vite-plugin-uni/src/vue/options.ts#L115-L164`: destructures `compiler` / `miniProgram` / `nodeTransforms` from `uniPluginOptions` and merges into `vueOptions`
- `vite-plugin-uni/src/vue/options.ts#L102-L105`: `const compilerOptions = templateOptions.compilerOptions || (templateOptions.compilerOptions = {})`

**Injection point of `miniProgram.emitFile`**: `uni-mp-vite/src/plugin/index.ts#L145-L164` puts `event`/`class`/`filter`/`directive`/`lazyElement`/`component`/`slot`/`checkPropName` together with `emitFile` into the `miniProgram` object.

**Transform order** (`uni-mp-compiler/src/compile.ts#L43-L61`):
`transformRoot` -> `transformVBindAttrs` -> `transformAttr` -> `transformTag` -> `transformHtml` -> `transformText` -> `transformIf` -> `transformFor` -> `transformSlot` -> `transformIdentifier` (skippable) -> `transformElement` -> `transformComponent` -> `transformExpression` (only with `prefixIdentifiers`); directive transforms exist only for `on` and `bind`.

**IR conclusion**: **there is only one IR throughout** = Vue 3's `TemplateNode` AST (`RootNode` / `ElementNode` / `DirectiveNode` / `SimpleExpressionNode`). **There is no platform-layer IR**. Platform differences are all expressed on the same AST via "transform mutates the AST + codegen reads options".

**Compiler source size** (`uni-mp-compiler/src/`, 11,152 lines total):

| File | Lines | Responsibility |
|---|---|---|
| `transform.ts` | 789 | rewritten transform driver (Vue's original is built into compiler-core) |
| `template/codegen.ts` | 693 | **WXML code generation** (focus of this document) |
| `transforms/transformIdentifier.ts` | 922 | identifier rewriting (which names can appear in expressions) |
| `codegen.ts` | 453 | JS render function code generation |
| `transforms/vFor.ts` | 488 | `v-for` -> `wx:for` |
| `transforms/vSlot.ts` | 422 | scoped slots |
| `transforms/transformComponent.ts` | 396 | component nodes |
| `transforms/transformExpression.ts` | 384 | expression prefixing |
| `transforms/vModel.ts` | 367 | |
| `transforms/utils.ts` | 368 | |
| `transforms/transformClass.ts` | 313 | |

| `transforms/vOn.ts` | 297 | `v-on` -> `bind`/`catch`/`capture-*` |
| `transforms/transformStyle.ts` | 284 | |
| `transforms/transformElement.ts` | 281 | |
| `transforms/transformUniElement.ts` | 283 | element ids for DOM queries |
| `transforms/transformSlot.ts` | 248 | |
| `transforms/vIf.ts` | 215 | `v-if` -> `wx:if` |
| `transforms/transformRef.ts` | 168 | |
| `transforms/transformVBindAttrs.ts` | 146 | |
| `transforms/transformHidden.ts` | 113 | `v-show` -> `hidden` |
| `transforms/transformRoot.ts` | 119 | |
| `ast.ts` | 148 | |
| `identifier.ts` | 102 | |
| `decodeHtml.ts` | 133 | |
| `options.ts` | 120 | |
| `parserOptions.ts` | 77 | |
| `runtimeHelpers.ts` | 44 | |

> The test directory `__tests__/` has 34 spec files (`vFor.spec.ts` 656 lines, `uniElement.spec.ts` 463 lines) — the fastest entry to read "what WXML a given syntax finally generates".

### 1.2 Vue2 chain (uni-app-vue2-dev)

Vue2 is **three-stage**, with one extra step "parse the generated render function back into an AST":

```
.vue SFC
 └─ webpack vue-loader (compiler = @dcloudio/uni-template-compiler)
     ├─ uni-template-compiler/lib/index.js#L40-L106
     │    require('@dcloudio/vue-cli-plugin-uni/packages/vue-template-compiler')   ← Vue2 compiler is forked again
     │    compileTemplate(source, options, compile)  →  res.render (JS render function string)
     ├─ lib/index.js#L138
     │    parser.parse(`function render(){${res.render}}`)   ← 2. Babel second compile to AST
     ├─ traverseScript + generateScript  → output 1: JS
     └─ traverseTemplate + generateTemplate → output 2: WXML string
          (lib/template/generate.js#L124-L201)
```

**Key line-number evidence**:

| Fact | Location |
|---|---|
| Depends on a forked `vue-template-compiler` (not the official package) | `uni-template-compiler/lib/index.js#L5-L11` |
| Forces `optimize: false` (disables staticRenderFns static-node hoisting) | `uni-template-compiler/lib/index.js#L104-L106` |
| Second compile: `parser.parse(`function render(){${res.render}}`)` | `uni-template-compiler/lib/index.js#L138` |
| Dual output: `res.render = generateScript(...)` / `template = generateTemplate(...)` | `uni-template-compiler/lib/index.js#L141-L144` |
| `emitFile` comment spells out the "option 1 / option 2" trade-off | `uni-template-compiler/lib/index.js#L179-L196` |
| WXML emitted by `options.emitFile(options.resourcePath, template)` | `uni-template-compiler/lib/index.js#L255` |
| scoped slot goes through `res.generic` / `res.componentGenerics` + callback | `uni-template-compiler/lib/index.js#L158-L164`, `#L269-L288` |

**Vue2's "module" mechanism** = `vue-template-compiler`'s native compiler module hooks (`preTransformNode` / `postTransformNode`), into which uni-app injects platform rules by stacking files: `module.js`, `module.uniad.js`, `module-alipay.js`, `module-toutiao.js`, `asset-url.js`, `bool-attr.js`, `app/service.js`, `app/view.js`. It is **code-hook style**, not a declarative table.

**Vue2 compiler size**: `uni-template-compiler/lib/` 6,793 lines total (`template/traverse.js` 633, `script/traverse/data/event.js` 581, `util.js` 398, `index.js` 299, `native-tags.js` 188).

---

## 2. Where platform rules live: tables exist, but "table + function hooks" two layers

### 2.1 Rule-table type definition (schema source)

The `MiniProgramCompilerOptions` interface at `packages/uni-cli-shared/src/mp/template.ts#L23-L103` — **this is uni-app's platform rule-table schema**:

```ts
export interface MiniProgramCompilerOptions {
  checkPropName?: (name, prop, node) => boolean          // function: Huawei QuickApp rejects key etc.
  lazyElement?: { [tag]: {name:'on'|'bind', arg:string[]}[] | true } | LazyElementFn  // table or function
  event?: { key?: boolean; format?(name, {isCatch,isCapture,isComponent}): string }   // bool + function
  class: { array: boolean }                              // pure scalar
  slot: { $slots?: boolean; fallbackContent?: boolean; dynamicSlotNames?: boolean }   // pure scalar
  filter?: { lang: string; setStyle?: boolean; generate?: GenFilterFn }               // string + function
  component?: {
    ':host'?: boolean
    dir?: string          // 'wxcomponents'
    vShow?: string        // component custom hidden attribute name
    getPropertySync?: boolean
    normalizeName?: (name: string) => string            // function: wx- -> weixin-
    mergeVirtualHostAttributes?: boolean
  }
  directive: string       // 'wx:'
  emitFile?: (emittedFile: EmittedAsset) => string
}
```

Companion `MiniProgramFilterOptions` (`#L104-L110`) and `GenFilterFn` (`#L112-L115`).

**Rule-table hybridity count** (18 fields): pure scalar/string 9 (`directive`, `class.array`, `slot.*` x3, `component.dir`, `component.vShow`, `component[':host']`, `component.getPropertySync`, `component.mergeVirtualHostAttributes`, `filter.lang`, `filter.setStyle`); **function 7** (`checkPropName`, `event.format`, `filter.generate`, `component.normalizeName`, `emitFile`, `lazyElement` itself may be a function, `GenFilterFn`); **pure table 1** (`lazyElement`'s object form).

> Conclusion: about **40% of the fields must be code**; a pure JSON rule table cannot contain them.

### 2.2 WeChat-end concrete values

`packages/uni-mp-weixin/src/compiler/options.ts` (235 lines):

| Rule | Value | Line |
|---|---|---|
| `class.array` | `true` | `#L101-L103` |
| `slot.fallbackContent` / `slot.dynamicSlotNames` | `false` / `true` | `#L104-L107` |
| `event.key` | `true` | `#L108-L110` |
| `directive` | `'wx:'` | `#L111` |
| `lazyElement` | canvas / editor / scroll-view / picker-view / input / textarea / movable-view / store-home | `#L112-L138` |
| `component[':host']` | `true` | `#L140` |
| `component.dir` | `'wxcomponents'` | `#L95`, `#L141` |
| `component.vShow` | `COMPONENT_CUSTOM_HIDDEN` | `#L142` |
| `component.getPropertySync` | `isX` (only enabled under uni-app X) | `#L144` |
| `component.normalizeName` | `name.startsWith('wx-') ? name.replace('wx-','weixin-') : name` | `#L145-L146` |
| `filter.lang` / `filter.extname` | `'wxs'` / `'.wxs'` | `#L148-L151`, `#L217-L218` |
| `filter.generate` | emits `<wxs src="…" module="…"/>` or inline `<wxs module="…">…</wxs>` | `#L219-L226` |
| `template.extname` / `style.extname` | `'.wxml'` / `'.wxss'` | `#L228`, `#L231-L233` |
| `template.customElements` | 60+ native component names (`ad-custom`…`voip-room`) + `getNativeTags()` dynamic supplement | `#L28-L71` |
| `compilerOptions.nodeTransforms` | `transformRef` / `transformComponentLink` / `transformAd` / `transformTeleport` | `#L73-L78` |
| Per-env extra transforms | `UNI_APP_X_VAPOR==='true'` -> `transformWaterflow`; `UNI_APP_X==='true'` -> `transformMPBuiltInTag`/`transformDirection`/`transformLoading` | `#L80-L89` |
| Vite `define` | `__VUE_CREATED_DEFERRED__: false` | `uni-mp-weixin/src/compiler/index.ts#L10-L12` |


### 2.3 The truly declarative part: HTML -> mini-program tag mapping table

`packages/uni-cli-shared/src/mp/tags.ts#L1-L120`'s `HTML_TO_MINI_PROGRAM_TAGS` is a **genuinely declarative table**, applied in `uni-mp-compiler/src/transforms/transformTag.ts`. Excerpt:

```ts
export const HTML_TO_MINI_PROGRAM_TAGS: Record<string, string> = {
  a: 'navigator', link: 'navigator', area: 'navigator',
  img: 'image',
  select: 'picker', datalist: 'picker',
  span: 'label',
  // the rest (p/h1-h6/div/ul/ol/li/table…) all become 'view'
  meter: 'progress',  // todo
  base: 'text',       // todo
}
```

Also `SELF_CLOSING_TAGS: ['input']` (Baidu needs self-closing).

### 2.4 Where rule tables are consumed (table -> artifact landing points)

| Rule field | Consumption site | Effect |
|---|---|---|
| `directive` | `template/codegen.ts#L224-L232` `genVIf`/`genVElseIf`/`genVElse` | emits `wx:if` / `wx:elif` / `wx:else` |
| `directive` | `template/codegen.ts#L234-L252` `genVFor` | emits `wx:for` / `wx:for-item` / `wx:for-index` / `wx:key` |
| `event.format` | `template/codegen.ts#L617-L638` `genOn` | emits `bind:xxx` / `catch:xxx` / `capture-*`; `isStatic` decides whether `{{}}` is needed |
| `lazyElement` | `template/codegen.ts#L418-L451` `isLazyElement` + `#L457-L479` `genLazyElement` | wraps matched element in `<block wx:if="{{r0}}">…</block>` |
| `slot.fallbackContent` | `template/codegen.ts#L254-L330` `genSlot` | whether a fallback branch is generated |
| `class.array` | `transforms/transformClass.ts` (313 lines) | whether class can bind an array |
| `component.normalizeName` | `template/codegen.ts#L514-L523` | component tag renaming |
| `component.vShow` | `template/codegen.ts#L640-L673` `genDirectiveNode`'s `show` branch | `v-show` -> component custom prop |
| `component.getPropertySync` | `template/codegen.ts#L392-L416` `genComponent` | whether to use `uP` synchronous value fetch |
| `filter.generate` | `template/codegen.ts#L117-L130` + `uni-mp-vite/src/plugin/index.ts#L213-L263` | extracts Vue filters into `.wxs` files |
| `checkPropName` | `template/codegen.ts#L580-L616` `genElementProps` | allowlist attribute filtering |
| `HTML_TO_MINI_PROGRAM_TAGS` | `transforms/transformTag.ts` | tag replacement |

### 2.5 Summary: the rule table is a "two-layer structure"

**Data layer** (can move into JSON tables): `directive`, `extname`, `style.extname`, `class.array`, `slot.*`, `event.key`, `component.dir`, `component.vShow`, `component[':host']`, `component.getPropertySync`, `component.mergeVirtualHostAttributes`, `filter.lang`, `lazyElement`'s object form, `customElements` list, `HTML_TO_MINI_PROGRAM_TAGS`.

**Code layer** (can only be named functions): `event.format`, `component.normalizeName`, `filter.generate`, `checkPropName`, `lazyElement`'s function form, `emitFile`, and the entire `nodeTransforms` array.

> Assembly of the platform-end registration entry: `uni-mp-vite/src/plugin/uni/index.ts#L27-L53` combines `miniProgram` (data layer) and `compilerOptions` (code layer, including `nodeTransforms`) into one object handed to `@vitejs/plugin-vue`.

---

## 3. Vue3-path runtime: `@dcloudio/uni-mp-vue` + setData diff

### 3.1 How heavy a runtime it carries

| Item | Value | Evidence |
|---|---|---|
| `uni-mp-vue/lib/vue.runtime.esm.js` | **5,410 lines / 177 KB** | file header `#L1-L8`: `@dcloudio/uni-mp-vue v3.4.21` + `(c) 2018-present Yuxi (Evan) You and Vue contributors` |
| What it is | **a fork of the entire Vue 3.4.21 runtime-core** | header `#L6` imports only utility functions from `@vue/shared` and `@dcloudio/uni-shared`; everything else is inlined |
| `uni-mp-weixin/dist/uni.mp.esm.js` | **33 KB** | platform glue layer |
| `uni-mp-core/src/` | **4,252 lines** | `component.ts` 300 / `componentProps.ts` 262 / `util.ts` 251 / `componentInstance.ts` 242 / `page.ts` 168 / `app.ts` 186 / `fixSetData.ts` |
| `defineAsyncComponent` | directly `console.error("defineAsyncComponent is unsupported")` | `vue.runtime.esm.js#L4588-L4590` |

For comparison: the Vue2 branch's `uni-mp-vue` dist = 176 KB, `uni-template-compiler` dist = 198 KB.

**Things removed from the Vue3 runtime** (grep count in 5,410 lines = **0**): `nodeOps`, `createRenderer`, `patchProp`. **Vue's DOM renderer is removed entirely**; only reactivity + scheduler + mp bridge remain.

### 3.2 The three core steps of setData diff

```
1. diff(current, pre)                          vue.runtime.esm.js#L4592-L4596
   → syncKeys() computes the delta object

2. Update entry (page / component)             vue.runtime.esm.js#L4819-L4837
   data.r0 = 1                                  ← first-render-complete marker
   diffData = diff(data, oldData || getMPInstanceData(mpInstance, keys))
   if (Object.keys(diffData).length) {
     ctx.__next_tick_pending = true
     mpInstance.setData(diffData, () => {
       ctx.__next_tick_pending = false
       flushCallbacks(instance)
     })
   }

3. scoped slot independent channel             vue.runtime.esm.js#L5163-L5194
   scopedSlotsData.forEach(({path, index, data}) => {
     diffPath = isString(index) ? `${path}.${index}` : `${path}[${index}]`
     diffData[diffPath] = data                // add
     // or diffData[diffPath + '.' + name] = …  // change
   })
   mpInstance.setData(diffData)
```

`getMPInstanceData(instance, keys)` (from `#L4802`) takes old values by key from the platform instance's `data` as the baseline. `deepCopy` (`#L4798-L4800`) uses a `WeakMap` to protect against cycles.

**Mechanism characterization**: this is **not** Taro-style "runtime vdom per-node patching". WXML is rendered by the platform's native renderer; Vue only compresses reactive state into a "JSON delta that can fit into `setData`". **The VNode tree does not participate in rendering**; compile time only determines which fields enter data.

### 3.3 The boundary list of "abandoning pure static translation" (this document's core output)

Each item below is a capability **that cannot be expressed statically in WXML and is forced down to the runtime**. This is where DCloud actually abandoned pure static translation:

| Capability | Static artifact (compile time) | Runtime dependency (runtime) | Evidence |
|---|---|---|---|
| **virtualHost merging** (component merges class/style from props into the root node) | WXML adds `virtualHostStyle="{{virtualHostStyle}}"`, `virtualHostClass`, `virtualHostHidden` | runtime computes merged values | `template/codegen.ts#L562-L578` `checkVirtualHostProps` |
| **lazyElement lazy mounting** | wraps `<block wx:if="{{r0}}">` | `r0` = first render complete marker | `template/codegen.ts#L461-L462`, runtime `#L4821` |
| **scoped slot** | data serialized into setData by data-path | `r1: 1` triggers a second setData + `setValueByDataPath` | runtime `#L4913-L4919`, `#L5163-L5194` |
| **uniElement (DOM query API)** | `u-e` element id attribute (`ATTR_ELEMENT_ID`) | runtime generates id; `SET_UNI_ELEMENT_ID` / `GEN_UNI_ELEMENT_ID` helpers | `uni-mp-compiler/src/runtimeHelpers.ts`; `template/codegen.ts` `ATTR_ELEMENT_ID` ignored during generation |
| **filter (expression filter)** | extracted into a standalone `.wxs` file + `<wxs src>` tag | **view layer** executes; the JS layer cannot call it | `template/codegen.ts#L117-L130`, `uni-mp-weixin/src/compiler/options.ts#L219-L226` |
| **v-show on component** | converted to `hidden` or a component custom prop | component must implement the prop | `template/codegen.ts#L640-L673`, `transformHidden.ts` (113 lines) |
| **component mount timing** | `<view wx:if="{{r0}}">` | `r0` | runtime `#L4821` |
| **events** | `bind:` / `catch:` / `capture-*` prefixes | runtime event forwarding + `INTERNAL_EVENT_LINK` link events | `template/codegen.ts#L617-L638` |
| **ref timing** | `u-e` + data-ref | `r1: 1` second setData then setTemplateRef | runtime `#L4907-L4919` |
| **static node hoisting** | `compilerOptions.hoistStatic = false` | — | `vite-plugin-uni/src/vue/options.ts#L275-L276` comment: `// App,MP platforms do not support static nodes` |

### 3.4 Corresponding limits on the Vue2 side

- `options.optimize = false` forces staticRenderFns off (`uni-template-compiler/lib/index.js#L104-L106`)
- scoped slot can only be bolted on via `res.generic` / `res.componentGenerics` + `updateGenericComponents` callbacks (`#L158-L164`, `#L269-L288`)
- Platform rules are injected via `vue-template-compiler`'s `modules` hooks, not a parameter table

**So the accurate statement is**: Vue3's progress over Vue2 is (a) IR converges from three stages to one AST; (b) platform rules change from "stacked code hooks" to "parameter table + named transforms"; (c) the Vue3 directive transform system expresses scoped slot / v-slot more completely. **But it did not abandon the runtime; both paths have an equally heavy runtime** (about 176-177 KB of Vue runtime fork each).


---

## 4. Conditional compilation: three-layer implementation

### 4.1 Layer A (main): comment-style preprocessor `@dcloudio/uni-preprocess`

`packages/uni-preprocess/src/preprocess.ts` (236 lines). **Pure compile-time text preprocessing, zero runtime overhead**.

**Implementation**: `magic-string` + `xregexp.matchRecursive` perform range deletion, preserving source maps (`#L13-L89`).

**Syntax** (regex at `#L99-L107`):

```
JS/TS/CSS:   // #ifdef MP-WEIXIN   …   // #endif          (/* #ifdef */ also works)
HTML template:   <!-- #ifdef MP-WEIXIN -->  …  <!-- #endif -->
```

**Condition evaluation** (`#L216-L236`) — note it is **direct eval**:

```ts
function getTestTemplate(test: string) {
  test = test || 'true'
  test = test.replace(/-/g, '_')            // MP-WEIXIN → MP_WEIXIN
  return new Function('context',
    'with (context||{}){ return ( ' + test + ' ); }')
}
```

So a condition expression can be any JS boolean expression: `MP-WEIXIN`, `MP-WEIXIN || MP-QQ`, `uniVersion >= 3.5`.
**Two directives**: `#ifdef` (keep if true) / `#ifndef` (delete if true), see `#L52-L73`.

**Error handling** (`uni-cli-shared/src/preprocess/index.ts#L155-L189`): when `#ifdef`/`#endif` are unbalanced it catches `Unbalanced delimiter`, **degrades to passing the text through unchanged + `console.error`, does not interrupt the build** (`return code`). There is also an `ERRORS` hint template (`#L122-L144`) giving syntax examples for html/js/css respectively.

**Entry points dispatched by SFC block** (`uni-cli-shared/src/preprocess/index.ts#L35-L120`): `preJs` / `preHtml` / `preCss` / `preJson`, mapping to `<script>` / `<template>` / `<style>` / json files; plus two sets of contexts `preNVue*` and `preUVue*` (uni-app X).

**Condition context** (`uni-cli-shared/src/preprocess/context.ts`):

`DEFAULT_KEYS` (`#L11-L44`) is a **declarative boolean-key table**, all default `false`, set `true` per platform:

```
UNI_APP_X, APP, APP_UVUE, APP_NVUE, APP_PLUS, APP_PLUS_NVUE, APP_VUE,
APP_ANDROID, APP_IOS, APP_HARMONY, APP_HARMONY_JSVM,
H5, WEB, MP, MP_360, MP_ALIPAY, MP_BAIDU, MP_HARMONY, MP_QQ, MP_LARK,
MP_TOUTIAO, MP_WEIXIN, MP_KUAISHOU, MP_JD, MP_XHS,
QUICKAPP_NATIVE, QUICKAPP_WEBVIEW, QUICKAPP_WEBVIEW_HUAWEI, QUICKAPP_WEBVIEW_UNION,
VUE2, VUE3, VUE3_VAPOR
```

Plus `uniVersion = parseFloat(process.env.UNI_COMPILER_VERSION)` (`#L77`).

Platform normalization logic (`#L62-L144` `initScopedPreContext`): `platform.startsWith('mp-')` -> `MP=true`; `h5` -> `WEB=true`; `app`/`app-plus`/`app-harmony` -> `APP=true` etc. Supports user custom key injection (`#L125-L138`, `userPreContext` can take an object or JSON string). Key-name normalization: `normalizeKey = name.replace(/-/g,'_').toUpperCase()` (`#L168-L170`).

### 4.2 Layer B (easily confused): platform directives in templates != conditional compilation

`wx:if` / `wx:for` / `wx:elif` are **platform-rule translations**, not conditional compilation. They are assembled by `genVIf` / `genVElseIf` / `genVElse` / `genVFor` in `template/codegen.ts#L224-L252` according to `options.miniProgram.directive` (WeChat: `'wx:'`) at the **codegen stage**. They are completely unrelated to `#ifdef`: one runs at the pre-compile text layer, the other at the AST codegen layer.

### 4.3 Layer C: file suffix — Vue SFC has **no** platform-suffix mechanism

The extension table in `uni-cli-shared/src/constants.ts#L2-L9` is **fixed** and platform-independent:

```ts
export const EXTNAME_VUE = ['.vue', '.nvue', '.uvue']
export const X_EXTNAME_VUE = ['.uvue', '.vue']
export const EXTNAME_VUE_RE = /\.(vue|nvue|uvue)$/
export const PAGE_EXTNAME = ['.vue', '.nvue', '.tsx', '.jsx', '.js']
export const X_PAGE_EXTNAME = ['.uvue', '.vue', '.tsx', '.jsx', '.js']
```

`resolve.ts#L19-L20` picks one by `UNI_APP_X`; there is **no** `.mp-weixin.vue` platform-suffix resolution. Whole-repo grep for `.mp-weixin.` hits only `uni-stat/src/plugin/index.ts` (a stats filename in the telemetry plugin, unrelated to source selection).

**Platform-dimension file splitting exists in only two places**:

1. **Platform keys in config files**: `manifestJson['mp-weixin']` etc. in `pages.json` / `manifest.json` (see `uni-cli-shared/src/utils.ts#L264-L276`, building ident with the platform's appid)
2. **uni-app X's UTS platform directories**: directory suffixes like `uts/ios/`, `uts/android/` (the language layer compiled to Kotlin/Swift, unrelated to the Vue compile chain)

> So for OmniLet: **conditional compilation only needs comment preprocessing + config platform keys**, no file-suffix resolution. This is a whole layer that can be skipped.


---

## 5. Styles: scoping / externalClasses / rpx / wxss

The pipeline is a **PostCSS plugin chain**, completely decoupled from template codegen.

### 5.1 Scoping `uni-sfc-scoped`

`uni-cli-shared/src/postcss/plugins/stylePluginScoped.ts` (241 lines):

- **Adaptive**: first checks whether `vue-sfc-scoped` is already in the PostCSS chain; enables itself only if absent (`#L8-L11`, `#L23-L31`)
- **Legacy syntax compatibility**: `::v-deep` / `>>>` / `/deep/` -> modern `:deep()` (`#L89-L110`)
- **Custom `::part()`**: `::part(name)` -> `:deep(.<partClass>)` (`#L47-L83` `_rewritePartSelector`), paired with the compiler's `MERGE_PART_CLASS` runtime helper
- **Skips rules inside `@keyframes`** (`#L23-L31`)
- Registration point: `vite-plugin-uni/src/vue/options.ts#L98-L100` (`styleOptions.postcssPlugins.push(uniPostcssExternalPlugin())`)

### 5.2 externalClasses escalation `uni-external`

`uni-cli-shared/src/postcss/plugins/stylePluginExternal.ts` (220 lines):

- **Effective only on `mp-*` platforms**; non-mp returns directly (`#L33-L35`)
- **Processes page files only**, component styles untouched (`#L49-L52`)
- dev mode always `hasDynamic = true` (`#L60-L62`)
- Core rule (file-header comment `#L11-L23`): `.a` -> `.a[class]`, **using the `[class]` attribute selector to raise specificity** rather than inserting a `page` wrapper node
- Alipay isolation 2.0 takes another path: prefix by source `-a-` (App) / `-p-` (page) / `-c-` (component) (`#L86-L110`)

### 5.3 rpx: compile-time PostCSS transform + runtime fallback

| Layer | Location | Contents |
|---|---|---|
| Registration entry | `uni-app-vite/src/vue/plugin/index.ts#L40-L45` | `initPostcssPlugin({ uniApp: parseRpx2UnitOnce(inputDir, process.env.UNI_PLATFORM) })` |
| Transform rule | `uni-cli-shared/src/postcss/plugins/uniapp.ts` | `rpx` x5 |
| Feature switch | `uni-cli-shared/src/vite/features.ts` | `rpx` x5 |
| manifest config reading | `uni-cli-shared/src/json/manifest.ts` | `rpx` x4 |
| Runtime fallback | `uni-api/src/service/base/upx2px.ts` | `uni.upx2px()` converts via `windowWidth` (`rpx` x4 / `windowWidth` x6) |
| Independent H5 set | `uni-h5/dist-x-vapor/uni-h5.es.js` | `rpx` x21 / `windowWidth` x27 |
| Global config | `pages.json` -> `globalStyle.rpxCalcMaxDeviceWidth` / `rpxCalcBaseDeviceWidth` | written into `__uniConfig` (`uni-app-vite/src/vue/plugin/index.ts#L134-L138`) |
| rem approach (X end) | `uni-core/src/view/init/rem.ts`, `uni-core/src/helpers/util.ts` | another conversion path |

### 5.4 wxss artifacts

- Extensions: `template.extname = '.wxml'`, `style.extname = '.wxss'` (`uni-mp-weixin/src/compiler/options.ts#L228`, `#L231-L233`)
- `.wxml` goes through template codegen's `emitFile` memory cache -> flushed in `generateBundle` (`uni-mp-vite/src/plugin/template.ts#L60-L88`, `src/plugin/index.ts#L256-L263`)
- `.wxss` goes through the normal PostCSS chunk output
- **`build.assetsInlineLimit = ASSETS_INLINE_LIMIT` (40 KB)** (`uni-mp-weixin/src/compiler/index.ts#L13-L17`; the constant is in `uni-cli-shared/src/constants.ts#L38`) — the comment states **"referencing local resources in css is not supported"**, so local images in CSS are forced to base64 inline
- `uni.scss` goes through PostCSS's scss pipeline; the `uni-nvue-styler` package handles nvue styles separately

---

## 6. Package and artifact size overview

**Vue3 stack package list** (`uni-app-vue3-dev/packages/`, mp-related):

| Package | Responsibility |
|---|---|
| `uni-mp-compiler` | mp template compiler (partial fork of Vue compiler-core, 11,152 lines of src) |
| `uni-mp-vue` | built-in Vue runtime fork (`lib/vue.runtime.esm.js` 5,410 lines / 177 KB) |
| `uni-mp-core` | mp runtime common layer (4,252 lines: component/page/subpackage/fixSetData/api) |
| `uni-mp-vite` | Vite plugin host (7,636 lines: `uni:mp` plugin, template emitFile, filter collection) |
| `uni-mp-weixin` | WeChat end (`compiler/options.ts` rule table + `dist/uni.mp.esm.js` 33 KB) |
| `uni-preprocess` | conditional-compilation preprocessor (236 lines) |
| `uni-cli-shared` | cross-end shared (256 src files: rule-table types, tag table, PostCSS plugins, resolve) |
| `vite-plugin-uni` | CLI entry (5,826 lines: stuffs compilerOptions into `@vitejs/plugin-vue`) |
| `uni-app-vite` | app end (43 src files) |
| `uni-h5-vite` / `uni-h5-vue` | H5 |

**Vue2-stack exclusive packages**: `uni-template-compiler` (6,793 lines lib), `vue-cli-plugin-uni`, `vue-cli-plugin-hbuilderx`, `vue-cli-plugin-uni-optimize`, `webpack-uni-mp-loader`, `webpack-uni-pages-loader`, `uni-cli-i18n`, `uni-migration`, `uni-h5-ui`, `uni-quickapp-native`. **No** `uni-mp-compiler`, `uni-preprocess`, `vite-plugin-uni`, `uni-mp-core`.

**Measured js-bundle sizes**:

| Package | Vue2 | Vue3 |
|---|---|---|
| `uni-mp-vue` | 176 KB | 338 KB (including dist + lib 177 KB) |
| `uni-mp-weixin` | 176 KB | 96 KB (dist 33 KB) |
| `uni-template-compiler` | 198 KB | — (replaced by `uni-mp-compiler`, no dist) |
| `uni-mp-compiler` / `uni-mp-core` / `uni-preprocess` | — | no dist (TS-only commits) |

---

## 7. Three directly usable pieces of evidence for OmniLet's compile side

> The following is **inference** (not a literal source statement), for the D5 track's rule-table schema discussion.

1. **"Table-driven" must be designed in three layers; pure JSON is not enough.** About 7 of uni-app's 18 rule-table fields must be code (`event.format`, `component.normalizeName`, `filter.generate`, `checkPropName`, `lazyElement`, `emitFile`, `nodeTransforms`). Recommend OmniLet's rule-table schema reserve a `hooks: [string]` field pointing to **named transforms** inside the kernel rather than embedding logic in JSON — otherwise either expressiveness is insufficient or one has to build a DSL of one's own.

2. **Do not add a platform-layer IR.** uni-app has only one Vue `TemplateNode` AST throughout; platform differences are expressed by "transform order + codegen reading options". The cost is visible: it has to use **two codegens** (JS + WXML) plus a **789-line self-built `transform.ts`**. One more platform IR layer equals maintaining a second compiler.

3. **Draw the "static translation boundary" before fixing the DSL syntax.** What can be expressed statically (`v-if`/`v-for`/`v-on`/`class`/`style`/tag mapping/attribute allowlist) goes through rule tables; what must sink down (scoped slot / virtual-node merging / lazy mounting / DOM query / expression filter / component v-show / ref timing / component mount timing) must be explicitly marked `runtime: true` in the rule table — because each item in the §3.3 table needs a corresponding diff channel at runtime; missing one is a runtime hole. This boundary is **independent of Vue2/Vue3** and is a prerequisite constraint on DSL syntax.

4. **Conditional compilation can be only two layers.** Comment preprocessing + config platform keys. **No file-suffix resolution needed** (uni-app itself has none, §4.3). Saves a whole layer.

5. **Runtime weight is a hard cost.** Even if static translation is very clean, as long as the DSL allows scoped slots / virtual nodes / DOM queries, a full Vue runtime fork (177 KB) must be carried. That is the bill already paid when D10 froze "static translation to WXML"; the rule-table design should explicitly account for the cost of every runtime capability.

---

## 8. Unverified items / notes

- **Branches change**: `uni-app-vue3-dev` is a development branch, `uni-mp-compiler/package.json` version = `3.0.0-alpha-4080120250820001` (alpha). **Line numbers drift with branch commits**; pin permalinks to SHA `c29c15de9430d45f8bb64155a7f821eea11ead5a` before citing.
- **uni-app X mixed in**: the `uni-app-vue3-dev` branch also carries the uni-app X compile chain (`UNI_APP_X`, `UNI_APP_X_DOM2`, `UNI_APP_X_VAPOR`, UTS->Kotlin/Swift, `uts2js`). Several `UNI_APP_X === 'true'` branch checks appear above; **those are X-only paths, not part of the classic uni-app Vue3 mp compile chain**.
- **`uni-mp-core` / `uni-mp-compiler` / `uni-preprocess` have no dist**: they are TS source commits; the actual artifacts are bundled by the HBuilderX build pipeline, and the final bundle is not visible in the repo.
- **The `vue-template-compiler` fork** sits at the `@dcloudio/vue-cli-plugin-uni/packages/vue-template-compiler` subpath and is another fork layer of the Vue2 chain, not expanded here (take another pass if Vue2 details are needed).
- **The official docs' "Vue2 static / Vue3 runtime" statement**: this pass did not obtain the original official doc text as a citation (source-only evidence). The corrections in §0/§3.4 are **source-based inference**, marked *UNCERTAIN*; if they conflict with official docs, the source is authoritative.
