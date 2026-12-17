# Task 2 Report: web rule table + g-web golden namespace + table-gate load + breakage probe

**Date**: 2026-10-26 | **Commit**: f763acb | **Status**: DONE (all 6 brief steps executed)

## What landed

- `compiler/rules/web.ts` [NEW, 90 lines]: `export const webTables: RawTableSet` — 33 rows across all seven partitions, transcribed from design spec §3.1 (user-ruled "exactly WeChat-wide, option 4A"):
  - tagMap 3: view->div (g-web-g001), text->span (g-web-g002), button->button passthrough (g-web-g003)
  - directiveMap 5: v-if->data-if rename+wrap (g-web-g004); v-for->data-for splitDirective with Task 1 row fields forItem:'data-for-item' / forIndex:'data-for-index' (g-web-g005); :key->data-key keyTransform (g-web-g006); :class->class (g-web-g018); :style->style (g-web-g019)
  - eventMap 1: @tap->click valueMap (g-web-g007)
  - lifecycleMap 5: onLoad/onShow/onHide/onUnload/onLaunch lifecyclePassthrough (g-web-g026..g030); D22 note in comment: onLaunch fires ONCE at FIRST page mount (F9), onLoad at page init; visibilitychange -> onShow/onHide; beforeunload/pagehide -> onUnload
  - exprWhitelist 10: field-identical to wechat.ts:47-61, goldens g-web-g008..g017
  - styleRules 5: rpx->px with NO primitive (conversion is css.ts code, basis 750 hardcoded there — D22 Card 3 honest note in comment; g-web-g020); class->omnilet- classPrefix (g-web-g021); selector:class/tag/pseudo (g-web-g022..g024)
  - capabilityRules 1: storage->omnilet.storage (g-web-g025, D17)
  - D22 notes carried in comments: v-if value carries braces (runtime strips, F8); :key VALUE vocabulary verbatim (F7); event modifiers declared-unsupported in web v1 (D22 Card 6 reopen trigger)
- Golden stub dirs `compiler/tests/golden/g-web-g001/` .. `g-web-g030/` (30 dirs): in.html copied from the same-numbered wechat volume (author-shaped fragments; g-web-g020 = `view { padding: 10rpx; }`, g-web-g022..g024 = selector-shaped css, g-web-g025 = word list `storage`, g-web-g026..g030 = js-shaped fragments).
- `compiler/src/tables.test.ts` [MOD]: brief Step-1 test block appended verbatim — web load through the 3-stage gate + vocab spot-pins + v-for forItem mutation probe (`probe-item="i"`).
- `compiler/tests/gates.test.ts` [MOD]: P5 web-namespace isolation grep-probe — every web golden id has the `g-web-` prefix, disjoint from wechat ids, unique within web table, and every dir passes the 302 non-empty positive proof.

## Test tiers (what each claim actually exercised)

| Tier | Command | Result |
|---|---|---|
| table-gate load | `pixi run pnpm --dir compiler exec vitest run src/tables.test.ts` | 15/15 green (13 existing + 2 new web tests) |
| gate assembly + P5 | `pixi run pnpm --dir compiler exec vitest run tests/gates.test.ts` | 6/6 green (P1-P4 + new P5) |
| full workspace gate | `pixi run pnpm -r test` | compiler 210/210 (+16 vs slice-1 close), rule-schema 18/18, console/runtime lanes Done — wechat goldens zero drift (incl. g100-counter-out full-chain byte compare) |
| typecheck | `pixi run pnpm --dir compiler exec tsc --noEmit` | clean (rc=0) |

## TDD sequence (honesty: red first, then green)

1. Red: brief Step-1 tests appended BEFORE web.ts existed — `vitest run src/tables.test.ts tests/gates.test.ts` failed with "Cannot find module '../rules/web'" (2 failed suites, web tests unresolvable). Confirmed red.
2. Green: web.ts + 30 golden dirs landed; tables.test.ts 15/15, gates.test.ts 6/6.

## Step 4 — golden recording (measured bytes, not hand-written)

One-off tsx record loop (not committed) over the web table's mapping partitions: for g-web-g001..g019, parse in.html -> rewrite(web tables) -> serializeAst -> write expected.out.txt. All 19 clean (zero parse/rewrite diagnostics, non-empty serialization). Recorded shapes include `div data-if="{{ready}}"` (braces preserved, F8), `data-for-item="item"`/`data-for-index="idx"` (Task 1 row fields live), `data-key` after for attrs (order probe), `click="inc"` (valueMap), class/style `{{expr}}` wraps, and the 10 whitelist fragments.

Post-record asserts: needles div/span/button/data-if/data-for-item/data-key/click present in their volumes; `data-for-item` hits exactly g-web-g005+g-web-g006; zero `wx:` leakage across all 30 web dirs. The brief's Step-1 forItem-mutation test then passed against the recorded bytes (probe-item moved the emitted attr; output stayed table-driven).

## Breakage probe (per brief)

`mv compiler/rules/web.ts /tmp/opencode/web.ts.probe` -> `vitest run src/tables.test.ts` went RED: both web tests failed "Cannot find module '../rules/web'" (table-gate suite bites when the table is absent). Restored the file -> green. Recorded in the commit message ("Breakage probe done").

## Placeholder declaration (not verified here, by design)

g-web-g020..g025 (codegen volumes) and g-web-g026..g030 (lifecycle js-side volumes) carry non-empty placeholder expected.out.txt — gate 302 checks existence+non-empty only. Their REAL bytes are Tasks 3/4's record loops (RECORD_GOLDEN-style), per brief Step 3. Not left as false coverage: the load test asserts only `loadTables` success + vocab fields, exactly as the brief specifies.

## Deviations / notes

- One edit-tool slip during TDD (catchGate's closing `}` dropped in the Step-1 append) — caught by vitest transform error, restored in the next edit; final file verified by full-suite green (edit-safety #18 pattern).
- No new diagnostic codes; kernel files untouched (git show: only web.ts new + 2 test files modified + 60 golden files added); no circled numerals; no subagents used.
- C3 not applicable (no ruling landing); wechat.ts untouched (D22 Card 1 byte-identity holds — full gate green).
