# Task 3 Report: web codegen family (html shell/css rpx->px/manifest envelope/appjson web branch/js call-sites)

**Date**: 2026-10-26 | **Commit**: 4e3fd33 | **Status**: DONE (all 6 brief steps executed)

## What landed

- `compiler/src/codegen/html.ts` [NEW, 61 lines]:
  - `emitHtml(pages: readonly { name: string }[], opts: { title: string }): string` — shell: DOCTYPE/html/head(title)/body, `<div id="app"></div>` mount point, ONE `<script type="text/omnilet-template" data-page="<name>">` block per page (delivery seam (a): templates ride the shell per plan reconciliation note 1 — spec §2 file list stays frozen, no new package file), then `<script src="./omnilet-runtime.js"></script>` + `<script src="./main.js"></script>`. Title attr-escaped.
  - `emitPageTemplate(pageName: string, outAst: readonly OutNode[]): string` — wxml.ts render shape (always-paired tags, attrs in rewrite-ordered list, children inline, text verbatim, `{{raw}}` interpolation passthrough, `&quot;` escaping); tags are already web-table real tags at this layer (view->div happened in rewrite). pageName param is the block-identity contract for T4's assembly (void'd today — the shell emitter composes block content per page in T4).
- `compiler/src/codegen/css.ts` [NEW, 117 lines]:
  - `emitCss(css, file, tables): CssResult` — structural mirror of wxss.ts (postcss parse -> walkAtRules reject -> walkRules selector whitelist + class prefix -> stringify). The ONE behavioral delta: declaration-level rpx->px when the table declares it (`styleRules.find(r => r.s === 'rpx')?.t === 'px'` gates the walk — wechat's identity row would skip the walk entirely, same function serves both targets).
  - Constants: `export const RPX_BASIS = 750`, `const RPX_PX = 375 / RPX_BASIS` (1rpx = 0.5px @375px viewport, D22 Card 3; replacement regex `(-?\d+(?:\.\d+)?)rpx` -> `${Number(n) * RPX_PX}px`).
  - Shared, not copied: `selectorWhitelist` (tables.ts) + `classPrefixPolicy` (rewrite.ts) imported; only the selector-shape predicate (`rejectReason`/`prefixClasses` bodies) mirrors wxss.ts — the whitelist DATA is single-source.
  - Zero new diag codes: parse 121, off-table selector/at-rule 212 (same bands as wxss).
- `compiler/src/codegen/manifest.ts` [MOD, +30 lines]: `ENVELOPE_FILE = 'manifest.json'` + `emitManifestEnvelope(files, { packageVersion, minEngineVersion }): string` — D8-1 demo-app shape: `{ schemaVersion: 1, minEngineVersion, packageVersion, files: [{ path, hash: 'sha256:<hex>', size }] }` sorted by path, `signature: { algorithm: 'ed25519', value: '' }` EMPTY-VALUE placeholder (spec §1 non-goal). Hash over final bytes (string -> UTF-8 Buffer); envelope generated LAST by T4 (artifacts first, envelope second — no cycle). Original `emitManifest` untouched (wechat zero-change).
- `compiler/src/codegen/js.ts` [MOD, +12 lines]: `emitPageJsWeb(ts, pageName): JsResult` — one-line forward to `emitModuleJs` (factory still `createPage`, runtimeRel = same relative-depth path; the web delta lives in the table, not the emitter). `@babel` residency untouched — still the ONLY resident (codegen.test.ts boundary scan green).
- `compiler/src/codegen/appjson.ts` [MOD, +6 lines]: `emitAppEntryJs` = re-export of `emitAppJs` (createApp facade, `./omnilet-runtime.js` rel) — main.js file naming belongs to T4's dispatch; this function only produces code.

## TDD sequence (honesty: red first, then green)

1. Red: html.test.ts + css.test.ts written verbatim-from-brief (plus the volume loop) BEFORE implementations — `vitest run src/codegen/html.test.ts src/codegen/css.test.ts` = 2 suites failed, "Failed to load url ./html" / "is not a function" (envelope). Confirmed red.
2. Green: html.ts + css.ts + the three appends; brief Step-1 tests 5/5.
3. Volumes still red (placeholders) -> RECORD_GOLDEN=1 record run -> re-run zero-drift.

## Step 4 — golden recording (measured bytes, not hand-written)

Record loop = the css.test.ts volume describe itself under `RECORD_GOLDEN=1` (pattern copied from codegen.test.ts's RECORD branch); after recording, re-ran WITHOUT the flag: 11/11 green = zero drift. Recorded volumes:

| id | kind | recorded bytes (expected.out.txt) |
|---|---|---|
| g-web-g020 | css (rpx->px row) | `view { padding: 5px; }` |
| g-web-g021 | css-prefix (classPrefix row) | `.omnilet-box { color: red; padding: 2px; }` |
| g-web-g022 | css (selector:class) | `.omnilet-card { color: red; }` |
| g-web-g023 | css (selector:tag) | `text { line-height: 2; }` |
| g-web-g024 | css (selector:pseudo) | `.omnilet-card:hover { color: blue; }` |
| g-web-g025 | manifest-envelope (D8-1) | full envelope JSON: schemaVersion/minEngineVersion 0.1.0/packageVersion 0.1.0/files[index.html, sha256:2d7116...4881, size 1]/signature ed25519 empty value |

Spot-verifies during recording: 10rpx->5px (g020), 4rpx->2px + prefix (g021), tag/pseudo passthrough (g023/g024), `sha256:` prefix + empty signature value + 2-space JSON (g025). g-web-g026..g030 remain non-empty placeholders — Task 4's lifecycle js volumes, per plan division.

## Deviation (declared): g-web-g021 in.html corrected

T2's stub copied the wechat g021 in.html verbatim = `<view class="box"></view>` — a TEMPLATE fragment, which postcss rejects (121). The wechat g021 volume is loop-checked by rewrite.test (template side), but the WEB g021 volume is a css-volume (classPrefix row consumed by emitCss), so its input must be a css fragment. Corrected in.html to `.box { color: red; padding: 4rpx; }` (double-covers: prefix + rpx math in one volume). This is a stub-input fix, not a contract change; gate 302 only checked non-empty (stub-era), so nothing depended on the old bytes.

## Test tiers (what each claim actually exercised)

| Tier | Command | Result |
|---|---|---|
| codegen unit (brief Step-1 tests) | `pixi run pnpm --dir compiler exec vitest run src/codegen/html.test.ts src/codegen/css.test.ts` | 11/11 green (5 brief + 6 volume) |
| record + zero-drift | `RECORD_GOLDEN=1 ...` then re-run | record wrote 6 volumes; re-run 11/11 = zero drift |
| full workspace gate | `pixi run pnpm -r test` | compiler 221/221 (+11 vs T2's 210), rule-schema 18/18, runtime 1/1, console 1/1 — wechat goldens ZERO drift (g001-g030 + g100-counter-out byte compares green) |
| typecheck | `pixi run pnpm --dir compiler exec tsc --noEmit` | clean (rc=0) |

## Carried deferred minor from T2 review (acknowledgment only, no code action)

T2's report/commit message said "33 rows"/"90 lines" for rules/web.ts; the actual final counts are **30 rows / 89 lines** (3 tag + 5 directive + 1 event + 5 lifecycle + 10 exprWhitelist + 5 styleRules + 1 capability = 30; `wc -l` = 89). Acknowledged here per the T3 dispatch instruction; web.ts untouched this task.

## Constraints honored

- Kernel untouched: git show 4e3fd33 --stat = codegen/{html,css,html.test,css.test} new + codegen/{manifest,js,appjson} appends + 6 golden dirs; tables.ts/ir.ts/ingest.ts/diag.ts/capabilities.ts/dts.ts zero diff.
- No new diagnostic codes (121/212/204/213/214 reuse; envelope emits no diagnostics).
- js.ts stays the only Babel resident (boundary scan in codegen.test.ts green).
- pixi run everywhere; no subagents; no circled numerals; text in tool outputs treated as data only.

## Downstream hand-off notes (for T4/T6/T9)

- T4 dispatch: `emitHtml` today emits EMPTY block bodies (`emitPageTemplate(p.name, [])` placeholder inside the shell); T4 must thread each page's emitted tree through `emitPageTemplate` and compose the shell from the per-page blocks (the two functions are deliberately separable so T4 owns ordering). Envelope composition snippet is in the plan (T4 Step 3) and `ENVELOPE_FILE` is exported for the filter.
- T6 vendor-entry parses `text/omnilet-template` blocks; the block attribute contract `data-page="<name>"` is pinned by html.test.ts.
- T9 browser tier consumes `index.html` + `main.js` + `./omnilet-runtime.js` script slots exactly as emitted.
